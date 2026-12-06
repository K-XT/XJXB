#![allow(dead_code)]
//! PDF 字体映射：ToUnicode CMap、WinAnsi/MacRoman/StandardEncoding。
//!
//! 无法映射的字形返回 `None`，由调用方计入 `unmapped`；本模块不产生替换字符。

use std::collections::BTreeMap;

use super::lexer::{LexError, Lexer, Token};

/// 预定义编码。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum Encoding {
    /// WinAnsiEncoding（CP1252 子集）。
    WinAnsi,
    /// MacRomanEncoding（子集）。
    MacRoman,
    /// StandardEncoding。
    Standard,
    /// 未声明编码。
    #[default]
    None,
}

/// 单个字体的映射表。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Font {
    /// 代码 → Unicode 字符串。
    pub(crate) cmap: BTreeMap<u16, String>,
    /// 预定义编码。
    pub(crate) encoding: Encoding,
    /// 是否复合字体（Type0/Identity-H）。
    pub(crate) composite: bool,
}

impl Encoding {
    /// 稳定的编码名。
    pub(crate) fn name(self) -> &'static str {
        match self {
            Encoding::WinAnsi => "WinAnsiEncoding",
            Encoding::MacRoman => "MacRomanEncoding",
            Encoding::Standard => "StandardEncoding",
            Encoding::None => "none",
        }
    }
}

impl Font {
    /// 解码代码；失败返回 `None`（不伪造字符）。
    pub(crate) fn decode(&self, code: u16) -> Option<String> {
        if let Some(text) = self.cmap.get(&code) {
            return Some(text.clone());
        }
        if self.composite {
            return None;
        }
        encoding_char(self.encoding, (code & 0xFF) as u8).map(|character| character.to_string())
    }
}

/// 由 `/Encoding` 名解析编码。
pub(crate) fn parse_encoding(name: Option<&str>) -> Encoding {
    match name {
        Some("WinAnsiEncoding") => Encoding::WinAnsi,
        Some("MacRomanEncoding") => Encoding::MacRoman,
        Some("StandardEncoding") => Encoding::Standard,
        _ => Encoding::None,
    }
}

/// 解析 ToUnicode CMap；非法 UTF-16BE 条目直接跳过。
pub(crate) fn parse_to_unicode(bytes: &[u8]) -> BTreeMap<u16, String> {
    let mut cmap = BTreeMap::new();
    let mut lexer = Lexer::new(bytes);
    while let Ok(token) = lexer.next_token() {
        match token {
            Token::Operator(keyword) if keyword == "beginbfchar" => {
                read_bfchar(&mut lexer, &mut cmap);
            }
            Token::Operator(keyword) if keyword == "beginbfrange" => {
                read_bfrange(&mut lexer, &mut cmap);
            }
            Token::Eof => break,
            _ => {}
        }
    }
    cmap
}

fn read_bfchar(lexer: &mut Lexer<'_>, cmap: &mut BTreeMap<u16, String>) {
    loop {
        let source = match lexer.next_token() {
            Ok(Token::HexString(bytes)) => bytes,
            Ok(Token::Operator(keyword)) if keyword == "endbfchar" => return,
            Ok(Token::Eof) | Err(_) => return,
            Ok(_) => continue,
        };
        let target = match lexer.next_token() {
            Ok(Token::HexString(bytes)) => bytes,
            Ok(Token::Operator(keyword)) if keyword == "endbfchar" => return,
            Ok(Token::Eof) | Err(_) => return,
            Ok(_) => continue,
        };
        if let (Some(code), Some(text)) = (code_of(&source), utf16be(&target)) {
            cmap.insert(code, text);
        }
    }
}

fn read_bfrange(lexer: &mut Lexer<'_>, cmap: &mut BTreeMap<u16, String>) {
    loop {
        let low = match lexer.next_token() {
            Ok(Token::HexString(bytes)) => bytes,
            Ok(Token::Operator(keyword)) if keyword == "endbfrange" => return,
            Ok(Token::Eof) | Err(_) => return,
            Ok(_) => continue,
        };
        let high = match lexer.next_token() {
            Ok(Token::HexString(bytes)) => bytes,
            Ok(Token::Operator(keyword)) if keyword == "endbfrange" => return,
            Ok(Token::Eof) | Err(_) => return,
            Ok(_) => continue,
        };
        let Some(low_code) = code_of(&low) else {
            continue;
        };
        let Some(high_code) = code_of(&high) else {
            continue;
        };
        if high_code < low_code {
            continue;
        }
        match lexer.next_token() {
            Ok(Token::HexString(bytes)) => {
                let Some(base) = utf16be(&bytes) else {
                    continue;
                };
                for code in low_code..=high_code {
                    let text = increment(&base, code.saturating_sub(low_code));
                    if !text.is_empty() {
                        cmap.insert(code, text);
                    }
                }
            }
            Ok(Token::ArrayStart) => {
                let mut index = 0u16;
                while let Ok(Token::HexString(bytes)) = lexer.next_token() {
                    let Some(text) = utf16be(&bytes) else {
                        continue;
                    };
                    if let Some(code) = low_code.checked_add(index) {
                        cmap.insert(code, text);
                    }
                    index = index.saturating_add(1);
                }
            }
            Ok(Token::Eof) | Err(_) => return,
            _ => {}
        }
    }
}

fn code_of(bytes: &[u8]) -> Option<u16> {
    match bytes.len() {
        1 => bytes.first().map(|value| u16::from(*value)),
        2 => bytes
            .get(..2)
            .map(|pair| u16::from_be_bytes([pair[0], pair[1]])),
        _ => None,
    }
}

fn utf16be(bytes: &[u8]) -> Option<String> {
    if !bytes.len().is_multiple_of(2) {
        return None;
    }
    let units: Vec<u16> = bytes
        .as_chunks::<2>()
        .0
        .iter()
        .map(|pair| u16::from_be_bytes([pair[0], pair[1]]))
        .collect();
    let mut text = String::new();
    for character in std::char::decode_utf16(units) {
        text.push(character.ok()?);
    }
    Some(text)
}

fn increment(base: &str, delta: u16) -> String {
    let mut characters: Vec<char> = base.chars().collect();
    if let Some(last) = characters.last_mut()
        && let Some(character) = char::from_u32((*last as u32).saturating_add(u32::from(delta)))
    {
        *last = character;
    }
    characters.into_iter().collect()
}

fn encoding_char(encoding: Encoding, byte: u8) -> Option<char> {
    if (0x20..=0x7E).contains(&byte) {
        return char::from_u32(u32::from(byte));
    }
    match encoding {
        Encoding::WinAnsi | Encoding::MacRoman | Encoding::Standard => {
            if (0xA0..=0xFF).contains(&byte) {
                return char::from_u32(u32::from(byte));
            }
            match byte {
                0x80 => Some('€'),
                0x91 => Some('‘'),
                0x92 => Some('’'),
                0x93 => Some('“'),
                0x94 => Some('”'),
                0x96 => Some('–'),
                0x97 => Some('—'),
                _ => None,
            }
        }
        Encoding::None => None,
    }
}

/// 简单的 CMap 解析失败类型（供调用方静默降级）。
pub(crate) fn cmap_error_is_fatal(error: &LexError) -> bool {
    matches!(error, LexError::Invalid)
}
