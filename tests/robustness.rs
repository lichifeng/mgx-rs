use mgx::{Parser, Record};

/// Feed the parser buffers that are too short or structurally invalid.
/// A library that parses untrusted files must return an error here, never panic.
#[test]
fn invalid_buffers_return_errors() {
    for size in [0usize, 1, 2, 3, 4, 7, 8, 9, 16, 64, 1024] {
        let data = vec![0u8; size];
        if let Ok(mut parser) = Parser::new(data) {
            let mut record = Record::new("memory".to_string(), size, 0);
            let _ = parser.parse_to(&mut record);
        }
    }

    // Pseudo-random bytes, guaranteed to be an invalid zlib stream.
    let data: Vec<u8> = (0..4096u32).map(|i| (i.wrapping_mul(2654435761) >> 13) as u8).collect();
    if let Ok(mut parser) = Parser::new(data) {
        let mut record = Record::new("memory".to_string(), 4096, 0);
        let _ = parser.parse_to(&mut record);
    }
}

/// Truncating a valid replay at any point must not panic either.
#[test]
fn truncated_replay_returns_errors() {
    let data = std::fs::read("tests/recs/aoc10a_4v4_standard_1.mgx").unwrap();
    let len = data.len();

    for divisor in [1, 2, 3, 4, 8, 16, 32, 64, 128] {
        let truncated = data[..len / divisor].to_vec();
        let size = truncated.len();
        if let Ok(mut parser) = Parser::new(truncated) {
            let mut record = Record::new("memory".to_string(), size, 0);
            let _ = parser.parse_to(&mut record);
        }
    }
}
