//! An owner's own web address for their booking pages, such as book.theirname.com, through Cloudflare custom hostnames.
//! The owner proves the address with a TXT record we name, and only then is it made at Cloudflare, which checks the
//! CNAME record and issues the certificate. Requests on it are scoped to that owner in own-address.ts.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use slots::DAY;
use wasm_bindgen::prelude::*;

use crate::d1::{D1Database, batch, first, first_object, num, opt, rows, run};
use crate::http::{Response, Url, send};
use crate::mail::{add_mail, email_on};
use crate::mails::{Block, Link, Mail, render};
use crate::words::User;
use crate::{Env, from_js, is_space, iso, js_text, json, log_error, need, now, parse, plan_of, random_uuid, refuse, text_of, trim, units};

/// How long one may go without working.
const LET_GO: i64 = 7 * DAY;

#[wasm_bindgen(raw_module = "../bookings/booking.ts")]
extern "C" {
    /// Whether owners can have their own web address on this server.
    #[wasm_bindgen(js_name = ownAddresses)]
    fn own_addresses(env: &Env) -> bool;
}
#[derive(Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Status {
    Waiting,
    Live,
    Failed,
}
impl Status {
    fn name(self) -> &'static str {
        match self {
            Self::Waiting => "waiting",
            Self::Live => "live",
            Self::Failed => "failed",
        }
    }
}
#[derive(Clone, Deserialize)]
struct Domain {
    user_id: String,
    hostname: String,
    status: Status,
    check_token: String,
    cf_id: Option<String>,
    error: Option<String>,
    since: i64,
    checked_at: i64,
}

/// The TXT record that proves an address is the owner's.
fn proof_name(host: &str) -> String {
    format!("_booking-check.{host}")
}

fn is_label(l: &str) -> bool {
    let plain = |b: u8| b.is_ascii_lowercase() || b.is_ascii_digit();
    l.len() <= 63 && l.bytes().all(|b| plain(b) || b == b'-') && l.bytes().next().is_some_and(plain) && l.bytes().last().is_some_and(plain)
}

/// The address as typed, when it can be an owner's own. Nothing is tidied for them, so what they see is what's kept.
fn check_host<'a>(env: &Env, typed: &'a str) -> Result<&'a str, JsValue> {
    let h = trim(typed);
    need((1..=253).contains(&units(h)), "Enter a web address such as book.yourname.com", 400)?;
    need(!h.contains(|c| is_space(c) || matches!(c, '/' | ':' | '@')), "Enter only the address, such as book.yourname.com, without https or a path", 400)?;
    need(h == h.to_lowercase(), "Use small letters only", 400)?;
    need(!h.ends_with('.'), "Leave off the dot at the end", 400)?;
    let labels: Vec<&str> = h.split('.').collect();
    let real = labels.iter().all(|l| is_label(l)) && labels.last().is_some_and(|l| l.bytes().any(|b| b.is_ascii_lowercase()));
    need(real, "That isn't a web address. Try one such as book.yourname.com", 400)?;
    // An address with nothing in front can't take the CNAME record this needs, and a bare ending such as co.uk is nobody's.
    need(labels.len() >= 3, "Use an address with a name in front, such as book.yourname.com", 400)?;
    let host_of = |key| env.get(key).map_or_default(|v| Url::new(&v).map_or_else(|_| v.to_lowercase(), |u| u.hostname()));
    let home = host_of("APP_URL");
    let parent = home.split_once('.').map_or("", |(_, rest)| rest);
    let ours = [home.as_str(), if parent.contains('.') { parent } else { "" }, &host_of("ACCOUNT_URL"), &host_of("CUSTOM_HOST_TARGET")];
    let within = |zone: &str| !zone.is_empty() && h.strip_suffix(zone).is_some_and(|front| front.is_empty() || front.ends_with('.'));
    need(!ours.into_iter().any(within), "That address belongs to this service. Use one of your own", 400)?;
    Ok(h)
}

/// What Cloudflare said.
struct Said {
    ok: bool,
    status: u16,
    result: Value,
}
impl Said {
    fn text(&self, at: &str) -> Option<&str> {
        self.result.pointer(at).and_then(Value::as_str).filter(|v| !v.is_empty())
    }
}

async fn read(res: &Response) -> Result<Value, JsValue> {
    parse(&from_js(&res.json().await?)?)
}

async fn cloudflare(env: &Env, method: &str, path: &str, body: JsValue) -> Result<Said, JsValue> {
    let (home, zone) = (env.get("CF_API_URL").unwrap_or_else(|| "https://api.cloudflare.com/client/v4".into()), js_text(&env.value("CF_ZONE_ID")));
    let auth = format!("Bearer {}", js_text(&env.value("CF_API_TOKEN")));
    let headers = [("authorization", auth.as_str()), ("content-type", "application/json")];
    let res = send(&format!("{home}/zones/{zone}/custom_hostnames{path}"), method, &headers, &body, false).await?;
    let mut said = read(&res).await.unwrap_or_default();
    let ok = res.ok() && said.get("success") != Some(&Value::Bool(false));
    Ok(Said { ok, status: res.status(), result: said.get_mut("result").map_or_default(Value::take) })
}

/// Whether the address's DNS has our TXT record with this owner's value.
async fn proven(env: &Env, d: &Domain) -> Result<bool, JsValue> {
    let home = env.get("DNS_URL").unwrap_or_else(|| "https://cloudflare-dns.com/dns-query".into());
    let url = format!("{home}?name={}&type=TXT", proof_name(&d.hostname));
    let res = send(&url, "GET", &[("accept", "application/dns-json")], &JsValue::UNDEFINED, false).await?;
    if !res.ok() {
        return Err(JsError::new(&format!("dns lookup answered {}", res.status())).into());
    }
    let said = read(&res).await?;
    let ours = |a: &Value| a.get("type") == Some(&16.into()) && trim(&text_of(a.get("data")).replace('"', "")) == d.check_token;
    Ok(said.get("Answer").and_then(Value::as_array).is_some_and(|all| all.iter().any(ours)))
}

async fn get(db: &D1Database, user_id: &str) -> Result<Option<Domain>, JsValue> {
    first(db, "SELECT * FROM custom_domains WHERE user_id = ?", &[user_id.into()]).await
}
/// Whether someone else proved it first. They hold it until they remove it.
async fn is_held(db: &D1Database, host: &str, user_id: &str) -> Result<bool, JsValue> {
    let sql = "SELECT 1 FROM custom_domains WHERE hostname = ? AND cf_id IS NOT NULL AND user_id != ?";
    Ok(first::<Value>(db, sql, &[host.into(), user_id.into()]).await?.is_some())
}

/// What the owner sees: the address, where it stands, and the two records to add at their DNS provider.
#[derive(Serialize)]
struct Shown {
    hostname: String,
    status: Status,
    url: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    problem: Option<String>,
    records: [Record; 2],
    #[serde(skip_serializing_if = "Option::is_none")]
    gives_up_at: Option<String>,
}
#[derive(Serialize)]
struct Record {
    #[serde(rename = "type")]
    kind: &'static str,
    name: String,
    value: String,
}
fn shown(env: &Env, d: Domain) -> Shown {
    Shown {
        status: d.status,
        url: format!("https://{}", d.hostname),
        problem: d.error.filter(|e| !e.is_empty()),
        records: [
            Record { kind: "CNAME", name: d.hostname.clone(), value: env.get("CUSTOM_HOST_TARGET").unwrap_or_default() },
            Record { kind: "TXT", name: proof_name(&d.hostname), value: d.check_token },
        ],
        gives_up_at: (d.status != Status::Live).then(|| iso((d.since + LET_GO) as f64)),
        hostname: d.hostname,
    }
}

#[wasm_bindgen]
pub async fn get_domain(env: Env, user: User) -> Result<String, JsValue> {
    #[derive(Serialize)]
    struct Found {
        available: bool,
        in_plan: bool,
        domain: Option<Shown>,
    }
    if !own_addresses(&env) {
        return Ok(r#"{"available":false}"#.into());
    }
    let (d, plan) = (get(&env.db(), &user.id()).await?, plan_of(&env, &user).await?);
    json(&Found { available: true, in_plan: plan.is_none_or(|p| p.own_address() == JsValue::TRUE), domain: d.map(|d| shown(&env, d)) })
}

/// Writes down what a look at the address found.
async fn save(db: &D1Database, d: &mut Domain, at: i64, status: Status, error: Option<&str>) -> Result<(), JsValue> {
    if status != d.status {
        (d.status, d.since) = (status, at);
    }
    (d.error, d.checked_at) = (error.map(Into::into), at);
    let sql = "UPDATE custom_domains SET status = ?, cf_id = ?, error = ?, since = ?, checked_at = ? WHERE user_id = ? AND hostname = ?";
    let bind = [status.name().into(), opt(d.cf_id.as_deref()), opt(error), num(d.since), num(at), d.user_id.as_str().into(), d.hostname.as_str().into()];
    run(db, sql, &bind).await.map(|_| ())
}

/// Looks at the address once: the TXT record first, then what Cloudflare says about the CNAME record and the certificate.
async fn check(env: &Env, mut d: Domain, at: i64) -> Result<Domain, JsValue> {
    if let Err(e) = look(env, &mut d, at).await {
        log_error("own address check failed", &e);
        run(&env.db(), "UPDATE custom_domains SET checked_at = ? WHERE user_id = ?", &[num(at), d.user_id.as_str().into()]).await?;
        d.checked_at = at;
    }
    Ok(d)
}

async fn look(env: &Env, d: &mut Domain, at: i64) -> Result<(), JsValue> {
    let (db, was) = (env.db(), d.status);
    if d.cf_id.as_deref().is_none_or(str::is_empty) {
        if !proven(env, d).await? {
            return save(&db, d, at, was, Some("We can't see the TXT record yet. DNS changes can take an hour to show.")).await;
        }
        if is_held(&db, &d.hostname, &d.user_id).await? {
            return save(&db, d, at, Status::Failed, Some("That address is already in use here.")).await;
        }
        let body = format!(r#"{{"hostname":{},"ssl":{{"method":"http","type":"dv"}}}}"#, json(&d.hostname)?);
        let made = cloudflare(env, "POST", "", body.into()).await?;
        let Some(id) = made.text("/id").filter(|_| made.ok) else {
            let taken = "That address is already in use at Cloudflare. Remove it there first.";
            let why = if made.status == 409 { taken } else { "We couldn't set the address up just now. We'll keep trying." };
            return save(&db, d, at, was, Some(why)).await;
        };
        d.cf_id = Some(id.into());
        save(&db, d, at, was, Some("Waiting for the CNAME record and the certificate.")).await?;
    }
    let got = cloudflare(env, "GET", &format!("/{}", d.cf_id.as_deref().unwrap_or_default()), JsValue::UNDEFINED).await?;
    if got.status == 404 {
        d.cf_id = None;
        return save(&db, d, at, if was == Status::Live { Status::Failed } else { was }, Some("The address was removed at Cloudflare.")).await;
    }
    if !got.ok {
        return Err(JsError::new(&format!("custom hostname check answered {}", got.status)).into());
    }
    let active = got.text("/status") == Some("active");
    if active && got.text("/ssl/status") == Some("active") {
        return save(&db, d, at, Status::Live, None).await;
    }
    if was == Status::Live {
        tell_lost(env, d).await?;
        return save(&db, d, at, Status::Failed, Some("The CNAME record no longer points here.")).await;
    }
    save(&db, d, at, was, Some(if active { "Waiting for the certificate." } else { "Waiting for the CNAME record." })).await
}

/// One email when a live address stops working. New links use this server's address from then on.
async fn tell_lost(env: &Env, d: &Domain) -> Result<(), JsValue> {
    #[derive(Deserialize)]
    struct Owner {
        email: Option<String>,
    }
    if !email_on(env) {
        return Ok(());
    }
    let db = env.db();
    let owner: Option<Owner> = first(&db, "SELECT email FROM users WHERE id = ?", &[d.user_id.as_str().into()]).await?;
    let Some(to) = owner.and_then(|o| o.email).filter(|e| !e.is_empty()) else { return Ok(()) };
    let (home, title) = (Url::new(&env.get("APP_URL").unwrap_or_default())?, format!("{} stopped working", d.hostname));
    let lines = vec![
        format!("New links and emails use {}, and those keep working.", home.host()),
        "Put the record back and the address comes back by itself within a day.".into(),
        "After 7 days without it, the address is removed.".into(),
    ];
    let link = Link { label: "Open Settings".into(), url: format!("{}/dashboard#settings", home.origin()), quiet: false };
    let intro = "Its CNAME record no longer points here, so guests can't open your pages at that address.";
    let said = render(&title, intro, &[Block::new("What happens now", lines, Some(link))], "Bookings you already have aren't affected.", None);
    let mail = Mail { to, subject: title, ..said };
    batch(&db, vec![add_mail(&db, &format!("address_lost:{}:{}", d.user_id, d.since), &d.user_id, &mail, now())?]).await
}

/// Starts an owner's own address, or asks first. Nothing is made at Cloudflare until the TXT record proves it's theirs.
#[wasm_bindgen]
pub async fn set_domain(env: Env, user: User, hostname: String, confirm: bool) -> Result<String, JsValue> {
    #[derive(Serialize)]
    struct Terms<'a> {
        hostname: &'a str,
        what_happens: [&'static str; 4],
    }
    need(own_addresses(&env), "This server isn't set up for your own web address", 400)?;
    let (host, db, id) = (check_host(&env, &hostname)?, env.db(), user.id());
    if let Some(plan) = plan_of(&env, &user).await?.filter(|p| p.own_address().is_falsy()) {
        let more = if plan.upgrade_url().is_truthy() { " See plans in Settings." } else { "" };
        return refuse(&format!("Your plan doesn't include your own web address.{more}"), 402);
    }
    let cur = get(&db, &id).await?;
    if let Some(other) = cur.as_ref().filter(|c| c.hostname != host) {
        return refuse(&format!("You already have {}. Remove it before adding another", other.hostname), 409);
    }
    need(!is_held(&db, host, &id).await?, "That address is already in use here", 409)?;
    let at = now();
    // Asking again looks now, for an owner who has just added the records. A minute apart at most, since each look asks Cloudflare.
    if let Some(cur) = cur {
        let cur = if at - cur.checked_at < 60_000 { cur } else { check(&env, cur, at).await? };
        return json(&shown(&env, cur));
    }
    if !confirm {
        return json(&Terms {
            hostname: host,
            what_happens: [
                "You add two DNS records where your web address is managed. We show them next.",
                "Once both are seen and the certificate is ready, your booking pages open at this address and new links and emails use it.",
                "Your dashboard and sign-in stay where they are, and links you already sent keep working.",
                "If it isn't ready within 7 days, it's removed and you can try again.",
            ],
        });
    }
    let (sql, token) =
        ("INSERT OR IGNORE INTO custom_domains (user_id, hostname, check_token, created_at, since) VALUES (?, ?, ?, ?, ?)", random_uuid().replace('-', ""));
    run(&db, sql, &[id.as_str().into(), host.into(), token.into(), num(at), num(at)]).await?;
    match get(&db, &id).await? {
        Some(d) => json(&shown(&env, d)),
        None => Err(JsError::new("The address wasn't kept").into()),
    }
}

/// Takes the address away, at Cloudflare too. Someone else can then have it, once they prove it.
async fn let_go(env: &Env, d: &Domain) -> Result<(), JsValue> {
    if let Some(id) = d.cf_id.as_deref().filter(|id| !id.is_empty()) {
        let gone = cloudflare(env, "DELETE", &format!("/{id}"), JsValue::UNDEFINED).await?;
        need(gone.ok || gone.status == 404, "We couldn't remove the address just now. Try again in a minute.", 409)?;
    }
    let sql = "DELETE FROM custom_domains WHERE user_id = ? AND hostname = ?";
    run(&env.db(), sql, &[d.user_id.as_str().into(), d.hostname.as_str().into()]).await.map(|_| ())
}

#[wasm_bindgen]
pub async fn remove_domain(env: Env, user: User, confirm: bool) -> Result<String, JsValue> {
    #[derive(Serialize)]
    struct Ask {
        remove: String,
        what_happens: [String; 2],
    }
    #[derive(Serialize)]
    struct Removed {
        removed: String,
    }
    let Some(d) = get(&env.db(), &user.id()).await? else { return refuse("You haven't added a web address", 404) };
    if confirm {
        let_go(&env, &d).await?;
        return json(&Removed { removed: d.hostname });
    }
    let first = if d.status == Status::Live {
        format!("Your pages stop opening at {}. Links you sent with that address stop working.", d.hostname)
    } else {
        "Nothing was live yet, so no link changes.".into()
    };
    json(&Ask { remove: d.hostname, what_happens: [first, "Links on this server's own address keep working, and new links and emails use it.".into()] })
}

/// For closing an account: the address goes first, so it isn't left at Cloudflare.
#[wasm_bindgen]
pub async fn forget_domain(env: Env, user_id: String) -> Result<(), JsValue> {
    match get(&env.db(), &user_id).await? {
        Some(d) => let_go(&env, &d).await,
        None => Ok(()),
    }
}

/// The five minute job: addresses not live yet are looked at each run, live ones once a day, and one that hasn't worked for 7 days is let go.
#[wasm_bindgen]
pub async fn check_domains(env: Env, at: f64) -> Result<(), JsValue> {
    if !own_addresses(&env) {
        return Ok(());
    }
    let (db, at) = (env.db(), at as i64);
    let sql = "SELECT * FROM custom_domains WHERE (status != 'live' AND checked_at < ?1) OR (status = 'live' AND checked_at < ?2) ORDER BY checked_at LIMIT 20";
    for d in rows::<Domain>(&db, sql, &[num(at - 4 * 60_000), num(at - DAY)]).await? {
        let done = if d.status != Status::Live && at - d.since > LET_GO { let_go(&env, &d).await } else { check(&env, d, at).await.map(|_| ()) };
        if let Err(e) = done {
            log_error("own address job failed", &e);
        }
    }
    Ok(())
}

/// The owner whose pages a request on this address may show. None: the address isn't live here.
#[wasm_bindgen]
pub async fn domain_owner(env: Env, host: String) -> Result<Option<User>, JsValue> {
    let sql = "SELECT u.* FROM custom_domains d JOIN users u ON u.id = d.user_id WHERE d.hostname = ? AND d.status = 'live'";
    Ok(first_object(&env.db(), sql, &[host.to_lowercase().into()]).await?.map(JsCast::unchecked_into))
}

#[cfg(test)]
mod tests {
    use super::is_label;

    #[test]
    fn a_part_of_an_address_is_small_letters_digits_and_inner_dashes() {
        for good in ["a", "9", "a-b", "xn--nxasmq6b", &"a".repeat(63)] {
            assert!(is_label(good), "{good}");
        }
        for bad in ["", "-", "-a", "a-", "A", "é", "a_b", &"a".repeat(64)] {
            assert!(!is_label(bad), "{bad}");
        }
    }
}
