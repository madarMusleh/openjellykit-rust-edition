use base64::{Engine as _, engine::general_purpose::STANDARD};
use sha2::{Digest, Sha256};
use std::{io::Read, path::Path};
use unicode_segmentation::UnicodeSegmentation;

pub fn format_json(input: &str) -> Result<String, String> {
    let value: serde_json::Value = serde_json::from_str(input).map_err(|error| {
        format!(
            "Invalid JSON at line {}, column {}: {error}",
            error.line(),
            error.column()
        )
    })?;
    serde_json::to_string_pretty(&value).map_err(|error| format!("Could not format JSON: {error}"))
}

pub fn encode_base64(input: &str) -> String {
    STANDARD.encode(input.as_bytes())
}

pub fn decode_base64(input: &str) -> Result<String, String> {
    let bytes = STANDARD
        .decode(input.trim())
        .map_err(|error| format!("Invalid Base64: {error}"))?;
    String::from_utf8(bytes).map_err(|error| format!("Decoded data is not valid UTF-8: {error}"))
}

#[derive(Debug, Eq, PartialEq)]
pub struct TextStats {
    pub characters: usize,
    pub characters_without_spaces: usize,
    pub words: usize,
    pub lines: usize,
    pub bytes: usize,
}

pub fn analyze_text(input: &str) -> TextStats {
    TextStats {
        characters: input.chars().count(),
        characters_without_spaces: input
            .chars()
            .filter(|character| !character.is_whitespace())
            .count(),
        words: input.split_whitespace().count(),
        lines: if input.is_empty() {
            0
        } else {
            input.lines().count()
        },
        bytes: input.len(),
    }
}

pub fn reverse_graphemes(input: &str) -> String {
    input.graphemes(true).rev().collect()
}

pub fn reverse_words(input: &str) -> String {
    let mut parts = Vec::new();
    let mut current = String::new();
    let mut whitespace = None;
    for character in input.chars() {
        let is_whitespace = is_js_whitespace(character);
        if whitespace.is_some_and(|previous| previous != is_whitespace) {
            parts.push(std::mem::take(&mut current));
        }
        current.push(character);
        whitespace = Some(is_whitespace);
    }
    if !current.is_empty() {
        parts.push(current);
    }

    let word_positions = parts
        .iter()
        .enumerate()
        .filter_map(|(index, part)| (!part.chars().all(is_js_whitespace)).then_some(index))
        .collect::<Vec<_>>();
    let words = word_positions
        .iter()
        .map(|index| parts[*index].clone())
        .rev()
        .collect::<Vec<_>>();
    for (index, word) in word_positions.into_iter().zip(words) {
        parts[index] = word;
    }
    parts.concat()
}

fn is_js_whitespace(character: char) -> bool {
    matches!(
        character,
        '\u{0009}' | '\u{000B}' | '\u{000C}' | '\u{0020}' | '\u{00A0}' | '\u{1680}' | '\u{2000}'
            ..='\u{200A}'
                | '\u{2028}'
                | '\u{2029}'
                | '\u{202F}'
                | '\u{205F}'
                | '\u{3000}'
                | '\u{FEFF}'
                | '\n'
                | '\r'
    )
}

pub fn reverse_text(input: &str, words: bool, whole_text: bool) -> String {
    let reverse = |part: &str| {
        if words {
            reverse_words(part)
        } else {
            reverse_graphemes(part)
        }
    };
    if whole_text {
        return reverse(input);
    }

    let mut output = String::with_capacity(input.len());
    let mut line_start = 0;
    let mut index = 0;
    while index < input.len() {
        let character = input[index..]
            .chars()
            .next()
            .expect("index remains in bounds");
        if character == '\r' || character == '\n' {
            output.push_str(&reverse(&input[line_start..index]));
            let break_end = if character == '\r' && input[index..].starts_with("\r\n") {
                index + 2
            } else {
                index + character.len_utf8()
            };
            output.push_str(&input[index..break_end]);
            line_start = break_end;
            index = break_end;
        } else {
            index += character.len_utf8();
        }
    }
    output.push_str(&reverse(&input[line_start..]));
    output
}

pub fn sha256_hex(input: &[u8]) -> String {
    format!("{:x}", Sha256::digest(input))
}

pub fn sha256_file(path: &Path) -> Result<String, String> {
    let mut file =
        std::fs::File::open(path).map_err(|error| format!("Could not open file: {error}"))?;
    let mut hasher = Sha256::new();
    let mut buffer = [0_u8; 64 * 1024];
    loop {
        let count = file
            .read(&mut buffer)
            .map_err(|error| format!("Could not read file: {error}"))?;
        if count == 0 {
            break;
        }
        hasher.update(&buffer[..count]);
    }
    Ok(format!("{:x}", hasher.finalize()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_and_rejects_json() {
        assert_eq!(format_json(r#"{"a":1}"#).unwrap(), "{\n  \"a\": 1\n}");
        assert!(format_json("{").unwrap_err().contains("Invalid JSON"));
    }

    #[test]
    fn preserves_large_and_decimal_json_numbers() {
        let formatted =
            format_json(r#"{"id":123456789012345678901234567890,"amount":1.100}"#).unwrap();
        assert!(formatted.contains("123456789012345678901234567890"));
        assert!(formatted.contains("1.100"));
    }

    #[test]
    fn base64_round_trips_utf8_and_rejects_bad_input() {
        assert_eq!(
            decode_base64(&encode_base64("jelly 🪼")).unwrap(),
            "jelly 🪼"
        );
        assert!(decode_base64("%%% ").is_err());
        assert!(decode_base64("/w==").unwrap_err().contains("UTF-8"));
    }

    #[test]
    fn counts_unicode_text_and_lines() {
        assert_eq!(
            analyze_text("Hi 🪼\nthere"),
            TextStats {
                characters: 10,
                characters_without_spaces: 8,
                words: 3,
                lines: 2,
                bytes: 13,
            }
        );
        assert_eq!(analyze_text("").lines, 0);
    }

    #[test]
    fn calculates_standard_sha256_vector() {
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn hashes_files_with_streaming_reader() {
        let path =
            std::env::temp_dir().join(format!("openjellykit-sha256-{}.bin", std::process::id()));
        let contents = (0..200_000)
            .map(|index| (index % 251) as u8)
            .collect::<Vec<_>>();
        std::fs::write(&path, &contents).unwrap();
        let result = sha256_file(&path);
        std::fs::remove_file(path).unwrap();
        assert_eq!(result.unwrap(), sha256_hex(&contents));
    }

    #[test]
    fn reverse_text_keeps_graphemes_and_line_breaks() {
        assert_eq!(reverse_text("ab 👋🏽\r\ncd", false, false), "👋🏽 ba\r\ndc");
        assert_eq!(reverse_text("ab\r\ncd\ref", false, false), "ba\r\ndc\rfe");
        assert_eq!(reverse_text("ab cd\nef gh", false, true), "hg fe\ndc ba");
    }

    #[test]
    fn reverse_word_order_preserves_whitespace_and_punctuation() {
        assert_eq!(
            reverse_text("  Hello,   world!\t🌊 ", true, false),
            "  🌊   world!\tHello, "
        );
        assert_eq!(reverse_words("A\u{FEFF}B"), "B\u{FEFF}A");
        assert_eq!(reverse_text("ab cd\nef gh", true, true), "gh ef\ncd ab");
    }
}
