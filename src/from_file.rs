use crate::{Parser, Record};
use anyhow::{Context, Result};
use std::fs;
use std::path::Path;
use std::time::UNIX_EPOCH;

/// Read a recorded game from disk and prepare it for parsing.
///
/// Returns the record metadata plus an unparsed [`Parser`]; call
/// [`Parser::parse_to`] to fill the record. Prefer this over [`from_file`] when
/// the raw header/body is needed before parsing (e.g. `--header`/`--body` dumps).
///
/// Accepts any path-like value, including non UTF-8 file names on Unix; the
/// name stored in [`Record::filename`] is lossily converted for display.
pub fn open_file(path: impl AsRef<Path>) -> Result<(Record, Parser<Vec<u8>>)> {
    let path = path.as_ref();
    let buffer = fs::read(path).with_context(|| format!("reading {}", path.display()))?;

    let filename =
        path.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_else(|| path.display().to_string());

    // Metadata is informational only: never fail parsing just because the
    // modification time is unavailable.
    let last_modified = fs::metadata(path)
        .and_then(|metadata| metadata.modified())
        .ok()
        .and_then(|modified| modified.duration_since(UNIX_EPOCH).ok())
        .map_or(0, |duration| duration.as_millis());

    let record = Record::new(filename, buffer.len(), last_modified);
    let parser = Parser::<Vec<u8>>::new(buffer)?;

    Ok((record, parser))
}

/// Parse a recorded game file into a `Record` and `Parser`. Game info can be accessed from `Record`
pub fn from_file(path: impl AsRef<Path>) -> Result<(Record, Parser<Vec<u8>>)> {
    let (mut record, mut parser) = open_file(path)?;
    parser.parse_to(&mut record)?;
    Ok((record, parser))
}
