//! Sentences and dates in the guest's language, which are still in TypeScript, and the owner they're about.

use js_sys::Object;
use wasm_bindgen::prelude::*;

use crate::object;

#[wasm_bindgen]
extern "C" {
    /// A row of users.
    #[wasm_bindgen(typescript_type = "User")]
    pub type User;
    #[wasm_bindgen(method, getter)]
    pub fn id(this: &User) -> String;
    #[wasm_bindgen(method, getter)]
    pub fn handle(this: &User) -> String;
    #[wasm_bindgen(method, getter)]
    pub fn name(this: &User) -> String;
    #[wasm_bindgen(method, getter)]
    pub fn email(this: &User) -> Option<String>;
    #[wasm_bindgen(method, getter)]
    pub fn timezone(this: &User) -> String;
    #[wasm_bindgen(method, getter)]
    pub fn logo_key(this: &User) -> Option<String>;
    #[wasm_bindgen(method, getter)]
    pub fn brand_color(this: &User) -> JsValue;
    #[wasm_bindgen(method, getter)]
    pub fn hide_app_name(this: &User) -> JsValue;
    #[wasm_bindgen(method, getter)]
    pub fn account_verified(this: &User) -> JsValue;
}
#[wasm_bindgen(typescript_custom_section)]
const USER: &str = "import type { Env, User } from \"../bookings/booking.ts\";";

#[wasm_bindgen(raw_module = "../pages/words.ts")]
extern "C" {
    #[wasm_bindgen(js_name = say, catch)]
    fn say_with(key: &str, values: &Object) -> Result<String, JsValue>;
    #[wasm_bindgen(catch)]
    pub fn dated(ms: f64, options: &Object) -> Result<String, JsValue>;
    /// Whether times have AM and PM. undefined: as the language has it.
    #[wasm_bindgen(js_name = ampm)]
    pub fn am_pm(user: &User) -> JsValue;
    #[wasm_bindgen(js_name = isLang)]
    pub fn is_lang(v: &str) -> bool;
    /// Keeps the language on a link in an email.
    #[wasm_bindgen(js_name = withLang)]
    pub fn with_lang(url: &str) -> String;
    /// The language being used.
    #[wasm_bindgen(js_name = now)]
    pub fn language() -> Voice;
    pub type Voice;
    #[wasm_bindgen(method, getter)]
    pub fn lang(this: &Voice) -> String;
    #[wasm_bindgen(js_name = inLang, catch)]
    fn in_lang_do(lang: Option<&str>, make: &mut dyn FnMut()) -> Result<(), JsValue>;
}
#[wasm_bindgen(raw_module = "../events/location.ts")]
extern "C" {
    /// Where to meet, for the guest.
    #[wasm_bindgen(js_name = guestDetail, catch)]
    pub fn guest_detail(place: &JsValue, host: &str) -> Result<Option<String>, JsValue>;
    /// The same for the owner.
    #[wasm_bindgen(js_name = bookingNote, catch)]
    pub fn booking_note(place: &JsValue, host: &str, guest: &str) -> Result<Option<String>, JsValue>;
    /// The same for a calendar.
    #[wasm_bindgen(js_name = calendarWhere)]
    pub fn calendar_where(place: &JsValue) -> Option<String>;
}

pub fn say(key: &str, values: &[(&str, &str)]) -> Result<String, JsValue> {
    let values: Vec<_> = values.iter().map(|(k, v)| (*k, JsValue::from_str(v))).collect();
    say_with(key, &object(&values)?)
}

/// What's made in there is in that language, or in English.
pub fn in_lang<T>(lang: Option<&str>, make: impl Fn() -> Result<T, JsValue>) -> Result<T, JsValue> {
    let mut out = None;
    in_lang_do(lang, &mut || out = Some(make()))?;
    out.unwrap_or_else(|| Err(JsError::new("Nothing was made").into()))
}
