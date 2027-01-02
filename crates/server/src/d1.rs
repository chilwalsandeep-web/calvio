//! The little of D1 we need. Not the `worker` crate: on a panic it ends the whole isolate, with every other request in it.

use serde::de::DeserializeOwned;
use wasm_bindgen::prelude::*;

use crate::parse;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(typescript_type = "D1Database")]
    pub type D1Database;
    #[wasm_bindgen(method, catch)]
    fn prepare(this: &D1Database, sql: &str) -> Result<Statement, JsValue>;

    #[wasm_bindgen(method, catch, js_name = batch)]
    async fn all_at_once(this: &D1Database, all: Vec<Statement>) -> Result<JsValue, JsValue>;

    pub type Statement;
    #[wasm_bindgen(method, catch, variadic)]
    fn bind(this: &Statement, values: &[JsValue]) -> Result<Statement, JsValue>;
    #[wasm_bindgen(method, catch)]
    async fn all(this: &Statement) -> Result<Found, JsValue>;
    #[wasm_bindgen(method, catch, js_name = first)]
    pub async fn first_of(this: &Statement) -> Result<JsValue, JsValue>;
    #[wasm_bindgen(method, catch, js_name = run)]
    async fn run_it(this: &Statement) -> Result<Ran, JsValue>;

    type Ran;
    #[wasm_bindgen(method, getter)]
    fn meta(this: &Ran) -> Meta;
    type Meta;
    #[wasm_bindgen(method, getter)]
    fn changes(this: &Meta) -> f64;

    /// The text stays JavaScript's, so it isn't copied here and back.
    #[wasm_bindgen(js_namespace = JSON, js_name = parse, catch)]
    fn read(text: &JsValue) -> Result<JsValue, JsValue>;

    type Found;
    #[wasm_bindgen(method, getter)]
    fn results(this: &Found) -> JsValue;
}

pub fn statement(db: &D1Database, sql: &str, bind: &[JsValue]) -> Result<Statement, JsValue> {
    db.prepare(sql)?.bind(bind)
}

/// The first row, if there is one.
pub async fn first<T: DeserializeOwned>(db: &D1Database, sql: &str, bind: &[JsValue]) -> Result<Option<T>, JsValue> {
    parse(&String::from(js_sys::JSON::stringify(&statement(db, sql, bind)?.first_of().await?)?))
}

/// The same, as JavaScript has it.
pub async fn first_object(db: &D1Database, sql: &str, bind: &[JsValue]) -> Result<Option<JsValue>, JsValue> {
    Ok(Some(statement(db, sql, bind)?.first_of().await?).filter(|r| !r.is_null()))
}

/// All of them or none.
pub async fn batch(db: &D1Database, all: Vec<Statement>) -> Result<(), JsValue> {
    db.all_at_once(all).await.map(|_| ())
}

/// The same, with each one's rows as JavaScript has them.
pub async fn batch_rows(db: &D1Database, all: Vec<Statement>) -> Result<Vec<JsValue>, JsValue> {
    let found = js_sys::Array::from(&db.all_at_once(all).await?);
    Ok(found.iter().map(|f| f.unchecked_into::<Found>().results()).collect())
}

/// How many rows it changed.
pub async fn run(db: &D1Database, sql: &str, bind: &[JsValue]) -> Result<i64, JsValue> {
    Ok(statement(db, sql, bind)?.run_it().await?.meta().changes() as i64)
}

pub async fn rows<T: DeserializeOwned>(db: &D1Database, sql: &str, bind: &[JsValue]) -> Result<Vec<T>, JsValue> {
    let found = statement(db, sql, bind)?.all().await?;
    // As one text, so the rows cross from JavaScript once and not field by field.
    parse(&String::from(js_sys::JSON::stringify(&found.results())?))
}

#[wasm_bindgen(raw_module = "./engine.ts")]
extern "C" {
    #[wasm_bindgen(js_name = pairs)]
    fn in_pairs(rows: &JsValue) -> Vec<f64>;
}

/// Rows of two whole numbers, copied over as numbers: far quicker than as text, for a list as long as a host's bookings.
pub async fn pairs(db: &D1Database, sql: &str, bind: &[JsValue]) -> Result<Vec<(i64, i64)>, JsValue> {
    let found = statement(db, sql, bind)?.all().await?;
    Ok(in_pairs(&found.results()).as_chunks::<2>().0.iter().map(|[a, b]| (*a as i64, *b as i64)).collect())
}

pub fn num(v: i64) -> JsValue {
    JsValue::from_f64(v as f64)
}

/// The rows as JavaScript has them, to hand back to it.
pub async fn objects(db: &D1Database, sql: &str, bind: &[JsValue]) -> Result<Vec<JsValue>, JsValue> {
    let found = statement(db, sql, bind)?.all().await?;
    Ok(js_sys::Array::from(&found.results()).to_vec())
}

/// Reads the JSON in these columns of a row, in place.
pub fn read_json(row: &JsValue, columns: &[&str]) -> Result<(), JsValue> {
    for c in columns {
        let c = JsValue::from_str(c);
        let text = js_sys::Reflect::get(row, &c)?;
        js_sys::Reflect::set(row, &c, &read(&text)?)?;
    }
    Ok(())
}

/// null when there's nothing.
pub fn opt<T: Into<JsValue>>(v: Option<T>) -> JsValue {
    v.map_or(JsValue::NULL, Into::into)
}
