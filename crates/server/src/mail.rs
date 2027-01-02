//! Booking emails: queued in the emails table, and sent by a swappable sender. A failed send is logged and retried later; it never touches the booking.

use std::collections::HashSet;

use futures_util::future::{join, try_join3};
use js_sys::{Array, Function, JsString, Object, Promise, Reflect};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use slots::DAY;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;

use crate::d1::{D1Database, Statement, batch, batch_rows, first, num, opt, rows, run, statement};
use crate::hooks::{out_of_calls, tell};
use crate::http::{Response, Url, send};
use crate::keys::{base64, bytes_of, hmac, hmac_fits};
use crate::mails::{Block, Booking, Context, EventType, Host, Link, MANAGE, Mail, Meeting, Who, build, fold, render, timed};
use crate::words::{User, in_lang, say};
use crate::{Env, cut, from_js, guest_site, js_text, json, log_error, now, num_of, object, over_limit, parse, to_js};

const HOUR: i64 = 3_600_000;
/// Stands for the link that takes someone off a waitlist.
const LEAVE: &str = "%LEAVE_URL%";

#[wasm_bindgen(raw_module = "../mail/email.ts")]
extern "C" {
    /// A mail the daily cap holds back. It waits without using up a try.
    type Held;
    #[wasm_bindgen(constructor)]
    fn new(why: &str, until: f64) -> Held;
    #[wasm_bindgen(method, getter)]
    fn until(this: &Held) -> f64;
    #[wasm_bindgen(method, getter)]
    fn message(this: &Held) -> String;

    // These two are started from TypeScript, so what waits on them hears when this part stops.
    #[wasm_bindgen(js_name = flush)]
    pub fn flush_later(env: &Env) -> Promise;
    #[wasm_bindgen(js_name = told)]
    fn told_later(env: &Env, ids: Vec<String>, status: &str, seq: Option<f64>) -> Promise;
}
#[wasm_bindgen(raw_module = "../bookings/booking.ts")]
extern "C" {
    // The ids of the emails that told the guest of a booking's time and asked whether they're coming, and an event type by its id, all in SQL.
    #[wasm_bindgen(thread_local_v2)]
    static TIME_MAIL: JsString;
    #[wasm_bindgen(thread_local_v2)]
    static CONFIRM_MAIL: JsString;
    #[wasm_bindgen(thread_local_v2)]
    static TYPE_BY_ID: JsString;
    /// The others who join a booking.
    #[wasm_bindgen(js_name = matesOf, catch)]
    async fn mates_of(db: &D1Database, booking: &str) -> Result<JsValue, JsValue>;
    /// The event type as a booking uses it.
    #[wasm_bindgen(js_name = typeFor, catch)]
    fn type_for(et: &JsValue, b: &JsValue) -> Result<JsValue, JsValue>;
    #[wasm_bindgen(js_name = planRelease, catch)]
    async fn plan_release(db: &D1Database, id: &str, scheduled: f64) -> Result<JsValue, JsValue>;
}
#[wasm_bindgen(raw_module = "../plan/plan.ts")]
extern "C" {
    /// What to warn an owner of whose month is nearly or fully used. null: nothing.
    #[wasm_bindgen(js_name = limitWarning, catch)]
    async fn limit_warning(env: &Env, user: &User) -> Result<JsValue, JsValue>;
}
#[wasm_bindgen(raw_module = "../calendar/connections.ts")]
extern "C" {
    /// An error for a service's refusal: the status and its own short code.
    #[wasm_bindgen(catch)]
    async fn refusal(what: &str, res: &Response, code: &Closure<dyn Fn(JsValue) -> JsValue>) -> Result<JsValue, JsValue>;
}
#[wasm_bindgen]
extern "C" {
    /// Cloudflare's own way to send.
    type Binding;
    #[wasm_bindgen(method, catch, js_name = send)]
    async fn send_mail(this: &Binding, mail: &Object) -> Result<JsValue, JsValue>;
}

/* What this server can do */

#[wasm_bindgen]
pub fn email_on(env: &Env) -> bool {
    env.has("EMAIL_FROM") && (env.has("EMAIL") || env.has("RESEND_API_KEY"))
}

/// Whether delivery results come back, which freeing unconfirmed times relies on. Only Resend sends them.
#[wasm_bindgen]
pub fn hears_back(env: &Env) -> bool {
    !env.has("EMAIL") && env.has("RESEND_WEBHOOK_SECRET")
}

#[wasm_bindgen]
pub fn signup(env: &Env) -> String {
    crate::trim(&env.get("SIGNUP").unwrap_or_default()).to_lowercase()
}

/// Whether strangers can have an account here.
#[wasm_bindgen]
pub fn strangers_join(env: &Env) -> bool {
    env.has("ACCOUNT_URL") || signup(env) == "open"
}

/// What guests' private links are made with.
#[wasm_bindgen]
pub fn link_key(env: &Env) -> Option<String> {
    env.get("LINK_KEY").filter(|k| !k.is_empty()).or_else(|| env.get("OWNER_TOKEN"))
}
fn link_key_set(env: &Env) -> Option<String> {
    link_key(env).filter(|k| !k.is_empty())
}

/// Where anyone can sign up, whether the email this owner signs in with is verified. Elsewhere they're trusted.
pub async fn is_verified(env: &Env, user: &User) -> Result<bool, JsValue> {
    if env.has("ACCOUNT_URL") {
        return Ok(user.account_verified().is_truthy());
    }
    if !strangers_join(env) {
        return Ok(true);
    }
    let found: Option<Value> = first(&env.db(), "SELECT 1 FROM identities WHERE user_id = ? AND email_verified = 1", &[user.id().into()]).await?;
    Ok(found.is_some())
}

/// Whether guests see the owner's name as the sender. Only for a verified owner, so nobody can quickly pose as someone else.
pub async fn shows_owner(env: &Env, user: &User) -> Result<bool, JsValue> {
    Ok(user.hide_app_name().is_truthy() && is_verified(env, user).await?)
}
#[wasm_bindgen]
pub async fn sends_as_owner(env: Env, user: User) -> Result<bool, JsValue> {
    shows_owner(&env, &user).await
}

/* Sending */

/// The address in "Name <address>", and what comes before it.
fn address_in(line: &str) -> Option<(&str, &str)> {
    let (before, address) = line.trim_end_matches(crate::is_space).strip_suffix('>')?.rsplit_once('<')?;
    (!address.is_empty() && !address.contains('>')).then_some((before, address))
}

/// The sender line with another name on the server's own address. Anything that could end the name early is dropped.
#[wasm_bindgen]
pub fn sender_line(from: &str, name: Option<String>) -> String {
    let clean = name.unwrap_or_default().replace(|c: char| c.is_ascii_control() || matches!(c, '"' | '\\' | '<' | '>'), "");
    match crate::trim(&clean) {
        "" => from.into(),
        name => format!("\"{name}\" <{}>", address_in(from).map_or_else(|| crate::trim(from), |(_, address)| address)),
    }
}

/// The only way mail leaves: through the EMAIL binding when there is one, else Resend, and never past `EMAIL_DAILY_CAP`.
/// The cap counts tries in a UTC day, so a failed send uses one up too.
/// The last fifth, rounded down, is kept for sign-in links (keys "magic:"), so nobody is locked out by booking mail. A hosted copy sends none.
/// The key is the same on every try of one email, so the provider can drop a repeat. Gives back the provider's id for it.
async fn leave(env: &Env, m: &Mail, key: &str) -> Result<JsValue, JsValue> {
    if let Some(cap) = env.get("EMAIL_DAILY_CAP") {
        // A cap that can't be read stops everything: it must never mean no cap.
        if cap.starts_with('0') || cap.is_empty() || !cap.bytes().all(|c| c.is_ascii_digit()) {
            return Err(Held::new("EMAIL_DAILY_CAP isn't a whole number above 0", (now() + HOUR) as f64).into());
        }
        let (db, cap) = (env.db(), cap.parse().unwrap_or(u32::MAX));
        let kept = if env.has("ACCOUNT_URL") { 0 } else { cap / 5 };
        // Everything else is counted on its own first, so a mail turned away here takes nothing from the kept part.
        if (!key.starts_with("magic:") && over_limit(&db, "mail:other", cap - kept, 1440).await?.is_truthy())
            || over_limit(&db, "mail", cap, 1440).await?.is_truthy()
        {
            return Err(Held::new("Daily email cap", ((now().div_euclid(DAY) + 1) * DAY) as f64).into());
        }
    }
    let binding = env.value("EMAIL");
    if binding.is_truthy() { through_cloudflare(env, binding.unchecked_ref(), m).await } else { through_resend(env, m, key).await }
}

#[wasm_bindgen]
pub async fn send_mail(env: Env, mail: String, key: String) -> Result<JsValue, JsValue> {
    leave(&env, &parse(&mail)?, &key).await
}

/// Resend alone, past any cap.
#[wasm_bindgen]
pub async fn send_by_resend(env: Env, mail: String, key: String) -> Result<JsValue, JsValue> {
    through_resend(&env, &parse(&mail)?, &key).await
}

fn sender(env: &Env, m: &Mail) -> String {
    sender_line(&env.get("EMAIL_FROM").unwrap_or_default(), m.from_name.clone())
}

/// Refusals that trying again won't change.
const FINAL: [&str; 6] = [
    "Resend 400",
    "Resend 422",
    "Cloudflare E_RECIPIENT_NOT_ALLOWED",
    "Cloudflare E_RECIPIENT_PLAN_RESTRICTED",
    "Cloudflare E_RECIPIENT_SUPPRESSED",
    "Cloudflare E_VALIDATION_ERROR",
];

async fn through_cloudflare(env: &Env, binding: &Binding, m: &Mail) -> Result<JsValue, JsValue> {
    let line = sender(env, m);
    let from = match address_in(&line) {
        Some((name, email)) => {
            let name = name.trim_start_matches(crate::is_space);
            let name = name.strip_prefix('"').unwrap_or(name).trim_end_matches(crate::is_space);
            match name.strip_suffix('"').unwrap_or(name) {
                "" => email.into(),
                name => object(&[("name", name.into()), ("email", email.into())])?.into(),
            }
        }
        None => crate::trim(&line).into(),
    };
    let mut mail = vec![
        ("from", from),
        ("to", m.to.as_str().into()),
        ("subject", m.subject.as_str().into()),
        ("text", m.text.as_str().into()),
        ("html", m.html.as_str().into()),
    ];
    mail.extend(m.reply_to.as_deref().filter(|r| !r.is_empty()).map(|r| ("replyTo", r.into())));
    if let Some(ics) = &m.ics {
        let file = object(&[
            ("filename", "invite.ics".into()),
            ("content", base64(ics.body.as_bytes()).into()),
            ("type", format!("text/calendar; method={}; charset=UTF-8", ics.method).into()),
            ("disposition", "attachment".into()),
        ])?;
        mail.push(("attachments", Array::of1(&file).into()));
    }
    let sent = match binding.send_mail(&object(&mail)?).await {
        Ok(sent) => Reflect::get(&sent, &"messageId".into()),
        Err(e) => Err(e),
    };
    sent.map_err(|e| {
        if out_of_calls(&e) {
            return e;
        }
        // Only the code is kept: Cloudflare's message can hold the address.
        let code = Reflect::get(&e, &"code".into()).ok().and_then(|c| c.as_string()).unwrap_or_default();
        let known = code.strip_prefix("E_").is_some_and(|c| (1..=60).contains(&c.len()) && c.bytes().all(|c| c.is_ascii_uppercase() || c == b'_'));
        js_sys::Error::new(&format!("Cloudflare {}", if known { &code } else { "error" })).into()
    })
}

async fn through_resend(env: &Env, m: &Mail, key: &str) -> Result<JsValue, JsValue> {
    #[derive(Serialize)]
    struct File<'a> {
        filename: &'a str,
        content: String,
        content_type: String,
    }
    #[derive(Serialize)]
    struct Body<'a> {
        from: String,
        to: [&'a str; 1],
        subject: &'a str,
        text: &'a str,
        html: &'a str,
        #[serde(skip_serializing_if = "Option::is_none")]
        reply_to: Option<&'a str>,
        #[serde(skip_serializing_if = "Option::is_none")]
        attachments: Option<[File<'a>; 1]>,
    }
    let file = |f: &crate::mails::File| {
        [File { filename: "invite.ics", content: base64(f.body.as_bytes()), content_type: format!("text/calendar; method={}; charset=UTF-8", f.method) }]
    };
    let body = json(&Body {
        from: sender(env, m),
        to: [&m.to],
        subject: &m.subject,
        text: &m.text,
        html: &m.html,
        reply_to: m.reply_to.as_deref().filter(|r| !r.is_empty()),
        attachments: m.ics.as_ref().map(file),
    })?;
    let url = env.get("RESEND_API_URL").filter(|u| !u.is_empty()).unwrap_or_else(|| "https://api.resend.com".into()) + "/emails";
    let auth = format!("Bearer {}", env.get("RESEND_API_KEY").unwrap_or_else(|| "undefined".into()));
    let res = send(&url, "POST", &[("authorization", &auth), ("content-type", "application/json"), ("idempotency-key", key)], &body.into(), false).await?;
    if !res.ok() {
        let name = Closure::new(|said: JsValue| Reflect::get(&said, &"name".into()).unwrap_or_default());
        return Err(refusal("Resend", &res, &name).await?);
    }
    let said = res.json().await.unwrap_or(JsValue::NULL);
    Ok(Reflect::get(&said, &"id".into()).ok().filter(|id| !id.is_undefined()).unwrap_or(JsValue::NULL))
}

/* Delivery results */

/// Whether Resend sent this body in the last 5 minutes. Its signature is base64 HMAC-SHA256 of "id.timestamp.body", and there can be several.
async fn from_resend(secret: &str, id: &str, at: &str, signatures: &str, body: &str) -> Result<bool, JsValue> {
    let age = (now() as f64 / 1000.0 - num_of(&at.into())).abs();
    if id.is_empty() || at.is_empty() || age.is_nan() || age > 300.0 {
        return Ok(false);
    }
    let (key, said) = (bytes_of(secret.strip_prefix("whsec_").unwrap_or(secret))?, format!("{id}.{at}.{body}"));
    for s in signatures.split(' ') {
        let Some(s) = s.strip_prefix("v1,").filter(|s| s.len() == 44 && s.ends_with('=')) else { continue };
        if s.bytes().take(43).all(|c| c.is_ascii_alphanumeric() || matches!(c, b'+' | b'/')) && hmac_fits(&key, &bytes_of(s)?, &said).await? {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Takes one delivery event and gives the status to answer with. Anything but 2xx makes Resend try again later.
#[wasm_bindgen]
pub async fn delivery_event(env: Env, id: String, at: String, signatures: String, body: String) -> Result<u16, JsValue> {
    #[derive(Deserialize)]
    struct Found {
        id: String,
        booking_id: Option<String>,
    }
    if !from_resend(&env.get("RESEND_WEBHOOK_SECRET").unwrap_or_default(), &id, &at, &signatures, &body).await? {
        return Ok(401);
    }
    let e: Value = parse(&from_js(&to_js(&body)?)?)?;
    // Resend's delivery events, as we keep them. "blocked" never left Resend: the address is on its do-not-send list, or sending failed there.
    // Results only move forward, so a repeat or a late "delayed" changes nothing. A server can take an email and bounce it afterwards.
    let (result, rank) = match e.get("type").and_then(Value::as_str).unwrap_or_default() {
        "email.delivery_delayed" => ("delayed", 1),
        "email.delivered" => ("delivered", 2),
        "email.bounced" => ("bounced", 3),
        "email.suppressed" | "email.failed" => ("blocked", 3),
        "email.complained" => ("complained", 3),
        _ => return Ok(200),
    };
    let id = e.pointer("/data/email_id").map_or(Ok(JsValue::NULL), |id| js_sys::JSON::parse(&json(id)?))?;
    if !id.is_truthy() {
        return Ok(200);
    }
    let db = env.db();
    let sql = "UPDATE emails SET delivery = ?, delivery_at = ? WHERE provider_id = ?
      AND CASE WHEN delivery IS NULL THEN 0 WHEN delivery = 'delayed' THEN 1 WHEN delivery = 'delivered' THEN 2 ELSE 3 END < ? RETURNING id, booking_id";
    if let Some(m) = first::<Found>(&db, sql, &[result.into(), num(now()), id.clone(), rank.into()]).await? {
        if matches!(result, "bounced" | "blocked") {
            warn_owner(&env, &m.id, m.booking_id.as_deref()).await?;
        }
        return Ok(200);
    }
    if first::<Value>(&db, "SELECT 1 FROM emails WHERE provider_id = ?", &[id]).await?.is_some() {
        return Ok(200);
    }
    // It can beat our own note of the email's id. After that it's not a booking email, such as a sign-in link.
    let sent = js_sys::Date::parse(&crate::text_of(e.get("created_at")));
    Ok(if now() as f64 - sent < 120_000.0 { 503 } else { 200 })
}

/// Tells the owner their guest wasn't told about a booking's present time. Each email fails once, and only the first to fail for that time is told about.
async fn warn_owner(env: &Env, mail: &str, booking: Option<&str>) -> Result<(), JsValue> {
    let (time, confirm) = (TIME_MAIL.with(|s| String::from(s)), CONFIRM_MAIL.with(|s| String::from(s)));
    let sql = format!(
        "SELECT 1 FROM bookings b WHERE b.id = ? AND b.status = 'confirmed' AND b.end_utc > ? AND ? IN ({time}, {confirm})
      AND NOT EXISTS (SELECT 1 FROM emails m WHERE m.id IN ({time}, {confirm}) AND m.id <> ? AND (m.status = 'failed' OR m.delivery IN ('bounced', 'blocked')))"
    );
    let b: Option<Value> = first(&env.db(), &sql, &[opt(booking), num(now()), mail.into(), mail.into()]).await?;
    if let (Some(_), Some(booking)) = (b, booking) {
        // Boxed, since telling can end in sending, which can end here.
        Box::pin(tell_all(env, "email_failed", booking, &Extra::default(), None, None)).await?;
    }
    Ok(())
}

/* Private links: derived from the booking id and the access key, so any email can carry one while the database keeps only a hash. */

async fn derive(key: &str, what: &str) -> Result<String, JsValue> {
    let mac = hmac("SHA-256", key, what).await?;
    Ok(base64(&mac[..24]).replace('+', "-").replace('/', "_"))
}
pub async fn manage_token_of(key: &str, booking: &str) -> Result<String, JsValue> {
    derive(key, &format!("manage:{booking}")).await
}
#[wasm_bindgen]
pub async fn manage_token(key: String, booking: String) -> Result<String, JsValue> {
    manage_token_of(&key, &booking).await
}
/// For the link that takes someone off a waitlist.
#[wasm_bindgen]
pub async fn wait_token(key: String, entry: String) -> Result<String, JsValue> {
    derive(&key, &format!("wait:{entry}")).await
}

/// The last line of a calendar invitation: the guest's own link. fixed: they can only cancel.
#[wasm_bindgen]
pub async fn invite_line(env: Env, user: User, booking: String, lang: Option<String>, fixed: bool) -> Result<Option<String>, JsValue> {
    let home = match (env.origin(), env.get("APP_URL").filter(|u| !u.is_empty())) {
        (Some(origin), _) => origin,
        (None, Some(app)) => Url::new(&app)?.origin(),
        (None, None) => return Ok(None),
    };
    let Some(key) = link_key_set(&env).filter(|_| !home.is_empty()) else { return Ok(None) };
    let url = format!("{}/manage/{}", String::from(guest_site(&env, &user.id(), &home).await?), manage_token_of(&key, &booking).await?);
    in_lang(lang.as_deref(), || say(invite_words(fixed), &[("url", &url)])).map(Some)
}
fn invite_words(fixed: bool) -> &'static str {
    if fixed { "Cancel at {url}" } else { "Move or cancel at {url}" }
}

/// That line once the guest's moves are used up: only the words change, so the link stays as it was sent.
#[wasm_bindgen]
#[allow(clippy::needless_pass_by_value)] // JavaScript hands it over.
pub fn drop_move_words(text: &str, lang: Option<String>) -> Result<String, JsValue> {
    let words = |fixed| in_lang(lang.as_deref(), || Ok(say(invite_words(fixed), &[("url", "\0")])?.split('\0').next().unwrap_or_default().to_owned()));
    let from = words(false)?;
    Ok(match text.rfind(&from) {
        Some(at) if text[at..].contains("/manage/") => format!("{}{}{}", &text[..at], words(true)?, &text[at + from.len()..]),
        _ => text.into(),
    })
}

/// For an entry a second guest is about to read: the first one's link stops working there.
#[wasm_bindgen]
pub fn drop_invite_link(text: &str) -> String {
    const BEFORE: &str = "/manage/";
    let (mut out, mut rest) = (String::with_capacity(text.len()), text);
    while let Some(at) = rest.find(BEFORE) {
        let after = at + BEFORE.len();
        out.push_str(&rest[..after]);
        rest = &rest[after..];
        if rest.len() >= 32 && rest.bytes().take(32).all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_')) {
            rest = &rest[32..];
        }
    }
    out + rest
}

/* Queueing */

/// What's known about a change besides its kind and booking.
#[derive(Default, Deserialize)]
#[serde(default)]
struct Extra {
    by: Option<String>,
    reason: Option<String>,
    origin: Option<String>,
    closed: bool,
    /// A reminder is for the booking as it was set at this time.
    scheduled: Option<i64>,
    /// Every booking it happened to at once. They share one email.
    run: Option<Vec<String>>,
    /// From the timer: the `ics_seq` of the change being told.
    of: Option<f64>,
    /// The calendar event of the host who had it.
    event: Option<String>,
}

/// Queues the emails for something that happened, and tells the webhooks. The id makes a second call for the same thing do nothing.
/// actor: the admin who did it for the host. from: the host who had it, when another took it over.
#[wasm_bindgen]
pub async fn notify(env: Env, kind: String, booking: String, extra: String, actor: Option<User>, from: Option<User>) -> Result<(), JsValue> {
    tell_all(&env, &kind, &booking, &parse(&extra)?, actor.as_ref(), from.as_ref()).await
}

/// For a booking made here.
pub async fn tell_booked(env: &Env, booking: &str, origin: Option<String>) -> Result<(), JsValue> {
    tell_all(env, "booked", booking, &Extra { origin, ..Extra::default() }, None, None).await
}

async fn tell_all(env: &Env, kind: &str, booking: &str, extra: &Extra, actor: Option<&User>, from: Option<&User>) -> Result<(), JsValue> {
    // Webhooks hear about the same changes, whether or not emails are on. Reminders aren't changes.
    let hooks = async |booking: &str| {
        timed(kind) || kind == "kept" || tell(env, if kind == "moved" { "rescheduled" } else { kind }, booking, from.map(User::id).as_deref()).await
    };
    let mails = async || queue(env, kind, booking, extra, actor, from, 0.0).await;
    let mut queued;
    if let Some(ids) = &extra.run {
        // The email first: sent again it's dropped, so a run that's cut short here and finished later doesn't repeat it.
        queued = mails().await?;
        for id in ids {
            queued &= hooks(id).await;
        }
    } else {
        let (told, mailed) = join(hooks(booking), mails()).await;
        queued = told && mailed?;
    }
    // The status a booking has after each change that notes it's owed.
    let status = match kind {
        "booked" | "moved" => "confirmed",
        "requested" => "pending",
        "cancelled" => "cancelled",
        "declined" => "declined",
        _ => return Ok(()),
    };
    // One that couldn't be queued keeps the booking's note, so the timer queues it again. What did get queued is not sent twice.
    // A closing account marks its whole round at once: a query each would go over the free plan's count.
    if !queued || extra.closed {
        return Ok(());
    }
    // After the answer where there is one: nobody waits for this. The timer marks one meeting of a run and sees to the rest.
    let ids = extra.run.clone().filter(|_| extra.of.is_none()).unwrap_or_else(|| vec![booking.into()]);
    let done = told_later(env, ids, status, extra.of);
    match env.wait_until() {
        Some(wait) => wait.call1(env, &done),
        None => JsFuture::from(done).await,
    }
    .map(|_| ())
}

/// Both are queued, so nothing is owed, unless the booking has changed again since. One whose calendar change failed on the way (-2) gets its first retry.
#[wasm_bindgen]
pub async fn told(db: D1Database, ids: String, status: String, seq: Option<f64>) -> Result<(), JsValue> {
    let sql =
        "UPDATE bookings SET calendar_retry_at = CASE WHEN calendar_tries = -2 THEN ?1 END, calendar_tries = CASE WHEN calendar_tries = -2 THEN 1 ELSE 0 END
  WHERE id IN (SELECT value FROM json_each(?2)) AND calendar_tries < 0 AND status = ?3 AND (?4 IS NULL OR ics_seq = ?4)";
    run(&db, sql, &[num(now() + 300_000), ids.into(), status.into(), opt(seq)]).await.map(|_| ())
}

/// The "booked" mail once more, to the guest only and under its own key: for a join link made after they were told.
#[wasm_bindgen]
pub async fn mail_link(env: Env, ids: Vec<String>, mark: f64) -> Result<(), JsValue> {
    let Some(booking) = ids.first().cloned() else { return Ok(()) };
    let extra = Extra { run: Some(ids).filter(|ids| ids.len() > 1), ..Extra::default() };
    queue(&env, "booked", &booking, &extra, None, None, mark).await.map(|_| ())
}

/// Whether the emails were queued. link: when a join link was made, for the mail that's only about that.
async fn queue(env: &Env, kind: &str, booking: &str, extra: &Extra, actor: Option<&User>, from: Option<&User>, link: f64) -> Result<bool, JsValue> {
    let Err(e) = add_mails(env, kind, booking, extra, actor, from, link).await else { return Ok(true) };
    log_error(&format!("emails not queued {kind} {booking}"), &e);
    // A booking's own mails are queued again by queue_missed; a link mail has nobody to do that, so its caller hears of it.
    if link == 0.0 { Ok(false) } else { Err(e) }
}

/// A row's JSON columns, read.
fn meeting(row: &JsValue, columns: &[(&str, &str)]) -> Result<Value, JsValue> {
    let mut row: Value = parse(&from_js(row)?)?;
    for (column, without) in columns {
        let text = row[*column].as_str().unwrap_or(without);
        row[*column] = parse(&from_js(&to_js(text)?)?)?;
    }
    Ok(row)
}
fn shaped<T: serde::de::DeserializeOwned>(v: Value) -> Result<T, JsValue> {
    serde_json::from_value(v).map_err(|e| crate::failed(&e))
}

#[allow(clippy::too_many_lines)] // One change, from its rows to its mails.
async fn add_mails(env: &Env, kind: &str, booking: &str, extra: &Extra, actor: Option<&User>, from: Option<&User>, link: f64) -> Result<(), JsValue> {
    #[derive(Deserialize)]
    struct Guest {
        email: String,
    }
    #[derive(Deserialize)]
    struct Set {
        status: String,
        scheduled_at: Option<i64>,
        erased_at: Option<f64>,
    }
    let db = env.db();
    // Kept even while emails are off, so reminders sent after they're turned on have full links.
    let origin = extra.origin.as_deref().filter(|o| !o.is_empty());
    let keep = origin.map(|o| statement(&db, "UPDATE bookings SET origin = ? WHERE id = ? AND origin IS NULL", &[o.into(), booking.into()])).transpose()?;
    if !email_on(env) {
        return match keep {
            Some(keep) => batch(&db, vec![keep]).await,
            None => Ok(()),
        };
    }
    // One batch counts as one query, and a busy hour of reminders comes close to the limit on those.
    let skip = usize::from(keep.is_some());
    let of = |sql: &str| statement(&db, sql, &[booking.into()]);
    let mut ask: Vec<Statement> = keep.into_iter().collect();
    ask.extend([
        of("SELECT * FROM bookings WHERE id = ?")?,
        of("SELECT * FROM users WHERE id = (SELECT user_id FROM bookings WHERE id = ?)")?,
        of(&TYPE_BY_ID.with(|s| String::from(s)).replacen("e.id = ?", "e.id = (SELECT event_type_id FROM bookings WHERE id = ?)", 1))?,
        // A cancellation only goes to those who were told of the meeting.
        statement(
            &db,
            "SELECT g.email FROM booking_guests g WHERE g.booking_id = ?1 AND (?2 <> 'cancelled'
        OR EXISTS (SELECT 1 FROM emails e JOIN bookings x ON x.id = e.booking_id WHERE e.to_addr = g.email AND (x.id = ?1 OR x.series_id = (SELECT series_id FROM bookings WHERE id = ?1))))",
            &[booking.into(), kind.into()],
        )?,
    ]);
    let found = batch_rows(&db, ask).await?;
    let top = |i: usize| Array::from(&found[skip + i]).get(0);
    let (row, user, et) = (top(0), top(1), top(2));
    if row.is_undefined() {
        return Ok(());
    }
    let set: Set = parse(&from_js(&row)?)?;
    // A deleted guest has nobody to write to.
    if set.erased_at.is_some_and(|at| at != 0.0)
        // Cancelled while the link was being made: no "booked" after the cancellation.
        || (link != 0.0 && set.status != "confirmed")
        // The reminder was due for a time this booking has since moved from.
        || (extra.scheduled.is_some() && extra.scheduled != set.scheduled_at)
        || user.is_undefined()
        || et.is_undefined()
    {
        return Ok(());
    }
    let user: User = user.unchecked_into();
    let et: EventType = parse(&from_js(&type_for(&et, &row)?)?)?;
    let b: Booking = shaped(meeting(&row, &[("answers", "[]"), ("location", "null")])?)?;
    let at = now();
    let Meeting { id, ics_seq, start_utc, .. } = &b.meeting;
    let scheduled = || set.scheduled_at.map_or("null".into(), |at| at.to_string());
    // Each move bumps ics_seq and sets scheduled_at, so moving back to an earlier time still mails and reminds again.
    let key = match kind {
        "moved" | "email_failed" | "kept" => format!("{kind}:{id}:{ics_seq}"),
        "release" => format!("{kind}:{id}:{start_utc}:{}:{}", scheduled(), b.release_at.map_or("null".into(), |at| at.to_string())),
        _ if timed(kind) => format!("{kind}:{id}:{start_utc}:{}", scheduled()),
        _ if link != 0.0 => format!("{kind}:{id}:{link}:link"),
        _ => format!("{kind}:{id}"),
    };
    let mates: Vec<User> =
        if et.mode.as_deref() == Some("collective") { Array::from(&mates_of(&db, id).await?).iter().map(JsCast::unchecked_into).collect() } else { Vec::new() };
    let run = if let Some(ids) = &extra.run {
        let sql = "SELECT id, start_utc, end_utc, calendar_event_id, meet_url, location, ics_seq FROM bookings WHERE id IN (SELECT value FROM json_each(?)) ORDER BY start_utc";
        let found = crate::d1::objects(&db, sql, &[json(ids)?.into()]).await?;
        Some(found.iter().map(|m| shaped(meeting(m, &[("location", "null")])?)).collect::<Result<Vec<Meeting>, _>>()?)
    } else {
        None
    };
    let context = Context {
        others: parse::<Vec<Guest>>(&from_js(&found[skip + 3])?)?.into_iter().map(|g| g.email).collect(),
        site: Some(guest_site(env, &user.id(), b.origin.as_deref().unwrap_or_default()).await?.into()),
        by: extra.by.clone(),
        reason: extra.reason.clone(),
        closed: extra.closed,
        as_owner: shows_owner(env, &user).await?,
        handed: from.is_some(),
        run,
    };
    let (app, did) = (env.get("APP_NAME").unwrap_or_default(), actor.unwrap_or(&user));
    let doer = |u: &User| (did.id() != u.id()).then(|| did.name());
    // Guests hear about everyone who joins. Each of the others gets the same news as the host who holds the booking, in their own time.
    let hosts = (!extra.closed && !mates.is_empty()).then(|| std::iter::once(&user).chain(&mates).map(User::name).collect());
    let own = Host { user: &user, hosts, lead: None, doer: doer(&user) };
    // A host who takes a booking over reads it as a new one, and the one who had it hears where it went.
    let mut made = build(&app, kind, &context, &own, &et, &b)?;
    if from.is_some() {
        made.retain(|m| m.who != Who::Owner);
        made.extend(build(&app, "booked", &context, &own, &et, &b)?.into_iter().filter(|m| m.who == Who::Owner));
    }
    let mut mails: Vec<(String, Who, Mail)> = Vec::new();
    for m in made {
        let id = match m.who {
            Who::Guest => format!("{key}:guest"),
            Who::Owner => format!("{key}:owner"),
            Who::With => format!("{key}:with:{}", m.mail.to),
        };
        mails.push((id, m.who, m.mail));
    }
    let mut for_host = |kind: &str, host: Host, b: &Booking| {
        let id = format!("{key}:{}:owner", host.user.id());
        let theirs = build(&app, kind, &context, &host, &et, b)?.into_iter().filter(|m| m.who == Who::Owner);
        mails.extend(theirs.map(|m| (id.clone(), m.who, m.mail)));
        Ok::<_, JsValue>(())
    };
    if let Some(had) = from {
        let b = Booking { meeting: Meeting { calendar_event_id: extra.event.clone(), ..b.meeting.clone() }, ..b.clone() };
        for_host("handed", Host { user: had, hosts: None, lead: Some(user.name()), doer: None }, &b)?;
    }
    if matches!(kind, "booked" | "requested" | "moved" | "cancelled" | "declined") {
        for u in &mates {
            for_host(kind, Host { user: u, hosts: None, lead: Some(user.name()), doer: doer(u) }, &b)?;
        }
    }
    let add = |(key, _, mail): &(String, Who, Mail)| add_mail(&db, key, id, mail, at);
    batch(&db, mails.iter().filter(|(_, who, _)| link == 0.0 || *who == Who::Guest).map(add).collect::<Result<_, _>>()?).await?;
    if matches!(kind, "booked" | "requested") || from.is_some() {
        warn_limit(env, &user, id, b.origin.as_deref().unwrap_or_default()).await?;
    }
    if let Some(wait) = env.wait_until() {
        wait.call1(env, &flush_later(env))?;
    }
    Ok(())
}

/// One more in the outbox, unless it's there. about: what it belongs to, so it goes when that does.
pub fn add_mail(db: &D1Database, id: &str, about: &str, mail: &Mail, at: i64) -> Result<Statement, JsValue> {
    let sql = "INSERT OR IGNORE INTO emails (id, booking_id, to_addr, mail, next_at, created_at) VALUES (?, ?, ?, ?, ?, ?)";
    statement(db, sql, &[id.into(), about.into(), mail.to.as_str().into(), json(mail)?.into(), num(at), num(at)])
}

/// Queues the emails of confirmed bookings that have none: the request died after booking, or queueing failed. Webhooks aren't sent again.
#[wasm_bindgen]
pub async fn queue_missed(env: Env, now: f64) -> Result<(), JsValue> {
    #[derive(Deserialize)]
    struct Missed {
        id: String,
        ics_seq: i64,
        series_id: Option<String>,
    }
    #[derive(Deserialize)]
    struct One {
        id: String,
    }
    if !email_on(&env) {
        return Ok(());
    }
    let (db, app) = (env.db(), env.get("APP_URL").filter(|u| !u.is_empty()));
    // Only what was set in the last day, so turning emails on doesn't mail old bookings, and not in the last 2 minutes, while its request may still be working.
    // A repeating booking shares one email, held under whichever meeting was first.
    let sql = format!(
        "SELECT b.id, b.ics_seq, b.series_id FROM bookings b
    -- The + keeps it on the scheduled_at index: only the last day's rows, not every booking ahead.
    WHERE +b.status = 'confirmed' AND +b.start_utc > ?1 AND b.scheduled_at > ?1 - 86400000 AND b.scheduled_at <= ?1 - 120000 AND b.erased_at IS NULL
      AND NOT EXISTS (SELECT 1 FROM emails WHERE id = {})
      AND (?2 OR b.origin IS NOT NULL) -- without either, the manage link would lead nowhere
      AND (b.series_id IS NULL OR b.ics_seq > 0 OR NOT EXISTS (SELECT 1 FROM emails m JOIN bookings x ON x.id = m.booking_id WHERE x.series_id = b.series_id AND m.id LIKE 'booked:%:guest'))
    ORDER BY b.scheduled_at, b.start_utc LIMIT 25",
        TIME_MAIL.with(|s| String::from(s))
    );
    let missed: Vec<Missed> = rows(&db, &sql, &[now.into(), num(app.is_some().into())]).await?;
    let mut runs = HashSet::new();
    for r in missed {
        let run = r.series_id.filter(|s| !s.is_empty() && r.ics_seq == 0);
        let mut ids = Vec::new();
        if let Some(run) = run {
            if runs.contains(&run) {
                continue;
            }
            let sql = "SELECT id FROM bookings WHERE series_id = ? AND status = 'confirmed' ORDER BY start_utc";
            ids = rows::<One>(&db, sql, &[run.as_str().into()]).await?.into_iter().map(|x| x.id).collect();
            runs.insert(run);
        }
        let booking = ids.first().cloned().unwrap_or(r.id);
        let origin = app.as_ref().map(|u| Ok::<_, JsValue>(Url::new(u)?.origin())).transpose()?;
        let extra = Extra { origin, run: Some(ids).filter(|ids| ids.len() > 1), ..Extra::default() };
        queue(&env, if r.ics_seq == 0 { "booked" } else { "moved" }, &booking, &extra, None, None, 0.0).await?;
    }
    Ok(())
}

/// Emails the owner when a new booking brings the month near its limit, and again when it's full.
async fn warn_limit(env: &Env, user: &User, booking: &str, origin: &str) -> Result<(), JsValue> {
    #[derive(Deserialize)]
    struct Warning {
        title: String,
        text: String,
        key: String,
        upgrade_url: Option<String>,
    }
    let Some(to) = user.email().filter(|e| !e.is_empty()) else { return Ok(()) };
    let Some(w) = parse::<Option<Warning>>(&from_js(&limit_warning(env, user).await?)?)? else { return Ok(()) };
    let block = match w.upgrade_url.filter(|u| !u.is_empty()) {
        Some(url) => Some(("Need more bookings?", "See plans", url)),
        None if !origin.is_empty() => Some(("Your plan", "Open Settings", format!("{origin}/dashboard#settings"))),
        None => None,
    };
    let blocks: Vec<_> =
        block.into_iter().map(|(heading, label, url)| Block::new(heading, Vec::new(), Some(Link { label: label.into(), url, quiet: false }))).collect();
    let mail = Mail { to, subject: w.title.clone(), ..render(&w.title, &w.text, &blocks, "Bookings you already have aren't affected.", None) };
    // It belongs to the booking that set it off, as the outbox drops sent mail that has no booking.
    batch(&env.db(), vec![add_mail(&env.db(), &w.key, booking, &mail, now())?]).await
}

/* The outbox */

// Waits double from 2 minutes up to an hour, so MAX_TRIES covers about a day of the provider being down.
// Mail it refuses outright (a bad address, say) won't get better, so that stops early and the owner hears sooner.
const MAX_TRIES: u32 = 30;
const MAX_REFUSED: u32 = 6;
const MAX_WAIT_MIN: i64 = 60;

/// A colleague's id ends in their address, which stays out of the log.
fn logged(id: &str) -> &str {
    id.find(":with:").map_or(id, |at| &id[..at + 5])
}
/// The last mails of a closed account or a deleted guest leave no copy behind.
fn clean_up(db: &D1Database, id: &str) -> Result<Statement, JsValue> {
    let sql = "DELETE FROM emails WHERE id = ? AND status IN ('sent', 'failed') AND NOT EXISTS (SELECT 1 FROM bookings WHERE id = emails.booking_id AND erased_at IS NULL)";
    statement(db, sql, &[id.into()])
}

/// After this long, nothing newer goes ahead of a waiting mail.
const OLDEST: i64 = 3 * DAY;
/// What goes first when more is due than gets out, as after a day at the cap: the mail about the soonest meeting that hasn't
/// started. A mail with no meeting keeps its place by age, ahead of those, and so does a "moved" one: the old time may be
/// sooner than the new. The rest count as 3 days after they were made.
fn turn(now: i64) -> String {
    format!(
        "CASE WHEN emails.id LIKE 'moved:%' THEN created_at ELSE COALESCE((SELECT MIN(CASE WHEN b.start_utc > {now} THEN b.start_utc ELSE emails.created_at + {OLDEST} END, emails.created_at + {OLDEST})
  FROM bookings b WHERE b.id = emails.booking_id), created_at) END"
    )
}

#[derive(Deserialize)]
struct Claimed {
    id: String,
    booking_id: Option<String>,
    mail: String,
    attempts: u32,
    #[serde(default)]
    turn: f64,
}

/// Sends what's due. Rows are claimed first, so two runs at once never send the same email. Gives back how many were dealt with, refused ones
/// too: the timer asks for another batch after a full one. Those held back for later don't count.
/// stands: `offerStands` from waitlist.ts, which the scheduled run passes in. Offers are left waiting without it, since they're checked right before they go.
#[wasm_bindgen]
pub async fn flush(env: Env, by: Option<Function>, limit: f64, stands: Option<Function>) -> Result<i32, JsValue> {
    let Some(key) = link_key_set(&env).filter(|_| email_on(&env)) else { return Ok(0) };
    let (db, at) = (env.db(), now());
    let (turn, offers) = (turn(at), if stands.is_some() { "" } else { " AND id NOT LIKE 'wait:%'" });
    let sql = format!(
        "UPDATE emails SET status = 'sending', next_at = ? WHERE id IN
      (SELECT id FROM emails WHERE status IN ('pending', 'sending') AND next_at <= ?{offers} ORDER BY {turn}, next_at LIMIT ?) RETURNING id, booking_id, mail, attempts, {turn} AS turn"
    );
    let mut due: Vec<Claimed> = rows(&db, &sql, &[num(at + 10 * 60_000), num(at), limit.into()]).await?;
    // The database gives claimed rows back in any order, and the cap can stop a run halfway.
    due.sort_by(|a, b| a.turn.total_cmp(&b.turn));
    let mut done = i32::try_from(due.len()).unwrap_or(i32::MAX);
    for (i, r) in due.iter().enumerate() {
        let Err(e) = send_one(&env, &db, r, &key, by.as_ref(), stands.as_ref(), at).await else { continue };
        if out_of_calls(&e) {
            // The rest would be refused too, so they all go back for the next run.
            let rest: Vec<&str> = due[i..].iter().map(|x| x.id.as_str()).collect();
            let sql = "UPDATE emails SET status = 'pending', next_at = ? WHERE status = 'sending' AND id IN (SELECT value FROM json_each(?))";
            run(&db, sql, &[num(at), json(&rest)?.into()]).await?;
            return Ok(done - i32::try_from(rest.len()).unwrap_or_default());
        }
        let e = match e.dyn_into::<Held>() {
            Ok(held) => {
                done -= 1;
                let sql = "UPDATE emails SET status = 'pending', next_at = ?, error = ? WHERE id = ?";
                run(&db, sql, &[held.until().into(), held.message().into(), r.id.as_str().into()]).await?;
                continue;
            }
            Err(e) => e,
        };
        let (tries, why) = (r.attempts + 1, js_text(&e));
        let over = tries >= if FINAL.iter().any(|f| why.contains(f)) { MAX_REFUSED } else { MAX_TRIES };
        log_error(&format!("email not sent {} try {tries}", logged(&r.id)), &e);
        let wait = 2_i64.saturating_pow(tries).min(MAX_WAIT_MIN) * 60_000;
        let bind = [if over { "failed" } else { "pending" }.into(), tries.into(), num(now() + wait), cut(&why, 300).into(), r.id.as_str().into()];
        run(&db, "UPDATE emails SET status = ?, attempts = ?, next_at = ?, error = ? WHERE id = ?", &bind).await?;
        if over {
            warn_owner(&env, &r.id, r.booking_id.as_deref()).await?;
        }
        batch(&db, vec![clean_up(&db, &r.id)?]).await?;
    }
    Ok(done)
}

/// Sends one, or drops it when it's no longer wanted.
async fn send_one(env: &Env, db: &D1Database, r: &Claimed, key: &str, by: Option<&Function>, stands: Option<&Function>, at: i64) -> Result<(), JsValue> {
    let id = JsValue::from(r.id.as_str());
    let about = r.booking_id.as_deref();
    let forget = async || run(db, "DELETE FROM emails WHERE id = ?", std::slice::from_ref(&id)).await.map(|_| ());
    // A reminder is for one meeting time; skip it if the booking was cancelled or moved after it was queued.
    if timed(&r.id)
        && let Some(why) = unwanted(db, r, at).await?
    {
        // A confirm email that wasn't needed goes, so it can't read as one that failed.
        if r.id.starts_with("release") || r.id.starts_with("confirm") {
            return forget().await;
        }
        return run(db, "UPDATE emails SET status = 'failed', error = ? WHERE id = ?", &[why.into(), id]).await.map(|_| ());
    }
    // Only the guest's own mails get the link: owner-written text could hold the placeholder too.
    let mail: Mail = if r.id.starts_with("wait:") {
        let mut parts = r.id.split(':').skip(1);
        let (entry, start) = (parts.next().unwrap_or_default(), parts.next().unwrap_or("undefined"));
        let still = stands.map(|s| s.call3(&JsValue::NULL, env, &entry.into(), &num_of(&start.into()).into())).transpose()?;
        if !JsFuture::from(Promise::resolve(&still.unwrap_or_default())).await?.is_truthy() {
            return forget().await;
        }
        parse(&r.mail.replace(LEAVE, &derive(key, &format!("wait:{entry}")).await?))?
    } else if r.id.ends_with(":guest") {
        let token = manage_token_of(key, about.unwrap_or("null")).await?;
        let mut m: Mail = parse(&r.mail.replace(MANAGE, &token))?;
        // A calendar file's folds can fall inside the placeholder, so it's unfolded, filled in and folded again.
        if let Some(ics) = &mut m.ics {
            ics.body = ics.body.replace("\r\n ", "").replace(MANAGE, &token).split("\r\n").map(fold).collect::<Vec<_>>().join("\r\n");
        }
        m
    } else {
        parse(&r.mail)?
    };
    // shortcut: the EMAIL binding takes no key against double sends, so a run that dies after sending and before the row is marked sends this again.
    let sent = match by {
        Some(by) => JsFuture::from(Promise::resolve(&by.call2(&JsValue::NULL, &to_js(&json(&mail)?)?, &id)?)).await?,
        None => leave(env, &mail, &r.id).await?,
    };
    let sent = if sent.is_undefined() { JsValue::NULL } else { sent };
    // It went out: a failed mark leaves the row claimed, never pending, and a later retry reuses the key so the provider drops it.
    let mark = statement(db, "UPDATE emails SET status = 'sent', sent_at = ?, error = NULL, provider_id = ? WHERE id = ?", &[num(now()), sent, id])?;
    if let Err(e) = batch(db, vec![mark, clean_up(db, &r.id)?]).await {
        log_error(&format!("email sent but not marked {}", logged(&r.id)), &e);
    }
    Ok(())
}

/// Why an email about one meeting time shouldn't go any more.
async fn unwanted(db: &D1Database, r: &Claimed, at: i64) -> Result<Option<&'static str>, JsValue> {
    #[derive(Deserialize)]
    struct Found {
        status: String,
        start_utc: i64,
        scheduled_at: Option<i64>,
        confirmed_for: Option<i64>,
        release_at: Option<i64>,
    }
    const GONE: Option<&str> = Some("Not sent: the booking was cancelled or moved");
    let sql = "SELECT status, start_utc, scheduled_at, confirmed_for, release_at FROM bookings WHERE id = ?";
    let Some(b) = first::<Found>(db, sql, &[opt(r.booking_id.as_deref())]).await? else { return Ok(GONE) };
    let (last, id) = (r.id.starts_with("release"), r.id.as_str());
    let said = |at: Option<i64>| at.map_or("null".into(), |at| at.to_string());
    let mut time = format!(":{}:{}", b.start_utc, said(b.scheduled_at));
    if last {
        time = format!("{time}:{}", said(b.release_at));
    }
    let whole = id.strip_suffix(":guest").or_else(|| id.strip_suffix(":owner")).unwrap_or(id);
    if b.status != "confirmed" || !whole.ends_with(&time) || ((last || id.starts_with("confirm")) && b.confirmed_for == Some(b.start_utc)) {
        return Ok(GONE);
    }
    // A meeting that has started needs no reminder. An owner's follow-up is meant for afterwards.
    let reminds = !id.starts_with("wf:") || id.split(':').nth(2) == Some("before_start");
    Ok((reminds && b.start_utc <= at).then_some("Not sent: the meeting had already started"))
}

/* Reminders */

const PAGE: usize = 25;
/// Reminders queued in one run. Each takes several queries, and a run that hits the database's limit would stop before sending; the rest go next run.
const MAX_REMINDERS: usize = 100;

/// Queues guest reminders and confirm emails that are due. Each reminder has its own id, so it goes out at most once per meeting time and move.
#[wasm_bindgen]
pub async fn queue_reminders(env: Env) -> Result<(), JsValue> {
    #[derive(Deserialize)]
    struct Due {
        id: String,
        scheduled_at: i64,
    }
    if !email_on(&env) {
        return Ok(());
    }
    let (db, at, confirm) = (env.db(), now(), CONFIRM_MAIL.with(|s| String::from(s)));
    // The confirm email stands in for the 24 hour reminder when both fall within an hour, whether it's gone out or is about to.
    let confirm_due = "e.confirm_hours IS NOT NULL AND b.confirmed_for IS NOT b.start_utc AND b.scheduled_at < b.start_utc - e.confirm_hours * 3600000";
    let replaced = format!("COALESCE(e.confirm_hours, 0) BETWEEN 23 AND 25 AND (({confirm_due}) OR EXISTS (SELECT 1 FROM emails WHERE id = {confirm}))");
    // Only bookings whose reminder isn't queued yet, so each run does new work only. The email's id is its key.
    let due = |kind: &str, flag: &str, more: &str| {
        format!(
            "SELECT b.id, b.scheduled_at FROM bookings b JOIN users u ON u.id = b.user_id JOIN event_types e ON e.id = b.event_type_id
      WHERE b.status = 'confirmed' AND b.start_utc > ? AND b.start_utc <= ? AND u.{flag} = 1 AND b.scheduled_at < b.start_utc - ?{more}
        AND NOT EXISTS (SELECT 1 FROM emails WHERE id = '{kind}:' || b.id || ':' || b.start_utc || ':' || b.scheduled_at || ':guest') ORDER BY b.start_utc LIMIT {PAGE}"
        )
    };
    let day = due("remind24", "remind_24h", &format!(" AND NOT ({replaced})"));
    let hour = due("remind1", "remind_1h", "");
    let ask = format!(
        "SELECT b.id, b.scheduled_at FROM bookings b JOIN event_types e ON e.id = b.event_type_id
      WHERE b.status = 'confirmed' AND b.start_utc > ? AND b.start_utc <= ? AND b.start_utc <= ? + e.confirm_hours * 3600000 AND {confirm_due}
        AND NOT EXISTS (SELECT 1 FROM emails WHERE id = {confirm}) ORDER BY b.start_utc LIMIT {PAGE}"
    );
    // 24 hours: due within the day ahead but not in the last hour, and only if booked more than a day before.
    let of_day = [num(at + HOUR), num(at + DAY), num(DAY)];
    let of_hour = [num(at), num(at + HOUR), num(HOUR)];
    let of_ask = [num(at + HOUR), num(at + 3 * DAY), num(at)];
    let mut done = 0;
    // Page until all come back short, so a busy hour reminds every guest, soonest first. The cap also stops a row that never queues from looping.
    while done < MAX_REMINDERS {
        let (day, hour, asks) = try_join3(rows::<Due>(&db, &day, &of_day), rows::<Due>(&db, &hour, &of_hour), rows::<Due>(&db, &ask, &of_ask)).await?;
        for (kind, list) in [("remind1", &hour), ("confirm", &asks), ("remind24", &day)] {
            for r in list {
                // Without delivery results nothing can be freed, so no deadline is given.
                if kind == "confirm" && hears_back(&env) {
                    plan_release(&db, &r.id, r.scheduled_at as f64).await?;
                }
                tell_all(&env, kind, &r.id, &Extra { scheduled: Some(r.scheduled_at), ..Extra::default() }, None, None).await?;
            }
        }
        if day.len().max(hour.len()).max(asks.len()) < PAGE {
            break;
        }
        done += day.len() + hour.len() + asks.len();
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{drop_invite_link, logged, sender_line};

    #[test]
    fn a_sender_keeps_the_servers_own_address() {
        for (from, name, said) in [
            ("App <a@example.com>", None, "App <a@example.com>"),
            ("App <a@example.com> ", Some(" \"Ava\" <x>\r\n"), "\"Ava x\" <a@example.com>"),
            (" a@example.com ", Some("Ava"), "\"Ava\" <a@example.com>"),
            ("App <a@example.com>", Some("\"<>"), "App <a@example.com>"),
        ] {
            assert_eq!(sender_line(from, name.map(Into::into)), said);
        }
    }

    #[test]
    fn a_link_goes_and_the_rest_stays() {
        let token = "aB-_".repeat(8);
        assert_eq!(drop_invite_link(&format!("é /manage/{token}x /manage/short /manage/{token}")), "é /manage/x /manage/short /manage/");
        assert_eq!(logged("booked:b1:with:g@example.com"), "booked:b1:with");
    }
}
