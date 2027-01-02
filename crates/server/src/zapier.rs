//! What Zapier can do with a Zapier key: hear about bookings, look things up, and make a single-use link.
//! Nothing here books, moves or cancels. A Zap runs with nobody there to ask first.

use futures_util::future::try_join_all;
use js_sys::{Object, Reflect};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use slots::DAY;
use wasm_bindgen::prelude::*;

use crate::d1::{first, rows};
use crate::hooks::{Body, add_zap, body_for, check_hook_url, remove};
use crate::http::{Url, UrlSearchParams};
use crate::words::User;
use crate::{Env, Ordered, from_js, given, iso, need, now, num_of, object, parse, refuse, trim};

/// Which bookings have been through each trigger, for samples. A moved one was scheduled again after it was made.
const TRIGGERS: [(&str, &str); 3] = [
    ("booked", "b.status = 'confirmed'"),
    ("rescheduled", "b.status = 'confirmed' AND b.scheduled_at > b.created_at"),
    ("cancelled", "b.status = 'cancelled'"),
];
const MAX_ZAPS: u32 = 50;
const FOUND: u32 = 10;
const HOUR: i64 = 3_600_000;

#[wasm_bindgen]
extern "C" {
    /// Runs one of the assistant's tools by its name. It's handed over, because importing it here would load the tools before what they list.
    #[wasm_bindgen(typescript_type = "(name: string, args: Record<string, unknown>) => Promise<unknown>")]
    pub type RunTool;
    #[wasm_bindgen(method, catch, js_name = call)]
    async fn with(this: &RunTool, on: &JsValue, name: &str, args: &Object) -> Result<JsValue, JsValue>;
}
impl RunTool {
    async fn run<T: DeserializeOwned>(&self, name: &str, args: &Object) -> Result<T, JsValue> {
        parse(&from_js(&self.with(&JsValue::NULL, name, args).await?)?)
    }
}

fn made_up(now: i64) -> String {
    let start = (now + DAY).div_euclid(HOUR) * HOUR;
    format!(
        r#"{{"id":"bk_sample","status":"confirmed","start":"{}","end":"{}","event_type":{{"id":"et_sample","slug":"intro","title":"Intro call"}},"guest":{{"name":"Sam Lee","email":"sam@example.com","timezone":"Europe/London"}},"answers":[{{"question":"What would you like to talk about?","answer":"Onboarding"}}],"location":{{"kind":"link","url":"https://meet.example.com/sample"}},"meeting_url":"https://meet.example.com/sample","cancelled_by":null,"cancel_reason":null,"created_at":"{}"}}"#,
        iso(start as f64),
        iso((start + HOUR / 2) as f64),
        iso(now as f64)
    )
}

/// The owner's own bookings, newest first, in the shape a live delivery has.
async fn bookings(env: &Env, user: &User, which: &str, limit: u32, more: Option<&str>) -> Result<Vec<Body>, JsValue> {
    #[derive(Deserialize)]
    struct Found {
        id: String,
    }
    let sql = format!("SELECT b.id FROM bookings b WHERE b.user_id = ? AND b.erased_at IS NULL AND {which} ORDER BY b.created_at DESC LIMIT ?");
    let mut bind = vec![user.id().into()];
    bind.extend(more.map(JsValue::from));
    bind.push(limit.into());
    let ids: Vec<Found> = rows(&env.db(), &sql, &bind).await?;
    Ok(try_join_all(ids.iter().map(|b| body_for(env, &b.id))).await?.into_iter().flatten().collect())
}

/// What a trigger is called, and its bookings.
fn trigger(v: Option<&str>) -> Result<(&'static str, &'static str), JsValue> {
    let found = TRIGGERS.into_iter().find(|(name, _)| Some(*name) == v);
    found.map_or_else(|| refuse(&format!("Use one of {}", TRIGGERS.map(|(name, _)| name).join(", ")), 400), Ok)
}

#[derive(Serialize)]
struct Said<T> {
    status: u16,
    body: T,
}
fn said<T: Serialize>(status: u16, body: T) -> Result<String, JsValue> {
    crate::json(&Said { status, body })
}

/// path: what comes after /api/zapier. sent: the JSON that came with it. user holds the key's id too.
#[wasm_bindgen]
pub async fn zapier(
    env: Env,
    user: User,
    method: String,
    path: Vec<String>,
    q: UrlSearchParams,
    sent: Option<String>,
    tools: RunTool,
) -> Result<String, JsValue> {
    let db = env.db();
    let key = || Reflect::get(&user, &"token_id".into()).ok().and_then(|id| id.as_string()).unwrap_or_default();
    let sent = || -> Result<Value, JsValue> {
        let b: Value = sent.as_deref().map_or(Ok(Value::Null), parse)?;
        need(b.is_object() || b.is_array(), "Send JSON", 400)?;
        Ok(b)
    };
    let path: Vec<&str> = path.iter().map(String::as_str).collect();
    match (method.as_str(), &path[..]) {
        ("GET", ["me"]) => said(200, Me { name: user.name(), handle: user.handle() }),
        ("POST", ["hooks"]) => {
            let b = sent()?;
            let to = check_hook_url(&given(b.get("url")), &env)?;
            let (on, _) = trigger(b.get("event").and_then(Value::as_str))?;
            need(Url::new(&to)?.hostname() == "hooks.zapier.com", "Only Zapier's own addresses work here", 400)?;
            said(201, json!({ "id": add_zap(&env, &user, &to, on, &key(), MAX_ZAPS).await? }))
        }
        ("DELETE", ["hooks", id]) => {
            let id = String::from(js_sys::decode_uri_component(id)?);
            let mine: Option<Value> = first(&db, "SELECT 1 FROM webhooks WHERE id = ? AND token_id = ?", &[id.as_str().into(), key().into()]).await?;
            need(mine.is_some(), "No such webhook", 404)?;
            remove(&db, &user.id(), &id).await?;
            said(200, Removed { id, removed: true })
        }
        ("GET", ["samples"]) => {
            let (on, which) = trigger(q.get("event").as_deref())?;
            let now = now();
            let at = iso(now as f64);
            let found = bookings(&env, &user, which, 3, None).await?;
            if found.is_empty() {
                let body = made_up(now);
                return Ok(format!(r#"{{"status":200,"body":[{{"id":"whd_bk_sample","event":"{on}","created_at":"{at}","booking":{body}}}]}}"#));
            }
            let sample = |body: Body| Sample { id: format!("whd_{}", body.booking.id), event: on, created_at: &at, body };
            said(200, found.into_iter().map(sample).collect::<Vec<_>>())
        }
        ("GET", ["event-types"]) => {
            #[derive(Deserialize)]
            struct Listed {
                #[serde(flatten)]
                shown: EventType,
                #[serde(default)]
                paused: bool,
            }
            let all: Vec<Listed> = tools.run("list_event_types", &Object::new()).await?;
            said(200, all.into_iter().filter(|e| !e.paused).map(|e| e.shown).collect::<Vec<_>>())
        }
        ("GET", ["bookings"]) => {
            let email = trim(&q.get("email").unwrap_or_default()).to_lowercase();
            need(!email.is_empty(), "Send the guest's email", 400)?;
            let found = bookings(&env, &user, "lower(b.guest_email) = ?", FOUND, Some(&email)).await?;
            said(200, found.into_iter().map(|body| Booked { id: body.booking.id.clone(), body }).collect::<Vec<_>>())
        }
        ("GET", ["slots"]) => {
            #[derive(Deserialize)]
            struct Found {
                slug: String,
            }
            let sql = "SELECT slug FROM event_types WHERE id = ? AND user_id = ? AND team_id IS NULL AND active = 1";
            let et: Option<Found> = first(&db, sql, &[q.get("event_type_id").unwrap_or_default().into(), user.id().into()]).await?;
            let Some(et) = et else { return refuse("No such event type", 404) };
            let from = q.get("from").filter(|f| !f.is_empty());
            let days = num_of(&q.get("days").filter(|d| !d.is_empty()).unwrap_or_else(|| "7".into()).into());
            need(from.as_ref().is_none_or(|f| !js_sys::Date::parse(f).is_nan()), "from isn't a date we can read", 400)?;
            need(days.fract() == 0.0 && (1.0..=62.0).contains(&days), "Use 1 to 62 days", 400)?;
            let mut args = vec![("slug", et.slug.into()), ("days", days.into())];
            args.extend(from.map(|f| ("from", f.into())));
            let open: Vec<Open> = tools.run("find_slots", &object(&args)?).await?;
            said(200, open.into_iter().map(Open::with_id).collect::<Vec<_>>())
        }
        ("POST", ["single-use-links"]) => {
            #[derive(Deserialize)]
            struct Link {
                token: String,
                url: String,
                event_type_id: String,
            }
            let b = sent()?;
            let mut args = Map::new();
            if let Some(id) = b.get("event_type_id") {
                args.insert("event_type_id".into(), id.clone());
            }
            let args = crate::to_js(&crate::json(&args)?)?.unchecked_into();
            let l: Link = tools.run("create_single_use_link", &args).await?;
            said(201, EventLink { id: l.token, url: l.url, event_type_id: l.event_type_id })
        }
        _ => said(404, json!({ "error": "Not found" })),
    }
}

#[derive(Serialize)]
struct Me {
    name: String,
    handle: String,
}
#[derive(Serialize)]
struct Removed {
    id: String,
    removed: bool,
}
#[derive(Serialize)]
struct Sample<'a> {
    id: String,
    event: &'a str,
    created_at: &'a str,
    #[serde(flatten)]
    body: Body,
}
#[derive(Serialize)]
struct Booked {
    id: String,
    #[serde(flatten)]
    body: Body,
}
#[derive(Serialize, Deserialize)]
struct EventType {
    id: String,
    title: String,
    slug: String,
    minutes: i64,
}
#[derive(Serialize)]
struct EventLink {
    id: String,
    url: String,
    event_type_id: String,
}

/// A free time, alone or with what else is said about it.
#[derive(Deserialize)]
#[serde(untagged)]
enum Open {
    At(String),
    More(Ordered<Value>),
}
impl Open {
    fn with_id(self) -> Ordered<Value> {
        let (start, rest) = match self {
            Open::At(start) => (json!(start), Ordered(vec![("start".into(), json!(start))])),
            Open::More(all) => (all.get("start").cloned().unwrap_or_default(), all),
        };
        let mut all = vec![("id".into(), start)];
        all.extend(rest.0);
        Ordered(all)
    }
}
