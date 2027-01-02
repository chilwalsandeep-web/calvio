//! Webhooks: an owner's own addresses hear when bookings change. Each call is signed, queued and retried.

use std::cell::RefCell;

use futures_util::future::join_all;
use js_sys::Reflect;
use serde::{Deserialize, Serialize};
use serde_json::value::RawValue;
use serde_json::{Map, Value};
use slots::DAY;
use wasm_bindgen::prelude::*;

use crate::d1::{D1Database, batch, batch_rows, first, num, opt, rows, run, statement};
use crate::http::{Url, send};
use crate::keys::{hex, hmac, random_base64};
use crate::words::User;
use crate::{Env, as_js, from_js, iso, js_text, json, log_error, need, now, parse, random_uuid, refuse, text_of};

const MAX_HOOKS: u32 = 10;
const MAX_TRIES: u32 = 6;
const KEEP_DAYS: i64 = 30;

#[wasm_bindgen(raw_module = "../hooks/webhooks.ts")]
extern "C" {
    /// What can be listened to, which the tools show too.
    #[wasm_bindgen(thread_local_v2)]
    static EVENTS: JsValue;
    /// Started from TypeScript, so what waits on it hears when this part stops.
    #[wasm_bindgen(js_name = flushHooks)]
    fn flush_later(env: &Env, limit: usize, ids: Vec<String>) -> js_sys::Promise;
}
#[wasm_bindgen(raw_module = "../mail/address.ts")]
extern "C" {
    #[wasm_bindgen(js_name = publicUrl, catch)]
    fn public_url(v: &str, env: &Env, what: &str) -> Result<Url, JsValue>;
}
#[wasm_bindgen(raw_module = "../bookings/booking.ts")]
extern "C" {
    /// A team event type's slug as people see it, in SQL.
    #[wasm_bindgen(js_name = slugOf)]
    fn slug_of(table: &str) -> String;
}

fn events() -> Result<Vec<String>, JsValue> {
    EVENTS.with(|e| parse(&from_js(e)?))
}

fn secret() -> String {
    format!("whsec_{}", random_base64(24).replace(['+', '/', '='], ""))
}

/// Public https addresses only, so a webhook can't reach this server, the account service or a private network.
#[wasm_bindgen]
pub fn check_hook_url(v: &str, env: &Env) -> Result<String, JsValue> {
    let u = public_url(v, env, "Webhook addresses")?;
    let host = u.hostname();
    let host = host.strip_suffix('.').unwrap_or(&host);
    let ours = host.strip_suffix("workers.dev").is_some_and(|h| h.is_empty() || h.ends_with('.'));
    need(!ours, "Webhook addresses can't be on workers.dev. Use the address's own domain.", 400)?;
    Ok(u.href())
}

fn events_in(v: Option<&Value>) -> Result<Vec<String>, JsValue> {
    let (mut all, asked) = (events()?, v.and_then(Value::as_array).map_or(&[][..], Vec::as_slice));
    need(!asked.is_empty(), &format!("Pick at least one event. They are {}.", all.join(", ")), 400)?;
    for e in asked {
        let known = e.as_str().is_some_and(|e| all.iter().any(|a| a == e));
        need(known, &format!("Unknown event {}. Use {}.", text_of(Some(e)), all.join(", ")), 400)?;
    }
    all.retain(|a| asked.iter().any(|e| e.as_str() == Some(a)));
    Ok(all)
}

#[wasm_bindgen]
pub fn check_hook_events(v: &str) -> Result<Vec<String>, JsValue> {
    events_in(Some(&parse(v)?))
}

#[derive(Serialize, Deserialize)]
struct Row {
    id: String,
    url: String,
    events: String,
    created_at: f64,
    token_id: Option<String>,
}
#[derive(Serialize)]
struct Shown {
    id: String,
    url: String,
    events: Vec<String>,
    created_at: f64,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    zapier: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    recent: Option<Vec<Delivery>>,
}
impl Row {
    fn shown(self) -> Result<Shown, JsValue> {
        let zapier = self.token_id.is_some_and(|t| !t.is_empty());
        Ok(Shown { id: self.id, url: self.url, events: parse(&self.events)?, created_at: self.created_at, zapier, recent: None })
    }
}
#[derive(Serialize, Deserialize)]
struct Delivery {
    id: String,
    #[serde(skip_serializing)]
    webhook_id: String,
    event: String,
    status: String,
    attempts: i64,
    response_code: Option<i64>,
    error: Option<String>,
    created_at: f64,
    sent_at: Option<f64>,
}

#[wasm_bindgen]
pub async fn list_webhooks(db: D1Database, user: User) -> Result<String, JsValue> {
    let id = [user.id().into()];
    let hooks: Vec<Row> = rows(&db, "SELECT id, url, events, created_at, token_id FROM webhooks WHERE user_id = ? ORDER BY created_at", &id).await?;
    // The last 10 per hook, so one busy hook can't push another's out of the list.
    let sql = "SELECT id, webhook_id, event, status, attempts, response_code, error, created_at, sent_at FROM (
    SELECT *, ROW_NUMBER() OVER (PARTITION BY webhook_id ORDER BY created_at DESC) AS n FROM webhook_deliveries WHERE user_id = ?)
    WHERE n <= 10 ORDER BY created_at DESC";
    let mut recent: Vec<Delivery> = rows(&db, sql, &id).await?;
    let mut list = Vec::with_capacity(hooks.len());
    for h in hooks {
        let of_it;
        (of_it, recent) = recent.into_iter().partition(|d| d.webhook_id == h.id);
        list.push(Shown { recent: Some(of_it), ..h.shown()? });
    }
    json(&list)
}

#[derive(Serialize)]
struct Added {
    pub id: String,
    url: String,
    events: Vec<String>,
    secret: String,
    created_at: i64,
}

/// token: the Zapier key turning it on, which has its own limit.
async fn add(env: &Env, user: &User, url: &str, events: Option<&Value>, token: Option<&str>, max: u32) -> Result<Added, JsValue> {
    #[derive(Deserialize)]
    struct N {
        n: u32,
    }
    let db = env.db();
    let sql = format!("SELECT COUNT(*) AS n FROM webhooks WHERE user_id = ? AND token_id IS {}", if token.is_some() { "NOT NULL" } else { "NULL" });
    let had: Option<N> = first(&db, &sql, &[user.id().into()]).await?;
    need(had.map_or(0, |h| h.n) < max, &format!("You can have up to {max} webhooks"), 400)?;
    let id = format!("wh_{}", random_uuid());
    let url = check_hook_url(url, env)?;
    let events = if events.is_none_or(Value::is_null) { self::events()? } else { events_in(events)? };
    let hook = Added { id, url, events, secret: secret(), created_at: now() };
    let bind = [
        hook.id.as_str().into(),
        user.id().into(),
        hook.url.as_str().into(),
        json(&hook.events)?.into(),
        hook.secret.as_str().into(),
        num(hook.created_at),
        opt(token),
    ];
    run(&db, "INSERT INTO webhooks (id, user_id, url, events, secret, created_at, token_id) VALUES (?, ?, ?, ?, ?, ?, ?)", &bind).await?;
    Ok(hook)
}

/// The secret is returned only here and when it's rolled.
#[wasm_bindgen]
pub async fn add_webhook(env: Env, user: User, a: String) -> Result<String, JsValue> {
    let a: Map<String, Value> = parse(&a)?;
    json(&add(&env, &user, &crate::given(a.get("url")), a.get("events"), None, MAX_HOOKS).await?)
}

/// For a Zap that's turned on, from its own key. Gives back the webhook's id.
pub async fn add_zap(env: &Env, user: &User, url: &str, event: &str, token: &str, max: u32) -> Result<String, JsValue> {
    Ok(add(env, user, url, Some(&serde_json::json!([event])), Some(token), max).await?.id)
}

#[wasm_bindgen]
pub async fn update_webhook(env: Env, user: User, id: String, a: String) -> Result<String, JsValue> {
    let (db, a): (_, Map<String, Value>) = (env.db(), parse(&a)?);
    let sql = "SELECT id, url, events, created_at, token_id FROM webhooks WHERE id = ? AND user_id = ?";
    let Some(cur) = first::<Row>(&db, sql, &[id.into(), user.id().into()]).await? else { return refuse("No such webhook", 404) };
    let mut hook = cur.shown()?;
    need(!hook.zapier, "Zapier looks after this one. Change it in your Zap.", 400)?;
    if let Some(url) = a.get("url") {
        hook.url = check_hook_url(&crate::given(Some(url)), &env)?;
    }
    if let Some(events) = a.get("events") {
        hook.events = events_in(Some(events))?;
    }
    let bind = [hook.url.as_str().into(), json(&hook.events)?.into(), hook.id.as_str().into()];
    run(&db, "UPDATE webhooks SET url = ?, events = ? WHERE id = ?", &bind).await?;
    json(&hook)
}

/// Gives back the new one.
#[wasm_bindgen]
pub async fn roll_webhook_secret(db: D1Database, user: User, id: String) -> Result<String, JsValue> {
    let secret = secret();
    let changed = run(&db, "UPDATE webhooks SET secret = ? WHERE id = ? AND user_id = ?", &[secret.as_str().into(), id.into(), user.id().into()]).await?;
    need(changed == 1, "No such webhook", 404)?;
    Ok(secret)
}

pub async fn remove(db: &D1Database, user_id: &str, id: &str) -> Result<(), JsValue> {
    let changed = run(db, "DELETE FROM webhooks WHERE id = ? AND user_id = ?", &[id.into(), user_id.into()]).await?;
    need(changed == 1, "No such webhook", 404)?;
    run(db, "DELETE FROM webhook_deliveries WHERE webhook_id = ?", &[id.into()]).await.map(|_| ())
}

#[wasm_bindgen]
pub async fn remove_webhook(db: D1Database, user: User, id: String) -> Result<(), JsValue> {
    remove(&db, &user.id(), &id).await
}

#[derive(Serialize)]
struct Payload {
    user_id: String,
    seq: i64,
    #[serde(flatten)]
    body: Body,
}
#[derive(Serialize)]
pub struct Body {
    pub booking: Booking,
}
#[derive(Serialize)]
pub struct Booking {
    pub id: String,
    status: String,
    start: String,
    end: String,
    event_type: EventType,
    guest: Guest,
    answers: Box<RawValue>,
    location: Box<RawValue>,
    meeting_url: Option<String>,
    cancelled_by: Option<String>,
    cancel_reason: Option<String>,
    created_at: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    utm: Option<Box<RawValue>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    form_response_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    series: Option<Series>,
    #[serde(flatten)]
    team: Option<OfTeam>,
}
#[derive(Serialize)]
struct EventType {
    id: String,
    slug: String,
    title: String,
}
#[derive(Serialize)]
struct Guest {
    name: String,
    email: String,
    timezone: Option<String>,
}
#[derive(Serialize)]
struct Series {
    id: String,
    number: Option<i64>,
    of: Option<i64>,
}
#[derive(Serialize)]
struct OfTeam {
    team: Team,
    host: Host,
}
#[derive(Serialize)]
struct Team {
    id: String,
    name: Option<String>,
}
#[derive(Serialize)]
struct Host {
    name: String,
    email: Option<String>,
}

fn kept_json(text: Option<&str>, without: &str) -> Result<Box<RawValue>, JsValue> {
    RawValue::from_string(as_js(text.unwrap_or(without))?).map_err(|e| crate::failed(&e))
}

/// What a delivery says about a booking. Never the guest's private manage link.
async fn payload_for(env: &Env, booking: &str) -> Result<Option<Payload>, JsValue> {
    #[derive(Deserialize)]
    struct Found {
        id: String,
        user_id: String,
        status: String,
        start_utc: f64,
        end_utc: f64,
        event_type_id: String,
        et_slug: String,
        et_title: String,
        guest_name: String,
        guest_email: String,
        guest_tz: Option<String>,
        answers: Option<String>,
        location: Option<String>,
        meet_url: Option<String>,
        cancelled_by: Option<String>,
        cancel_reason: Option<String>,
        created_at: f64,
        utm: Option<String>,
        series_id: Option<String>,
        series_no: Option<i64>,
        series_of: Option<i64>,
        team_id: Option<String>,
        team_name: Option<String>,
        host_name: String,
        host_email: Option<String>,
        ics_seq: i64,
        erased_at: Option<f64>,
    }
    #[derive(Deserialize)]
    struct Form {
        id: String,
    }
    let db = env.db();
    let sql = format!(
        "SELECT b.*, {} AS et_slug, e.title AS et_title, e.team_id, u.name AS host_name, u.email AS host_email, (SELECT t.name FROM team_pages t WHERE t.team_id = e.team_id) AS team_name, (SELECT s.count FROM booking_series s WHERE s.id = b.series_id) AS series_of
    FROM bookings b JOIN event_types e ON e.id = b.event_type_id JOIN users u ON u.id = b.user_id WHERE b.id = ?",
        slug_of("e")
    );
    let found = batch_rows(
        &db,
        vec![statement(&db, &sql, &[booking.into()])?, statement(&db, "SELECT id FROM form_responses WHERE booking_id = ?", &[booking.into()])?],
    )
    .await?;
    let some = |v: Option<String>| v.filter(|v| !v.is_empty());
    let Some(b) = parse::<Vec<Found>>(&from_js(&found[0])?)?.into_iter().next().filter(|b| b.erased_at.is_none_or(|at| at == 0.0)) else { return Ok(None) };
    let form = parse::<Vec<Form>>(&from_js(&found[1])?)?.into_iter().next();
    Ok(Some(Payload {
        user_id: b.user_id,
        seq: b.ics_seq,
        body: Body {
            booking: Booking {
                id: b.id,
                status: b.status,
                start: iso(b.start_utc),
                end: iso(b.end_utc),
                event_type: EventType { id: b.event_type_id, slug: b.et_slug, title: b.et_title },
                guest: Guest { name: b.guest_name, email: b.guest_email, timezone: b.guest_tz },
                answers: kept_json(b.answers.as_deref(), "[]")?,
                location: kept_json(b.location.as_deref(), "null")?,
                meeting_url: b.meet_url,
                cancelled_by: b.cancelled_by,
                cancel_reason: b.cancel_reason,
                created_at: iso(b.created_at),
                utm: some(b.utm).map(|utm| kept_json(Some(&utm), "")).transpose()?,
                form_response_id: form.map(|f| f.id),
                series: some(b.series_id).map(|id| Series { id, number: b.series_no, of: b.series_of }),
                team: some(b.team_id).map(|id| OfTeam { team: Team { id, name: b.team_name }, host: Host { name: b.host_name, email: b.host_email } }),
            },
        },
    }))
}

/// The same for a lookup or a sample.
pub async fn body_for(env: &Env, booking: &str) -> Result<Option<Body>, JsValue> {
    Ok(payload_for(env, booking).await?.map(|p| p.body))
}

#[wasm_bindgen]
pub async fn hook_payload(env: Env, booking: String) -> Result<String, JsValue> {
    json(&payload_for(&env, &booking).await?)
}

/// Cloudflare stopped the run from making more calls. Nothing was tried, so it counts against nothing.
#[wasm_bindgen]
pub fn out_of_calls(e: &JsValue) -> bool {
    let cause = Reflect::get(e, &"cause".into()).unwrap_or_default();
    let said = format!("{} {}", js_text(e), js_text(&cause));
    said.contains("Too many subrequests") || said.contains("Too many API requests")
}

/// Queues a delivery to each of the owner's webhooks that wants this event, and to those of the host who had it before.
/// Never fails what the guest or owner was doing. Whether they were queued.
#[wasm_bindgen]
pub async fn queue_hooks(env: Env, event: String, booking: String, before: Option<String>) -> bool {
    tell(&env, &event, &booking, before.as_deref()).await
}

pub async fn tell(env: &Env, event: &str, booking: &str, before: Option<&str>) -> bool {
    let told = async {
        let Some(p) = payload_for(env, booking).await? else { return Ok(()) };
        // A change is told once however often it's queued. A no-show or a failed email can rightly happen again.
        let once = (!matches!(event, "no_show" | "email_failed")).then(|| format!("{booking}:{event}:{}", p.seq));
        let body = json(&p.body)?;
        for id in [Some(p.user_id.as_str()), before.filter(|b| !b.is_empty())].into_iter().flatten() {
            queue(env, event, id, &body, Some(booking), once.as_deref()).await?;
        }
        Ok::<_, JsValue>(())
    };
    let told = told.await;
    if let Err(e) = &told {
        log_error(&format!("webhooks not queued {event} {booking}"), e);
    }
    told.is_ok()
}

/// Tells the owner's webhooks that a visitor sent a routing form. body: JSON of what it says.
pub async fn tell_form(env: &Env, user_id: &str, response: &str, body: &str) {
    if let Err(e) = queue(env, "form_submitted", user_id, body, Some(response), None).await {
        log_error(&format!("webhooks not queued form_submitted {response}"), &e);
    }
}

/// Tells the owner's webhooks which bookings lost their guest, so receivers can delete their copies. Never who it was.
#[wasm_bindgen]
pub async fn queue_guest_deleted(env: Env, user_id: String, bookings: Vec<String>) -> Result<(), JsValue> {
    let body = json(&serde_json::json!({ "bookings": bookings }))?;
    if let Err(e) = queue(&env, "guest_deleted", &user_id, &body, None, None).await {
        log_error("webhooks not queued guest_deleted", &e);
    }
    Ok(())
}

/// about: the booking or form response it's about, so deleting a guest can find it. once: the same for every try at telling one change.
async fn queue(env: &Env, event: &str, user_id: &str, body: &str, about: Option<&str>, once: Option<&str>) -> Result<(), JsValue> {
    #[derive(Deserialize)]
    struct Hook {
        id: String,
        events: String,
    }
    let (db, mut wanted) = (env.db(), Vec::new());
    for h in rows::<Hook>(&db, "SELECT id, events FROM webhooks WHERE user_id = ?", &[user_id.into()]).await? {
        if parse::<Vec<String>>(&h.events)?.iter().any(|e| e == event) {
            wanted.push(h.id);
        }
    }
    if wanted.is_empty() {
        return Ok(());
    }
    let at = now();
    let ids: Vec<String> = wanted.iter().map(|h| once.map_or_else(|| format!("whd_{}", random_uuid()), |once| format!("whd_{once}:{h}"))).collect();
    let sql =
        "INSERT OR IGNORE INTO webhook_deliveries (id, webhook_id, user_id, event, payload, booking_id, next_at, created_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?)";
    let add = |(id, hook): (&String, &String)| {
        // What was said about the booking goes after these, in the same object.
        let payload = format!("{{\"id\":{},\"event\":{},\"created_at\":\"{}\",{}", json(id)?, json(&event)?, iso(at as f64), &body[1..]);
        let bind = [id.into(), hook.into(), user_id.into(), event.into(), payload.into(), opt(about), num(at), num(at)];
        statement(&db, sql, &bind)
    };
    batch(&db, ids.iter().zip(&wanted).map(add).collect::<Result<_, _>>()?).await?;
    // Only these rows: anything else due is the timer's, so a short request never strands claimed rows.
    if let Some(wait) = env.wait_until() {
        wait.call1(env, &flush_later(env, ids.len(), ids))?;
    }
    Ok(())
}

/// HMAC-SHA256 of "timestamp.body", so the receiver can check it came from this server and isn't replayed late.
#[wasm_bindgen]
pub async fn sign_hook(secret: String, timestamp: f64, body: String) -> Result<String, JsValue> {
    let mac = hmac("SHA-256", &secret, &format!("{timestamp}.{body}")).await?;
    Ok(hex(&mac))
}

/// Finished deliveries hold guests' details, so they go after a month. A page at a time, by the index the queue uses.
#[wasm_bindgen]
pub async fn prune_hooks(db: D1Database, now: f64) -> Result<(), JsValue> {
    let sql = "DELETE FROM webhook_deliveries WHERE id IN (SELECT id FROM webhook_deliveries WHERE status IN ('sent', 'failed') AND next_at < ? LIMIT 1000)";
    run(&db, sql, &[num(now as i64 - KEEP_DAYS * DAY)]).await.map(|_| ())
}

#[derive(Deserialize)]
struct Claimed {
    id: String,
    webhook_id: String,
    payload: String,
    attempts: u32,
}
#[derive(Deserialize)]
struct Hook {
    url: String,
    secret: String,
    token_id: Option<String>,
    user_id: String,
}

/// Sends what's due, six at a time, so one slow address can't hold up the rest of the batch. Rows are claimed first, so two runs never
/// send the same delivery. Gives back how many were dealt with, failed ones too: the timer asks for another batch after a full one.
/// Those put back for lack of calls don't count.
#[wasm_bindgen]
pub async fn flush_hooks(env: Env, limit: f64, ids: Option<Vec<String>>) -> Result<u32, JsValue> {
    let (db, at) = (env.db(), now());
    let only = ids.as_ref().map_or_default(|ids| format!(" AND id IN ({})", vec!["?"; ids.len()].join(", ")));
    let sql = format!(
        "UPDATE webhook_deliveries SET status = 'sending', next_at = ? WHERE id IN
      (SELECT id FROM webhook_deliveries AS d WHERE status IN ('pending', 'sending') AND next_at <= ?{only}
        -- A receiver who deleted their copy mustn't get the guest again, so this waits for all that still names one.
        AND NOT (event = 'guest_deleted' AND EXISTS (SELECT 1 FROM webhook_deliveries w JOIN bookings b ON b.id = w.booking_id
          WHERE w.webhook_id = d.webhook_id AND w.status IN ('pending', 'sending') AND b.erased_at IS NOT NULL))
        ORDER BY next_at LIMIT ?)
      RETURNING id, webhook_id, payload, attempts"
    );
    let mut bind = vec![num(at + 10 * 60_000), num(at)];
    bind.extend(ids.into_iter().flatten().map(JsValue::from));
    bind.push(limit.into());
    let due = RefCell::new(rows::<Claimed>(&db, &sql, &bind).await?.into_iter());
    // A Worker holds 6 connections open at once and queues the rest; pull from one list so each timeout starts when its call does.
    let one_by_one = async || {
        let mut done = 0;
        loop {
            let Some(r) = due.borrow_mut().next() else { return Ok::<_, JsValue>(done) };
            done += u32::from(deliver(&db, &r, at).await?);
            // A deleted guest's last delivery leaves no copy behind.
            let sql = "DELETE FROM webhook_deliveries WHERE id = ? AND status IN ('sent', 'failed') AND booking_id IN (SELECT id FROM bookings WHERE erased_at IS NOT NULL)";
            run(&db, sql, &[r.id.as_str().into()]).await?;
        }
    };
    // All of them finish, whatever happens to one.
    join_all((0..6).map(|_| one_by_one())).await.into_iter().sum()
}

/// Makes one call and keeps how it went. Whether it was tried.
async fn deliver(db: &D1Database, r: &Claimed, at: i64) -> Result<bool, JsValue> {
    let id = JsValue::from(r.id.as_str());
    let hook: Option<Hook> = first(db, "SELECT url, secret, token_id, user_id FROM webhooks WHERE id = ?", &[r.webhook_id.as_str().into()]).await?;
    let Some(hook) = hook else {
        run(db, "DELETE FROM webhook_deliveries WHERE id = ?", &[id]).await?;
        return Ok(true);
    };
    let tries = r.attempts + 1;
    let (code, error) = match call(&hook, r).await {
        // Zapier says this once a Zap is gone.
        Ok(410) if hook.token_id.as_ref().is_some_and(|t| !t.is_empty()) => {
            // Someone else may have removed it already.
            let _ = remove(db, &hook.user_id, &r.webhook_id).await;
            return Ok(true);
        }
        Ok(code @ 200..=299) => (Some(code), None),
        Ok(code) => (Some(code), Some(format!("The address answered {code}"))),
        Err(e) if out_of_calls(&e) => {
            run(db, "UPDATE webhook_deliveries SET status = 'pending', next_at = ? WHERE id = ?", &[num(at), id]).await?;
            return Ok(false);
        }
        Err(e) => {
            let late = Reflect::get(&e, &"name".into()).is_ok_and(|n| n == "TimeoutError");
            (None, Some(if late { "No answer within 10 seconds" } else { "Couldn't reach the address" }.into()))
        }
    };
    let code = opt(code);
    let Some(error) = error else {
        let sql = "UPDATE webhook_deliveries SET status = 'sent', attempts = ?, response_code = ?, error = NULL, sent_at = ? WHERE id = ?";
        run(db, sql, &[tries.into(), code, num(now()), id]).await?;
        return Ok(true);
    };
    let sql = "UPDATE webhook_deliveries SET status = ?, attempts = ?, response_code = ?, error = ?, next_at = ? WHERE id = ?";
    let status = if tries >= MAX_TRIES { "failed" } else { "pending" };
    run(db, sql, &[status.into(), tries.into(), code, error.into(), num(now() + 2_i64.pow(tries) * 60_000), id]).await?;
    Ok(true)
}

async fn call(hook: &Hook, r: &Claimed) -> Result<u16, JsValue> {
    let at = now().div_euclid(1000);
    let signature = format!("v1={}", sign_hook(hook.secret.clone(), at as f64, r.payload.clone()).await?);
    let headers = [("content-type", "application/json"), ("webhook-id", &r.id), ("webhook-timestamp", &at.to_string()), ("webhook-signature", &signature)];
    Ok(send(&hook.url, "POST", &headers, &r.payload.as_str().into(), true).await?.status())
}
