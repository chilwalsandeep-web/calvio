//! Signatures and chance, through the platform's own crypto.

use js_sys::{Array, ArrayBuffer, Object, Uint8Array};
use wasm_bindgen::prelude::*;

use crate::object;

#[wasm_bindgen]
extern "C" {
    type Key;
    #[wasm_bindgen(js_namespace = ["crypto", "subtle"], js_name = importKey, catch)]
    async fn import_key(kind: &str, key: &Uint8Array, how: &Object, out: bool, uses: &Array) -> Result<Key, JsValue>;
    #[wasm_bindgen(js_namespace = ["crypto", "subtle"], js_name = sign, catch)]
    async fn sign_with(how: &str, key: &Key, data: &Uint8Array) -> Result<ArrayBuffer, JsValue>;
    #[wasm_bindgen(js_namespace = crypto, js_name = getRandomValues)]
    fn fill_random(into: &Uint8Array);
    /// Each letter is one byte.
    fn btoa(bytes: &str) -> String;
}

/// hash: SHA-256, or SHA-1 where a service asks for it.
pub async fn hmac(hash: &str, key: &str, text: &str) -> Result<Vec<u8>, JsValue> {
    let how = object(&[("name", "HMAC".into()), ("hash", hash.into())])?;
    let key = import_key("raw", &key.as_bytes().into(), &how, false, &Array::of1(&"sign".into())).await?;
    let mac = sign_with("HMAC", &key, &text.as_bytes().into()).await?;
    Ok(Uint8Array::new(&mac).to_vec())
}

pub fn base64(bytes: &[u8]) -> String {
    btoa(&bytes.iter().map(|b| char::from(*b)).collect::<String>())
}

/// So many random bytes.
pub fn random_base64(n: u32) -> String {
    let bytes = Uint8Array::new_with_length(n);
    fill_random(&bytes);
    base64(&bytes.to_vec())
}

pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().flat_map(|b| [b >> 4, b & 15]).filter_map(|d| char::from_digit(d.into(), 16)).collect()
}
