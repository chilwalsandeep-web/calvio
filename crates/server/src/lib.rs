//! The server's areas that run in Rust. TypeScript checks who asks, hands over the database and passes plain values.
//! Bookings, calendars and sign-in don't belong in here: a panic stops this whole part, and may never stop those.

// Every number here comes from JavaScript or goes back to it, and is far below the 2^53 both hold exactly.
#![allow(clippy::cast_possible_truncation, clippy::cast_precision_loss)]

mod address;
mod d1;
mod domains;
mod forms;
mod hooks;
mod http;
mod insights;
mod keys;
mod mail;
mod mails;
mod polls;
mod team_log;
mod telemetry;
mod texts;
mod visits;
mod words;
mod workflows;
mod zapier;

use serde::ser::SerializeMap;
use serde::{Deserialize, Deserializer, Serialize, Serializer, de, de::DeserializeOwned};
use serde_json::Value;
use slots::ics::{civil_from_days, days_from_civil};
use slots::{DAY, Zone};
use wasm_bindgen::prelude::*;

#[wasm_bindgen(raw_module = "../slots/slots.ts")]
extern "C" {
    #[wasm_bindgen(js_name = tzOffset, catch)]
    fn tz_offset(ms: f64, tz: &JsValue) -> Result<f64, JsValue>;
}

#[wasm_bindgen(raw_module = "../bookings/booking.ts")]
extern "C" {
    /// Refuses with these words, as the TypeScript areas do.
    #[wasm_bindgen(catch)]
    fn need(ok: bool, msg: &str, status: u16) -> Result<(), JsValue>;
    /// Counts one more under this key. Whether that's over the most in so many minutes.
    #[wasm_bindgen(js_name = overLimit, catch)]
    async fn over_limit(db: &d1::D1Database, key: &str, most: u32, minutes: u32) -> Result<JsValue, JsValue>;
    /// An address as a hash that changes every day.
    #[wasm_bindgen(js_name = ipKey, catch)]
    async fn ip_key(db: &d1::D1Database, ip: &str) -> Result<JsValue, JsValue>;
    /// Where a guest's links start: the owner's own web address while it's live.
    #[wasm_bindgen(js_name = guestSite, catch)]
    async fn guest_site(env: &Env, user_id: &str, fallback: &str) -> Result<js_sys::JsString, JsValue>;
}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_name = String)]
    fn js_text(v: &JsValue) -> String;
    #[wasm_bindgen(js_name = Number)]
    fn num_of(v: &JsValue) -> f64;
    #[wasm_bindgen(js_namespace = crypto, js_name = randomUUID)]
    fn random_uuid() -> String;
    #[wasm_bindgen(js_namespace = console, js_name = error)]
    fn log_error(what: &str, why: &JsValue);

    /// The server's settings and what it runs on.
    #[wasm_bindgen(typescript_type = "Env")]
    pub type Env;
    #[wasm_bindgen(method, getter, js_name = DB)]
    fn db(this: &Env) -> d1::D1Database;
    #[wasm_bindgen(method, getter)]
    fn origin(this: &Env) -> Option<String>;
    #[wasm_bindgen(method, getter, js_name = waitUntil)]
    fn wait_until(this: &Env) -> Option<js_sys::Function>;
}

impl Env {
    fn value(&self, key: &str) -> JsValue {
        js_sys::Reflect::get(self, &key.into()).unwrap_or_default()
    }
    fn get(&self, key: &str) -> Option<String> {
        self.value(key).as_string()
    }
    fn has(&self, key: &str) -> bool {
        self.value(key).is_truthy()
    }
}

#[wasm_bindgen(raw_module = "../auth/auth.ts")]
extern "C" {
    fn hosted(env: &Env) -> bool;
}

#[wasm_bindgen(raw_module = "../plan/plan.ts")]
extern "C" {
    /// Refuses when the owner's plan has no room for one more. None: the plan has no limit.
    #[wasm_bindgen(js_name = needRoom, catch)]
    async fn need_room(env: &Env, user: &words::User, meter: &str) -> Result<Option<Room>, JsValue>;
    /// The owner's plan. None: this server has no plans.
    #[wasm_bindgen(js_name = planOf, catch)]
    async fn plan_of(env: &Env, user: &words::User) -> Result<Option<Plan>, JsValue>;
    type Plan;
    #[wasm_bindgen(method, getter)]
    fn own_address(this: &Plan) -> JsValue;
    #[wasm_bindgen(method, getter)]
    fn upgrade_url(this: &Plan) -> JsValue;
    #[wasm_bindgen(method, getter)]
    fn texts(this: &Plan) -> JsValue;
    type Room;
    #[wasm_bindgen(method, getter)]
    fn max(this: &Room) -> f64;
    /// What to refuse with.
    #[wasm_bindgen(method, getter)]
    fn full(this: &Room) -> JsValue;
}

#[wasm_bindgen(raw_module = "./engine.ts")]
extern "C" {
    fn crashed(why: &str);
}

/// After a panic nothing in here can be trusted, and a request waiting on it would hang. `engine.ts` is told, so it can fail those and start again.
#[wasm_bindgen(start)]
fn start() {
    std::panic::set_hook(Box::new(|info| crashed(&info.to_string())));
}

/// Refuses, whatever was asked for.
fn refuse<T>(msg: &str, status: u16) -> Result<T, JsValue> {
    Err(need(false, msg, status).err().unwrap_or_default())
}

/// The zone's name stays a JavaScript string, so it isn't copied for every row.
struct Tz(JsValue);
impl Tz {
    /// Refuses a zone that doesn't exist, which `offset` takes for UTC.
    fn known(&self, ms: i64) -> Result<(), JsValue> {
        tz_offset(ms as f64, &self.0).map(|_| ())
    }
}
impl Zone for Tz {
    fn offset(&self, ms: i64) -> i64 {
        tz_offset(ms as f64, &self.0).unwrap_or(0.0) as i64
    }
}

fn iso_day(ms: i64) -> String {
    let (y, m, d) = civil_from_days(ms.div_euclid(DAY));
    if y < 0 {
        // The first ten letters of JavaScript's date, which has six digits for such a year.
        return format!("-{:06}-{m:02}", -y);
    }
    format!("{y:04}-{m:02}-{d:02}")
}

/// An instant as JavaScript writes it, like 2027-01-31T09:00:00.000Z.
fn iso(ms: f64) -> String {
    let at = ms as i64;
    if !(0..253_402_300_800_000).contains(&at) {
        return js_sys::Date::new(&ms.into()).to_iso_string().into();
    }
    let (day, rest) = (at.div_euclid(DAY), at.rem_euclid(DAY));
    let (h, m, s, ms) = (rest / 3_600_000, rest / 60_000 % 60, rest / 1000 % 60, rest % 1000);
    format!("{}T{h:02}:{m:02}:{s:02}.{ms:03}Z", iso_day(day * DAY))
}

/// What `String()` makes of a value someone sent. None: it wasn't sent.
fn text_of(v: Option<&Value>) -> String {
    match v {
        None => "undefined".into(),
        Some(Value::String(s)) => s.clone(),
        Some(v) => js_sys::JSON::parse(&v.to_string()).map_or_default(|v| js_text(&v)),
    }
}

/// The same, with nothing for what wasn't sent.
fn given(v: Option<&Value>) -> String {
    v.filter(|v| !v.is_null()).map_or_default(|v| text_of(Some(v)))
}

fn now() -> i64 {
    js_sys::Date::now() as i64
}

/// Each once, in the order they came.
fn unique(all: impl Iterator<Item = String>) -> Vec<String> {
    let mut list: Vec<String> = Vec::new();
    for one in all {
        if !list.contains(&one) {
            list.push(one);
        }
    }
    list
}

/// For a page or an email.
fn esc(v: &str) -> String {
    let mut out = String::with_capacity(v.len());
    for c in v.chars() {
        match c {
            '&' => out.push_str("&#38;"),
            '<' => out.push_str("&#60;"),
            '>' => out.push_str("&#62;"),
            '"' => out.push_str("&#34;"),
            '\'' => out.push_str("&#39;"),
            c => out.push(c),
        }
    }
    out
}

/// Whether JavaScript takes it for a yes.
fn truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64() != Some(0.0),
        Value::String(s) => !s.is_empty(),
        _ => true,
    }
}

/// What JavaScript counts as a space, which is nearly what Rust does.
fn is_space(c: char) -> bool {
    c == '\u{feff}' || (c.is_whitespace() && c != '\u{85}')
}

/// How long JavaScript says a text is.
fn units(v: &str) -> usize {
    v.encode_utf16().count()
}

fn trim(v: &str) -> &str {
    v.trim_matches(is_space)
}

/// A date like 2027-01-31 that exists, as UTC midnight.
fn read_day(s: &str) -> Option<i64> {
    let shaped = s.len() == 10 && s.bytes().enumerate().all(|(i, b)| if matches!(i, 4 | 7) { b == b'-' } else { b.is_ascii_digit() });
    if !shaped {
        return None;
    }
    let (y, m, d) = (s[..4].parse().ok()?, s[5..7].parse().ok()?, s[8..].parse().ok()?);
    let day = (1..=12).contains(&m).then(|| days_from_civil(y, m, d))?;
    (civil_from_days(day) == (y, m, d)).then_some(day * DAY)
}

thread_local! {
    /// Making one is slow, so it's kept.
    static ORDER: js_sys::Function = js_sys::Intl::Collator::new(&js_sys::Array::new(), &js_sys::Object::new()).compare();
}

/// The most first, and as many by name. Names go by the language's rules, which only JavaScript has here, so each crosses to it once.
fn most_first<T>(list: Vec<T>, of: impl Fn(&T) -> (i64, &str)) -> Vec<T> {
    let by_name = |a: &JsValue, b: &JsValue| ORDER.with(|o| o.call2(&JsValue::NULL, a, b)).ok().and_then(|o| o.as_f64()).unwrap_or(0.0);
    let mut keyed: Vec<_> = list
        .into_iter()
        .map(|t| {
            let (n, name) = of(&t);
            (n, JsValue::from_str(name), t)
        })
        .collect();
    keyed.sort_by(|(n, a, _), (m, b, _)| m.cmp(n).then_with(|| by_name(a, b).total_cmp(&0.0)));
    keyed.into_iter().map(|(.., t)| t).collect()
}

/// An object whose keys keep the order they came in.
struct Ordered<T>(Vec<(String, T)>);
impl<T> Default for Ordered<T> {
    fn default() -> Self {
        Self(Vec::new())
    }
}
impl<T> Ordered<T> {
    fn get(&self, key: &str) -> Option<&T> {
        self.0.iter().find(|(k, _)| k == key).map(|(_, v)| v)
    }
    /// One that's there keeps its place.
    fn set(&mut self, key: String, value: T) {
        match self.0.iter_mut().find(|(k, _)| *k == key) {
            Some((_, v)) => *v = value,
            None => self.0.push((key, value)),
        }
    }
}
impl<'de, T: Deserialize<'de>> Deserialize<'de> for Ordered<T> {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct InOrder<T>(std::marker::PhantomData<T>);
        impl<'de, T: Deserialize<'de>> de::Visitor<'de> for InOrder<T> {
            type Value = Ordered<T>;
            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                f.write_str("an object")
            }
            fn visit_map<A: de::MapAccess<'de>>(self, mut map: A) -> Result<Ordered<T>, A::Error> {
                let mut all = Vec::new();
                while let Some(entry) = map.next_entry()? {
                    all.push(entry);
                }
                Ok(Ordered(all))
            }
        }
        d.deserialize_map(InOrder(std::marker::PhantomData))
    }
}
impl<T: Serialize> Serialize for Ordered<T> {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let mut map = s.serialize_map(Some(self.0.len()))?;
        for (k, v) in &self.0 {
            map.serialize_entry(k, v)?;
        }
        map.end()
    }
}

/// A JavaScript object with these in it.
fn object(all: &[(&str, JsValue)]) -> Result<js_sys::Object, JsValue> {
    let o = js_sys::Object::new();
    for (k, v) in all {
        js_sys::Reflect::set(&o, &(*k).into(), v)?;
    }
    Ok(o)
}

/// JSON of what JavaScript has.
fn from_js(v: &JsValue) -> Result<String, JsValue> {
    Ok(js_sys::JSON::stringify(v)?.into())
}

fn to_js(text: &str) -> Result<JsValue, JsValue> {
    js_sys::JSON::parse(text)
}

/// JSON written the way JavaScript does, for what's kept: numbers can be written in more ways than one.
fn as_js(text: &str) -> Result<String, JsValue> {
    from_js(&to_js(text)?)
}

/// As many letters as that from the start, as JavaScript counts them.
fn cut(v: &str, most: u32) -> String {
    js_sys::JsString::from(v).slice(0, most).into()
}

fn failed(e: &serde_json::Error) -> JsValue {
    JsError::new(&e.to_string()).into()
}

fn json<T: Serialize>(v: &T) -> Result<String, JsValue> {
    serde_json::to_string(v).map_err(|e| failed(&e))
}

fn parse<T: DeserializeOwned>(text: &str) -> Result<T, JsValue> {
    serde_json::from_str(text).map_err(|e| failed(&e))
}

#[cfg(test)]
mod tests {
    use super::{DAY, iso, iso_day, read_day};

    #[test]
    fn an_instant_is_written_as_javascript_does() {
        for (ms, said) in [(0.0, "1970-01-01T00:00:00.000Z"), (1_798_794_061_007.0, "2027-01-01T09:01:01.007Z")] {
            assert_eq!(iso(ms), said);
        }
    }

    #[test]
    fn a_date_is_read_only_if_it_exists() {
        for (day, ms) in [("1970-01-01", 0), ("2024-02-29", 19_782 * DAY), ("2027-12-31", 21_183 * DAY)] {
            assert_eq!(read_day(day), Some(ms));
            assert_eq!(iso_day(ms), day);
        }
        assert_eq!(iso_day(-719_529 * DAY), "-000001-12");
        for bad in ["", "2027-02-29", "2027-13-01", "2027-00-10", "2027-01-00", "2027-1-1", "2027/01/01", "+027-01-01", "２０２７-01"] {
            assert_eq!(read_day(bad), None, "{bad}");
        }
    }
}
