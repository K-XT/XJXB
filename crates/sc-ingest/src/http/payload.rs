#![allow(dead_code)]
//! 职责：载荷解析，拒绝未知字段。

use crate::http::reply::RejectCode;
use crate::state::Payload;

pub(crate) struct PayloadError {
    pub(crate) code: RejectCode,
    pub(crate) field: Option<String>,
}

fn fail(field: &str) -> PayloadError {
    PayloadError {
        code: RejectCode::InvalidPayload,
        field: Some(field.to_owned()),
    }
}

struct Cursor<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl Cursor<'_> {
    fn bump(&mut self) -> Option<u8> {
        let byte = self.bytes.get(self.at).copied()?;
        self.at += 1;
        Some(byte)
    }

    fn ws(&mut self) {
        while matches!(
            self.bytes.get(self.at).copied(),
            Some(b' ' | b'\t' | b'\n' | b'\r')
        ) {
            self.at += 1;
        }
    }

    fn eat(&mut self, byte: u8) -> bool {
        let hit = self.bytes.get(self.at).copied() == Some(byte);
        self.at += usize::from(hit);
        hit
    }

    fn string(&mut self) -> Result<String, ()> {
        if !self.eat(b'"') {
            return Err(());
        }
        let mut out = Vec::new();
        loop {
            match self.bump().ok_or(())? {
                b'"' => return String::from_utf8(out).map_err(|_| ()),
                b'\\' => {
                    let escaped = self.bump().ok_or(())?;
                    out.push(match escaped {
                        b'"' => b'"',
                        b'\\' => b'\\',
                        b'/' => b'/',
                        b'b' => 0x08,
                        b'f' => 0x0c,
                        b'n' => b'\n',
                        b'r' => b'\r',
                        b't' => b'\t',
                        _ => return Err(()),
                    });
                }
                byte if byte < 0x20 => return Err(()),
                byte => out.push(byte),
            }
        }
    }
}

pub(crate) fn parse_payload(bytes: &[u8]) -> Result<Payload, PayloadError> {
    let text = std::str::from_utf8(bytes).map_err(|_| fail("body"))?;
    let mut cursor = Cursor {
        bytes: text.as_bytes(),
        at: 0,
    };
    cursor.ws();
    if !cursor.eat(b'{') {
        return Err(fail("body"));
    }
    let mut url: Option<String> = None;
    let mut html: Option<String> = None;
    cursor.ws();
    if cursor.eat(b'}') {
        return Err(fail("url"));
    }
    loop {
        cursor.ws();
        let key = cursor.string().map_err(|_| fail("body"))?;
        cursor.ws();
        if !cursor.eat(b':') {
            return Err(fail("body"));
        }
        cursor.ws();
        let value = cursor.string().map_err(|_| fail(key.as_str()))?;
        match key.as_str() {
            "url" => {
                let trimmed = value.trim();
                if trimmed.is_empty()
                    || trimmed.chars().count() > 2_048
                    || trimmed.chars().any(char::is_control)
                {
                    return Err(fail("url"));
                }
                url = Some(value);
            }
            "html" => {
                if value.trim().is_empty() {
                    return Err(fail("html"));
                }
                html = Some(value);
            }
            other => return Err(fail(other)),
        }
        cursor.ws();
        if cursor.eat(b',') {
            continue;
        }
        if cursor.eat(b'}') {
            break;
        }
        return Err(fail("body"));
    }
    Ok(Payload {
        url: url.ok_or_else(|| fail("url"))?,
        html: html.ok_or_else(|| fail("html"))?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn error(body: &[u8]) -> PayloadError {
        match parse_payload(body) {
            Ok(_) => panic!("expected payload error"),
            Err(error) => error,
        }
    }

    #[test]
    fn si_map_payload_unknown_field() {
        let error = error(br#"{"url":"u","html":"h","extra":1}"#);
        assert_eq!(error.code, RejectCode::InvalidPayload);
        assert_eq!(error.field.as_deref(), Some("extra"));
    }

    #[test]
    fn si_map_payload_required_fields() {
        for (body, field) in [
            ("{", "body"),
            (r#"{"html":"h"}"#, "url"),
            (r#"{"url":"u"}"#, "html"),
            (r#"{"url":1,"html":"h"}"#, "url"),
            (r#"{"url":"","html":"h"}"#, "url"),
            (r#"{"url":"u","html":"   "}"#, "html"),
        ] {
            let error = error(body.as_bytes());
            assert_eq!(error.code, RejectCode::InvalidPayload);
            assert_eq!(error.field.as_deref(), Some(field), "{body}");
        }
    }

    #[test]
    fn si_map_payload_url_rules() {
        let long = "a".repeat(2_048);
        let body = format!(r#"{{"url":"{long}","html":"h"}}"#);
        assert!(parse_payload(body.as_bytes()).is_ok());
        let longer = "a".repeat(2_049);
        let body = format!(r#"{{"url":"{longer}","html":"h"}}"#);
        assert!(parse_payload(body.as_bytes()).is_err());
        assert!(parse_payload(br#"{"url":"a\u0000b","html":"h"}"#).is_err());
        assert!(parse_payload(br#"{"url":"ftp://x","html":"h"}"#).is_ok());
    }
}
