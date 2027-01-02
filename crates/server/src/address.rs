//! Checks on addresses owners give: where webhooks are sent, and where guests go after booking.

use serde::Serialize;
use serde_json::Value;
use wasm_bindgen::prelude::*;

use crate::http::Url;
use crate::{Env, from_js, given, json, need, parse, trim, units};

#[wasm_bindgen(raw_module = "../bookings/after.ts")]
extern "C" {
    /// What can be passed on to the page guests go to.
    #[wasm_bindgen(thread_local_v2)]
    static PASS: JsValue;
}

/// A full https address on the public internet that isn't this service's own. port: one of its own is fine. what: starts the messages, such as "Webhook addresses".
#[wasm_bindgen]
pub fn public_url(v: &str, env: &Env, what: &str, port: bool) -> Result<Url, JsValue> {
    let url = trim(v);
    let Ok(u) = Url::new(url) else { return crate::refuse("Enter a full address, starting with https://", 400) };
    need(u.protocol() == "https:", &format!("{what} must start with https://"), 400)?;
    need(units(url) <= 500, "Keep the address to 500 characters or fewer", 400)?;
    need(u.username().is_empty() && u.password().is_empty(), &format!("{what} can't hold a username or password"), 400)?;
    let whole = u.hostname().to_lowercase();
    let host = whole.trim_end_matches('.');
    // The URL parser already turns every IPv4 spelling (0x7f.1, 2130706433) into dotted digits.
    let number = !host.is_empty() && host.bytes().all(|c| c.is_ascii_digit() || c == b'.');
    need(!number && !host.starts_with('['), "Use a domain name, not an IP address", 400)?;
    let inside =
        ["localhost", "internal", "local", "lan", "home.arpa"].iter().any(|end| host.strip_suffix(end).is_some_and(|h| h.is_empty() || h.ends_with('.')));
    need(!whole.ends_with("..") && host.contains('.') && !inside, &format!("{what} must be on the public internet"), 400)?;
    need(port || u.port().is_empty(), &format!("{what} can't name a port"), 400)?;
    let ours = [env.origin(), env.get("ACCOUNT_URL")].into_iter().flatten().filter_map(|url| Url::new(&url).ok()).any(|o| o.hostname() == host);
    need(!ours, &format!("{what} can't point back at this service"), 400)?;
    Ok(u)
}

/// What guests see after booking, checked.
#[wasm_bindgen]
pub fn check_after(v: &str, env: &Env) -> Result<String, JsValue> {
    const WHAT: &str = "Addresses for guests";
    #[derive(Serialize)]
    struct Link {
        label: String,
        url: String,
    }
    #[derive(Serialize)]
    #[serde(tag = "kind", rename_all = "lowercase")]
    enum After {
        Message { text: String, links: Vec<Link> },
        Redirect { url: String, pass: Vec<String> },
    }
    let a: Value = parse(v)?;
    let list = |key: &str| a.get(key).filter(|v| !v.is_null()).map_or(Some(&[][..]), |v| v.as_array().map(Vec::as_slice));
    let checked = |of: &Value| Ok::<_, JsValue>(public_url(&given(of.get("url")), env, WHAT, false)?.href());
    if a.get("kind").and_then(Value::as_str) == Some("message") {
        let text = given(a.get("text"));
        let text = trim(&text);
        need((1..=1000).contains(&units(text)), "Write a message of up to 1000 characters", 400)?;
        let links = list("links").filter(|l| l.len() <= 3);
        need(links.is_some(), "Add up to 3 links", 400)?;
        let link = |l: &Value| {
            let label = given(l.get("label"));
            let label = trim(&label);
            need((1..=60).contains(&units(label)), "Give each link a name of up to 60 characters", 400)?;
            Ok(Link { label: label.into(), url: checked(l)? })
        };
        let links = links.unwrap_or_default().iter().map(link).collect::<Result<_, JsValue>>()?;
        return json(&After::Message { text: text.into(), links });
    }
    need(a.get("kind").and_then(Value::as_str) == Some("redirect"), "after_booking must be a message, a redirect, or null", 400)?;
    let mut all: Vec<String> = PASS.with(|p| parse(&from_js(p)?))?;
    // Refused rather than dropped, so nobody thinks a guest's details are being sent.
    let pass = list("pass").filter(|pass| pass.iter().all(|p| p.as_str().is_some_and(|p| all.iter().any(|a| a == p))));
    need(pass.is_some(), &format!("Only {} can be passed on. Nothing about the guest can.", all.join(", ")), 400)?;
    let url = checked(&a)?;
    all.retain(|a| pass.unwrap_or_default().iter().any(|p| p.as_str() == Some(a)));
    json(&After::Redirect { url, pass: all })
}
