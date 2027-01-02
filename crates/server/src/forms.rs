//! Routing forms: a few questions on a public page, then each visitor goes to the right event type, a page or a message.
//! The checks of questions and answers, and which rule fits, are in TypeScript, as the dashboard uses them too.

use std::collections::HashMap;

use futures_util::future::{try_join, try_join3};
use js_sys::{Array, Object, Reflect, Set};
use serde::{Deserialize, Deserializer, Serialize, de};
use serde_json::value::RawValue;
use serde_json::{Map, Value};
use slots::DAY;
use wasm_bindgen::prelude::*;

use crate::d1::{D1Database, batch, first, num, objects, opt, read_json, rows, run, statement};
use crate::words::User;
use crate::{
    Env, Room, as_js, cut, failed, from_js, given, iso, js_text, json, need, need_room, now, object, parse, random_uuid, refuse, text_of, to_js, trim, unique,
    units,
};

const MAX_FORMS: i64 = 50;
const MAX_RULES: usize = 30;
const MAX_CONDITIONS: usize = 10;
/// Past this many stored answers in a month a form still sends visitors on, but keeps nothing, so a script can't fill the database.
const MAX_STORED: i64 = 5000;
/// How long a visitor's answers stay on their way into a booking.
const USE_WITHIN: i64 = DAY;

#[wasm_bindgen(raw_module = "../events/questions.ts")]
extern "C" {
    #[wasm_bindgen(js_name = checkQuestions, catch)]
    fn check_questions(input: &JsValue, kinds: &JsValue) -> Result<JsValue, JsValue>;
    #[wasm_bindgen(js_name = checkAnswers, catch)]
    fn check_answers(questions: &JsValue, input: &JsValue) -> Result<JsValue, JsValue>;
    #[wasm_bindgen(thread_local_v2)]
    static FORM_KINDS: JsValue;
}
#[wasm_bindgen(raw_module = "../events/routing.ts")]
extern "C" {
    #[wasm_bindgen(js_name = pickOutcome, catch)]
    fn pick_outcome(fields: &JsValue, rules: &JsValue, fallback: &JsValue, answers: &Object, live: &mut dyn FnMut(String) -> bool) -> Result<JsValue, JsValue>;
    /// The checks each kind of question can have.
    #[wasm_bindgen(thread_local_v2)]
    static OPS: JsValue;
}
#[wasm_bindgen(raw_module = "../mail/address.ts")]
extern "C" {
    #[wasm_bindgen(js_name = publicUrl, catch)]
    fn public_url(v: &JsValue, env: &Env, what: &str) -> Result<JsValue, JsValue>;
}
#[wasm_bindgen(raw_module = "../plan/plan.ts")]
extern "C" {
    /// The event types that can be booked. null: all of them.
    #[wasm_bindgen(js_name = liveEventTypes, catch)]
    async fn live_event_types(env: &Env, user: &User) -> Result<Option<Set>, JsValue>;
}
#[wasm_bindgen(raw_module = "../account/profile.ts")]
extern "C" {
    #[wasm_bindgen(js_name = userByHandle, catch)]
    async fn user_by_handle(db: &D1Database, handle: &str) -> Result<Option<User>, JsValue>;
}
#[wasm_bindgen(raw_module = "../hooks/webhooks.ts")]
extern "C" {
    #[wasm_bindgen(js_name = queueFormHook, catch)]
    async fn queue_form_hook(env: &Env, user_id: &str, response: &str, body: &JsValue) -> Result<JsValue, JsValue>;
}
#[wasm_bindgen(raw_module = "../bookings/booking.ts")]
extern "C" {
    #[wasm_bindgen(js_name = monthStart, catch)]
    fn month_start(tz: &str) -> Result<JsValue, JsValue>;
    #[wasm_bindgen(js_name = siteOf)]
    fn site_of(env: &Env) -> String;
    /// Says a slug is taken in the words people know.
    #[wasm_bindgen(js_name = uniqueSlug, catch)]
    async fn unique_slug(run: &mut dyn FnMut() -> js_sys::Promise) -> Result<JsValue, JsValue>;
}
#[wasm_bindgen]
extern "C" {
    type FormRow;
    #[wasm_bindgen(method, getter)]
    fn id(this: &FormRow) -> JsValue;
    #[wasm_bindgen(method, getter)]
    fn slug(this: &FormRow) -> String;
    #[wasm_bindgen(method, getter)]
    fn title(this: &FormRow) -> JsValue;
    #[wasm_bindgen(method, getter)]
    fn active(this: &FormRow) -> JsValue;
    #[wasm_bindgen(method, getter)]
    fn fields(this: &FormRow) -> JsValue;
    #[wasm_bindgen(method, getter)]
    fn rules(this: &FormRow) -> Array;
    #[wasm_bindgen(method, getter)]
    fn fallback(this: &FormRow) -> JsValue;
    #[wasm_bindgen(method, getter)]
    fn created_at(this: &FormRow) -> JsValue;
    type RuleRow;
    #[wasm_bindgen(method, getter)]
    fn then(this: &RuleRow) -> JsValue;
    type ActionRow;
    #[wasm_bindgen(method, getter)]
    fn kind(this: &ActionRow) -> Option<String>;
    #[wasm_bindgen(method, getter)]
    fn event_type_id(this: &ActionRow) -> Option<String>;

    #[wasm_bindgen(js_name = URL)]
    type Url;
    #[wasm_bindgen(constructor, js_class = "URL", catch)]
    fn new(url: &str) -> Result<Url, JsValue>;
    #[wasm_bindgen(method, getter)]
    fn search(this: &Url) -> String;
    #[wasm_bindgen(method, setter)]
    fn set_search(this: &Url, v: &str);
    #[wasm_bindgen(js_name = URLSearchParams)]
    type Params;
    #[wasm_bindgen(constructor, js_class = "URLSearchParams")]
    fn from_pairs(pairs: &Array) -> Params;
}

/// JSON kept as it is.
type Raw = Box<RawValue>;
fn raw(text: String) -> Result<Raw, JsValue> {
    RawValue::from_string(text).map_err(|e| failed(&e))
}
/// JSON kept in a column, which is text.
fn kept<'de, D: Deserializer<'de>>(d: D) -> Result<Raw, D::Error> {
    RawValue::from_string(String::deserialize(d)?).map_err(de::Error::custom)
}

/// A form as it's kept, and as its page gets it.
#[derive(Serialize, Deserialize)]
struct Form {
    id: String,
    user_id: String,
    slug: String,
    title: String,
    #[serde(deserialize_with = "kept")]
    fields: Raw,
    #[serde(deserialize_with = "kept")]
    rules: Raw,
    #[serde(deserialize_with = "kept")]
    fallback: Raw,
    active: i64,
    created_at: i64,
    updated_at: i64,
}

#[derive(Deserialize)]
struct Question {
    id: String,
    kind: String,
    label: String,
    #[serde(default)]
    options: Vec<String>,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
enum Action {
    Event { event_type_id: String },
    Url { url: String, pass_answers: bool },
    Message { text: String },
    Disqualify { text: String },
}

#[derive(Serialize)]
#[serde(untagged)]
enum Looks {
    One { value: String },
    Any { value: Vec<String> },
    Between { min: Value, max: Value },
    Free {},
}
#[derive(Serialize)]
struct Condition {
    field: String,
    op: String,
    #[serde(flatten)]
    looks: Looks,
}
#[derive(Serialize)]
struct Rule {
    r#match: String,
    when: Vec<Condition>,
    then: Action,
}

#[derive(Deserialize)]
struct Target {
    id: String,
    slug: String,
    title: String,
}
type Targets = HashMap<String, Target>;

async fn event_types(db: &D1Database, user: &User) -> Result<Targets, JsValue> {
    let list: Vec<Target> =
        rows(db, "SELECT id, slug, title FROM event_types WHERE user_id = ? AND team_id IS NULL AND active = 1", &[user.id().into()]).await?;
    Ok(list.into_iter().map(|t| (t.id.clone(), t)).collect())
}

fn text(v: Option<&str>, max: usize, msg: &str) -> Result<String, JsValue> {
    let s = trim(v.unwrap_or_default());
    need(!s.is_empty() && units(s) <= max, msg, 400)?;
    Ok(s.into())
}

fn check_action(v: Option<&Value>, env: &Env, events: &Targets) -> Result<Action, JsValue> {
    let of = |key: &str| v.and_then(|v| v.get(key));
    let said = || text(of("text").and_then(Value::as_str), 1000, "Write the message to show, up to 1000 characters");
    match of("kind").and_then(Value::as_str) {
        Some("event") => match of("event_type_id").and_then(Value::as_str).filter(|id| events.contains_key(*id)) {
            Some(id) => Ok(Action::Event { event_type_id: id.into() }),
            None => refuse("A rule or the last step sends people to an event type that isn't there. Pick another.", 400),
        },
        Some("url") => {
            let url = public_url(&JsValue::from(given(of("url"))), env, "Addresses for visitors")?;
            Ok(Action::Url { url: js_text(&url), pass_answers: of("pass_answers") == Some(&Value::Bool(true)) })
        }
        Some("message") => Ok(Action::Message { text: said()? }),
        Some("disqualify") => Ok(Action::Disqualify { text: said()? }),
        _ => refuse("Each rule and the last step must go to an event, a url, a message or disqualify", 400),
    }
}

fn check_condition(c: &Value, fields: &[Question]) -> Result<Condition, JsValue> {
    let Some(f) = fields.iter().find(|f| c.get("field").and_then(Value::as_str) == Some(&f.id)) else {
        return refuse("A rule uses a question that isn't on the form", 400);
    };
    let (label, ops) = (&f.label, OPS.with(|ops| Reflect::get(ops, &f.kind.as_str().into()))?);
    let ops: Vec<String> = Array::from(&ops).iter().filter_map(|op| op.as_string()).collect();
    let Some(op) = c.get("op").and_then(Value::as_str).filter(|op| ops.iter().any(|o| o == op)) else {
        return refuse(&format!("\"{label}\" can be checked with {}", ops.join(", ")), 400);
    };
    let value = |v: Option<&Value>| {
        let v = v.filter(|v| v.is_string() || v.is_number()).map(|v| text_of(Some(v)));
        let s = text(v.as_deref(), 200, &format!("Say what to look for in \"{label}\", up to 200 characters"))?;
        let listed = f.kind != "choice" || f.options.iter().any(|o| o.to_lowercase() == s.to_lowercase());
        need(listed, &format!("\"{s}\" isn't one of the choices for \"{label}\""), 400)?;
        let counts = f.kind != "number" || JsValue::from_str(&s).unchecked_into_f64().is_finite();
        need(counts, &format!("Give a number to look for in \"{label}\""), 400)?;
        Ok::<_, JsValue>(s)
    };
    let looks = match op {
        "free_email" => Looks::Free {},
        "between" => {
            let of = |key: &str| c.get(key).cloned().unwrap_or_default();
            let (min, max) = (of("min"), of("max"));
            let fit = [&min, &max].iter().all(|n| n.is_null() || n.is_number()) && !(min.is_null() && max.is_null());
            need(fit, &format!("Give a smallest number, a largest or both for \"{label}\""), 400)?;
            let upside_down = min.as_f64().zip(max.as_f64()).is_some_and(|(min, max)| min > max);
            need(!upside_down, &format!("The smallest number for \"{label}\" is above the largest"), 400)?;
            Looks::Between { min, max }
        }
        "in" | "email_domain" => {
            let list = c.get("value").and_then(Value::as_array).filter(|l| (1..=50).contains(&l.len()));
            need(list.is_some(), &format!("Give 1 to 50 things to look for in \"{label}\""), 400)?;
            let list = list.into_iter().flatten().map(|v| value(Some(v))).collect::<Result<Vec<_>, _>>()?;
            let mut list = unique(list.into_iter());
            if op == "email_domain" {
                for d in &mut list {
                    *d = d.to_lowercase();
                    if d.starts_with('@') {
                        d.remove(0);
                    }
                }
                for d in &list {
                    let real = d.contains('.') && !d.contains(|c| c == '@' || crate::is_space(c)) && d.split('.').all(|part| !part.is_empty());
                    need(real, &format!("\"{d}\" isn't an email domain. Write it like example.com."), 400)?;
                }
            }
            Looks::Any { value: list }
        }
        _ => Looks::One { value: value(c.get("value"))? },
    };
    Ok(Condition { field: f.id.clone(), op: op.into(), looks })
}

fn check_rule(r: &Value, env: &Env, events: &Targets, fields: &[Question]) -> Result<Rule, JsValue> {
    let when = r.get("when").and_then(Value::as_array).filter(|w| (1..=MAX_CONDITIONS).contains(&w.len()));
    need(when.is_some(), &format!("Each rule needs 1 to {MAX_CONDITIONS} checks"), 400)?;
    let fits = r.get("match").map_or(Some("all"), Value::as_str).filter(|m| matches!(*m, "all" | "any"));
    need(fits.is_some(), "A rule's match must be all or any", 400)?;
    Ok(Rule {
        r#match: fits.unwrap_or_default().into(),
        when: when.into_iter().flatten().map(|c| check_condition(c, fields)).collect::<Result<_, _>>()?,
        then: check_action(r.get("then"), env, events)?,
    })
}

struct Routing {
    fields: Raw,
    rules: Raw,
    fallback: Raw,
}

/// The questions, rules and last step together, since each rule names a question and most name an event type.
/// What isn't in `a` is as it was in `cur`.
fn check_routing(env: &Env, events: &Targets, a: &Map<String, Value>, cur: Option<&Form>) -> Result<Routing, JsValue> {
    let of = |key: &str, was: fn(&Form) -> &Raw| match a.get(key).filter(|v| !v.is_null()) {
        Some(v) => Ok(Some(v.clone())),
        None => cur.map(|cur| parse(was(cur).get())).transpose(),
    };
    let (fields, rules, fallback) = (of("fields", |f| &f.fields)?, of("rules", |f| &f.rules)?, of("fallback", |f| &f.fallback)?);
    let fields = FORM_KINDS.with(|kinds| check_questions(&to_js(&json(&fields)?)?, kinds))?;
    let fields = raw(from_js(&fields)?)?;
    let list: Vec<Question> = parse(fields.get())?;
    need(!list.is_empty(), "Add at least one question", 400)?;
    need(unique(list.iter().map(|f| f.id.clone())).len() == list.len(), "Two questions have the same id", 400)?;
    let rules = rules.unwrap_or_else(|| Value::Array(Vec::new()));
    let rules = rules.as_array().filter(|r| r.len() <= MAX_RULES);
    need(rules.is_some(), &format!("Rules must be a list of up to {MAX_RULES}"), 400)?;
    let fallback = check_action(fallback.as_ref(), env, events)?;
    let rules = rules.into_iter().flatten().map(|r| check_rule(r, env, events, &list)).collect::<Result<Vec<_>, _>>()?;
    Ok(Routing { fields, rules: raw(as_js(&json(&rules)?)?)?, fallback: raw(json(&fallback)?)? })
}

fn check_slug(v: Option<&Value>) -> Result<String, JsValue> {
    let fits = |s: &&str| (1..=41).contains(&s.len()) && !s.starts_with('-') && s.bytes().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-');
    match v.and_then(Value::as_str).filter(fits) {
        Some(slug) => Ok(slug.into()),
        None => refuse("Slug must be lowercase letters, digits and dashes", 400),
    }
}
fn check_title(v: Option<&Value>) -> Result<String, JsValue> {
    text(v.and_then(Value::as_str), 100, "Title is required, up to 100 characters")
}

const COLUMNS: [&str; 3] = ["fields", "rules", "fallback"];

/// A form as its owner sees it, from a row with its JSON read.
fn shape(env: &Env, user: &User, f: &FormRow, events: &Targets) -> Result<Object, JsValue> {
    let gone = |a: &JsValue| -> Result<bool, JsValue> {
        let a: &ActionRow = a.unchecked_ref();
        Ok(a.kind().as_deref() == Some("event") && !a.event_type_id().is_some_and(|id| events.contains_key(&id)))
    };
    let mut deleted = u32::from(gone(&f.fallback())?);
    for r in f.rules().iter() {
        deleted += u32::from(gone(&r.unchecked_ref::<RuleRow>().then())?);
    }
    let slug = f.slug();
    let out = object(&[
        ("id", f.id()),
        ("slug", slug.as_str().into()),
        ("title", f.title()),
        ("url", format!("{}/{}/form/{slug}", site_of(env), user.handle()).into()),
        ("active", f.active().is_truthy().into()),
        ("fields", f.fields()),
        ("rules", f.rules().into()),
        ("fallback", f.fallback()),
        ("created_at", f.created_at()),
    ])?;
    // Visitors these would send there get the last step instead.
    if deleted > 0 {
        Reflect::set(&out, &"deleted_event_types".into(), &deleted.into())?;
    }
    Ok(out)
}

async fn form(db: &D1Database, user: &User, id: &str) -> Result<Form, JsValue> {
    match first(db, "SELECT * FROM forms WHERE id = ? AND user_id = ?", &[id.into(), user.id().into()]).await? {
        Some(f) => Ok(f),
        None => refuse("No such form", 404),
    }
}

#[wasm_bindgen]
pub async fn form_of(db: D1Database, user: User, id: String) -> Result<String, JsValue> {
    json(&form(&db, &user, &id).await?)
}

/// How many rows it changed, or that the slug is taken.
async fn save(db: &D1Database, sql: &str, bind: &[JsValue]) -> Result<i64, JsValue> {
    match run(db, sql, bind).await {
        Err(e) => Err(unique_slug(&mut || js_sys::Promise::reject(&e)).await.err().unwrap_or_default()),
        done => done,
    }
}

#[wasm_bindgen]
pub async fn create_form(env: Env, user: User, a: String) -> Result<JsValue, JsValue> {
    let (db, a): (_, Map<String, Value>) = (env.db(), parse(&a)?);
    let room = need_room(&env, &user, "routing_forms").await?;
    let events = event_types(&db, &user).await?;
    let at = now();
    let id = format!("form_{}", random_uuid());
    let (slug, title) = (check_slug(a.get("slug"))?, check_title(a.get("title"))?);
    let Routing { fields, rules, fallback } = check_routing(&env, &events, &a, None)?;
    let (most, owner) = (opt(room.as_ref().map(Room::max)), JsValue::from(user.id()));
    let sql = "INSERT INTO forms (id, user_id, slug, title, fields, rules, fallback, active, created_at, updated_at) SELECT ?, ?, ?, ?, ?, ?, ?, 1, ?, ?
    WHERE (SELECT COUNT(*) FROM forms WHERE user_id = ?) < ? AND (? IS NULL OR (SELECT COUNT(*) FROM forms WHERE user_id = ? AND active = 1) < ?)";
    let bind = [
        id.as_str().into(),
        owner.clone(),
        slug.as_str().into(),
        title.as_str().into(),
        fields.get().into(),
        rules.get().into(),
        fallback.get().into(),
        num(at),
        num(at),
        owner.clone(),
        num(MAX_FORMS),
        most.clone(),
        owner,
        most,
    ];
    // Two at once can both pass the plan's check above, so the insert has the last word.
    if save(&db, sql, &bind).await? != 1 {
        need_room(&env, &user, "routing_forms").await?;
        return refuse(&format!("You can have up to {MAX_FORMS} forms"), 400);
    }
    let f = Form { id, user_id: user.id(), slug, title, fields, rules, fallback, active: 1, created_at: at, updated_at: at };
    Ok(shape(&env, &user, to_js(&json(&f)?)?.unchecked_ref(), &events)?.into())
}

#[wasm_bindgen]
pub async fn update_form(env: Env, user: User, a: String) -> Result<JsValue, JsValue> {
    let (db, a): (_, Map<String, Value>) = (env.db(), parse(&a)?);
    let mut f = form(&db, &user, &given(a.get("id"))).await?;
    let events = event_types(&db, &user).await?;
    // Checked together, but only when one changes, so a form whose event type was deleted can still be renamed or turned off.
    let routed = if ["fields", "rules", "fallback"].iter().any(|k| a.contains_key(*k)) {
        check_routing(&env, &events, &a, Some(&f))?
    } else {
        Routing { fields: raw(as_js(f.fields.get())?)?, rules: raw(as_js(f.rules.get())?)?, fallback: raw(as_js(f.fallback.get())?)? }
    };
    (f.fields, f.rules, f.fallback) = (routed.fields, routed.rules, routed.fallback);
    let active = a.get("active").map(Value::as_bool);
    need(active != Some(None), "active must be true or false", 400)?;
    if let Some(slug) = a.get("slug") {
        f.slug = check_slug(Some(slug))?;
    }
    if let Some(title) = a.get("title") {
        f.title = check_title(Some(title))?;
    }
    let was = f.active;
    f.active = active.flatten().map_or(was, i64::from);
    let room = if f.active != 0 && was == 0 { need_room(&env, &user, "routing_forms").await? } else { None };
    let (most, owner) = (opt(room.as_ref().map(Room::max)), JsValue::from(user.id()));
    let sql = "UPDATE forms SET slug = ?, title = ?, fields = ?, rules = ?, fallback = ?, active = ?, updated_at = ? WHERE id = ? AND user_id = ?
    AND (? IS NULL OR (SELECT COUNT(*) FROM forms WHERE user_id = ? AND active = 1) < ?)";
    let bind = [
        f.slug.as_str().into(),
        f.title.as_str().into(),
        f.fields.get().into(),
        f.rules.get().into(),
        f.fallback.get().into(),
        num(f.active),
        num(now()),
        f.id.as_str().into(),
        owner.clone(),
        most.clone(),
        owner,
        most,
    ];
    if save(&db, sql, &bind).await? != 1 {
        return room.map_or_else(|| refuse("No such form", 404), |room| Err(room.full()));
    }
    Ok(shape(&env, &user, to_js(&json(&f)?)?.unchecked_ref(), &events)?.into())
}

/// Without confirm it only says what would go. Bookings made from the form keep their copy of the answers.
#[wasm_bindgen]
pub async fn delete_form(db: D1Database, user: User, id: String, confirm: bool) -> Result<String, JsValue> {
    #[derive(Deserialize)]
    struct N {
        n: i64,
    }
    #[derive(Serialize)]
    struct Gone {
        id: String,
        title: String,
        responses: i64,
        #[serde(skip_serializing_if = "Option::is_none")]
        deleted: Option<bool>,
    }
    let f = form(&db, &user, &id).await?;
    let id = JsValue::from(f.id.as_str());
    let n: Option<N> = first(&db, "SELECT COUNT(*) AS n FROM form_responses WHERE form_id = ?", std::slice::from_ref(&id)).await?;
    if confirm {
        let answers = statement(&db, "DELETE FROM form_responses WHERE form_id = ?", std::slice::from_ref(&id))?;
        batch(&db, vec![answers, statement(&db, "DELETE FROM forms WHERE id = ? AND user_id = ?", &[id, user.id().into()])?]).await?;
    }
    json(&Gone { id: f.id, title: f.title, responses: n.map_or(0, |n| n.n), deleted: confirm.then_some(true) })
}

#[wasm_bindgen]
pub async fn list_forms(env: Env, user: User) -> Result<Vec<JsValue>, JsValue> {
    #[derive(Deserialize)]
    struct Count {
        form_id: String,
        n: f64,
        booked: f64,
    }
    let (db, mine) = (env.db(), [user.id().into()]);
    let since = [user.id().into(), month_start(&user.timezone())?];
    let (forms, counts, events) = try_join3(
        objects(&db, "SELECT * FROM forms WHERE user_id = ? ORDER BY created_at DESC", &mine),
        rows::<Count>(
            &db,
            "SELECT form_id, COUNT(*) AS n, COUNT(booking_id) AS booked FROM form_responses WHERE user_id = ? AND created_at >= ? GROUP BY form_id",
            &since,
        ),
        event_types(&db, &user),
    )
    .await?;
    let mut list = Vec::with_capacity(forms.len());
    for f in forms {
        read_json(&f, &COLUMNS)?;
        let f: FormRow = f.unchecked_into();
        let id = f.id().as_string().unwrap_or_default();
        let (n, booked) = counts.iter().find(|c| c.form_id == id).map_or((0.0, 0.0), |c| (c.n, c.booked));
        let out = shape(&env, &user, &f, &events)?;
        Reflect::set(&out, &"this_month".into(), &object(&[("responses", n.into()), ("booked", booked.into())])?.into())?;
        list.push(out.into());
    }
    Ok(list)
}

/// What visitors answered, newest first, a page at a time.
#[wasm_bindgen]
pub async fn list_responses(db: D1Database, user: User, form_id: String, show: Option<String>, page: u32, skip: f64) -> Result<Vec<JsValue>, JsValue> {
    let f = form(&db, &user, &form_id).await?;
    let only = match show.as_deref() {
        None => "",
        Some("booked") => "AND booking_id IS NOT NULL",
        Some("not_booked") => "AND booking_id IS NULL AND outcome <> 'disqualified'",
        Some("disqualified") => "AND outcome = 'disqualified'",
        Some(_) => return refuse("show must be booked, not_booked, disqualified or left out", 400),
    };
    let sql = format!(
        "SELECT id, answers, outcome, target, booking_id, created_at FROM form_responses WHERE form_id = ? {only} ORDER BY created_at DESC, id LIMIT ? OFFSET ?"
    );
    let list = objects(&db, &sql, &[f.id.into(), page.into(), skip.into()]).await?;
    list.iter().try_for_each(|r| read_json(r, &["answers"]))?;
    Ok(list)
}

/// Where a visitor goes, and what they answered.
struct Routed {
    answers: Raw,
    events: Targets,
    /// None: the last step itself can't be used, since its event type was deleted or is paused.
    action: Option<Action>,
    rule: Option<usize>,
    /// By question, as they typed it.
    values: Object,
}

async fn route(env: &Env, user: &User, fields: &Raw, rules: &Raw, fallback: &Raw, sent: &JsValue) -> Result<Routed, JsValue> {
    #[derive(Deserialize)]
    struct Picked {
        action: Option<Value>,
        rule: Option<usize>,
    }
    let asked = to_js(fields.get())?;
    let answers = check_answers(&asked, sent)?;
    let db = env.db();
    let (events, live) = try_join(event_types(&db, user), live_event_types(env, user)).await?;
    let values = Object::new();
    for f in parse::<Vec<Question>>(fields.get())? {
        let v = if sent.is_object() { Reflect::get(sent, &f.id.as_str().into())? } else { JsValue::NULL };
        let v = if v.is_null() || v.is_undefined() { String::new() } else { js_text(&v) };
        Reflect::set(&values, &f.id.into(), &trim(&v).into())?;
    }
    // With nothing open at all, the form still leads there, so the guest is told that page takes no bookings.
    let mut open = |id: String| events.contains_key(&id) && live.as_ref().is_none_or(|live| live.size() == 0 || live.has(&id.into()));
    let picked = pick_outcome(&asked, &to_js(rules.get())?, &to_js(fallback.get())?, &values, &mut open)?;
    let Picked { action, rule } = parse(&from_js(&picked)?)?;
    // A last step with nothing in it is like none.
    let action = action.and_then(|a| serde_json::from_value(a).ok());
    Ok(Routed { answers: raw(from_js(&answers)?)?, events, action, rule, values })
}

fn nowhere(user: &User) -> String {
    format!("Thanks for your answers. Ask {} how to book a time.", user.name())
}

/// Where these answers would lead, for a saved form or one still being written. Stores nothing and tells nobody.
#[wasm_bindgen]
pub async fn test_form(env: Env, user: User, a: String, answers: JsValue) -> Result<String, JsValue> {
    #[derive(Serialize)]
    struct To {
        #[serde(flatten)]
        action: Action,
        #[serde(skip_serializing_if = "Option::is_none")]
        event_title: Option<String>,
    }
    #[derive(Serialize)]
    struct Tested {
        matched_rule: Option<usize>,
        goes_to: To,
    }
    let (db, a): (_, Map<String, Value>) = (env.db(), parse(&a)?);
    let cur = if a.contains_key("id") { Some(form(&db, &user, &given(a.get("id"))).await?) } else { None };
    let f = check_routing(&env, &event_types(&db, &user).await?, &a, cur.as_ref())?;
    let r = route(&env, &user, &f.fields, &f.rules, &f.fallback, &answers).await?;
    let event_title = match &r.action {
        Some(Action::Event { event_type_id }) => r.events.get(event_type_id).map(|e| e.title.clone()),
        _ => None,
    };
    let action = r.action.unwrap_or_else(|| Action::Message { text: nowhere(&user) });
    json(&Tested { matched_rule: r.rule.map(|i| i + 1), goes_to: To { action, event_title } })
}

async fn find(db: &D1Database, handle: &str, slug: &str) -> Result<Option<(User, Form)>, JsValue> {
    let Some(user) = user_by_handle(db, handle).await? else { return Ok(None) };
    let form = first(db, "SELECT * FROM forms WHERE user_id = ? AND slug = ?", &[user.id().into(), slug.into()]).await?;
    Ok(form.map(|f| (user, f)))
}

/// The form at a public address, or null.
#[wasm_bindgen]
pub async fn find_form(db: D1Database, handle: String, slug: String) -> Result<JsValue, JsValue> {
    Ok(match find(&db, &handle, &slug).await? {
        Some((user, form)) => object(&[("user", user.into()), ("form", to_js(&json(&form)?)?)])?.into(),
        None => JsValue::NULL,
    })
}

/// The owner's address with the visitor's answers added, only when the owner asked for it. Long answers stay behind, as they don't fit in an address.
fn with_answers(url: &str, fields: &Raw, values: &Object) -> Result<String, JsValue> {
    let (u, pairs) = (Url::new(url)?, Array::new());
    for f in parse::<Vec<Question>>(fields.get())? {
        let v = Reflect::get(values, &f.id.into())?;
        if f.kind != "long" && v.is_truthy() {
            pairs.push(&Array::of2(&f.label.into(), &v));
        }
    }
    let (add, had) = (js_text(&Params::from_pairs(&pairs)), u.search());
    if !add.is_empty() {
        u.set_search(&if had.is_empty() { format!("?{add}") } else { format!("{had}&{add}") });
    }
    Ok(js_text(&u))
}

/// A visitor sends a form: their answers are kept for the owner, and they're told where to go.
#[wasm_bindgen]
pub async fn submit_form(env: Env, handle: String, slug: String, sent: JsValue) -> Result<String, JsValue> {
    #[derive(Serialize)]
    struct About<'a> {
        id: &'a str,
        slug: &'a str,
        title: &'a str,
    }
    #[derive(Serialize)]
    struct Said<'a> {
        id: &'a str,
        answers: &'a Raw,
        outcome: &'a str,
        target: Option<&'a str>,
        created_at: String,
    }
    #[derive(Serialize)]
    struct Hook<'a> {
        form: About<'a>,
        response: Said<'a>,
    }
    #[derive(Serialize)]
    #[serde(untagged)]
    enum Next {
        Page { url: String },
        Outside { url: String, outside: bool },
        Message { message: String },
    }
    let db = env.db();
    let Some((user, form)) = find(&db, &handle, &slug).await?.filter(|(_, f)| f.active != 0) else {
        return refuse("This form isn't taking answers any more", 404);
    };
    let Routed { answers, events, action, values, .. } = route(&env, &user, &form.fields, &form.rules, &form.fallback, &sent).await?;
    let (outcome, target) = match &action {
        Some(Action::Event { event_type_id }) => ("event", Some(event_type_id.as_str())),
        Some(Action::Url { url, .. }) => ("url", Some(url.as_str())),
        Some(Action::Disqualify { .. }) => ("disqualified", None),
        Some(Action::Message { .. }) | None => ("message", None),
    };
    let (id, at) = (format!("fr_{}", random_uuid()), now());
    let sql = "INSERT INTO form_responses (id, form_id, user_id, answers, outcome, target, created_at) SELECT ?, ?, ?, ?, ?, ?, ?
    WHERE (SELECT COUNT(*) FROM form_responses WHERE form_id = ? AND created_at >= ?) < ?";
    let bind = [
        id.as_str().into(),
        form.id.as_str().into(),
        user.id().into(),
        answers.get().into(),
        outcome.into(),
        opt(target),
        num(at),
        form.id.as_str().into(),
        month_start(&user.timezone())?,
        num(MAX_STORED),
    ];
    let kept = run(&db, sql, &bind).await? == 1;
    if kept {
        let about = About { id: &form.id, slug: &form.slug, title: &form.title };
        let hook = Hook { form: about, response: Said { id: &id, answers: &answers, outcome, target, created_at: iso(at as f64) } };
        queue_form_hook(&env, &user.id(), &id, &to_js(&json(&hook)?)?).await?;
    }
    json(&match action {
        Some(Action::Event { event_type_id }) => {
            let slug = events.get(&event_type_id).map_or("", |e| &e.slug);
            Next::Page { url: format!("/{}/{slug}{}", user.handle(), if kept { format!("?r={id}") } else { String::new() }) }
        }
        Some(Action::Url { url, pass_answers: true }) => Next::Outside { url: with_answers(&url, &form.fields, &values)?, outside: true },
        Some(Action::Url { url, .. }) => Next::Outside { url, outside: true },
        Some(Action::Message { text } | Action::Disqualify { text }) => Next::Message { message: text },
        None => Next::Message { message: nowhere(&user) },
    })
}

/// A visitor's answers on their way into a booking of the event type the form sent them to: used once, within a day.
#[wasm_bindgen]
pub async fn response_for(db: D1Database, user: User, event_type_id: String, id: String) -> Result<String, JsValue> {
    #[derive(Serialize, Deserialize)]
    struct Found {
        id: String,
        #[serde(deserialize_with = "kept")]
        answers: Raw,
    }
    let sql =
        "SELECT id, answers FROM form_responses WHERE id = ? AND user_id = ? AND outcome = 'event' AND target = ? AND booking_id IS NULL AND created_at > ?";
    json(&first::<Found>(&db, sql, &[id.into(), user.id().into(), event_type_id.into(), num(now() - USE_WITHIN)]).await?)
}

/// "Name", "Your name", "Full name" and the like.
fn asks_name(question: &str) -> bool {
    let low = trim(question).to_ascii_lowercase();
    let mut rest = low.as_str();
    while let Some(after) = rest.strip_prefix("your ").or_else(|| rest.strip_prefix("full ")) {
        rest = after;
    }
    rest == "name"
}
fn is_address(answer: &str) -> bool {
    answer.split_once('@').is_some_and(|(name, place)| !name.is_empty() && !place.is_empty() && !place.contains('@')) && !answer.contains(crate::is_space)
}

/// What the booking page can fill in already: name, email, phone, and any question with the same words.
#[wasm_bindgen]
pub fn prefill(response: &str, questions: &Array) -> Result<JsValue, JsValue> {
    #[derive(Deserialize)]
    struct Answer {
        question: String,
        answer: String,
    }
    #[derive(Deserialize)]
    struct Found {
        id: String,
        answers: Vec<Answer>,
    }
    let r: Found = parse(response)?;
    let find = |ok: &dyn Fn(&Answer) -> bool| r.answers.iter().find(|a| ok(a)).map_or("", |a| a.answer.as_str());
    let same = |v: &str| trim(v).to_lowercase();
    let filled = Object::new();
    for q in questions.iter() {
        let (id, label) = (Reflect::get(&q, &"id".into())?, same(&js_text(&Reflect::get(&q, &"label".into())?)));
        let v = JsValue::from(find(&|a| same(&a.question) == label));
        let one = Object::new();
        Reflect::set(&one, &id, &v)?;
        if v.is_truthy() && check_answers(&Array::of1(&q), &one).is_ok_and(|a| Array::from(&a).length() > 0) {
            Reflect::set(&filled, &id, &v)?;
        }
    }
    let phone = |a: &Answer| ["phone", "mobile"].iter().any(|w| a.question.to_ascii_lowercase().contains(w));
    Ok(object(&[
        ("id", r.id.as_str().into()),
        ("name", cut(find(&|a| asks_name(&a.question)), 100).into()),
        ("email", find(&|a| is_address(&a.answer)).into()),
        ("phone", cut(find(&phone), 30).into()),
        ("answers", filled.into()),
    ])?
    .into())
}

/// Deletes answers of visitors who never booked from before then, some at a time.
#[wasm_bindgen]
pub async fn tidy_forms(db: D1Database, before: f64) -> Result<(), JsValue> {
    let sql =
        "DELETE FROM form_responses WHERE id IN (SELECT id FROM form_responses WHERE booking_id IS NULL AND created_at < ? ORDER BY created_at LIMIT 500)";
    run(&db, sql, &[before.into()]).await.map(|_| ())
}

/// Every form and answer, for the owner's export.
#[wasm_bindgen]
pub async fn all_forms(db: D1Database, user: User) -> Result<JsValue, JsValue> {
    let mine = [user.id().into()];
    let (forms, responses) = try_join(
        objects(&db, "SELECT id, slug, title, fields, rules, fallback, active, created_at, updated_at FROM forms WHERE user_id = ? ORDER BY created_at", &mine),
        objects(&db, "SELECT id, form_id, answers, outcome, target, booking_id, created_at FROM form_responses WHERE user_id = ? ORDER BY created_at", &mine),
    )
    .await?;
    forms.iter().try_for_each(|f| read_json(f, &COLUMNS))?;
    responses.iter().try_for_each(|r| read_json(r, &["answers"]))?;
    Ok(object(&[("forms", Array::from_iter(forms).into()), ("form_responses", Array::from_iter(responses).into())])?.into())
}

#[cfg(test)]
mod tests {
    use super::{asks_name, is_address};

    #[test]
    fn a_question_for_a_name_or_address_is_known() {
        for (q, yes) in [("Name", true), (" your FULL name ", true), ("full your name", true), ("Company name", false), ("names", false)] {
            assert_eq!(asks_name(q), yes, "{q}");
        }
        for (a, yes) in [("a@b", true), ("a@b.co", true), ("a@b@c", false), ("@b", false), ("a@", false), ("a b@c", false)] {
            assert_eq!(is_address(a), yes, "{a}");
        }
    }
}
