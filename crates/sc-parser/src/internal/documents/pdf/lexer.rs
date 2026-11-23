#![allow(dead_code)]
//! PDF 词法：数字、名字、字符串、十六进制串、数组/字典定界符与操作符。
//!
//! 所有读取都先 `get()`/长度检查，截断输入返回 `LexError`，不 panic。

/// 词法错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum LexError {
    /// 输入在 token 中途结束。
    Truncated,
    /// 非法字符或转义。
    Invalid,
    /// 嵌套超过深度上限。
    TooDeep,
}

/// PDF token。
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Token {
    /// 整数。
    Integer(i64),
    /// 实数。
    Real(f64),
    /// 名字（不含 `/`，已解码 `#xx`）。
    Name(String),
    /// 字面字符串（原始字节）。
    LiteralString(Vec<u8>),
    /// 十六进制字符串（原始字节）。
    HexString(Vec<u8>),
    /// `[`。
    ArrayStart,
    /// `]`。
    ArrayEnd,
    /// `<<`。
    DictStart,
    /// `>>`。
    DictEnd,
    /// 操作符或关键字。
    Operator(String),
    /// 输入结束。
    Eof,
}

/// 字节游标。
pub(crate) struct Lexer<'a> {
    bytes: &'a [u8],
    position: usize,
}

impl<'a> Lexer<'a> {
    /// 在给定字节上建立词法器。
    pub(crate) fn new(bytes: &'a [u8]) -> Lexer<'a> {
        Lexer { bytes, position: 0 }
    }

    /// 当前偏移。
    pub(crate) fn position(&self) -> usize {
        self.position
    }

    /// 跳转到指定偏移。
    pub(crate) fn seek(&mut self, position: usize) {
        self.position = position.min(self.bytes.len());
    }

    /// 读取下一个 token。
    pub(crate) fn next_token(&mut self) -> Result<Token, LexError> {
        self.skip_space();
        let Some(&byte) = self.bytes.get(self.position) else {
            return Ok(Token::Eof);
        };
        match byte {
            b'[' => {
                self.position += 1;
                Ok(Token::ArrayStart)
            }
            b']' => {
                self.position += 1;
                Ok(Token::ArrayEnd)
            }
            b'<' => {
                if self.bytes.get(self.position + 1) == Some(&b'<') {
                    self.position += 2;
                    Ok(Token::DictStart)
                } else {
                    self.hex_string()
                }
            }
            b'>' => {
                if self.bytes.get(self.position + 1) == Some(&b'>') {
                    self.position += 2;
                    Ok(Token::DictEnd)
                } else {
                    Err(LexError::Invalid)
                }
            }
            b'/' => self.name(),
            b'(' => self.literal_string(),
            b')' => Err(LexError::Invalid),
            b'+' | b'-' | b'.' | b'0'..=b'9' => self.number(),
            _ => self.operator(),
        }
    }

    fn skip_space(&mut self) {
        loop {
            match self.bytes.get(self.position) {
                Some(byte) if byte.is_ascii_whitespace() => self.position += 1,
                Some(b'%') => {
                    while let Some(byte) = self.bytes.get(self.position) {
                        self.position += 1;
                        if *byte == b'\n' || *byte == b'\r' {
                            break;
                        }
                    }
                }
                _ => break,
            }
        }
    }

    fn number(&mut self) -> Result<Token, LexError> {
        let start = self.position;
        let mut is_real = false;
        while let Some(byte) = self.bytes.get(self.position) {
            if byte.is_ascii_digit() || *byte == b'+' || *byte == b'-' {
                self.position += 1;
            } else if *byte == b'.' {
                is_real = true;
                self.position += 1;
            } else {
                break;
            }
        }
        let slice = self
            .bytes
            .get(start..self.position)
            .ok_or(LexError::Truncated)?;
        let text = std::str::from_utf8(slice).map_err(|_| LexError::Invalid)?;
        if is_real {
            text.parse::<f64>()
                .map(Token::Real)
                .map_err(|_| LexError::Invalid)
        } else {
            text.parse::<i64>()
                .map(Token::Integer)
                .map_err(|_| LexError::Invalid)
        }
    }

    fn name(&mut self) -> Result<Token, LexError> {
        self.position += 1;
        let mut out = Vec::new();
        while let Some(&byte) = self.bytes.get(self.position) {
            if is_delimiter(byte) || byte.is_ascii_whitespace() {
                break;
            }
            if byte == b'#' {
                let high = self
                    .bytes
                    .get(self.position + 1)
                    .and_then(|value| hex_value(*value));
                let low = self
                    .bytes
                    .get(self.position + 2)
                    .and_then(|value| hex_value(*value));
                match (high, low) {
                    (Some(high), Some(low)) => {
                        out.push(high * 16 + low);
                        self.position += 3;
                        continue;
                    }
                    _ => return Err(LexError::Invalid),
                }
            }
            out.push(byte);
            self.position += 1;
        }
        String::from_utf8(out)
            .map(Token::Name)
            .map_err(|_| LexError::Invalid)
    }

    fn literal_string(&mut self) -> Result<Token, LexError> {
        self.position += 1;
        let mut out = Vec::new();
        let mut depth = 1usize;
        while let Some(&byte) = self.bytes.get(self.position) {
            self.position += 1;
            match byte {
                b'(' => {
                    depth += 1;
                    out.push(byte);
                }
                b')' => {
                    depth -= 1;
                    if depth == 0 {
                        return Ok(Token::LiteralString(out));
                    }
                    out.push(byte);
                }
                b'\\' => self.escape(&mut out)?,
                _ => out.push(byte),
            }
        }
        Err(LexError::Truncated)
    }

    fn escape(&mut self, out: &mut Vec<u8>) -> Result<(), LexError> {
        let Some(&byte) = self.bytes.get(self.position) else {
            return Err(LexError::Truncated);
        };
        self.position += 1;
        match byte {
            b'n' => out.push(b'\n'),
            b'r' => out.push(b'\r'),
            b't' => out.push(b'\t'),
            b'b' => out.push(0x08),
            b'f' => out.push(0x0C),
            b'(' | b')' | b'\\' => out.push(byte),
            b'\r' => {
                if self.bytes.get(self.position) == Some(&b'\n') {
                    self.position += 1;
                }
            }
            b'\n' => {}
            b'0'..=b'7' => {
                let mut value = byte - b'0';
                for _ in 0..2 {
                    match self.bytes.get(self.position) {
                        Some(next @ b'0'..=b'7') => {
                            value = value.saturating_mul(8).saturating_add(*next - b'0');
                            self.position += 1;
                        }
                        _ => break,
                    }
                }
                out.push(value);
            }
            _ => out.push(byte),
        }
        Ok(())
    }

    fn hex_string(&mut self) -> Result<Token, LexError> {
        self.position += 1;
        let mut digits = Vec::new();
        while let Some(&byte) = self.bytes.get(self.position) {
            self.position += 1;
            if byte == b'>' {
                if digits.len() % 2 == 1 {
                    digits.push(0);
                }
                let mut out = Vec::with_capacity(digits.len() / 2);
                for pair in digits.chunks(2) {
                    let high = hex_value(pair[0]).ok_or(LexError::Invalid)?;
                    let low = hex_value(pair[1]).ok_or(LexError::Invalid)?;
                    out.push(high * 16 + low);
                }
                return Ok(Token::HexString(out));
            }
            if byte.is_ascii_whitespace() {
                continue;
            }
            if hex_value(byte).is_some() {
                digits.push(byte);
            } else {
                return Err(LexError::Invalid);
            }
        }
        Err(LexError::Truncated)
    }

    fn operator(&mut self) -> Result<Token, LexError> {
        let start = self.position;
        while let Some(&byte) = self.bytes.get(self.position) {
            if is_delimiter(byte) || byte.is_ascii_whitespace() {
                break;
            }
            self.position += 1;
        }
        if start == self.position {
            return Err(LexError::Invalid);
        }
        let slice = self
            .bytes
            .get(start..self.position)
            .ok_or(LexError::Truncated)?;
        String::from_utf8(slice.to_vec())
            .map(Token::Operator)
            .map_err(|_| LexError::Invalid)
    }
}

fn is_delimiter(byte: u8) -> bool {
    matches!(
        byte,
        b'(' | b')' | b'<' | b'>' | b'[' | b']' | b'{' | b'}' | b'/' | b'%'
    )
}

fn hex_value(byte: u8) -> Option<u8> {
    (byte as char).to_digit(16).map(|value| value as u8)
}

#[cfg(test)]
fn lexer_probe() {
    let mut lexer = Lexer::new(b"1 0 R << /Type /Page >> (a\\)b) <48656c6c6f>");
    let mut tokens = Vec::new();
    while let Ok(token) = lexer.next_token() {
        let done = token == Token::Eof;
        tokens.push(token);
        if done {
            break;
        }
    }
    assert!(tokens.contains(&Token::Integer(1)));
    assert!(tokens.contains(&Token::Operator("R".to_owned())));
    assert!(tokens.contains(&Token::DictStart));
    assert!(tokens.contains(&Token::LiteralString(b"a)b".to_vec())));
    assert!(tokens.contains(&Token::HexString(b"Hello".to_vec())));
}
