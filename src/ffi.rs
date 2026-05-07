use std::ffi::{CStr, CString};
use std::os::raw::c_char;

/// Resolve language parameter: default to "zh" when NULL or unrecognized.
fn resolve_lang(lang: *const c_char) -> &'static str {
    if lang.is_null() {
        return "zh";
    }
    match unsafe { CStr::from_ptr(lang) }.to_str() {
        Ok("en") => "en",
        _ => "zh",
    }
}

/// Internal: translate and serialize a parsed [`Record`] to JSON.
fn dump_json(mut record: crate::Record, lang: &str) -> anyhow::Result<String> {
    record.translate(lang);
    record.dump_json()
}

/// Parse a recorded game file (.mgl/.mgx/.mgz) and return the result as a JSON string.
///
/// The returned string must be freed with [`mgx_free_string`]. Returns NULL on error
/// (e.g. file not found, unsupported format, parse failure).
///
/// `lang` controls translation of game identifiers (civ, map name, game type, speed, etc.):
/// - `"en"` — English
/// - `NULL`, `""`, or any other value — Chinese (default)
///
/// String fields (player names, chat, instructions) are always decoded from the
/// detected encoding (GBK, Big5, Shift_JIS, etc.) into UTF-8 regardless of `lang`.
///
/// # Safety
///
/// `path` must be a valid, null-terminated C string pointing to readable memory.
/// `lang` must be NULL or a valid, null-terminated C string.
#[no_mangle]
pub unsafe extern "C" fn mgx_parse_file(path: *const c_char, lang: *const c_char) -> *mut c_char {
    let result = std::panic::catch_unwind(|| {
        if path.is_null() {
            return Err(anyhow::anyhow!("mgx_parse_file: path is null"));
        }
        let path_str = unsafe { CStr::from_ptr(path) }
            .to_str()
            .map_err(|e| anyhow::anyhow!("mgx_parse_file: path is not valid UTF-8: {}", e))?
            .to_owned();

        let (record, _parser) = crate::from_file(&path_str)?;
        dump_json(record, resolve_lang(lang))
    });

    match result {
        Ok(Ok(json)) => CString::new(json)
            .ok()
            .map(CString::into_raw)
            .unwrap_or(std::ptr::null_mut()),
        _ => std::ptr::null_mut(),
    }
}

/// Parse a recorded game from an in-memory byte buffer and return the result as a JSON string.
///
/// The returned string must be freed with [`mgx_free_string`]. Returns NULL on error.
///
/// `lang` controls translation of game identifiers (civ, map name, game type, speed, etc.):
/// - `"en"` — English
/// - `NULL`, `""`, or any other value — Chinese (default)
///
/// String fields (player names, chat, instructions) are always decoded from the
/// detected encoding (GBK, Big5, Shift_JIS, etc.) into UTF-8 regardless of `lang`.
///
/// # Safety
///
/// `data` must point to a valid memory region of at least `len` bytes.
/// `filename` is used for metadata only (display purposes), but must be a valid
/// null-terminated C string if non-NULL. Pass NULL to use a default name.
/// `lang` must be NULL or a valid, null-terminated C string.
#[no_mangle]
pub unsafe extern "C" fn mgx_parse_bytes(
    data: *const u8,
    len: usize,
    filename: *const c_char,
    lang: *const c_char,
) -> *mut c_char {
    let result = std::panic::catch_unwind(|| {
        if data.is_null() {
            return Err(anyhow::anyhow!("mgx_parse_bytes: data is null"));
        }
        let buffer = unsafe { std::slice::from_raw_parts(data, len) }.to_vec();

        let name = if filename.is_null() {
            "memory.mgx".to_string()
        } else {
            unsafe { CStr::from_ptr(filename) }
                .to_str()
                .map_err(|e| anyhow::anyhow!("mgx_parse_bytes: filename is not valid UTF-8: {}", e))?
                .to_owned()
        };

        let mut record = crate::Record::new(name, buffer.len(), 0);
        let mut parser = crate::Parser::new(buffer)?;
        parser.parse_to(&mut record)?;
        dump_json(record, resolve_lang(lang))
    });

    match result {
        Ok(Ok(json)) => CString::new(json)
            .ok()
            .map(CString::into_raw)
            .unwrap_or(std::ptr::null_mut()),
        _ => std::ptr::null_mut(),
    }
}

/// Free a string previously returned by [`mgx_parse_file`] or [`mgx_parse_bytes`].
///
/// Passing NULL is safe and does nothing.
///
/// # Safety
///
/// `ptr` must be a pointer previously returned by one of the `mgx_parse_*` functions,
/// or NULL. Passing any other pointer results in undefined behavior.
#[no_mangle]
pub unsafe extern "C" fn mgx_free_string(ptr: *mut c_char) {
    if !ptr.is_null() {
        unsafe { drop(CString::from_raw(ptr)) };
    }
}
