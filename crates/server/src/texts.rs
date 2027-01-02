//! Text reminders. An owner connects their own Twilio account, a guest ticks a box when they book, and each reminder is
//! written down before it's sent, so two runs at once send one text and a lost answer doesn't send a second.

use std::collections::{BTreeSet, HashMap};

use futures_util::future::{try_join, try_join3};
use js_sys::Array;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use serde_json::value::RawValue;
use slots::Zone;
use wasm_bindgen::prelude::*;

use crate::d1::{D1Database, batch, first, first_object, num, opt, rows, run, statement};
use crate::http::{Url, UrlSearchParams, send};
use crate::keys::{base64, btoa, hmac};
use crate::mail::{add_mail, email_on, link_key, manage_token_of};
use crate::mails::{Block, Link, Mail, render};
use crate::words::{User, in_lang, say};
use crate::workflows::{Booking, text_for};
use crate::{
    Env, Tz, cut, from_js, given, guest_site, hosted, is_space, json, log_error, need, now, over_limit, parse, plan_of, random_uuid, refuse, trim, units,
};

const MIN: i64 = 60_000;
const HOUR: i64 = 60 * MIN;
/// What Twilio itself treats as stop and start. Read from the guest's reply, so it works with or without Twilio's own opt-out settings.
const STOPS: [&str; 8] = ["STOP", "UNSUBSCRIBE", "END", "QUIT", "STOPALL", "REVOKE", "OPTOUT", "CANCEL"];
const STARTS: [&str; 2] = ["START", "UNSTOP"];
/// Twilio's answer when the number has told Twilio to stop.
const UNSUBSCRIBED: i64 = 21610;
const ASKED_TO_STOP: &str = "This number asked Twilio to stop texts";
const GONE: &str = "Twilio was disconnected";
/// Texts sent in one run.
/// shortcut: 20 every 5 minutes, since each is a call to Twilio. Raise it when that many are due at once.
const MAX_RUN: u32 = 20;
/// Reminders read at a time, until `MAX_RUN` is sent or there are no more.
const PAGE: usize = 200;
/// Texts are polite between 8 in the morning and 9 at night where the guest is.
const DAY_START: i64 = 8 * 60;
const DAY_END: i64 = 21 * 60;
/// Where one moved off the night is aimed: half an hour before the day ends, so six runs of the job can take it.
const MOVED_TO: i64 = DAY_END - 30;
/// What counts toward the month: everything Twilio took, or may have. One it refused cost nothing.
const COUNTS: &str = "(status <> 'failed' OR sid IS NOT NULL)";

#[wasm_bindgen(raw_module = "../shared/seal.ts")]
extern "C" {
    #[wasm_bindgen(catch)]
    async fn seal(env: &Env, text: &str) -> Result<JsValue, JsValue>;
    #[wasm_bindgen(catch)]
    async fn open(env: &Env, sealed: &str) -> Result<JsValue, JsValue>;
}

#[derive(Deserialize)]
struct Conn {
    account_sid: String,
    token: String,
    sender: String,
    hook_key: String,
    /// JSON of the calling codes that are on.
    countries: String,
    monthly_cap: i64,
}
#[derive(Deserialize)]
struct Text {
    key: String,
    booking_id: String,
    user_id: String,
    to_phone: String,
    body: String,
    tries: i64,
    created_at: i64,
    updated_at: i64,
}

fn texts_on(env: &Env) -> bool {
    env.get("TOKEN_KEY").is_some_and(|k| k.len() == 64 && k.bytes().all(|b| b.is_ascii_hexdigit()))
}
/// On the hosted app a plan has to include texts. A server someone runs themselves has no plans.
async fn in_plan(env: &Env, user: &User) -> Result<bool, JsValue> {
    Ok(!env.has("ACCOUNT_URL") || plan_of(env, user).await?.is_some_and(|p| p.texts().is_truthy()))
}
async fn conn_of(db: &D1Database, user_id: &str) -> Result<Option<Conn>, JsValue> {
    first(db, "SELECT * FROM sms_connections WHERE user_id = ?", &[user_id.into()]).await
}
fn month_start(user: &User, at: i64) -> i64 {
    slots::periods(&Tz(user.timezone().into()), at)[2].0
}

/// A number as it's kept: a plus, the country code and the digits, with nothing between.
fn clean_phone(v: &str) -> String {
    v.replace(|c| is_space(c) || matches!(c, '(' | ')' | '.' | '-'), "")
}
/// A plus and then so many digits, not starting with a 0.
fn is_number(v: &str, digits: std::ops::RangeInclusive<usize>) -> bool {
    v.strip_prefix('+').is_some_and(|d| digits.contains(&d.len()) && !d.starts_with('0') && d.bytes().all(|b| b.is_ascii_digit()))
}
fn is_phone(v: &str) -> bool {
    is_number(v, 8..=15)
}
/// One of Twilio's own ids: these two letters and 32 more.
fn is_twilio_id(v: &str, start: &str) -> bool {
    v.len() == 34 && v.is_char_boundary(2) && v[..2].eq_ignore_ascii_case(start) && v[2..].bytes().all(|b| b.is_ascii_hexdigit())
}

struct Said {
    status: u16,
    body: Value,
}

async fn twilio(env: &Env, sid: &str, token: &str, path: &str, form: Option<&[(&str, &str)]>) -> Result<Said, JsValue> {
    let home = env.get("TWILIO_API_URL").unwrap_or_else(|| "https://api.twilio.com".into());
    let auth = format!("Basic {}", btoa(&format!("{sid}:{token}"))?);
    let mut headers = vec![("authorization", auth.as_str())];
    let mut body = JsValue::UNDEFINED;
    if let Some(form) = form {
        headers.push(("content-type", "application/x-www-form-urlencoded"));
        let fields = UrlSearchParams::new("");
        for (k, v) in form {
            fields.append(k, v);
        }
        body = fields.into();
    }
    let res = send(&format!("{home}/2010-04-01/Accounts/{sid}{path}"), if form.is_some() { "POST" } else { "GET" }, &headers, &body, false).await?;
    let body = res.json().await.ok().and_then(|v| parse(&from_js(&v).ok()?).ok()).unwrap_or_default();
    Ok(Said { status: res.status(), body })
}
async fn ask(env: &Env, c: &Conn, path: &str, form: Option<&[(&str, &str)]>) -> Result<Said, JsValue> {
    let token = open(env, &c.token).await?.as_string().unwrap_or_default();
    twilio(env, &c.account_sid, &token, path, form).await
}

/* The owner's connection */

/// origin: where Twilio is told to report replies.
#[wasm_bindgen]
pub async fn text_setup(env: Env, user: User, origin: String) -> Result<String, JsValue> {
    #[derive(Serialize)]
    struct Setup {
        available: bool,
        in_plan: bool,
        connected: bool,
        #[serde(flatten)]
        more: Option<More>,
    }
    #[derive(Serialize)]
    struct More {
        account: String,
        sender: String,
        countries: Vec<String>,
        monthly_cap: i64,
        sent_this_month: i64,
        /// Where Twilio tells us a guest replied STOP. The owner pastes it into their number's settings.
        replies_url: String,
    }
    #[derive(Deserialize)]
    struct Count {
        n: i64,
    }
    if !texts_on(&env) {
        return Ok(r#"{"available":false}"#.into());
    }
    let (db, id) = (env.db(), user.id());
    let (c, in_plan) = try_join(conn_of(&db, &id), in_plan(&env, &user)).await?;
    let more = if let Some(c) = c {
        let sql = format!("SELECT COUNT(*) AS n FROM text_messages WHERE user_id = ? AND created_at >= ? AND {COUNTS}");
        let sent: Option<Count> = first(&db, &sql, &[id.into(), num(month_start(&user, now()))]).await?;
        let end = c.account_sid.len().saturating_sub(4);
        Some(More {
            account: format!("…{}", c.account_sid.get(end..).unwrap_or_default()),
            sender: c.sender,
            countries: parse(&c.countries)?,
            monthly_cap: c.monthly_cap,
            sent_this_month: sent.map_or(0, |s| s.n),
            replies_url: format!("{origin}/sms/events/{}", c.hook_key),
        })
    } else {
        None
    };
    json(&Setup { available: true, in_plan, connected: more.is_some(), more })
}

/// a: JSON of what was sent.
#[wasm_bindgen]
pub async fn connect_texts(env: Env, user: User, a: String) -> Result<String, JsValue> {
    need(texts_on(&env), if hosted(&env) { "Texts aren't ready yet" } else { "Add TOKEN_KEY to the server's settings to send texts" }, 400)?;
    need(in_plan(&env, &user).await?, "Your plan doesn't include text reminders", 402)?;
    let (db, a): (_, Value) = (env.db(), parse(&a)?);
    let (sid, token, sender) = (given(a.get("account_sid")), given(a.get("auth_token")), clean_phone(&given(a.get("sender"))));
    let (sid, token) = (trim(&sid), trim(&token));
    need(is_twilio_id(sid, "AC"), "Enter your Twilio Account SID. It starts with AC.", 400)?;
    need((16..=100).contains(&units(token)) && !token.contains(is_space), "Enter your Twilio Auth Token", 400)?;
    let from = "Enter the Twilio number texts come from, such as +14155550123, or a Messaging Service SID";
    need(is_phone(&sender) || is_twilio_id(&sender, "MG"), from, 400)?;
    let tries = over_limit(&db, &format!("texts:{}", user.id()), 10, 10).await?;
    need(tries.is_falsy(), "Too many tries. Wait a few minutes and try again.", 429)?;
    let Ok(answer) = twilio(&env, sid, token, ".json", None).await else { return refuse("We couldn't reach Twilio. Try again in a few minutes.", 400) };
    need(answer.status == 200, "Twilio didn't accept that Account SID and Auth Token. Check both and try again.", 400)?;
    // Connecting again keeps the countries, the cap and the address Twilio already reports to.
    let sql = "INSERT INTO sms_connections (user_id, account_sid, token, sender, hook_key, created_at) VALUES (?, ?, ?, ?, ?, ?)
      ON CONFLICT (user_id) DO UPDATE SET account_sid = excluded.account_sid, token = excluded.token, sender = excluded.sender";
    let sealed = seal(&env, token).await?;
    run(&db, sql, &[user.id().into(), sid.into(), sealed, sender.into(), random_uuid().replace('-', "").into(), num(now())]).await?;
    let origin = env.origin().unwrap_or_default();
    text_setup(env, user, origin).await
}

#[wasm_bindgen]
pub async fn update_texts(env: Env, user: User, a: String) -> Result<String, JsValue> {
    let (db, a): (_, Value) = (env.db(), parse(&a)?);
    let Some(c) = conn_of(&db, &user.id()).await? else { return refuse("Connect Twilio first", 404) };
    let (mut countries, mut cap): (Vec<String>, _) = (parse(&c.countries)?, c.monthly_cap);
    if let Some(list) = a.get("countries") {
        let Some(list) = list.as_array().filter(|l| l.len() <= 50) else {
            return refuse("countries is a list of up to 50 calling codes, such as +1 and +44", 400);
        };
        // In order, each once.
        let codes: BTreeSet<String> = list.iter().map(|x| trim(&crate::text_of(Some(x))).to_owned()).collect();
        need(codes.iter().all(|x| is_number(x, 1..=4)), "Write each country as its calling code, such as +1 or +44", 400)?;
        countries = codes.into_iter().collect();
    }
    if let Some(most) = a.get("monthly_cap") {
        let Some(most) = most.as_f64().filter(|n| n.fract() == 0.0 && (0.0..=10_000.0).contains(n)) else {
            return refuse("monthly_cap is a whole number from 0 to 10,000", 400);
        };
        cap = most as i64;
    }
    let sql = "UPDATE sms_connections SET countries = ?, monthly_cap = ? WHERE user_id = ?";
    run(&db, sql, &[json(&countries)?.into(), num(cap), user.id().into()]).await?;
    let origin = env.origin().unwrap_or_default();
    text_setup(env, user, origin).await
}

#[wasm_bindgen]
pub async fn disconnect_texts(env: Env, user: User, confirm: bool) -> Result<String, JsValue> {
    let id = user.id();
    need(conn_of(&env.db(), &id).await?.is_some(), "Twilio isn't connected", 404)?;
    if !confirm {
        return Ok(concat!(
            r#"{"disconnect":"Twilio","what_happens":["No more texts are sent, and guests are no longer asked for a number.","#,
            r#""Your text reminders stay, turned on or off as they are, and start again if you reconnect.","Emails aren't affected."]}"#
        )
        .into());
    }
    forget_texts(env, id).await?;
    Ok(r#"{"connected":false}"#.into())
}

/// The key goes, and with it any text still on its way. Numbers that said stop are kept, in case the owner connects again.
#[wasm_bindgen]
pub async fn forget_texts(env: Env, user_id: String) -> Result<(), JsValue> {
    let db = env.db();
    let sql = format!("UPDATE text_messages SET status = 'failed', error = '{GONE}', updated_at = ? WHERE user_id = ? AND status IN ('sending', 'unsure')");
    let id = JsValue::from(user_id);
    batch(&db, vec![statement(&db, "DELETE FROM sms_connections WHERE user_id = ?", std::slice::from_ref(&id))?, statement(&db, &sql, &[num(now()), id])?])
        .await
}

/// Everything kept about an owner's texts, for their export. The key itself never leaves.
#[wasm_bindgen]
pub async fn texts_of(env: Env, user: User) -> Result<String, JsValue> {
    type Rows = Vec<Box<RawValue>>;
    #[derive(Serialize)]
    struct All {
        consents: Rows,
        messages: Rows,
        stops: Rows,
    }
    let (db, id) = (env.db(), [user.id().into()]);
    let (consents, messages, stops) = try_join3(
        rows(&db, "SELECT booking_id, phone, consent_at, wording FROM text_consents WHERE user_id = ? ORDER BY consent_at", &id),
        rows(&db, "SELECT booking_id, to_phone, body, status, error, created_at FROM text_messages WHERE user_id = ? ORDER BY created_at", &id),
        rows(&db, "SELECT phone, stopped_at FROM sms_stops WHERE user_id = ? ORDER BY stopped_at", &id),
    )
    .await?;
    json(&All { consents, messages, stops })
}

/* The guest's yes */

/// The calling codes a guest of this event type may give a number for. None: they aren't asked at all.
async fn codes_for(env: &Env, user: &User, et: &str, team: bool) -> Result<Option<Vec<String>>, JsValue> {
    #[derive(Deserialize)]
    struct Codes {
        countries: String,
    }
    if !texts_on(env) || team {
        return Ok(None);
    }
    let sql = "SELECT s.countries FROM sms_connections s WHERE s.user_id = ?1 AND s.countries <> '[]' AND EXISTS (SELECT 1 FROM workflows w
      WHERE w.user_id = ?1 AND w.channel = 'text' AND w.active = 1 AND (w.event_type_ids IS NULL OR ?2 IN (SELECT value FROM json_each(w.event_type_ids))))";
    let Some(row) = first::<Codes>(&env.db(), sql, &[user.id().into(), et.into()]).await? else { return Ok(None) };
    if in_plan(env, user).await? { parse(&row.countries).map(Some) } else { Ok(None) }
}
/// team: the event type is a team's.
#[wasm_bindgen]
pub async fn text_codes(env: Env, user: User, et: String, team: bool) -> Result<Option<Vec<String>>, JsValue> {
    codes_for(&env, &user, &et, team).await
}

/// What the guest reads next to the box, kept with their yes.
#[wasm_bindgen]
pub fn consent_words(user: &User) -> Result<String, JsValue> {
    let words = "Text me a reminder before this meeting. {name} sends it to this number. Message and data rates may apply. Reply STOP to end them.";
    say(words, &[("name", &user.name())])
}

/// Refuses a ticked box whose number can't be right, before anything is booked.
#[wasm_bindgen]
pub fn check_phone(phone: &str) -> Result<(), JsValue> {
    need(is_phone(&clean_phone(phone)), "Enter your mobile number with its country code, such as +14155550123.", 400)
}

/// Keeps a guest's yes for the meetings they just booked. For a country that isn't on, nothing is kept and no text goes.
#[wasm_bindgen]
pub async fn keep_yes(env: Env, user: User, et: String, team: bool, bookings: Vec<String>, phone: String, lang: Option<String>) -> Result<bool, JsValue> {
    let phone = clean_phone(&phone);
    if !is_phone(&phone) || bookings.is_empty() {
        return Ok(false);
    }
    if !codes_for(&env, &user, &et, team).await?.is_some_and(|codes| codes.iter().any(|c| phone.starts_with(c))) {
        return Ok(false);
    }
    let (db, at, id, phone) = (env.db(), num(now()), JsValue::from(user.id()), JsValue::from(phone));
    let wording = JsValue::from(in_lang(Some(lang.as_deref().unwrap_or("en")), || consent_words(&user))?);
    let sql = "INSERT OR REPLACE INTO text_consents (booking_id, user_id, phone, consent_at, wording) SELECT id, user_id, ?, ?, ? FROM bookings WHERE id = ? AND user_id = ?";
    let yes = |b: &String| statement(&db, sql, &[phone.clone(), at.clone(), wording.clone(), b.into(), id.clone()]);
    let mut all = bookings.iter().map(yes).collect::<Result<Vec<_>, _>>()?;
    // Ticking the box again is the guest saying yes again.
    all.push(statement(&db, "DELETE FROM sms_stops WHERE user_id = ? AND phone = ?", &[id.clone(), phone.clone()])?);
    batch(&db, all).await?;
    Ok(true)
}

/* Good manners */

fn minute_of_day(at: i64, tz: &Tz) -> i64 {
    (at + tz.offset(at)).div_euclid(MIN).rem_euclid(24 * 60)
}
/// The guest's zone, or the owner's when there's none that exists.
fn zone_or(tz: &str, fallback: &str) -> Tz {
    let theirs = Tz(tz.into());
    if tz.is_empty() || theirs.known(0).is_err() { Tz(fallback.into()) } else { theirs }
}
fn is_polite(at: i64, tz: &Tz) -> bool {
    (DAY_START..DAY_END).contains(&minute_of_day(at, tz))
}
#[wasm_bindgen]
pub fn polite(at: f64, tz: &str) -> bool {
    is_polite(at as i64, &Tz(tz.into()))
}

/// The moment a text goes. One that would land at night goes the evening before, never later.
fn moved(at: i64, tz: &Tz) -> i64 {
    // More than once, since the night a clock goes back is an hour longer than it looks.
    let mut t = at;
    for _ in 0..3 {
        if is_polite(t, tz) {
            break;
        }
        t -= (minute_of_day(t, tz) - MOVED_TO).rem_euclid(24 * 60) * MIN;
    }
    // And the night it goes forward is an hour shorter, which would send it an hour sooner than it needs to go.
    let m = minute_of_day(t, tz);
    if t != at && m < MOVED_TO { t + (MOVED_TO - m) * MIN } else { t }
}
#[wasm_bindgen]
pub fn polite_at(at: f64, tz: &str) -> f64 {
    moved(at as i64, &Tz(tz.into())) as f64
}

/* Sending */

async fn note(db: &D1Database, key: &str, status: &str, sid: Option<&str>, error: Option<&str>) -> Result<(), JsValue> {
    let sql = "UPDATE text_messages SET status = ?, sid = COALESCE(?, sid), error = ?, updated_at = ? WHERE key = ? AND status IN ('sending', 'unsure')";
    run(db, sql, &[status.into(), opt(sid), opt(error), num(now()), key.into()]).await.map(|_| ())
}
async fn stop(db: &D1Database, user_id: &str, phone: &str) -> Result<(), JsValue> {
    run(db, "INSERT OR IGNORE INTO sms_stops (user_id, phone, stopped_at) VALUES (?, ?, ?)", &[user_id.into(), phone.into(), num(now())]).await.map(|_| ())
}

/// A text that's written down.
struct Written<'a> {
    key: &'a str,
    user_id: &'a str,
    to: &'a str,
    body: &'a str,
}

/// Hands one to Twilio and records what it said. No answer leaves it unsure, to be asked about next run.
async fn hand(env: &Env, c: &Conn, t: Written<'_>, origin: &str) -> Result<(), JsValue> {
    let db = env.db();
    let report = format!("{origin}/sms/events/{}", c.hook_key);
    let from = if c.sender.starts_with("MG") { "MessagingServiceSid" } else { "From" };
    let mut form = vec![("To", t.to), ("Body", t.body), (from, c.sender.as_str())];
    if origin.starts_with("https:") {
        form.push(("StatusCallback", &report));
    }
    let said = match ask(env, c, "/Messages.json", Some(&form)).await {
        Ok(said) if said.status < 500 && said.status != 429 => said,
        Ok(_) => return note(&db, t.key, "unsure", None, None).await,
        Err(e) => {
            log_error(&format!("text not answered {}", t.key), &e);
            return note(&db, t.key, "unsure", None, None).await;
        }
    };
    if let Some(sid) = said.body.get("sid").and_then(Value::as_str).filter(|_| said.status < 400) {
        return note(&db, t.key, "sent", Some(sid), None).await;
    }
    if said.body.get("code") == Some(&UNSUBSCRIBED.into()) {
        stop(&db, t.user_id, t.to).await?;
        return note(&db, t.key, "failed", None, Some(ASKED_TO_STOP)).await;
    }
    let why = match said.body.get("message").filter(|m| !m.is_null()) {
        _ if said.status == 401 => "Twilio refused your key. Connect it again in Settings.".into(),
        Some(m) => cut(&given(Some(m)), 200),
        None => "Twilio refused it".into(),
    };
    note(&db, t.key, "failed", None, Some(&why)).await
}

/// Where the links of a reminder's meeting start, if it should still go now: the meeting is still on at that time, hasn't started, and it isn't night for the guest.
async fn still_due(db: &D1Database, t: &Text, at: i64) -> Result<Option<String>, JsValue> {
    #[derive(Deserialize)]
    struct Found {
        start_utc: i64,
        scheduled_at: Option<i64>,
        guest_tz: Option<String>,
        origin: Option<String>,
        timezone: String,
    }
    let sql = "SELECT b.start_utc, b.scheduled_at, b.guest_tz, b.origin, u.timezone FROM bookings b JOIN users u ON u.id = b.user_id JOIN text_consents c ON c.booking_id = b.id
      WHERE b.id = ? AND b.status = 'confirmed' AND b.erased_at IS NULL AND b.start_utc > ? AND NOT EXISTS (SELECT 1 FROM sms_stops s WHERE s.user_id = b.user_id AND s.phone = c.phone)";
    let b: Option<Found> = first(db, sql, &[t.booking_id.as_str().into(), num(at)]).await?;
    let fits = |b: &Found| {
        let set = b.scheduled_at.map_or("null".into(), |at| at.to_string());
        t.key.ends_with(&format!(":{}:{set}", b.start_utc)) && is_polite(at, &zone_or(b.guest_tz.as_deref().unwrap_or_default(), &b.timezone))
    };
    Ok(b.filter(fits).map(|b| b.origin.unwrap_or_default()))
}

/// Texts Twilio never answered about. It's asked whether it has them before anything is sent again.
async fn settle(env: &Env, at: i64) -> Result<(), JsValue> {
    const SILENT: Option<&str> = Some("Twilio didn't answer");
    let db = env.db();
    let sql = "SELECT * FROM text_messages WHERE (status = 'unsure' OR (status = 'sending' AND updated_at < ?)) ORDER BY updated_at LIMIT ?";
    for t in rows::<Text>(&db, sql, &[num(at - 2 * MIN), MAX_RUN.into()]).await? {
        let Some(c) = conn_of(&db, &t.user_id).await? else {
            note(&db, &t.key, "failed", None, Some(GONE)).await?;
            continue;
        };
        // shortcut: the last 100 texts to this number, matched on their words, since Twilio takes no reference of ours. Enough unless one number gets over 100 texts between two runs.
        let path = format!("/Messages.json?To={}&PageSize=100", t.to_phone.replace('+', "%2B"));
        let Some(had) = ask(env, &c, &path, None).await.ok().filter(|had| had.status == 200) else {
            if at - t.created_at > HOUR {
                note(&db, &t.key, "failed", None, SILENT).await?;
            } else {
                run(&db, "UPDATE text_messages SET updated_at = ? WHERE key = ?", &[num(at), t.key.as_str().into()]).await?;
            }
            continue;
        };
        let is_it = |m: &&Value| {
            let made = m.get("date_created").and_then(Value::as_str).map_or(f64::NAN, js_sys::Date::parse);
            m.get("body").and_then(Value::as_str) == Some(&t.body) && made >= (t.created_at - 5 * MIN) as f64
        };
        if let Some(same) = had.body.get("messages").and_then(Value::as_array).and_then(|all| all.iter().find(is_it)) {
            let status = match same.get("status").and_then(Value::as_str) {
                Some("delivered") => "delivered",
                Some("failed" | "undelivered") => "failed",
                _ => "sent",
            };
            let error = same.get("error_code").filter(|c| crate::truthy(c)).map(|c| format!("Twilio error {}", given(Some(c))));
            note(&db, &t.key, status, same.get("sid").and_then(Value::as_str), error.as_deref()).await?;
            continue;
        }
        // Twilio doesn't have it, so it's safe to send, if it still should go. Claimed again first, so two runs can't both retry.
        let Some(origin) = (if t.tries < 3 { still_due(&db, &t, at).await? } else { None }) else {
            note(&db, &t.key, "failed", None, SILENT).await?;
            continue;
        };
        let sql = "UPDATE text_messages SET status = 'sending', tries = tries + 1, updated_at = ? WHERE key = ? AND tries = ? AND updated_at = ?";
        if run(&db, sql, &[num(at), t.key.as_str().into(), num(t.tries), num(t.updated_at)]).await? == 1 {
            hand(env, &c, Written { key: &t.key, user_id: &t.user_id, to: &t.to_phone, body: &t.body }, &origin).await?;
        }
    }
    Ok(())
}

/// Tells the owner once a month that their cap was reached. Emails go on as before.
async fn tell_capped(env: &Env, o: &Sender) -> Result<(), JsValue> {
    let Some(to) = o.user.email().filter(|e| !e.is_empty() && email_on(env)) else { return Ok(()) };
    let home = env.get("APP_URL").filter(|u| !u.is_empty()).map(|u| Url::new(&u)).transpose()?;
    let link = home.map(|home| Link { label: "Open Settings".into(), url: format!("{}/dashboard#settings", home.origin()), quiet: false });
    let lines = ["No more texts go out until next month.", "Emails to your guests carry on as before.", "Raise the limit in Settings and texts start again."];
    let said = render(
        "Your text reminders have paused",
        &format!("You set a limit of {} texts a month, and this month has reached it.", o.conn.monthly_cap),
        &[Block::new("What happens now", lines.map(Into::into).into(), link)],
        "Texts that already went aren't affected.",
        None,
    );
    let (db, id) = (env.db(), o.user.id());
    let mail = Mail { to, subject: "Your text reminders have paused for this month".into(), ..said };
    batch(&db, vec![add_mail(&db, &format!("text_cap:{id}:{}", o.month), &id, &mail, now())?]).await
}

/// An owner who can send, and when their month began.
struct Sender {
    user: User,
    conn: Conn,
    month: i64,
}

#[derive(Deserialize)]
struct Due {
    w: String,
    body: String,
    #[serde(flatten)]
    booking: Booking,
    title: String,
    phone: String,
    at: i64,
}

/// Sends the text reminders that are due. The key holds the meeting time and when it was set, so each goes once per time and a move starts over.
#[wasm_bindgen]
pub async fn send_texts(env: Env, at: f64) -> Result<(), JsValue> {
    #[derive(Deserialize)]
    struct Zones {
        g: String,
        o: String,
    }
    if !texts_on(&env) {
        return Ok(());
    }
    let (db, at) = (env.db(), at as i64);
    if let Err(e) = settle(&env, at).await {
        log_error("texts not settled", &e);
    }
    // None: they can't send in this run, with no account or plan, or the month full. Later pages leave them out.
    let mut owners: HashMap<String, Option<Sender>> = HashMap::new();
    let (mut skip, mut sent, mut after): (Vec<String>, _, _) = (Vec::new(), 0, (0, String::new(), String::new()));
    // A text not due yet can only go now if it's moved off the night, so only for a guest whose clock says between MOVED_TO and DAY_END.
    let sql = format!(
        "SELECT DISTINCT COALESCE(b.guest_tz, '') AS g, u.timezone AS o
      FROM workflows w JOIN sms_connections s ON s.user_id = w.user_id JOIN users u ON u.id = w.user_id CROSS JOIN bookings b INDEXED BY bookings_user_time
      WHERE w.active = 1 AND w.channel = 'text' AND b.user_id = w.user_id AND b.status = 'confirmed'
        AND b.start_utc > ?1 + w.offset_min * 60000 AND b.start_utc <= ?1 + w.offset_min * 60000 + {}",
        12 * HOUR
    );
    let evening = rows::<Zones>(&db, &sql, &[num(at)]).await?.into_iter();
    let evening: Vec<String> =
        evening.filter(|z| (MOVED_TO..DAY_END).contains(&minute_of_day(at, &zone_or(&z.g, &z.o)))).map(|z| format!("{} {}", z.g, z.o)).collect();
    let ahead = num(if evening.is_empty() { 0 } else { 12 * HOUR });
    let evening = JsValue::from(json(&evening)?);
    // A reminder moved off the night can go up to 11 hours early, which the 12 hours above and in ?7 allow for.
    // A text has always had the start as the meeting's end too.
    let sql = format!(
        "SELECT w.id AS w, w.body, b.id, w.user_id, b.start_utc, b.start_utc AS end_utc, b.scheduled_at, b.guest_tz, b.guest_lang, b.guest_name, b.guest_email, b.meet_url, b.location, b.origin, e.title, c.phone,
        b.start_utc - w.offset_min * 60000 AS at
      FROM workflows w JOIN sms_connections s ON s.user_id = w.user_id JOIN users u ON u.id = w.user_id CROSS JOIN bookings b INDEXED BY bookings_user_time JOIN text_consents c ON c.booking_id = b.id JOIN event_types e ON e.id = b.event_type_id
      WHERE w.active = 1 AND w.channel = 'text' AND b.user_id = w.user_id AND b.status = 'confirmed' AND b.erased_at IS NULL AND e.team_id IS NULL
        AND b.start_utc > ?1 AND b.start_utc <= ?1 + w.offset_min * 60000 + ?7
        AND (b.start_utc <= ?1 + w.offset_min * 60000 OR COALESCE(b.guest_tz, '') || ' ' || u.timezone IN (SELECT value FROM json_each(?6)))
        -- Someone who books later than the moment has only just read the details.
        AND b.scheduled_at < b.start_utc - w.offset_min * 60000 AND b.start_utc - w.offset_min * 60000 >= w.since
        AND (w.event_type_ids IS NULL OR b.event_type_id IN (SELECT value FROM json_each(w.event_type_ids)))
        AND EXISTS (SELECT 1 FROM json_each(s.countries) k WHERE instr(c.phone, k.value) = 1)
        AND NOT EXISTS (SELECT 1 FROM text_messages m WHERE m.key = 'txt:' || w.id || ':' || b.id || ':' || b.start_utc || ':' || b.scheduled_at)
        AND NOT EXISTS (SELECT 1 FROM sms_stops x WHERE x.user_id = w.user_id AND x.phone = c.phone)
        AND w.user_id NOT IN (SELECT value FROM json_each(?2))
        AND (b.start_utc - w.offset_min * 60000, b.id, w.id) > (?3, ?4, ?5)
      ORDER BY at, b.id, w.id LIMIT {PAGE}"
    );
    // Paged by the moment each is meant to go, so ones that can't go yet, or at all, never keep another owner's from being read.
    while sent < MAX_RUN {
        let bind = [num(at), json(&skip)?.into(), num(after.0), after.1.into(), after.2.into(), evening.clone(), ahead.clone()];
        let due: Vec<Due> = rows(&db, &sql, &bind).await?;
        for d in &due {
            if sent >= MAX_RUN {
                break;
            }
            let id = &d.booking.user_id;
            if !owners.contains_key(id) {
                let owner = sender(&env, &db, id, at).await?;
                if owner.is_none() {
                    skip.push(id.clone());
                }
                owners.insert(id.clone(), owner);
            }
            let Some(Some(o)) = owners.get(id) else { continue };
            let tz = zone_or(d.booking.guest_tz.as_deref().unwrap_or_default(), &o.user.timezone());
            // A text only ever moves earlier, so one already due needs no working out.
            if (d.at > at && moved(d.at, &tz) > at) || !is_polite(at, &tz) {
                continue;
            }
            match send_one(&env, &db, o, d, at).await? {
                Wrote::Ours => sent += 1,
                Wrote::Taken => {}
                Wrote::Full => {
                    tell_capped(&env, o).await?;
                    skip.push(id.clone());
                    owners.insert(id.clone(), None);
                }
            }
        }
        let Some(last) = due.into_iter().nth(PAGE - 1) else { break };
        after = (last.at, last.booking.id, last.w);
    }
    Ok(())
}

async fn sender(env: &Env, db: &D1Database, id: &str, at: i64) -> Result<Option<Sender>, JsValue> {
    let bind = [id.into()];
    let (user, conn) = try_join(first_object(db, "SELECT * FROM users WHERE id = ?", &bind), conn_of(db, id)).await?;
    let (Some(user), Some(conn)) = (user.map(JsCast::unchecked_into::<User>), conn) else { return Ok(None) };
    if !in_plan(env, &user).await? {
        return Ok(None);
    }
    Ok(Some(Sender { month: month_start(&user, at), user, conn }))
}

enum Wrote {
    Ours,
    /// Another run has it.
    Taken,
    /// The month has no room.
    Full,
}

/// Writes one down, and only while the month has room. Whoever writes it sends it.
async fn send_one(env: &Env, db: &D1Database, o: &Sender, d: &Due, at: i64) -> Result<Wrote, JsValue> {
    let (b, origin) = (&d.booking, d.booking.origin.as_deref().unwrap_or_default());
    let (id, set) = (&b.user_id, b.scheduled_at.map_or("null".into(), |at| at.to_string()));
    let key = format!("txt:{}:{}:{}:{set}", d.w, b.id, b.start_utc);
    let site = String::from(guest_site(env, id, origin).await?);
    let body = in_lang(Some(b.guest_lang.as_deref().unwrap_or("en")), || text_for(&d.body, &o.user, &d.title, b, &site, "x").map(String::from))?;
    let token = manage_token_of(&link_key(env).unwrap_or_default(), &b.id).await?;
    let body = body.replacen("/manage/x", &format!("/manage/{token}"), 1);
    let sql = format!(
        "INSERT OR IGNORE INTO text_messages (key, booking_id, user_id, workflow_id, to_phone, body, status, created_at, updated_at)
      SELECT ?, ?, ?, ?, ?, ?, 'sending', ?, ? WHERE (SELECT COUNT(*) FROM text_messages WHERE user_id = ? AND created_at >= ? AND {COUNTS}) < ?"
    );
    let bind = [
        key.as_str().into(),
        b.id.as_str().into(),
        id.into(),
        d.w.as_str().into(),
        d.phone.as_str().into(),
        body.as_str().into(),
        num(at),
        num(at),
        id.into(),
        num(o.month),
        num(o.conn.monthly_cap),
    ];
    if run(db, &sql, &bind).await? == 1 {
        hand(env, &o.conn, Written { key: &key, user_id: id, to: &d.phone, body: &body }, origin).await?;
        return Ok(Wrote::Ours);
    }
    let there: Option<Value> = first(db, "SELECT 1 FROM text_messages WHERE key = ?", &[key.into()]).await?;
    Ok(if there.is_some() { Wrote::Taken } else { Wrote::Full })
}

/* Hearing from Twilio */

/// Twilio signs each message with the owner's Auth Token: the address it called, then every field in name order.
async fn signed_by(token: &str, url: &str, form: &UrlSearchParams, signature: &str) -> Result<bool, JsValue> {
    let names: BTreeSet<String> = Array::from(&form.keys()).iter().filter_map(|k| k.as_string()).collect();
    let said = names.into_iter().fold(url.to_owned(), |said, k| said + &k + &form.get_all(&k).concat());
    let want = base64(&hmac("SHA-1", token, &said).await?);
    // Every letter is looked at, so how long it takes says nothing about where they differ.
    let differ = want.bytes().zip(signature.bytes()).fold(0, |all, (a, b)| all | (a ^ b));
    Ok(want.len() == signature.len() && differ == 0)
}

/// A delivery report, or a guest's reply. false: it isn't signed with that owner's token, so it's refused.
#[wasm_bindgen]
pub async fn receive_text(env: Env, hook_key: String, url: String, body: String, signature: String) -> Result<bool, JsValue> {
    #[derive(Deserialize)]
    struct Owned {
        user_id: String,
        token: String,
    }
    #[derive(Deserialize)]
    struct To {
        to_phone: String,
    }
    if !texts_on(&env) {
        return Ok(false);
    }
    let db = env.db();
    let Some(c) = first::<Owned>(&db, "SELECT user_id, token FROM sms_connections WHERE hook_key = ?", &[hook_key.into()]).await? else { return Ok(false) };
    let (form, token) = (UrlSearchParams::new(&body), open(&env, &c.token).await?.as_string().unwrap_or_default());
    if !signed_by(&token, &url, &form, &signature).await? {
        return Ok(false);
    }
    let (owner, sid) = (c.user_id.as_str(), form.get("MessageSid").unwrap_or_default());
    match form.get("MessageStatus").as_deref().filter(|s| !s.is_empty()) {
        Some("delivered") => {
            let sql = "UPDATE text_messages SET status = 'delivered', error = NULL, updated_at = ? WHERE sid = ? AND user_id = ?";
            run(&db, sql, &[num(now()), sid.into(), owner.into()]).await?;
        }
        Some("failed" | "undelivered") => {
            let code = form.get("ErrorCode").filter(|c| !c.is_empty());
            let stopped = code.as_ref().is_some_and(|c| trim(c) == UNSUBSCRIBED.to_string());
            let why = match code {
                _ if stopped => ASKED_TO_STOP.into(),
                Some(code) => format!("Twilio error {}", cut(&code, 10)),
                None => "Not delivered".into(),
            };
            let sql = "UPDATE text_messages SET status = 'failed', error = ?, updated_at = ? WHERE sid = ? AND user_id = ? AND status <> 'delivered' RETURNING to_phone";
            let t: Option<To> = first(&db, sql, &[why.into(), num(now()), sid.into(), owner.into()]).await?;
            if let Some(t) = t.filter(|_| stopped) {
                stop(&db, owner, &t.to_phone).await?;
            }
        }
        Some(_) => {}
        None => {
            let from = clean_phone(&form.get("From").unwrap_or_default());
            let reply = form.get("OptOutType").or_else(|| form.get("Body")).unwrap_or_default();
            let word = trim(&reply).to_uppercase();
            if is_phone(&from) && STOPS.contains(&word.as_str()) {
                stop(&db, owner, &from).await?;
            } else if is_phone(&from) && STARTS.contains(&word.as_str()) {
                run(&db, "DELETE FROM sms_stops WHERE user_id = ? AND phone = ?", &[owner.into(), from.into()]).await?;
            }
        }
    }
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::{clean_phone, is_number, is_phone, is_twilio_id};

    #[test]
    fn a_number_is_a_plus_and_its_digits() {
        assert_eq!(clean_phone(" +1 (415) 555-01.23\u{a0}"), "+14155550123");
        for (v, fits) in [
            ("+14155550123", true),
            ("+1234567", false),
            ("+12345678", true),
            ("+0234567890", false),
            ("14155550123", false),
            ("+1234567890123456", false),
            ("+1415555012x", false),
        ] {
            assert_eq!(is_phone(v), fits, "{v}");
        }
        assert!(is_number("+1", 1..=4) && is_number("+1264", 1..=4) && !is_number("+", 1..=4) && !is_number("+12345", 1..=4));
    }

    #[test]
    fn twilios_ids_have_their_letters_first() {
        let rest = "0123456789abcdefABCDEF0123456789";
        assert!(is_twilio_id(&format!("AC{rest}"), "AC") && is_twilio_id(&format!("mg{rest}"), "MG"));
        assert!(!is_twilio_id(&format!("MG{rest}"), "AC") && !is_twilio_id(&format!("AC{}g", &rest[1..]), "AC") && !is_twilio_id(&format!("é{rest}"), "AC"));
    }
}
