#![allow(dead_code)]
//! 自建 PDF 对象层：经典 xref、`/Prev` 链、对象解析与加密识别（fail-closed）。
//!
//! 本层只产出对象表；流解码与解密在后续 `stream.rs`。

use std::collections::{BTreeMap, VecDeque};
use std::io::Read;

use flate2::read::ZlibDecoder;

use super::lexer::{LexError, Lexer, Token};
use super::stream::{
    CryptMethod, check_user_legacy, decrypt_bytes, derive_key_legacy, derive_key_r5, derive_key_r6,
    object_key, zeroize,
};

/// 单流/总输入上限（对象层只用总输入上限）。
pub(crate) const MAX_INPUT_BYTES: usize = 67_108_864;

/// 对象表键：`(obj, gen)`。
type ObjectKey = (u32, u16);
/// 对象表偏移。
type ObjectOffsets = BTreeMap<ObjectKey, usize>;
/// PDF 字典。
pub(crate) type PdfDict = BTreeMap<String, PdfValue>;
/// 单个 xref 段的结果。
type XrefSection = (ObjectOffsets, PdfDict, Option<usize>);

/// PDF 值。
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum PdfValue {
    /// `null`。
    Null,
    /// 布尔。
    Bool(bool),
    /// 整数。
    Integer(i64),
    /// 实数。
    Real(f64),
    /// 名字。
    Name(String),
    /// 字符串原始字节。
    String(Vec<u8>),
    /// 数组。
    Array(Vec<PdfValue>),
    /// 字典。
    Dict(BTreeMap<String, PdfValue>),
    /// 间接引用。
    Reference(u32, u16),
    /// 流（字典 + 原始字节）。
    Stream {
        /// 流字典。
        dict: BTreeMap<String, PdfValue>,
        /// 原始字节。
        data: Vec<u8>,
    },
}

/// 对象层错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PdfError {
    /// xref/对象不可恢复。
    Corrupt,
    /// 加密且需要非空用户密码。
    Encrypted,
    /// 超过输入上限。
    TooLarge,
    /// 对象嵌套超过深度上限。
    TooDeep,
}

/// 解析后的文档对象表。
#[derive(Debug, Clone, Default)]
pub(crate) struct PdfDocument {
    /// `(obj, gen) -> 值`。
    pub(crate) objects: BTreeMap<(u32, u16), PdfValue>,
    /// trailer 字典（最新优先，缺失键由旧 trailer 补齐）。
    pub(crate) trailer: BTreeMap<String, PdfValue>,
}

/// 标准安全处理器参数（仅空用户密码解密所需）。
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct EncryptInfo {
    /// `/V`。
    pub(crate) v: i64,
    /// `/R`。
    pub(crate) r: i64,
    /// `/Length`。
    pub(crate) length: i64,
    /// `/O`。
    pub(crate) o: Vec<u8>,
    /// `/U`。
    pub(crate) u: Vec<u8>,
    /// `/P`。
    pub(crate) p: i64,
    /// 首元素 `/ID`。
    pub(crate) id: Vec<u8>,
    /// `/EncryptMetadata`（缺省 true）。
    pub(crate) encrypt_metadata: bool,
    /// `/UE`（R5/R6 文件密钥密文）。
    pub(crate) ue: Vec<u8>,
    /// 字符串解密方法。
    pub(crate) str_method: CryptMethod,
    /// 理解密方法。
    pub(crate) stm_method: CryptMethod,
}

impl PdfDocument {
    /// 按编号取对象。
    pub(crate) fn object(&self, number: u32, generation: u16) -> Option<&PdfValue> {
        self.objects.get(&(number, generation))
    }

    /// 解引用；非引用原样返回。
    pub(crate) fn resolve<'a>(&'a self, value: &'a PdfValue) -> Option<&'a PdfValue> {
        match value {
            PdfValue::Reference(number, generation) => self.object(*number, *generation),
            other => Some(other),
        }
    }

    /// 解析 `/Encrypt`；不支持组合一律 `Encrypted`，不降级读明文。
    pub(crate) fn encrypt_info(&self) -> Result<Option<EncryptInfo>, PdfError> {
        let Some(value) = self.trailer.get("Encrypt") else {
            return Ok(None);
        };
        let Some(PdfValue::Dict(dict)) = self.resolve(value) else {
            return Err(PdfError::Corrupt);
        };
        if dict_name(dict, "Filter") != Some("Standard") {
            return Err(PdfError::Encrypted);
        }
        let v = dict_int(dict, "V").ok_or(PdfError::Encrypted)?;
        let r = dict_int(dict, "R").ok_or(PdfError::Encrypted)?;
        let length = dict_int(dict, "Length").ok_or(PdfError::Encrypted)?;
        if !matches!(v, 1 | 2 | 4 | 5) || !(2..=6).contains(&r) || !matches!(length, 40 | 128 | 256)
        {
            return Err(PdfError::Encrypted);
        }
        let o = dict_string(dict, "O").ok_or(PdfError::Encrypted)?;
        let u = dict_string(dict, "U").ok_or(PdfError::Encrypted)?;
        let p = dict_int(dict, "P").ok_or(PdfError::Encrypted)?;
        let ue = dict_string(dict, "UE").unwrap_or_default();
        let (str_method, stm_method) = if v == 5 {
            (CryptMethod::Aes256, CryptMethod::Aes256)
        } else if v == 4 {
            (
                crypt_method(dict, "StrF", CryptMethod::Identity),
                crypt_method(dict, "StmF", CryptMethod::Identity),
            )
        } else {
            (CryptMethod::Rc4, CryptMethod::Rc4)
        };
        let id = self
            .trailer
            .get("ID")
            .and_then(|value| self.resolve(value))
            .and_then(|value| match value {
                PdfValue::Array(items) => items.first(),
                _ => None,
            })
            .and_then(|value| match value {
                PdfValue::String(bytes) => Some(bytes.clone()),
                _ => None,
            })
            .unwrap_or_default();
        let encrypt_metadata = !matches!(dict.get("EncryptMetadata"), Some(PdfValue::Bool(false)));
        Ok(Some(EncryptInfo {
            v,
            r,
            length,
            o,
            u,
            p,
            id,
            encrypt_metadata,
            ue,
            str_method,
            stm_method,
        }))
    }
}

fn crypt_method(dict: &PdfDict, key: &str, default: CryptMethod) -> CryptMethod {
    let Some(name) = dict_name(dict, key) else {
        return default;
    };
    if name == "Identity" {
        return CryptMethod::Identity;
    }
    let Some(PdfValue::Dict(cf)) = dict.get("CF") else {
        return CryptMethod::Rc4;
    };
    let Some(PdfValue::Dict(filter)) = cf.get(name) else {
        return CryptMethod::Rc4;
    };
    match dict_name(filter, "CFM") {
        Some("AESV2") => CryptMethod::Aes128,
        Some("AESV3") => CryptMethod::Aes256,
        _ => CryptMethod::Rc4,
    }
}

fn decrypt_objects(
    document: &mut PdfDocument,
    info: &EncryptInfo,
    key: &[u8],
) -> Result<(), PdfError> {
    let encrypt_reference = match document.trailer.get("Encrypt") {
        Some(PdfValue::Reference(number, generation)) => Some((*number, *generation)),
        _ => None,
    };
    for ((number, generation), value) in document.objects.iter_mut() {
        if Some((*number, *generation)) == encrypt_reference {
            continue;
        }
        decrypt_value(value, info, key, *number, *generation)?;
    }
    Ok(())
}

fn decrypt_value(
    value: &mut PdfValue,
    info: &EncryptInfo,
    key: &[u8],
    number: u32,
    generation: u16,
) -> Result<(), PdfError> {
    match value {
        PdfValue::String(data) => {
            let aes = matches!(info.str_method, CryptMethod::Aes128 | CryptMethod::Aes256);
            let object = object_key(key, number, generation, aes);
            *data = decrypt_bytes(info.str_method, &object, data).map_err(|_| PdfError::Corrupt)?;
        }
        PdfValue::Stream { dict, data } => {
            if dict_name(dict, "Type") == Some("XRef") {
                return Ok(());
            }
            let aes = matches!(info.stm_method, CryptMethod::Aes128 | CryptMethod::Aes256);
            let object = object_key(key, number, generation, aes);
            *data = decrypt_bytes(info.stm_method, &object, data).map_err(|_| PdfError::Corrupt)?;
            for value in dict.values_mut() {
                decrypt_value(value, info, key, number, generation)?;
            }
        }
        PdfValue::Array(items) => {
            for item in items {
                decrypt_value(item, info, key, number, generation)?;
            }
        }
        PdfValue::Dict(values) => {
            for item in values.values_mut() {
                decrypt_value(item, info, key, number, generation)?;
            }
        }
        _ => {}
    }
    Ok(())
}

/// 解析对象层；不解析页树/内容。
pub(crate) fn parse_pdf(bytes: &[u8]) -> Result<PdfDocument, PdfError> {
    if bytes.len() > MAX_INPUT_BYTES {
        return Err(PdfError::TooLarge);
    }
    let (entries, trailer) = if let Some(offset) = find_startxref(bytes) {
        match parse_xref_chain(bytes, offset) {
            Ok(value) => value,
            Err(_) => recover_scan(bytes).ok_or(PdfError::Corrupt)?,
        }
    } else {
        recover_scan(bytes).ok_or(PdfError::Corrupt)?
    };
    let mut document = PdfDocument {
        objects: BTreeMap::new(),
        trailer,
    };
    for ((number, generation), offset) in entries {
        match parse_object_at(bytes, offset) {
            Ok(value) => {
                document.objects.insert((number, generation), value);
            }
            Err(LexError::TooDeep) => return Err(PdfError::TooDeep),
            Err(_) => {}
        }
    }
    expand_object_streams(&mut document);
    if document.objects.is_empty() {
        return Err(PdfError::Corrupt);
    }
    if let Some(info) = document.encrypt_info()? {
        if info.r > 6 {
            return Err(PdfError::Encrypted);
        }
        let mut key = if info.r == 6 {
            derive_key_r6(&info.u, &info.ue).map_err(|_| PdfError::Encrypted)?
        } else if info.r == 5 {
            derive_key_r5(&info.u, &info.ue).map_err(|_| PdfError::Encrypted)?
        } else {
            derive_key_legacy(
                &info.o,
                info.p,
                &info.id,
                info.r,
                info.length,
                info.encrypt_metadata,
            )
            .map_err(|_| PdfError::Corrupt)?
        };
        if info.r < 5 && !check_user_legacy(&key, &info.u, info.r, &info.id) {
            return Err(PdfError::Encrypted);
        }
        decrypt_objects(&mut document, &info, &key)?;
        zeroize(&mut key);
    }
    Ok(document)
}

fn find_startxref(bytes: &[u8]) -> Option<usize> {
    let window_start = bytes.len().saturating_sub(2_048);
    let window = bytes.get(window_start..)?;
    let position = window
        .windows(b"startxref".len())
        .rposition(|window| window == b"startxref")?;
    let mut index = position + b"startxref".len();
    let mut value = 0usize;
    let mut found = false;
    while let Some(&byte) = window.get(index) {
        if byte.is_ascii_whitespace() {
            index += 1;
            continue;
        }
        if byte.is_ascii_digit() {
            value = value
                .checked_mul(10)?
                .checked_add(usize::from(byte - b'0'))?;
            found = true;
            index += 1;
            continue;
        }
        break;
    }
    if found { Some(value) } else { None }
}

/// 解析 xref 链：经典 xref 或 `/XRef` 流；按 `/Prev` 逐段回溯。
fn parse_xref_chain(
    bytes: &[u8],
    first_offset: usize,
) -> Result<(ObjectOffsets, PdfDict), LexError> {
    let mut entries = BTreeMap::new();
    let mut trailer = BTreeMap::new();
    let mut visited = std::collections::BTreeSet::new();
    let mut offset = Some(first_offset);
    while let Some(current) = offset {
        if !visited.insert(current) {
            break;
        }
        let (section_entries, section_trailer, previous) = {
            let mut probe = Lexer::new(bytes);
            probe.seek(current);
            match probe.next_token()? {
                Token::Operator(keyword) if keyword == "xref" => {
                    parse_xref_section(bytes, current)?
                }
                _ => parse_xref_stream(bytes, current)?,
            }
        };
        for (key, value) in section_entries {
            entries.entry(key).or_insert(value);
        }
        for (key, value) in section_trailer {
            trailer.entry(key).or_insert(value);
        }
        offset = previous;
    }
    Ok((entries, trailer))
}

fn parse_xref_section(bytes: &[u8], offset: usize) -> Result<XrefSection, LexError> {
    let mut parser = Parser::new(bytes, offset);
    match parser.next_token()? {
        Token::Operator(keyword) if keyword == "xref" => {}
        _ => return Err(LexError::Invalid),
    }
    let mut entries = BTreeMap::new();
    loop {
        match parser.peek_token()? {
            Token::Integer(_) => {
                let start = integer(parser.next_token()?)?;
                let count = integer(parser.next_token()?)?;
                if start < 0 || count < 0 {
                    return Err(LexError::Invalid);
                }
                for index in 0..count {
                    let object_offset = integer(parser.next_token()?)?;
                    let generation = integer(parser.next_token()?)?;
                    let kind = parser.next_token()?;
                    let is_used = matches!(&kind, Token::Operator(value) if value == "n");
                    if is_used && object_offset >= 0 && generation >= 0 {
                        let number = start.saturating_add(index) as u32;
                        entries.insert((number, generation as u16), object_offset as usize);
                    }
                }
            }
            Token::Operator(keyword) if keyword == "trailer" => {
                let _ = parser.next_token()?;
                let value = parser.parse_value()?;
                let trailer = match value {
                    PdfValue::Dict(dict) => dict,
                    _ => return Err(LexError::Invalid),
                };
                let previous = match trailer.get("Prev") {
                    Some(PdfValue::Integer(value)) if *value >= 0 => Some(*value as usize),
                    _ => None,
                };
                return Ok((entries, trailer, previous));
            }
            _ => return Err(LexError::Invalid),
        }
    }
}

fn parse_object_at(bytes: &[u8], offset: usize) -> Result<PdfValue, LexError> {
    let mut parser = Parser::new(bytes, offset);
    let _number = integer(parser.next_token()?)?;
    let _generation = integer(parser.next_token()?)?;
    match parser.next_token()? {
        Token::Operator(keyword) if keyword == "obj" => {}
        _ => return Err(LexError::Invalid),
    }
    let mut value = parser.parse_value()?;
    if let PdfValue::Dict(dict) = &value
        && let Token::Operator(keyword) = parser.peek_token()?
        && keyword == "stream"
    {
        let _ = parser.next_token()?;
        let mut start = parser.position();
        while matches!(bytes.get(start), Some(b'\r') | Some(b'\n')) {
            start += 1;
        }
        let (end, next) = stream_declared_end(bytes, start, dict)
            .or_else(|| {
                let end = find_subslice(bytes, b"endstream", start)?;
                Some((end, end + b"endstream".len()))
            })
            .ok_or(LexError::Truncated)?;
        let data = bytes.get(start..end).ok_or(LexError::Truncated)?.to_vec();
        parser.seek(next);
        value = PdfValue::Stream {
            dict: dict.clone(),
            data,
        };
    }
    match parser.next_token()? {
        Token::Operator(keyword) if keyword == "endobj" => Ok(value),
        _ => Err(LexError::Invalid),
    }
}

fn integer(token: Token) -> Result<i64, LexError> {
    match token {
        Token::Integer(value) => Ok(value),
        _ => Err(LexError::Invalid),
    }
}

/// 优先用 `/Length` 精确定位流数据末尾；返回 `(数据末尾, endstream 之后)`。
fn stream_declared_end(bytes: &[u8], start: usize, dict: &PdfDict) -> Option<(usize, usize)> {
    let Some(PdfValue::Integer(length)) = dict.get("Length") else {
        return None;
    };
    if *length < 0 {
        return None;
    }
    let end = start.checked_add(*length as usize)?;
    let mut cursor = end;
    while matches!(bytes.get(cursor), Some(b'\r') | Some(b'\n')) {
        cursor += 1;
    }
    let after = cursor.checked_add(b"endstream".len())?;
    (bytes.get(cursor..after)? == b"endstream").then_some((end, after))
}

fn find_subslice(haystack: &[u8], needle: &[u8], start: usize) -> Option<usize> {
    let window = haystack.get(start..)?;
    window
        .windows(needle.len())
        .position(|window| window == needle)
        .map(|position| start + position)
}

fn parse_xref_stream(bytes: &[u8], offset: usize) -> Result<XrefSection, LexError> {
    let value = parse_object_at(bytes, offset)?;
    let PdfValue::Stream { dict, data } = value else {
        return Err(LexError::Invalid);
    };
    if dict_name(&dict, "Type") != Some("XRef") {
        return Err(LexError::Invalid);
    }
    let widths = dict_ints(&dict, "W").ok_or(LexError::Invalid)?;
    if widths.len() < 3 {
        return Err(LexError::Invalid);
    }
    let width1 = widths[0].max(0) as usize;
    let width2 = widths[1].max(0) as usize;
    let width3 = widths[2].max(0) as usize;
    if width1 + width2 + width3 == 0 {
        return Err(LexError::Invalid);
    }
    let index =
        dict_ints(&dict, "Index").unwrap_or_else(|| vec![0, dict_int(&dict, "Size").unwrap_or(0)]);
    let decoded = decode_flate(&data)?;
    let mut entries = BTreeMap::new();
    let mut cursor = 0usize;
    for pair in index.chunks(2) {
        if pair.len() < 2 {
            break;
        }
        let (start, count) = (pair[0], pair[1]);
        if start < 0 || count < 0 {
            continue;
        }
        for step in 0..count {
            let number = start.saturating_add(step);
            let kind = if width1 == 0 {
                1
            } else {
                read_field(&decoded, &mut cursor, width1).ok_or(LexError::Truncated)?
            };
            let field2 = read_field(&decoded, &mut cursor, width2).ok_or(LexError::Truncated)?;
            let field3 = read_field(&decoded, &mut cursor, width3).ok_or(LexError::Truncated)?;
            if kind == 1 && number >= 0 && field2 >= 0 && field3 >= 0 {
                entries.insert((number as u32, field3 as u16), field2 as usize);
            }
        }
    }
    let previous = dict_int(&dict, "Prev")
        .filter(|value| *value >= 0)
        .map(|value| value as usize);
    Ok((entries, dict, previous))
}

fn read_field(data: &[u8], cursor: &mut usize, width: usize) -> Option<i64> {
    let mut value = 0i64;
    for _ in 0..width {
        let byte = *data.get(*cursor)?;
        value = value.checked_mul(256)?.checked_add(i64::from(byte))?;
        *cursor += 1;
    }
    Some(value)
}

fn decode_flate(data: &[u8]) -> Result<Vec<u8>, LexError> {
    let decoder = ZlibDecoder::new(data);
    let mut limited = decoder.take(MAX_INPUT_BYTES as u64);
    let mut out = Vec::new();
    limited
        .read_to_end(&mut out)
        .map_err(|_| LexError::Invalid)?;
    if out.len() > MAX_INPUT_BYTES {
        return Err(LexError::Truncated);
    }
    Ok(out)
}

fn expand_object_streams(document: &mut PdfDocument) {
    let streams: Vec<(PdfDict, Vec<u8>)> = document
        .objects
        .values()
        .filter_map(|value| match value {
            PdfValue::Stream { dict, data } if dict_name(dict, "Type") == Some("ObjStm") => {
                Some((dict.clone(), data.clone()))
            }
            _ => None,
        })
        .collect();
    for (dict, data) in streams {
        let Some(count) = dict_int(&dict, "N") else {
            continue;
        };
        let Some(first) = dict_int(&dict, "First") else {
            continue;
        };
        if count <= 0 || first < 0 {
            continue;
        }
        let Ok(decoded) = decode_flate(&data) else {
            continue;
        };
        let mut lexer = Lexer::new(&decoded);
        let mut pairs = Vec::new();
        for _ in 0..count {
            match (lexer.next_token(), lexer.next_token()) {
                (Ok(Token::Integer(number)), Ok(Token::Integer(offset)))
                    if number >= 0 && offset >= 0 =>
                {
                    pairs.push((number as u32, offset as usize));
                }
                _ => break,
            }
        }
        for (number, offset) in pairs {
            let position = (first as usize).saturating_add(offset);
            let mut parser = Parser::new(&decoded, position);
            if let Ok(value) = parser.parse_value() {
                document.objects.insert((number, 0), value);
            }
        }
    }
}

/// 恢复模式：正向扫描 `N G obj` 头，不依赖 startxref 与 xref 表。
fn recover_scan(bytes: &[u8]) -> Option<(ObjectOffsets, PdfDict)> {
    let mut entries = BTreeMap::new();
    let mut search = 0usize;
    while let Some(position) = find_subslice(bytes, b" obj", search) {
        if entries.len() > 20_000 {
            break;
        }
        if let Some(start) = object_start_before(bytes, position)
            && let Some((number, generation)) = object_header_at(bytes, start)
            && parse_object_at(bytes, start).is_ok()
        {
            entries.insert((number, generation), start);
        }
        search = position + 4;
    }
    let mut trailer = BTreeMap::new();
    if let Some(position) = find_last_subslice(bytes, b"trailer") {
        let mut parser = Parser::new(bytes, position + b"trailer".len());
        if let Ok(PdfValue::Dict(dict)) = parser.parse_value() {
            trailer = dict;
        }
    }
    if entries.is_empty() {
        None
    } else {
        Some((entries, trailer))
    }
}

fn object_start_before(bytes: &[u8], position: usize) -> Option<usize> {
    let mut start = position.saturating_sub(1);
    loop {
        match bytes.get(start) {
            Some(b'\n') | Some(b'\r') => {
                start += 1;
                break;
            }
            Some(_) if start > 0 => start -= 1,
            _ => break,
        }
    }
    while matches!(bytes.get(start), Some(b' ') | Some(b'\t')) {
        start += 1;
    }
    object_header_at(bytes, start).map(|_| start)
}

fn object_header_at(bytes: &[u8], start: usize) -> Option<(u32, u16)> {
    let mut lexer = Lexer::new(bytes);
    lexer.seek(start);
    let Token::Integer(number) = lexer.next_token().ok()? else {
        return None;
    };
    let Token::Integer(generation) = lexer.next_token().ok()? else {
        return None;
    };
    let Token::Operator(keyword) = lexer.next_token().ok()? else {
        return None;
    };
    if keyword != "obj" || number < 0 || generation < 0 {
        return None;
    }
    Some((number as u32, generation as u16))
}

fn find_last_subslice(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack
        .windows(needle.len())
        .rposition(|window| window == needle)
}

pub(crate) fn dict_name<'a>(dict: &'a PdfDict, key: &str) -> Option<&'a str> {
    match dict.get(key)? {
        PdfValue::Name(value) => Some(value.as_str()),
        _ => None,
    }
}

pub(crate) fn dict_int(dict: &PdfDict, key: &str) -> Option<i64> {
    match dict.get(key)? {
        PdfValue::Integer(value) => Some(*value),
        _ => None,
    }
}

fn dict_ints(dict: &PdfDict, key: &str) -> Option<Vec<i64>> {
    match dict.get(key)? {
        PdfValue::Array(items) => items
            .iter()
            .map(|item| match item {
                PdfValue::Integer(value) => Some(*value),
                _ => None,
            })
            .collect(),
        _ => None,
    }
}

fn dict_string(dict: &PdfDict, key: &str) -> Option<Vec<u8>> {
    match dict.get(key)? {
        PdfValue::String(bytes) => Some(bytes.clone()),
        _ => None,
    }
}

/// token 流解析器（带两 token 前瞻）。
struct Parser<'a> {
    lexer: Lexer<'a>,
    buffer: VecDeque<Token>,
    depth: usize,
}

impl<'a> Parser<'a> {
    fn new(bytes: &'a [u8], offset: usize) -> Parser<'a> {
        let mut lexer = Lexer::new(bytes);
        lexer.seek(offset);
        Parser {
            lexer,
            buffer: VecDeque::new(),
            depth: 0,
        }
    }

    fn position(&self) -> usize {
        self.lexer.position()
    }

    fn seek(&mut self, position: usize) {
        self.buffer.clear();
        self.lexer.seek(position);
    }

    fn next_token(&mut self) -> Result<Token, LexError> {
        if let Some(token) = self.buffer.pop_front() {
            return Ok(token);
        }
        self.lexer.next_token()
    }

    fn peek_token(&mut self) -> Result<Token, LexError> {
        if self.buffer.is_empty() {
            self.buffer.push_back(self.lexer.next_token()?);
        }
        self.buffer.front().cloned().ok_or(LexError::Truncated)
    }

    fn peek_second(&mut self) -> Result<Token, LexError> {
        while self.buffer.len() < 2 {
            self.buffer.push_back(self.lexer.next_token()?);
        }
        self.buffer.get(1).cloned().ok_or(LexError::Truncated)
    }

    fn parse_value(&mut self) -> Result<PdfValue, LexError> {
        self.depth += 1;
        if self.depth > 256 {
            self.depth -= 1;
            return Err(LexError::TooDeep);
        }
        let result = self.parse_value_inner();
        self.depth -= 1;
        result
    }

    fn parse_value_inner(&mut self) -> Result<PdfValue, LexError> {
        match self.next_token()? {
            Token::Integer(value) => {
                let second = self.peek_token()?;
                if let Token::Integer(generation) = second {
                    let _ = self.next_token()?;
                    if let Token::Operator(keyword) = self.peek_token()?
                        && keyword == "R"
                    {
                        let _ = self.next_token()?;
                        if value < 0 || generation < 0 {
                            return Err(LexError::Invalid);
                        }
                        return Ok(PdfValue::Reference(value as u32, generation as u16));
                    }
                    self.buffer.push_front(Token::Integer(generation));
                }
                Ok(PdfValue::Integer(value))
            }
            Token::Real(value) => Ok(PdfValue::Real(value)),
            Token::Name(name) => match name.as_str() {
                "true" => Ok(PdfValue::Bool(true)),
                "false" => Ok(PdfValue::Bool(false)),
                "null" => Ok(PdfValue::Null),
                _ => Ok(PdfValue::Name(name)),
            },
            Token::LiteralString(bytes) | Token::HexString(bytes) => Ok(PdfValue::String(bytes)),
            Token::ArrayStart => {
                let mut items = Vec::new();
                loop {
                    if self.peek_token()? == Token::ArrayEnd {
                        let _ = self.next_token()?;
                        return Ok(PdfValue::Array(items));
                    }
                    items.push(self.parse_value()?);
                }
            }
            Token::DictStart => {
                let mut dict = BTreeMap::new();
                loop {
                    match self.peek_token()? {
                        Token::DictEnd => {
                            let _ = self.next_token()?;
                            return Ok(PdfValue::Dict(dict));
                        }
                        Token::Name(key) => {
                            let _ = self.next_token()?;
                            dict.insert(key, self.parse_value()?);
                        }
                        _ => return Err(LexError::Invalid),
                    }
                }
            }
            Token::Operator(keyword) => match keyword.as_str() {
                "true" => Ok(PdfValue::Bool(true)),
                "false" => Ok(PdfValue::Bool(false)),
                "null" => Ok(PdfValue::Null),
                _ => Err(LexError::Invalid),
            },
            _ => Err(LexError::Invalid),
        }
    }
}
