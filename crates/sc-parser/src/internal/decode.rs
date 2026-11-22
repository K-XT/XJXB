#![allow(dead_code)]
//! 解码：长度闸门、BOM、换行归一、UTF-8/Fffd 校验、charset 冲突与实体解码。

use crate::api::{FailureCode, ParseOptions, Warning, WarningCode};

const UTF8_BOM: [u8; 3] = [0xEF, 0xBB, 0xBF];
const REPLACEMENT: char = '\u{FFFD}';

/// 解码产物。
#[derive(Debug)]
pub(crate) struct Decoded {
    pub(crate) text: String,
    pub(crate) dom_text: String,
    pub(crate) unknown_entity_count: usize,
    pub(crate) warnings: Vec<Warning>,
}

/// 解码并执行 G-1…G-5 闸门；不构建 DOM。
pub(crate) fn decode(
    bytes: &[u8],
    options: &ParseOptions,
    content_type: Option<&str>,
) -> Result<Decoded, FailureCode> {
    if bytes.len() > options.max_input_bytes {
        return Err(FailureCode::TooLarge);
    }

    let without_bom = strip_bom(bytes);
    if without_bom.iter().all(|byte| byte.is_ascii_whitespace()) {
        return Err(FailureCode::EmptyInput);
    }

    let raw = std::str::from_utf8(without_bom).map_err(|_| FailureCode::InvalidEncoding)?;

    let replacement_count = raw.chars().filter(|ch| *ch == REPLACEMENT).count();
    let total = raw.chars().count().max(1);
    if replacement_count * 100 > total {
        return Err(FailureCode::InvalidEncoding);
    }

    let normalized = normalize_newlines(raw);

    if !looks_like_html(&normalized) {
        return Err(FailureCode::NotHtml);
    }

    let (text, dom_text, unknown_entity_count) = decode_entities(&normalized);

    let mut warnings = Vec::new();
    if declares_non_utf8(content_type) {
        warnings.push(Warning {
            code: WarningCode::EncodingDeclarationMismatch,
            detail: None,
            count: 1,
        });
    }

    Ok(Decoded {
        text,
        dom_text,
        unknown_entity_count,
        warnings,
    })
}

fn strip_bom(bytes: &[u8]) -> &[u8] {
    if bytes.starts_with(&UTF8_BOM) {
        &bytes[UTF8_BOM.len()..]
    } else {
        bytes
    }
}

fn normalize_newlines(text: &str) -> String {
    text.replace("\r\n", "\n").replace('\r', "\n")
}

fn looks_like_html(text: &str) -> bool {
    text.contains('<')
}

fn declares_non_utf8(content_type: Option<&str>) -> bool {
    let Some(value) = content_type else {
        return false;
    };
    let lower = value.to_ascii_lowercase();
    match lower.find("charset=") {
        Some(index) => {
            let charset = lower[index + "charset=".len()..]
                .trim()
                .trim_matches('"')
                .trim_end_matches(';');
            !(charset.starts_with("utf-8") || charset.starts_with("utf8"))
        }
        None => false,
    }
}

fn decode_entities(input: &str) -> (String, String, usize) {
    let mut out = String::with_capacity(input.len());
    let mut escaped = String::with_capacity(input.len());
    let mut unknown = 0usize;
    let mut rest = input;

    while let Some(position) = rest.find('&') {
        out.push_str(&rest[..position]);
        escaped.push_str(&rest[..position]);
        rest = &rest[position..];

        let Some(end) = rest.find(';') else {
            out.push('&');
            escaped.push('&');
            rest = &rest[1..];
            continue;
        };

        let entity = &rest[1..end];
        if let Some(character) = resolve_entity(entity) {
            out.push(character);
            escaped.push(character);
        } else {
            out.push_str(&rest[..=end]);
            escaped.push_str("&amp;");
            escaped.push_str(&rest[1..=end]);
            unknown += 1;
        }
        rest = &rest[end + 1..];
    }

    out.push_str(rest);
    escaped.push_str(rest);
    (out, escaped, unknown)
}

fn resolve_entity(entity: &str) -> Option<char> {
    if let Some(rest) = entity.strip_prefix('#') {
        let code = if let Some(hex) = rest.strip_prefix('x').or_else(|| rest.strip_prefix('X')) {
            u32::from_str_radix(hex, 16).ok()?
        } else {
            rest.parse::<u32>().ok()?
        };
        return char::from_u32(code);
    }

    match entity {
        "amp" => Some('&'),
        "lt" => Some('<'),
        "gt" => Some('>'),
        "quot" => Some('"'),
        "apos" => Some('\''),
        "nbsp" => Some('\u{00A0}'),
        "hellip" => Some('…'),
        "mdash" => Some('—'),
        "ndash" => Some('–'),
        "copy" => Some('©'),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn options() -> ParseOptions {
        ParseOptions::default()
    }

    fn decode_ok(bytes: &[u8]) -> Decoded {
        decode(bytes, &options(), None).expect("decode")
    }

    #[test]
    fn test_empty_zero_bytes() {
        assert_eq!(
            decode(b"", &options(), None).unwrap_err(),
            FailureCode::EmptyInput
        );
    }

    #[test]
    fn test_empty_whitespace_only() {
        assert_eq!(
            decode(b"   \t\n", &options(), None).unwrap_err(),
            FailureCode::EmptyInput
        );
    }

    #[test]
    fn test_bom_only_is_empty() {
        assert_eq!(
            decode(&UTF8_BOM, &options(), None).unwrap_err(),
            FailureCode::EmptyInput
        );
    }

    #[test]
    fn test_bom_and_no_bom_equal() {
        let with = decode_ok(b"\xEF\xBB\xBF<p>x</p>");
        let without = decode_ok(b"<p>x</p>");
        assert_eq!(with.text, without.text);
    }

    #[test]
    fn test_crlf_normalized() {
        assert_eq!(decode_ok(b"<p>a\r\nb</p>").text, "<p>a\nb</p>");
        assert_eq!(decode_ok(b"<p>a\rb</p>").text, "<p>a\nb</p>");
    }

    #[test]
    fn test_gbk_bytes_invalid() {
        let gbk = [0xC4, 0xE3, 0xBA, 0xC3];
        assert_eq!(
            decode(&gbk, &options(), None).unwrap_err(),
            FailureCode::InvalidEncoding
        );
    }

    #[test]
    fn test_manual_invalid_sequence() {
        assert_eq!(
            decode(&[0xFF, 0xFE, b'<', b'p'], &options(), None).unwrap_err(),
            FailureCode::InvalidEncoding
        );
    }

    #[test]
    fn test_json_not_html() {
        assert_eq!(
            decode(b"{\"a\":1}", &options(), None).unwrap_err(),
            FailureCode::NotHtml
        );
    }

    #[test]
    fn test_markdown_not_html() {
        assert_eq!(
            decode(b"# title", &options(), None).unwrap_err(),
            FailureCode::NotHtml
        );
    }

    #[test]
    fn test_minimal_html_ok() {
        assert!(decode(b"<html><body>x</body></html>", &options(), None).is_ok());
    }

    #[test]
    fn test_size_eight_mib_ok() {
        let limit = options().max_input_bytes;
        let mut bytes = vec![b' '; limit];
        bytes[0] = b'<';
        assert!(decode(&bytes, &options(), None).is_ok());
    }

    #[test]
    fn test_size_eight_mib_plus_one_too_large() {
        let mut bytes = vec![b' '; options().max_input_bytes + 1];
        bytes[0] = b'<';
        assert_eq!(
            decode(&bytes, &options(), None).unwrap_err(),
            FailureCode::TooLarge
        );
    }

    #[test]
    fn test_charset_mismatch_warning() {
        let decoded =
            decode(b"<p>x</p>", &options(), Some("text/html; charset=gbk")).expect("decode");
        assert_eq!(decoded.warnings.len(), 1);
        assert_eq!(
            decoded.warnings[0].code,
            WarningCode::EncodingDeclarationMismatch
        );
    }

    #[test]
    fn test_named_entity_decoded() {
        assert_eq!(decode_ok(b"<p>&amp;</p>").text, "<p>&</p>");
        assert_eq!(decode_ok(b"<p>&nbsp;</p>").text, "<p>\u{00A0}</p>");
    }

    #[test]
    fn test_numeric_entity_decoded() {
        assert_eq!(decode_ok(b"<p>&#20013;</p>").text, "<p>中</p>");
        assert_eq!(decode_ok(b"<p>&#x4E2D;</p>").text, "<p>中</p>");
    }

    #[test]
    fn test_invalid_entities_preserved() {
        let decoded = decode_ok(b"<p>&#xD800; &foo;</p>");
        assert_eq!(decoded.text, "<p>&#xD800; &foo;</p>");
        assert_eq!(decoded.unknown_entity_count, 2);
    }
}
