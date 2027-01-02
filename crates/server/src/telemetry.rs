//! Install reports: what a self-hosted server sends once a day, and what the project's own server keeps of it.

use serde::Deserialize;
use serde_json::{Value, json};
use slots::DAY;
use wasm_bindgen::prelude::*;

use crate::d1::{D1Database, Statement, batch, first, num, rows, run, statement};
use crate::http::post_json;
use crate::{ip_key, is_space, need, over_limit, parse, refuse, text_of, units};

/// Stored per install, so one made-up install can't grow the list without end.
const MAX_EMAILS: usize = 100;

/// An owner's yes or no to product-update emails. A no is kept as a withdrawal, so the next report tells the receiver to delete it.
#[wasm_bindgen]
pub async fn set_updates(db: D1Database, user_id: String, email: String, on: bool) -> Result<(), JsValue> {
    let (now, user, email): (JsValue, JsValue, JsValue) = (js_sys::Date::now().into(), user_id.into(), email.into());
    let mut all = vec![statement(
        &db,
        "UPDATE update_emails SET withdrawn_at = ? WHERE user_id = ? AND withdrawn_at IS NULL AND (? = 0 OR email != ?)",
        &[now.clone(), user.clone(), num(on.into()), email.clone()],
    )?];
    if on {
        let sql = "INSERT INTO update_emails (user_id, email, consented_at) VALUES (?, ?, ?)
      ON CONFLICT DO UPDATE SET consented_at = excluded.consented_at, withdrawn_at = NULL";
        all.push(statement(&db, sql, &[user, email, now])?);
    }
    batch(&db, all).await
}

/// This server, as its report says it. None: reports are off.
#[derive(Deserialize)]
struct Me {
    /// For a server that has none yet.
    id: String,
    version: String,
    mode: String,
    methods: Vec<String>,
}

fn unique(all: impl Iterator<Item = String>) -> Vec<String> {
    let mut list: Vec<String> = Vec::new();
    for one in all {
        if !list.contains(&one) {
            list.push(one);
        }
    }
    list
}

/// Sends the day's report. A failed send waits for the next day; withdrawals stay until one goes through.
/// With reports off, only withdrawals still go, to where reports went, so the receiver deletes those emails.
#[wasm_bindgen]
pub async fn report(db: D1Database, url: String, me: Option<String>, now: f64) -> Result<bool, JsValue> {
    #[derive(Deserialize)]
    struct Install {
        id: String,
        sent_at: i64,
    }
    #[derive(Deserialize)]
    struct Said {
        email: String,
        withdrawn_at: Option<i64>,
    }
    #[derive(Deserialize)]
    struct Owners {
        n: i64,
    }
    let (now, me) = (now as i64, me.map(|m| parse::<Me>(&m)).transpose()?);
    if let Some(me) = &me {
        run(&db, "INSERT OR IGNORE INTO install (key, id) VALUES (1, ?)", &[me.id.as_str().into()]).await?;
    }
    let install: Option<Install> = first(&db, "SELECT id, sent_at FROM install", &[]).await?;
    let said: Vec<Said> = rows(&db, "SELECT email, withdrawn_at FROM update_emails", &[]).await?;
    // The receiver takes at most MAX_EMAILS of each list, so withdrawals go in batches and only sent ones are cleared.
    let mut withdrawn = unique(said.iter().filter(|r| r.withdrawn_at.is_some()).map(|r| r.email.clone()));
    withdrawn.truncate(MAX_EMAILS);
    let body = match (&me, &install) {
        (Some(_), Some(i)) if now - i.sent_at < DAY => return Ok(false),
        (Some(me), Some(i)) => {
            sent(&db, now).await?;
            let owners = first::<Owners>(&db, "SELECT COUNT(*) AS n FROM users", &[]).await?.map_or(0, |o| o.n);
            let mut emails = unique(said.into_iter().filter(|r| r.withdrawn_at.is_none()).map(|r| r.email));
            emails.retain(|e| !withdrawn.contains(e));
            emails.truncate(MAX_EMAILS);
            Some(Body {
                install: &i.id,
                more: Some(More { version: &me.version, mode: &me.mode, owners, methods: &me.methods, emails }),
                withdrawn: &withdrawn,
            })
        }
        // Never reported, or nowhere to send: nothing left the server, so the withdrawals just go.
        (None, Some(i)) if !withdrawn.is_empty() && i.sent_at != 0 && !url.is_empty() => {
            if now - i.sent_at < DAY {
                return Ok(false);
            }
            sent(&db, now).await?;
            Some(Body { install: &i.id, more: None, withdrawn: &withdrawn })
        }
        _ => None,
    };
    if let Some(body) = body
        && !post_json(&url, &crate::json(&body)?).await?
    {
        return Ok(false);
    }
    if !withdrawn.is_empty() {
        let clear = |e: &String| statement(&db, "DELETE FROM update_emails WHERE email = ? AND withdrawn_at IS NOT NULL", &[e.into()]);
        batch(&db, withdrawn.iter().map(clear).collect::<Result<_, _>>()?).await?;
    }
    Ok(me.is_some())
}

#[derive(serde::Serialize)]
struct Body<'a> {
    install: &'a str,
    #[serde(flatten)]
    more: Option<More<'a>>,
    withdrawn: &'a [String],
}
#[derive(serde::Serialize)]
struct More<'a> {
    version: &'a str,
    mode: &'a str,
    owners: i64,
    methods: &'a [String],
    emails: Vec<String>,
}

async fn sent(db: &D1Database, now: i64) -> Result<i64, JsValue> {
    run(db, "UPDATE install SET sent_at = ?", &[num(now)]).await
}

fn is_email(e: &str) -> bool {
    let Some((name, place)) = e.split_once('@') else { return false };
    let dotted = place.char_indices().any(|(i, c)| c == '.' && i > 0 && units(&place[i + 1..]) >= 2);
    (1..=64).contains(&units(name)) && dotted && !place.contains('@') && !e.contains(is_space)
}

fn emails(v: Option<&Value>) -> Result<Vec<String>, JsValue> {
    let list = match v {
        None | Some(Value::Null) => return Ok(Vec::new()),
        Some(Value::Array(list)) if list.len() <= MAX_EMAILS => list,
        _ => return bad(),
    };
    let each = list.iter().map(|e| e.as_str().filter(|e| units(e) <= 254 && is_email(e)).map(str::to_lowercase));
    each.collect::<Option<_>>().map_or_else(bad, Ok)
}

fn bad<T>() -> Result<T, JsValue> {
    refuse("Bad report", 400)
}

/// Takes a report from another server. Keeps only what the report says, never who sent it.
/// Nothing proves an email's owner said yes: they are claims by the sending server, to be confirmed before any mail.
#[wasm_bindgen]
pub async fn receive_report(db: D1Database, sent: String, methods: Vec<String>, ip: String) -> Result<(), JsValue> {
    let b: Value = parse(&sent)?;
    let Some(install) = b.get("install").and_then(Value::as_str) else { return bad() };
    if !(16..=64).contains(&install.len()) || !install.bytes().all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_')) {
        return bad();
    }
    let no = emails(b.get("withdrawn"))?;
    let forget = |e: &String| statement(&db, "DELETE FROM telemetry_emails WHERE install_id = ? AND email = ?", &[install.into(), e.into()]);
    let mut all: Vec<Statement> = no.iter().map(forget).collect::<Result<_, _>>()?;
    // A coarse ceiling per sender, high enough for the address all Workers-hosted servers share. Keyed by a short hash, never the address.
    let sender = format!("telemetry:ip:{}", ip_key(&db, &ip).await?.as_string().unwrap_or_default().get(..6).unwrap_or_default());
    let known = first::<Value>(&db, "SELECT 1 FROM telemetry_installs WHERE id = ?", &[install.into()]).await?.is_some();
    // Withdrawals only, from a server whose reports are now off. An unknown install has nothing stored to withdraw: no write at all.
    let Some(version) = b.get("version") else {
        if known {
            under(&db, install).await?;
            if !all.is_empty() {
                batch(&db, all).await?;
            }
        }
        return Ok(());
    };
    let (Some(version), Some(mode @ ("local" | "public"))) = (version.as_str().filter(|v| units(v) <= 40), b.get("mode").and_then(Value::as_str)) else {
        return bad();
    };
    let Some(owners) = b.get("owners").and_then(Value::as_f64).filter(|n| n.fract() == 0.0 && (0.0..=1_000_000.0).contains(n)) else { return bad() };
    let Some(used) = b.get("methods").and_then(Value::as_array).filter(|used| used.iter().all(|m| methods.contains(&text_of(Some(m))))) else { return bad() };
    let yes = emails(b.get("emails"))?;
    // Only a sanity check: the sender sets owners too. What bounds stored claims is the new-install ceiling and the per-install cap.
    if yes.len() as f64 > owners {
        return bad();
    }
    many(&over_limit(&db, &sender, 3000, 720).await?)?;
    under(&db, install).await?;
    // Made-up install ids are free: new ones are limited per sender, so one sender can't hold the shared ceiling shut.
    if !known {
        many(&over_limit(&db, &format!("{sender}:new"), 50, 720).await?)?;
        many(&over_limit(&db, "telemetry:new", 1000, 720).await?)?;
    }
    let now: JsValue = js_sys::Date::now().into();
    let mut once: Vec<&Value> = Vec::new();
    for m in used {
        // Two lists are never the same one, as in JavaScript.
        if m.is_array() || !once.contains(&m) {
            once.push(m);
        }
    }
    let keep = "INSERT INTO telemetry_installs (id, version, mode, owners, methods, first_seen, last_seen) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?6)
      ON CONFLICT DO UPDATE SET version = excluded.version, mode = excluded.mode, owners = excluded.owners, methods = excluded.methods, last_seen = excluded.last_seen";
    all.insert(0, statement(&db, keep, &[install.into(), version.into(), mode.into(), owners.into(), json!(once).to_string().into(), now.clone()])?);
    let add = format!(
        "INSERT OR IGNORE INTO telemetry_emails (install_id, email, consented_at)
      SELECT ?1, ?2, ?3 WHERE (SELECT COUNT(*) FROM telemetry_emails WHERE install_id = ?1) < {MAX_EMAILS}"
    );
    for e in yes.iter().filter(|e| !no.contains(e)) {
        all.push(statement(&db, &add, &[install.into(), e.into(), now.clone()])?);
    }
    batch(&db, all).await
}

/// A server reports once a day. Its id is random and secret, so nobody else can use up its allowance or its withdrawals.
async fn under(db: &D1Database, install: &str) -> Result<(), JsValue> {
    many(&over_limit(db, &format!("telemetry:{install}"), 4, 720).await?)
}

fn many(over: &JsValue) -> Result<(), JsValue> {
    need(over.is_falsy(), "Too many requests", 429)
}
