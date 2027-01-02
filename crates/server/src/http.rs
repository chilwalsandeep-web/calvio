//! Requests to other servers, through the platform's own fetch.

use wasm_bindgen::prelude::*;

use crate::object;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(catch)]
    async fn fetch(url: &str, init: &js_sys::Object) -> Result<Response, JsValue>;

    pub type Response;
    #[wasm_bindgen(method, getter)]
    pub fn ok(this: &Response) -> bool;
    #[wasm_bindgen(method, getter)]
    pub fn status(this: &Response) -> u16;
    #[wasm_bindgen(method, catch)]
    pub async fn json(this: &Response) -> Result<JsValue, JsValue>;

    type AbortSignal;
    #[wasm_bindgen(static_method_of = AbortSignal)]
    fn timeout(ms: u32) -> AbortSignal;

    #[wasm_bindgen(js_name = URL, typescript_type = "URL")]
    pub type Url;
    #[wasm_bindgen(constructor, js_class = "URL", catch)]
    pub fn new(url: &str) -> Result<Url, JsValue>;
    #[wasm_bindgen(method, getter)]
    pub fn hostname(this: &Url) -> String;
    #[wasm_bindgen(method, getter)]
    pub fn href(this: &Url) -> String;
    #[wasm_bindgen(method, getter)]
    pub fn origin(this: &Url) -> String;
    #[wasm_bindgen(method, getter)]
    pub fn host(this: &Url) -> String;
    #[wasm_bindgen(method, getter)]
    pub fn protocol(this: &Url) -> String;
    #[wasm_bindgen(method, getter)]
    pub fn port(this: &Url) -> String;
    #[wasm_bindgen(method, getter)]
    pub fn username(this: &Url) -> String;
    #[wasm_bindgen(method, getter)]
    pub fn password(this: &Url) -> String;

    #[wasm_bindgen(js_name = URLSearchParams, typescript_type = "URLSearchParams")]
    pub type UrlSearchParams;
    #[wasm_bindgen(constructor, js_class = "URLSearchParams")]
    pub fn new(text: &str) -> UrlSearchParams;
    #[wasm_bindgen(method)]
    pub fn get(this: &UrlSearchParams, name: &str) -> Option<String>;
    #[wasm_bindgen(method, js_name = getAll)]
    pub fn get_all(this: &UrlSearchParams, name: &str) -> Vec<String>;
    #[wasm_bindgen(method)]
    pub fn append(this: &UrlSearchParams, name: &str, value: &str);
    #[wasm_bindgen(method)]
    pub fn keys(this: &UrlSearchParams) -> js_sys::Iterator;
}

/// Gives up after 10 seconds. stay: a redirect is the answer, and isn't followed.
pub async fn send(url: &str, method: &str, headers: &[(&str, &str)], body: &JsValue, stay: bool) -> Result<Response, JsValue> {
    let headers: Vec<_> = headers.iter().map(|(k, v)| (*k, JsValue::from_str(v))).collect();
    let mut init =
        vec![("method", method.into()), ("signal", AbortSignal::timeout(10_000).into()), ("headers", object(&headers)?.into()), ("body", body.clone())];
    if stay {
        init.push(("redirect", "manual".into()));
    }
    fetch(url, &object(&init)?).await
}

/// Sends JSON. Whether it was taken.
pub async fn post_json(url: &str, body: &str) -> Result<bool, JsValue> {
    Ok(send(url, "POST", &[("content-type", "application/json")], &body.into(), false).await?.ok())
}
