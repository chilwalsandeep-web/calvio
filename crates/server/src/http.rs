//! Requests to other servers, through the platform's own fetch.

use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(catch)]
    async fn fetch(url: &str, init: &js_sys::Object) -> Result<Response, JsValue>;

    type Response;
    #[wasm_bindgen(method, getter)]
    fn ok(this: &Response) -> bool;

    type AbortSignal;
    #[wasm_bindgen(static_method_of = AbortSignal)]
    fn timeout(ms: u32) -> AbortSignal;
}

/// Sends JSON, within 10 seconds. Whether it was taken.
pub async fn post_json(url: &str, body: &str) -> Result<bool, JsValue> {
    let headers = js_sys::Object::new();
    js_sys::Reflect::set(&headers, &"content-type".into(), &"application/json".into())?;
    let init = js_sys::Object::new();
    for (k, v) in [("signal", AbortSignal::timeout(10_000).into()), ("method", "POST".into()), ("headers", headers.into()), ("body", JsValue::from_str(body))] {
        js_sys::Reflect::set(&init, &k.into(), &v)?;
    }
    Ok(fetch(url, &init).await?.ok())
}
