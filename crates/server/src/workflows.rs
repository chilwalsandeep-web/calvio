//! Emails owners write themselves: before a meeting, after it, or when the guest didn't show up. They go through the same outbox as the rest.

use std::collections::{HashMap, HashSet};

use futures_util::future::{join, try_join, try_join_all};
use js_sys::JsString;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use slots::DAY;
use wasm_bindgen::prelude::*;

use crate::d1::{D1Database, batch, first, num, objects, opt, rows, run, statement};
use crate::words::{User, am_pm, booking_note, dated, guest_detail, in_lang, say};
use crate::{
    Env, Room, Tz, esc, failed, given, hosted, is_space, json, need, need_room, now, object, over_limit, parse, random_uuid, refuse, text_of, trim, unique,
    units,
};

// The lists and limits that tools show are also in workflows.ts.
const TRIGGERS: [&str; 3] = ["before_start", "after_end", "no_show"];
const VARIABLES: [&str; 8] = ["guest_name", "event", "start", "end", "timezone", "join_link", "manage_link", "owner_name"];
const MAX_WORKFLOWS: i64 = 20;
const MAX_TEXT: usize = 300;
const DAILY: i64 = 200;
const MAX_OFFSET: f64 = 43_200.0;
const HOUR: i64 = 3_600_000;
/// Stands for the guest's private link until the email goes out.
const MANAGE: &str = "%MANAGE_URL%";
const COLS: &str = "id, trigger, offset_min, send_to, event_type_ids, subject, body, active, channel";
const ACTIVE: &str = "(SELECT COUNT(*) FROM workflows WHERE user_id = ? AND active = 1)";

#[wasm_bindgen(raw_module = "../mail/email.ts")]
extern "C" {
    #[wasm_bindgen(js_name = emailOn)]
    fn email_on(env: &Env) -> bool;
    #[wasm_bindgen(js_name = verifiedOwner, catch)]
    async fn verified_owner(env: &Env, user: &User) -> Result<JsValue, JsValue>;
    #[wasm_bindgen(js_name = sendsAsOwner, catch)]
    async fn sends_as_owner(env: &Env, user: &User) -> Result<JsValue, JsValue>;
    #[wasm_bindgen(js_name = brandOf, catch)]
    fn brand_of(user: &User, origin: &str) -> Result<JsValue, JsValue>;
    #[wasm_bindgen(catch)]
    fn render(title: &str, intro: &str, blocks: &js_sys::Array, footer: &str, brand: &JsValue) -> Result<Rendered, JsValue>;
    type Rendered;
    #[wasm_bindgen(method, getter)]
    fn text(this: &Rendered) -> String;
    #[wasm_bindgen(method, getter)]
    fn html(this: &Rendered) -> String;
    fn flush(env: &Env) -> js_sys::Promise;
}
#[wasm_bindgen(raw_module = "../bookings/booking.ts")]
extern "C" {
    #[wasm_bindgen(js_name = guestSite, catch)]
    async fn guest_site(env: &Env, user_id: &str, fallback: &str) -> Result<JsString, JsValue>;
}
#[wasm_bindgen(raw_module = "../hooks/webhooks.ts")]
extern "C" {
    #[wasm_bindgen(js_name = queueHooks, catch)]
    async fn queue_hooks(env: &Env, event: &str, booking: &str) -> Result<JsValue, JsValue>;
}
#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = console, js_name = error)]
    fn log_error(what: &str, id: &str, why: &JsValue);
}

fn no_email(env: &Env) -> &'static str {
    if hosted(env) { "Email isn't ready yet, so these emails can't be sent." } else { "Email isn't set up on this server, so these emails can't be sent." }
}

#[derive(Clone, Serialize, Deserialize)]
struct Workflow {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    id: Option<String>,
    trigger: String,
    offset_min: i64,
    send_to: String,
    event_type_ids: Option<Vec<String>>,
    subject: String,
    body: String,
    active: bool,
    channel: String,
    /// For a text: how many messages a usual one takes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    segments: Option<usize>,
}

#[derive(Deserialize)]
struct Row {
    id: String,
    trigger: String,
    offset_min: i64,
    send_to: String,
    event_type_ids: Option<String>,
    subject: String,
    body: String,
    active: i64,
    channel: String,
}
impl Row {
    fn shown(self, user: &User) -> Result<Workflow, JsValue> {
        Ok(Workflow {
            segments: if self.channel == "text" { Some(sample_segments(&self.body, user)?) } else { None },
            id: Some(self.id),
            trigger: self.trigger,
            offset_min: self.offset_min,
            send_to: self.send_to,
            event_type_ids: self.event_type_ids.map(|ids| parse(&ids)).transpose()?,
            subject: self.subject,
            body: self.body,
            active: self.active != 0,
            channel: self.channel,
        })
    }
}

/// How many messages a text is sent as, which is what the provider charges for.
#[wasm_bindgen]
pub fn segments(text: &str) -> usize {
    // The letters a text can carry seven bits each. Anything else, an emoji or a curly quote, makes the whole text cost more than twice as much.
    const GSM: &str = "@£$¥èéùìòÇ\nØø\rÅåΔ_ΦΓΛΩΠΨΣΘΞÆæßÉ !\"#¤%&'()*+,-./:;<=>?¡ÄÖÑÜ§¿äöñüà";
    let mut n: usize = 0;
    for c in text.chars() {
        n += match c {
            c if c.is_ascii_alphanumeric() || GSM.contains(c) => 1,
            '^' | '{' | '}' | '\\' | '[' | '~' | ']' | '|' | '€' => 2,
            _ => {
                let long = units(text);
                return long.div_ceil(if long <= 70 { 70 } else { 67 });
            }
        };
    }
    n.div_ceil(if n <= 160 { 160 } else { 153 }).max(1)
}

/// Unknown variables are refused, so a typo never reaches a guest.
fn check_variables(text: &str) -> Result<(), JsValue> {
    let mut open = None;
    for (i, c) in text.char_indices() {
        if c == '{' {
            open = Some(i);
        } else if c == '}'
            && let Some(from) = open.take()
            && !VARIABLES.contains(&&text[from + 1..i])
        {
            let all: Vec<String> = VARIABLES.iter().map(|v| format!("{{{v}}}")).collect();
            return refuse(&format!("{} isn't something we can fill in. Use {}.", &text[from..=i], all.join(", ")), 400);
        }
    }
    Ok(())
}

/// Subject and body as they're kept.
fn check_text(subject: Option<&Value>, body: Option<&Value>, to_guest: bool) -> Result<(String, String), JsValue> {
    let (subject, body) = (given(subject), given(body));
    let (subject, body) = (trim(&subject), trim(&body));
    need(!subject.is_empty() && !body.is_empty(), "Write a subject and a message", 400)?;
    need(units(subject) <= 150 && !subject.contains(['\r', '\n']), "Keep the subject to one line of 150 characters or fewer", 400)?;
    need(units(body) <= 5000, "Keep the message to 5,000 characters or fewer", 400)?;
    check_variables(&format!("{subject} {body}"))?;
    need(!subject.contains("{join_link}") && !subject.contains("{manage_link}"), "Links go in the message, not the subject", 400)?;
    need(to_guest || !body.contains("{manage_link}"), "{manage_link} is the guest's private link, so it only works in emails to guests", 400)?;
    Ok((subject.into(), body.into()))
}

/// A whole workflow, checked. With `cur`, only what's given changes.
async fn check(env: &Env, user: &User, a: &Map<String, Value>, cur: Option<&Workflow>) -> Result<Workflow, JsValue> {
    let channel = a.get("channel");
    let text = cur.map_or(channel.and_then(Value::as_str), |c| Some(&c.channel)) == Some("text");
    need(channel.is_none_or(|c| matches!(c.as_str(), Some("email" | "text"))), "channel is email or text", 400)?;
    need(cur.is_none_or(|cur| channel.is_none_or(|c| c.as_str() == Some(&cur.channel))), "An email can't become a text. Add a new one instead.", 400)?;
    if text {
        let twilio: Option<Value> = first(&env.db(), "SELECT 1 FROM sms_connections WHERE user_id = ?", &[user.id().into()]).await?;
        need(twilio.is_some(), "Connect Twilio in Settings before adding a text reminder", 400)?;
    } else {
        need(email_on(env), no_email(env), 400)?;
        need(verified_owner(env, user).await?.is_truthy(), "Verify the email you sign in with before writing your own emails", 400)?;
    }
    let before = match cur {
        Some(cur) => serde_json::to_value(cur).map_err(|e| failed(&e))?,
        None => serde_json::json!({ "active": true, "send_to": "guest", "event_type_ids": null }),
    };
    let of = |key: &str| a.get(key).or_else(|| before.get(key));
    let one_of = |key: &str, all: &[&str]| of(key).and_then(Value::as_str).filter(|v| all.contains(v)).map(str::to_owned);
    let trigger = one_of("trigger", &TRIGGERS);
    need(trigger.is_some(), &format!("trigger is one of {}", TRIGGERS.join(", ")), 400)?;
    let trigger = trigger.unwrap_or_default();
    let send_to = one_of("send_to", &["guest", "owner"]);
    need(send_to.is_some(), "send_to is guest or owner", 400)?;
    let send_to = send_to.unwrap_or_default();
    let before_start = trigger == "before_start";
    // A text costs money and needs the guest's yes, so it's only the reminder they agreed to.
    need(!text || (before_start && send_to == "guest"), "A text is a reminder to the guest before the meeting. Use an email for anything else.", 400)?;
    let least = if before_start { 5.0 } else { 0.0 };
    let offset = if trigger == "no_show" {
        Some(0.0)
    } else {
        of("offset_min").and_then(Value::as_f64).filter(|n| n.fract() == 0.0 && (least..=MAX_OFFSET).contains(n))
    };
    need(offset.is_some(), if before_start { "Choose 5 minutes to 30 days before the start" } else { "Choose up to 30 days after the end" }, 400)?;
    let active = of("active").and_then(Value::as_bool);
    need(active.is_some(), "active is true or false", 400)?;
    let event_type_ids = match a.get("event_type_ids") {
        None => cur.and_then(|c| c.event_type_ids.clone()),
        Some(Value::Null) => None,
        Some(ids) => Some(known_types(&env.db(), user, ids).await?),
    };
    let (subject, body) = if text {
        let body = given(of("body"));
        let body = trim(&body);
        let fits = !body.is_empty() && units(body) <= MAX_TEXT && !body.contains(['\r', '\n']);
        need(fits, &format!("Write the text on one line, {MAX_TEXT} characters or fewer"), 400)?;
        check_variables(body)?;
        (String::new(), body.to_owned())
    } else {
        check_text(of("subject"), of("body"), send_to == "guest")?
    };
    Ok(Workflow {
        id: None,
        trigger,
        offset_min: offset.unwrap_or_default() as i64,
        send_to,
        event_type_ids,
        subject,
        active: active.unwrap_or_default(),
        channel: if text { "text" } else { "email" }.into(),
        segments: if text { Some(sample_segments(&body, user)?) } else { None },
        body,
    })
}

#[derive(Deserialize)]
struct N {
    n: i64,
}

async fn known_types(db: &D1Database, user: &User, ids: &Value) -> Result<Vec<String>, JsValue> {
    let list = ids.as_array().filter(|ids| (1..=100).contains(&ids.len()));
    need(list.is_some(), "Pick at least one event type, or all of them", 400)?;
    let ids = unique(list.into_iter().flatten().map(|id| text_of(Some(id))));
    let sql = "SELECT COUNT(*) AS n FROM event_types WHERE user_id = ? AND active = 1 AND id IN (SELECT value FROM json_each(?))";
    let known: Option<N> = first(db, sql, &[user.id().into(), json(&ids)?.into()]).await?;
    need(known.is_some_and(|k| usize::try_from(k.n) == Ok(ids.len())), "No event type with that id", 404)?;
    Ok(ids)
}

#[wasm_bindgen]
pub async fn check_workflow(env: Env, user: User, a: String, cur: Option<String>) -> Result<String, JsValue> {
    let cur = cur.map(|c| parse(&c)).transpose()?;
    json(&check(&env, &user, &parse(&a)?, cur.as_ref()).await?)
}

#[wasm_bindgen]
pub async fn list_workflows(env: Env, user: User) -> Result<String, JsValue> {
    #[derive(Serialize)]
    struct List {
        emails: &'static str,
        sent_today: i64,
        daily_limit: i64,
        workflows: Vec<Workflow>,
    }
    let (db, id) = (env.db(), JsValue::from(user.id()));
    let (sql, mine, since) = (format!("SELECT {COLS} FROM workflows WHERE user_id = ? ORDER BY created_at, id"), [id.clone()], [id, num(now() - DAY)]);
    let sent = first::<N>(&db, "SELECT COUNT(*) AS n FROM emails WHERE own_of = ? AND created_at > ?", &since);
    let (list, sent) = try_join(rows::<Row>(&db, &sql, &mine), sent).await?;
    json(&List {
        emails: if email_on(&env) { "on" } else { "off" },
        sent_today: sent.map_or(0, |s| s.n),
        daily_limit: DAILY,
        workflows: list.into_iter().map(|r| r.shown(&user)).collect::<Result<_, _>>()?,
    })
}

async fn get(db: &D1Database, user: &User, id: &str) -> Result<Workflow, JsValue> {
    let row: Option<Row> = first(db, &format!("SELECT {COLS} FROM workflows WHERE id = ? AND user_id = ?"), &[id.into(), user.id().into()]).await?;
    match row {
        Some(row) => row.shown(user),
        None => refuse("No email with that id", 404),
    }
}

#[wasm_bindgen]
pub async fn get_workflow(db: D1Database, user: User, id: String) -> Result<String, JsValue> {
    json(&get(&db, &user, &id).await?)
}

fn ids_of(w: &Workflow) -> Result<JsValue, JsValue> {
    Ok(opt(w.event_type_ids.as_ref().map(json).transpose()?))
}

#[wasm_bindgen]
pub async fn add_workflow(env: Env, user: User, a: String) -> Result<String, JsValue> {
    let mut w = check(&env, &user, &parse(&a)?, None).await?;
    let room = if w.active { need_room(&env, &user, "workflows").await? } else { None };
    let (db, id, at, most) = (env.db(), format!("wf_{}", random_uuid()), num(now()), opt(room.as_ref().map(Room::max)));
    // The counts are checked again here, since requests sent together can all pass the checks before.
    let sql = format!(
        "INSERT INTO workflows (id, user_id, trigger, offset_min, send_to, event_type_ids, subject, body, active, since, created_at, channel)
      SELECT ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ? WHERE (SELECT COUNT(*) FROM workflows WHERE user_id = ?) < ? AND (? IS NULL OR {ACTIVE} < ?)"
    );
    let bind = [
        id.as_str().into(),
        user.id().into(),
        w.trigger.as_str().into(),
        num(w.offset_min),
        w.send_to.as_str().into(),
        ids_of(&w)?,
        w.subject.as_str().into(),
        w.body.as_str().into(),
        num(w.active.into()),
        at.clone(),
        at,
        w.channel.as_str().into(),
        user.id().into(),
        num(MAX_WORKFLOWS),
        most.clone(),
        user.id().into(),
        most,
    ];
    if run(&db, &sql, &bind).await? != 1 {
        let had: Option<N> = first(&db, "SELECT COUNT(*) AS n FROM workflows WHERE user_id = ?", &[user.id().into()]).await?;
        return match room {
            Some(room) if had.is_none_or(|h| h.n < MAX_WORKFLOWS) => Err(room.full()),
            _ => refuse(&format!("You can have up to {MAX_WORKFLOWS} of your own emails"), 400),
        };
    }
    w.id = Some(id);
    json(&w)
}

/// Emails already waiting to go out are dropped with the workflow that made them.
async fn drop_queued(db: &D1Database, id: &str) -> Result<(), JsValue> {
    let sql = "DELETE FROM emails WHERE id >= ? AND id < ? AND status = 'pending'";
    run(db, sql, &[format!("wf:{id}:").into(), format!("wf:{id};").into()]).await.map(|_| ())
}

#[wasm_bindgen]
pub async fn update_workflow(env: Env, user: User, a: String) -> Result<String, JsValue> {
    let (db, a): (_, Map<String, Value>) = (env.db(), parse(&a)?);
    let id = given(a.get("id"));
    let cur = get(&db, &user, &id).await?;
    // Turning one off always works, even once emails are off.
    if a.get("active") == Some(&Value::Bool(false)) && a.keys().all(|k| matches!(k.as_str(), "id" | "active" | "confirm")) {
        run(&db, "UPDATE workflows SET active = 0 WHERE id = ?", &[id.as_str().into()]).await?;
        drop_queued(&db, &id).await?;
        return json(&Workflow { active: false, ..cur });
    }
    let w = check(&env, &user, &a, Some(&cur)).await?;
    let on = w.active && !cur.active;
    let room = if on { need_room(&env, &user, "workflows").await? } else { None };
    let fresh = on || w.trigger != cur.trigger || w.offset_min != cur.offset_min || w.send_to != cur.send_to || w.event_type_ids != cur.event_type_ids;
    let most = opt(room.as_ref().map(Room::max));
    let sql = format!(
        "UPDATE workflows SET trigger = ?, offset_min = ?, send_to = ?, event_type_ids = ?, subject = ?, body = ?, active = ?, since = CASE WHEN ? THEN ? ELSE since END
      WHERE id = ? AND (? IS NULL OR {ACTIVE} < ?)"
    );
    let bind = [
        w.trigger.as_str().into(),
        num(w.offset_min),
        w.send_to.as_str().into(),
        ids_of(&w)?,
        w.subject.as_str().into(),
        w.body.as_str().into(),
        num(w.active.into()),
        num(fresh.into()),
        num(now()),
        id.as_str().into(),
        most.clone(),
        user.id().into(),
        most,
    ];
    if run(&db, &sql, &bind).await? != 1 {
        return room.map_or_else(|| refuse("No email with that id", 404), |room| Err(room.full()));
    }
    if !w.active {
        drop_queued(&db, &id).await?;
    }
    json(&Workflow { id: Some(id), ..w })
}

#[wasm_bindgen]
pub async fn remove_workflow(db: D1Database, user: User, id: String) -> Result<(), JsValue> {
    get(&db, &user, &id).await?;
    run(&db, "DELETE FROM workflows WHERE id = ?", &[id.as_str().into()]).await?;
    drop_queued(&db, &id).await
}

/// What an email says about a booking.
#[derive(Deserialize)]
struct Booking {
    #[serde(default)]
    id: String,
    #[serde(default)]
    user_id: String,
    start_utc: f64,
    end_utc: f64,
    guest_name: String,
    guest_email: String,
    meet_url: Option<String>,
    /// As it's kept, in JSON.
    location: Option<String>,
    guest_tz: Option<String>,
    guest_lang: Option<String>,
    origin: Option<String>,
    scheduled_at: Option<i64>,
}
impl Booking {
    fn sample(start: f64, origin: String) -> Self {
        Self {
            id: String::new(),
            user_id: String::new(),
            start_utc: start,
            end_utc: start + 1_800_000.0,
            guest_name: "Sam Sample".into(),
            guest_email: String::new(),
            meet_url: Some("https://example.com/your-meeting-link".into()),
            location: None,
            guest_tz: None,
            guest_lang: None,
            origin: Some(origin),
            scheduled_at: None,
        }
    }
}

struct Values {
    link: Option<String>,
    manage: String,
    /// In the order of `VARIABLES`.
    all: [String; 8],
}
impl Values {
    /// texts: what gets filled in. Writing a date is slow, so only those asked for are. site: where the guest's pages are.
    fn of(texts: &[&str], guest: bool, user: &User, event: &str, b: &Booking, site: &str) -> Result<Self, JsValue> {
        let zone = b.guest_tz.clone().filter(|tz| guest && !tz.is_empty()).unwrap_or_else(|| user.timezone());
        Tz(zone.as_str().into()).known(b.start_utc as i64)?;
        let asked = |name: &str| texts.iter().any(|t| t.contains(name));
        let (says_start, says_end) = (asked("{start}"), asked("{end}"));
        let zoned = ("timeZone", JsValue::from(zone.as_str()));
        let clock = object(&[("hour", "numeric".into()), ("minute", "2-digit".into()), ("hour12", am_pm(user)), zoned.clone()])?;
        let start = if says_start {
            let day = object(&[("weekday", "long".into()), ("month", "long".into()), ("day", "numeric".into()), ("year", "numeric".into()), zoned])?;
            say("{day} at {time}", &[("day", &dated(b.start_utc, &day)?), ("time", &dated(b.start_utc, &clock)?)])?
        } else {
            String::new()
        };
        let end = if says_end { dated(b.end_utc, &clock)? } else { String::new() };
        let (link, manage) = (b.meet_url.clone().filter(|url| url.starts_with("https:")), format!("{site}/manage/{MANAGE}"));
        let join_link = if let Some(link) = &link {
            link.clone()
        } else {
            let place = js_sys::JSON::parse(b.location.as_deref().unwrap_or("null"))?;
            if guest { guest_detail(&place, &user.name())? } else { booking_note(&place, &user.name(), &b.guest_name)? }.unwrap_or_default()
        };
        let all = [
            b.guest_name.clone(),
            event.into(),
            start,
            end,
            zone.replace('_', " "),
            join_link,
            if guest { manage.clone() } else { String::new() },
            user.name(),
        ];
        Ok(Self { link, manage, all })
    }

    fn fill(&self, text: &str) -> String {
        let (mut out, mut rest) = (String::with_capacity(text.len()), text);
        while let Some(at) = rest.find('{') {
            out.push_str(&rest[..at]);
            rest = &rest[at + 1..];
            let found = VARIABLES.iter().zip(&self.all).find_map(|(k, v)| Some((v, rest.strip_prefix(k)?.strip_prefix('}')?)));
            if let Some((value, after)) = found {
                out.push_str(value);
                rest = after;
            } else {
                out.push('{');
            }
        }
        out.push_str(rest);
        out
    }
}

/// Every run of spaces as one.
fn in_one_line(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        if !is_space(c) {
            out.push(c);
        } else if !out.ends_with(' ') {
            out.push(' ');
        }
    }
    out
}

fn text_for(body: &str, user: &User, event: &str, b: &Booking, site: &str, token: &str) -> Result<JsString, JsValue> {
    let said = in_one_line(&Values::of(&[body], true, user, event, b, site)?.fill(body).replace(MANAGE, token));
    // Cut by JavaScript, as the cut can fall inside an emoji.
    Ok(JsString::from(format!("{} {}", trim(&said), say("Reply STOP to end texts.", &[])?)).slice(0, 640))
}

/// One text to a guest with its variables filled in, and how to stop them. token: what ends their private link.
#[wasm_bindgen(unchecked_return_type = "string")]
pub fn fill_text(body: &str, user: &User, event: &str, booking: &str, site: &str, token: &str) -> Result<JsString, JsValue> {
    text_for(body, user, event, &parse(booking)?, site, token)
}

fn sample_segments(body: &str, user: &User) -> Result<usize, JsValue> {
    const START: f64 = 1_821_625_200_000.0; // 2027-09-22 15:00
    const SITE: &str = "https://example.com";
    let text = text_for(body, user, "Sample meeting", &Booking::sample(START, SITE.into()), SITE, "0123456789abcdefghijklmnopqrstuv")?;
    Ok(segments(&String::from(text)))
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Mail {
    to: String,
    subject: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    reply_to: Option<String>,
    text: String,
    html: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    from_name: Option<String>,
}

/// One email with its variables filled in. Everything is plain text, and only the two links become clickable.
fn mail_for(w: (&str, &str, &str), user: &User, event: &str, b: &Booking, site: &str, as_owner: bool) -> Result<Mail, JsValue> {
    let (send_to, subject, body) = w;
    let guest = send_to == "guest";
    let values = Values::of(&[subject, body], guest, user, event, b, site)?;
    let subject = in_one_line(&values.fill(subject));
    let footer = if guest { say("Sent for {name}. Reply to reach them.", &[("name", &user.name())])? } else { "Reply to reach your guest.".into() };
    let brand = brand_of(user, b.origin.as_deref().unwrap_or_default())?;
    let m = render(&subject, &values.fill(body), &js_sys::Array::new(), &footer, &brand)?;
    let mut html = m.html();
    for url in values.link.iter().chain(guest.then_some(&values.manage)) {
        let url = esc(url);
        html = html.replace(&url, &format!("<a href=\"{url}\">{url}</a>"));
    }
    let owner = user.email().unwrap_or_default();
    let (to, back) = if guest { (b.guest_email.clone(), owner) } else { (owner, b.guest_email.clone()) };
    Ok(Mail { to, subject, reply_to: Some(back).filter(|r| !r.is_empty()), text: m.text(), html, from_name: (guest && as_owner).then(|| user.name()) })
}

/// A sample for the owner's own address, never one that's passed in.
#[wasm_bindgen]
pub async fn test_workflow(env: Env, user: User, a: String) -> Result<String, JsValue> {
    need(email_on(&env), no_email(&env), 400)?;
    need(verified_owner(&env, &user).await?.is_truthy(), "Verify the email you sign in with before writing your own emails", 400)?;
    let email = user.email().unwrap_or_default();
    need(!email.is_empty(), "Add your email in Settings first, so the test has somewhere to go", 400)?;
    let (db, a): (_, Map<String, Value>) = (env.db(), parse(&a)?);
    let (send_to, subject, body) = if a.contains_key("id") {
        let w = get(&db, &user, &given(a.get("id"))).await?;
        (w.send_to, w.subject, w.body)
    } else {
        let to = a.get("send_to").filter(|to| !to.is_null()).map_or(Some("guest"), Value::as_str);
        let (subject, body) = check_text(a.get("subject"), a.get("body"), to == Some("guest"))?;
        (if to == Some("owner") { "owner" } else { "guest" }.into(), subject, body)
    };
    need(over_limit(&db, &format!("wftest:{}", user.id()), 10, 60).await?.is_falsy(), "That's a lot of tests. Try again in an hour.", 429)?;
    let start = (now() + HOUR - 1).div_euclid(HOUR) * HOUR + DAY;
    let origin = env.origin().unwrap_or_default();
    let m = mail_for((&send_to, &subject, &body), &user, "Sample meeting", &Booking::sample(start as f64, origin.clone()), &origin, false)?;
    json(&Mail {
        to: email,
        subject: format!("Test, {}", m.subject),
        reply_to: None,
        text: m.text.replace(MANAGE, "sample"),
        html: m.html.replace(MANAGE, "sample"),
        from_name: None,
    })
}

const PAGE: usize = 50;
/// Own emails queued in one run, so sending them stays inside the database's limit. The rest go next run.
/// shortcut: a fixed number per run, raise it as use grows.
const MAX_RUN: usize = 100;
/// How long after its moment a follow-up still goes out, for when the job was down or the day's limit was reached.
const LATE: i64 = 3 * DAY;
const KEY: &str = "'wf:' || w.id || ':' || w.trigger || ':' || b.id || ':' || b.start_utc || ':' || b.scheduled_at || ':' || w.send_to";

/// The bookings a trigger is due for at ?1: the index, which ones, and their order. The time ranges are written so the index can be used.
fn due_when(trigger: &str) -> (&'static str, String, &'static str) {
    const OFFSET: &str = "w.offset_min * 60000";
    match trigger {
        // Someone who books later than the moment has only just read the details.
        "before_start" => (
            "bookings_user_time",
            format!("b.start_utc > ?1 AND b.start_utc <= ?1 + {OFFSET} AND b.scheduled_at < b.start_utc - {OFFSET} AND b.start_utc - {OFFSET} >= w.since"),
            "b.start_utc",
        ),
        // Meetings last 8 hours at most, which bounds the start. A thank-you would be wrong for someone who didn't come.
        "after_end" => (
            "bookings_user_time",
            format!(
                "b.start_utc > ?1 - {OFFSET} - {} AND b.start_utc <= ?1 - {OFFSET} AND b.end_utc <= ?1 - {OFFSET}
    AND b.end_utc + {OFFSET} >= MAX(w.since, ?1 - {LATE}) AND b.no_show_at IS NULL",
                LATE + 8 * HOUR
            ),
            "b.end_utc",
        ),
        _ => ("bookings_no_show", format!("b.no_show_at >= MAX(w.since, ?1 - {LATE})"), "b.no_show_at"),
    }
}

#[derive(Deserialize)]
struct Due {
    key: String,
    w: String,
    b: String,
    u: String,
    e: String,
}

/// The rows with these ids.
async fn load<T: DeserializeOwned>(db: &D1Database, table: &str, due: &[Due], id: fn(&Due) -> &str) -> Result<Vec<T>, JsValue> {
    rows(db, &format!("SELECT * FROM {table} WHERE id IN (SELECT value FROM json_each(?))"), &[ids_in(due, id)?]).await
}
fn ids_in(due: &[Due], id: fn(&Due) -> &str) -> Result<JsValue, JsValue> {
    Ok(json(&due.iter().map(id).collect::<HashSet<_>>())?.into())
}

/// Queues own emails that are due. The email's id holds the meeting time and when it was set, so each goes once per time and a move starts over.
/// only: one booking's no-show.
async fn queue(env: &Env, until: f64, only: Option<&str>) -> Result<(), JsValue> {
    if !email_on(env) {
        return Ok(());
    }
    let (db, mut done) = (env.db(), 0);
    for trigger in if only.is_some() { &TRIGGERS[2..] } else { &TRIGGERS[..] } {
        let (index, which, order) = due_when(trigger);
        let sql = format!(
            "SELECT {KEY} AS key, w.id AS w, b.id AS b, w.user_id AS u, b.event_type_id AS e
        FROM workflows w CROSS JOIN bookings b INDEXED BY {index} JOIN users u ON u.id = w.user_id
        WHERE w.active = 1 AND w.channel = 'email' AND w.trigger = '{trigger}' AND b.user_id = w.user_id AND b.status = 'confirmed' AND b.erased_at IS NULL AND {which} AND (?2 IS NULL OR b.id = ?2)
          AND (w.event_type_ids IS NULL OR b.event_type_id IN (SELECT value FROM json_each(w.event_type_ids))) AND CASE w.send_to WHEN 'guest' THEN b.guest_email ELSE COALESCE(u.email, '') END <> ''
          AND NOT EXISTS (SELECT 1 FROM emails WHERE id = {KEY})
          AND (SELECT COUNT(*) FROM emails WHERE own_of = w.user_id AND created_at > ?1 - {DAY}) < {DAILY}
        ORDER BY {order} LIMIT {PAGE}"
        );
        while done < MAX_RUN && (now() as f64) < until {
            let at = now();
            let due: Vec<Due> = rows(&db, &sql, &[num(at), opt(only)]).await?;
            if !due.is_empty() {
                add_mails(env, &db, &due, at).await?;
            }
            done += due.len();
            if due.len() < PAGE {
                break;
            }
        }
    }
    Ok(())
}

async fn add_mails(env: &Env, db: &D1Database, due: &[Due], at: i64) -> Result<(), JsValue> {
    #[derive(Deserialize)]
    struct EventType {
        id: String,
        title: String,
    }
    let (sql, ids) = ("SELECT * FROM users WHERE id IN (SELECT value FROM json_each(?))", [ids_in(due, |d| &d.u)?]);
    let ((flows, bookings), (users, types)) = try_join(
        try_join(load::<Row>(db, "workflows", due, |d| &d.w), load::<Booking>(db, "bookings", due, |d| &d.b)),
        try_join(objects(db, sql, &ids), load::<EventType>(db, "event_types", due, |d| &d.e)),
    )
    .await?;
    let users: Vec<User> = users.into_iter().map(JsCast::unchecked_into).collect();
    let (as_owner, sites) = try_join(
        try_join_all(users.iter().map(|u| sends_as_owner(env, u))),
        try_join_all(bookings.iter().map(async |b| guest_site(env, &b.user_id, b.origin.as_deref().unwrap_or_default()).await.map(String::from))),
    )
    .await?;
    let flows: HashMap<&str, &Row> = flows.iter().map(|w| (w.id.as_str(), w)).collect();
    let types: HashMap<&str, &EventType> = types.iter().map(|e| (e.id.as_str(), e)).collect();
    let bookings: HashMap<&str, (&Booking, String)> = bookings.iter().zip(sites).map(|(b, site)| (b.id.as_str(), (b, site))).collect();
    let users: HashMap<String, (User, bool)> = users.into_iter().zip(as_owner).map(|(u, own)| (u.id(), (u, own.is_truthy()))).collect();
    let insert = format!(
        "INSERT OR IGNORE INTO emails (id, booking_id, to_addr, mail, next_at, created_at, own_of)
          SELECT ?, ?, ?, ?, ?, ?, ? WHERE (SELECT COUNT(*) FROM emails WHERE own_of = ? AND created_at > ?) < {DAILY}"
    );
    let mut adds = Vec::with_capacity(due.len());
    for d in due {
        let (Some(w), Some((b, site)), Some((u, as_owner)), Some(e)) = (flows.get(&*d.w), bookings.get(&*d.b), users.get(&d.u), types.get(&*d.e)) else {
            continue;
        };
        // Moved or removed since the list was read: the next run sees it as it is now.
        let set = b.scheduled_at.map_or("null".into(), |at| at.to_string());
        if !d.key.ends_with(&format!(":{}:{set}:{}", b.start_utc, w.send_to)) {
            continue;
        }
        let lang = if w.send_to == "guest" { b.guest_lang.as_deref() } else { Some("en") };
        let mail = in_lang(lang, || mail_for((&w.send_to, &w.subject, &w.body), u, &e.title, b, site, *as_owner))?;
        let (id, at) = (JsValue::from(u.id()), num(at));
        let bind = [
            d.key.as_str().into(),
            b.id.as_str().into(),
            mail.to.as_str().into(),
            json(&mail)?.into(),
            at.clone(),
            at.clone(),
            id.clone(),
            id,
            num(at.as_f64().unwrap_or_default() as i64 - DAY),
        ];
        adds.push(statement(db, &insert, &bind)?);
    }
    if adds.is_empty() { Ok(()) } else { batch(db, adds).await }
}

#[wasm_bindgen]
pub async fn queue_workflows(env: Env, until: f64) -> Result<(), JsValue> {
    queue(&env, until, None).await
}

/// Marks a guest as not having come, once. Sends the owner's no-show emails and tells their webhooks.
#[wasm_bindgen]
pub async fn mark_no_show(env: Env, user: User, id: String) -> Result<f64, JsValue> {
    #[derive(Deserialize)]
    struct Found {
        status: String,
        no_show_at: Option<f64>,
    }
    let (db, at, owner) = (env.db(), num(now()), JsValue::from(user.id()));
    let sql = "UPDATE bookings SET no_show_at = ? WHERE id = ? AND user_id = ? AND status = 'confirmed' AND end_utc <= ? AND no_show_at IS NULL";
    if run(&db, sql, &[at.clone(), id.as_str().into(), owner.clone(), at]).await? == 1 {
        let (told, queued) = join(queue_hooks(&env, "no_show", &id), queue(&env, f64::INFINITY, Some(&id))).await;
        if let Err(e) = queued {
            log_error("no-show emails not queued", &id, &e);
        }
        told?;
        if let Some(wait) = env.wait_until() {
            wait.call1(&env, &flush(&env))?;
        }
    }
    let found: Option<Found> = first(&db, "SELECT status, no_show_at FROM bookings WHERE id = ? AND user_id = ?", &[id.into(), owner]).await?;
    let Some(b) = found else { return refuse("No booking with that id", 404) };
    need(b.status == "confirmed", "Only a confirmed meeting can be a no-show", 400)?;
    match b.no_show_at {
        Some(at) if at != 0.0 => Ok(at),
        _ => refuse("Wait until the meeting is over", 400),
    }
}

#[cfg(test)]
mod tests {
    use super::{Values, in_one_line, segments};

    #[test]
    fn a_text_is_counted_as_the_provider_does() {
        for (text, n) in
            [("", 1), (&*"a".repeat(160), 1), (&"a".repeat(161), 2), (&"{".repeat(81), 2), (&"ś".repeat(70), 1), (&"ś".repeat(71), 2), (&"😀".repeat(35), 1)]
        {
            assert_eq!(segments(text), n, "{text}");
        }
    }

    #[test]
    fn only_whole_variables_are_filled_in() {
        let values = Values { link: None, manage: String::new(), all: ["{event}", "Intro", "", "", "", "", "", "Ava"].map(Into::into) };
        assert_eq!(values.fill("{{guest_name}} {event {event}{owner_name} {nobody} {"), "{{event}} {event IntroAva {nobody} {");
        assert_eq!(in_one_line(" a \n\u{feff} b\u{85}"), " a b\u{85}");
    }
}
