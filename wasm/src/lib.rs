//! WebAssembly bindings for `mgx`, used by the browser demo in `demo/`.
//!
//! Both functions take the recording bytes directly (there is no filesystem in
//! the browser) and return either a JSON string or PNG bytes.

use mgx::{Parser, Record};
use wasm_bindgen::prelude::*;

/// Crate version, displayed in the demo footer.
#[wasm_bindgen]
pub fn version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}

fn to_js(error: mgx::Error) -> JsValue {
    JsValue::from_str(&error.to_string())
}

fn parse(name: &str, bytes: Vec<u8>, lang: &str) -> Result<(Record, Parser<Vec<u8>>), JsValue> {
    let size = bytes.len();
    let mut record = Record::new(name.to_string(), size, 0);
    let mut parser = Parser::new(bytes).map_err(to_js)?;
    parser.parse_to(&mut record).map_err(to_js)?;
    record.convert_encoding();
    record.translate(lang);
    Ok((record, parser))
}

/// Parse a recording and return the record as a JSON string.
///
/// `lang` is `"en"` or `"zh"`; anything else falls back to Chinese.
#[wasm_bindgen]
pub fn parse_recording(name: &str, bytes: Vec<u8>, lang: &str) -> Result<String, JsValue> {
    let (record, _parser) = parse(name, bytes, lang)?;
    record.to_json().map_err(to_js)
}

/// Render the minimap of a recording as PNG-encoded bytes.
#[wasm_bindgen]
pub fn render_map_png(name: &str, bytes: Vec<u8>) -> Result<Vec<u8>, JsValue> {
    let (record, parser) = parse(name, bytes, "en")?;
    mgx::draw_map_png(&record, &parser).map_err(to_js)
}
