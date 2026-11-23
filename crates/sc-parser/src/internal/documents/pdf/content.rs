#![allow(dead_code)]
//! PDF 内容流 → glyph runs：只解释文本算子，不执行脚本。
//!
//! 坐标换算为“千分之一页高/页宽”的整数，供版式层做稳定排序。

use std::collections::BTreeMap;

use crate::api::ParseOptions;

use super::font::{Font, parse_encoding, parse_to_unicode};
use super::lexer::{Lexer, Token};
use super::object::{PdfDict, PdfDocument, PdfValue, dict_name};
use super::page::Page;
use super::stream::decode_filters;

/// 一段同字体、同起点的文本。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct GlyphRun {
    /// 页号（1 起）。
    pub(crate) page: usize,
    /// 千分之一页宽的 x。
    pub(crate) x: i64,
    /// 千分之一页高的 y（PDF 原点左下）。
    pub(crate) y: i64,
    /// 字号（千分之一页高）。
    pub(crate) size: i64,
    /// 已映射文本。
    pub(crate) text: String,
}

/// 内容流提取结果。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct ContentResult {
    /// glyph runs。
    pub(crate) runs: Vec<GlyphRun>,
    /// 未映射字形数。
    pub(crate) unmapped: usize,
    /// 内容流被 `max_chars_per_page` 截断。
    pub(crate) truncated: bool,
}

#[derive(Debug, Clone)]
enum Operand {
    Number(f64),
    Name(String),
    Bytes(Vec<u8>),
    Array(Vec<Operand>),
}

/// 提取单页文本。
pub(crate) fn extract(
    document: &PdfDocument,
    page: &Page,
    options: &ParseOptions,
) -> ContentResult {
    let fonts = load_fonts(document, page.resources.as_ref());
    let mut bytes = Vec::new();
    let mut truncated = false;
    for content in &page.contents {
        let Some(value) = document.resolve(content) else {
            continue;
        };
        if let PdfValue::Stream { dict, data } = value {
            let filters = filters_of(dict);
            if let Ok(mut decoded) = decode_filters(data, &filters) {
                if decoded.len() > options.max_chars_per_page {
                    decoded.truncate(options.max_chars_per_page);
                    truncated = true;
                }
                bytes.extend_from_slice(&decoded);
                bytes.push(b'\n');
            }
        }
    }

    let width = (page.media_box[2] - page.media_box[0]).max(1) as f64;
    let height = (page.media_box[3] - page.media_box[1]).max(1) as f64;
    let mut result = ContentResult::default();
    let mut lexer = Lexer::new(&bytes);
    let mut operands: Vec<Operand> = Vec::new();
    let mut x = 0.0f64;
    let mut y = 0.0f64;
    let mut size = 12.0f64;
    let mut leading = 0.0f64;
    let mut font_name = String::new();

    while let Ok(token) = lexer.next_token() {
        match token {
            Token::Eof => break,
            Token::Integer(number) => {
                operands.push(Operand::Number(number as f64));
            }
            Token::Real(number) => operands.push(Operand::Number(number)),
            Token::Name(name) => operands.push(Operand::Name(name)),
            Token::LiteralString(data) | Token::HexString(data) => {
                operands.push(Operand::Bytes(data));
            }
            Token::ArrayStart => {
                let mut items = Vec::new();
                while let Ok(token) = lexer.next_token() {
                    match token {
                        Token::Integer(number) => {
                            items.push(Operand::Number(number as f64));
                        }
                        Token::Real(number) => items.push(Operand::Number(number)),
                        Token::LiteralString(data) | Token::HexString(data) => {
                            items.push(Operand::Bytes(data));
                        }
                        Token::ArrayEnd | Token::Eof => break,
                        _ => {}
                    }
                }
                operands.push(Operand::Array(items));
            }
            Token::Operator(operator) => {
                match operator.as_str() {
                    "Tf" => {
                        if let [Operand::Name(name), Operand::Number(value)] = operands.as_slice() {
                            font_name = name.clone();
                            size = *value;
                        }
                    }
                    "Td" | "TD" => {
                        if let [Operand::Number(tx), Operand::Number(ty)] = operands.as_slice() {
                            x += tx;
                            y += ty;
                            if operator == "TD" {
                                leading = -*ty;
                            }
                        }
                    }
                    "Tm" => {
                        if let [_, _, _, _, Operand::Number(tx), Operand::Number(ty)] =
                            operands.as_slice()
                        {
                            x = *tx;
                            y = *ty;
                        }
                    }
                    "T*" => y -= leading,
                    "TL" => {
                        if let [Operand::Number(value)] = operands.as_slice() {
                            leading = *value;
                        }
                    }
                    "Tj" | "'" | "\"" => {
                        if operator != "Tj" {
                            y -= leading;
                        }
                        if let Some(Operand::Bytes(data)) = operands.last() {
                            emit(
                                &mut result,
                                &fonts,
                                &font_name,
                                page.number,
                                x,
                                y,
                                size,
                                width,
                                height,
                                data,
                            );
                        }
                    }
                    "TJ" => {
                        if let Some(Operand::Array(items)) = operands.last() {
                            let mut text = String::new();
                            let mut unmapped = 0usize;
                            for item in items {
                                match item {
                                    Operand::Bytes(data) => {
                                        let (decoded, miss) =
                                            decode_bytes(fonts.get(&font_name), data);
                                        text.push_str(&decoded);
                                        unmapped += miss;
                                    }
                                    Operand::Number(value) if *value < -200.0 => {
                                        text.push(' ');
                                    }
                                    _ => {}
                                }
                            }
                            if !text.is_empty() {
                                result.runs.push(GlyphRun {
                                    page: page.number,
                                    x: scale(x, width),
                                    y: scale(y, height),
                                    size: scale(size, height).max(1),
                                    text,
                                });
                            }
                            result.unmapped += unmapped;
                        }
                    }
                    _ => {}
                }
                operands.clear();
            }
            _ => {}
        }
    }
    result.truncated = truncated;
    result
}

#[allow(clippy::too_many_arguments)]
fn emit(
    result: &mut ContentResult,
    fonts: &BTreeMap<String, Font>,
    font_name: &str,
    page: usize,
    x: f64,
    y: f64,
    size: f64,
    width: f64,
    height: f64,
    data: &[u8],
) {
    let (text, unmapped) = decode_bytes(fonts.get(font_name), data);
    result.unmapped += unmapped;
    if text.is_empty() {
        return;
    }
    result.runs.push(GlyphRun {
        page,
        x: scale(x, width),
        y: scale(y, height),
        size: scale(size, height).max(1),
        text,
    });
}

fn decode_bytes(font: Option<&Font>, data: &[u8]) -> (String, usize) {
    let Some(font) = font else {
        return (String::new(), data.len());
    };
    if font.composite {
        let mut text = String::new();
        let mut unmapped = 0usize;
        for pair in data.chunks(2) {
            if pair.len() < 2 {
                unmapped += 1;
                continue;
            }
            let code = u16::from_be_bytes([pair[0], pair[1]]);
            match font.decode(code) {
                Some(value) => text.push_str(&value),
                None => unmapped += 1,
            }
        }
        return (text, unmapped);
    }
    let mut text = String::new();
    let mut unmapped = 0usize;
    for byte in data {
        match font.decode(u16::from(*byte)) {
            Some(value) => text.push_str(&value),
            None => unmapped += 1,
        }
    }
    (text, unmapped)
}

fn load_fonts(document: &PdfDocument, resources: Option<&PdfDict>) -> BTreeMap<String, Font> {
    let mut fonts = BTreeMap::new();
    let Some(resources) = resources else {
        return fonts;
    };
    let Some(value) = resources.get("Font") else {
        return fonts;
    };
    let Some(PdfValue::Dict(dict)) = document.resolve(value) else {
        return fonts;
    };
    for (name, value) in dict {
        let Some(PdfValue::Dict(font_dict)) = document.resolve(value) else {
            continue;
        };
        let composite = dict_name(font_dict, "Subtype") == Some("Type0");
        let encoding = parse_encoding(dict_name(font_dict, "Encoding"));
        let mut font = Font {
            cmap: BTreeMap::new(),
            encoding,
            composite,
        };
        if let Some(PdfValue::Stream { dict, data }) = font_dict
            .get("ToUnicode")
            .and_then(|value| document.resolve(value))
        {
            let filters = filters_of(dict);
            if let Ok(decoded) = decode_filters(data, &filters) {
                font.cmap = parse_to_unicode(&decoded);
            }
        }
        fonts.insert(name.clone(), font);
    }
    fonts
}

fn filters_of(dict: &PdfDict) -> Vec<String> {
    match dict.get("Filter") {
        Some(PdfValue::Name(name)) => vec![name.clone()],
        Some(PdfValue::Array(items)) => items
            .iter()
            .filter_map(|item| match item {
                PdfValue::Name(name) => Some(name.clone()),
                _ => None,
            })
            .collect(),
        _ => Vec::new(),
    }
}

fn scale(value: f64, dimension: f64) -> i64 {
    if !value.is_finite() || !dimension.is_finite() || dimension <= 0.0 {
        return 0;
    }
    (value / dimension * 1000.0).round() as i64
}
