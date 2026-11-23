#![allow(dead_code)]
//! 只读 ZIP：EOCD、central directory、local header、stored/deflate 与包安全限额。
//!
//! 不落盘、不写临时文件；解压累计复检防伪造 `uncompressed_size`。

use std::collections::BTreeMap;
use std::io::Read;

use flate2::read::DeflateDecoder;

use crate::api::ParseOptions;

/// ZIP 错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ZipError {
    /// 结构损坏或截断。
    Corrupt,
    /// 超过包安全限额。
    TooLarge,
    /// 压缩方法不支持。
    Unsupported,
}

/// 中央目录条目。
#[derive(Debug, Clone, Copy)]
pub(crate) struct Entry {
    method: u16,
    compressed_size: usize,
    uncompressed_size: usize,
    local_offset: usize,
}

/// 只读包。
#[derive(Debug, Clone, Default)]
pub(crate) struct Zip {
    entries: BTreeMap<String, Entry>,
}

impl Zip {
    /// 条目是否存在。
    pub(crate) fn contains(&self, name: &str) -> bool {
        self.entries.contains_key(name)
    }

    /// 条目名列表。
    pub(crate) fn names(&self) -> Vec<String> {
        self.entries.keys().cloned().collect()
    }

    /// 解压单条目；`running` 为累计输出字节数。
    pub(crate) fn read(
        &self,
        bytes: &[u8],
        name: &str,
        running: &mut u64,
        options: &ParseOptions,
    ) -> Result<Vec<u8>, ZipError> {
        let entry = self.entries.get(name).ok_or(ZipError::Corrupt)?;
        let local = entry.local_offset;
        if bytes.get(local..local + 4) != Some(b"PK\x03\x04") {
            return Err(ZipError::Corrupt);
        }
        let name_len = u16_at(bytes, local + 26)? as usize;
        let extra_len = u16_at(bytes, local + 28)? as usize;
        let start = local
            .checked_add(30)
            .and_then(|value| value.checked_add(name_len))
            .and_then(|value| value.checked_add(extra_len))
            .ok_or(ZipError::Corrupt)?;
        let end = start
            .checked_add(entry.compressed_size)
            .ok_or(ZipError::Corrupt)?;
        let data = bytes.get(start..end).ok_or(ZipError::Corrupt)?;
        let mut output = match entry.method {
            0 => {
                if entry.compressed_size != entry.uncompressed_size {
                    return Err(ZipError::Corrupt);
                }
                data.to_vec()
            }
            8 => inflate(data, entry.uncompressed_size, options)?,
            _ => return Err(ZipError::Unsupported),
        };
        if output.len() > entry.uncompressed_size.max(1)
            && entry.uncompressed_size != 0
            && output.len() > entry.uncompressed_size
        {
            return Err(ZipError::TooLarge);
        }
        *running = running
            .checked_add(output.len() as u64)
            .ok_or(ZipError::TooLarge)?;
        if *running > options.max_docx_uncompressed_bytes {
            return Err(ZipError::TooLarge);
        }
        if output.len() > 16 * 1024 * 1024 {
            output.truncate(16 * 1024 * 1024);
        }
        Ok(output)
    }
}

/// 解析中央目录并做预检；超限时不解压任何条目。
pub(crate) fn open(bytes: &[u8], options: &ParseOptions) -> Result<Zip, ZipError> {
    let eocd = find_eocd(bytes).ok_or(ZipError::Corrupt)?;
    let count = u16_at(bytes, eocd + 10)? as usize;
    let cd_size = u32_at(bytes, eocd + 12)? as usize;
    let cd_offset = u32_at(bytes, eocd + 16)? as usize;
    if count > options.max_docx_entries {
        return Err(ZipError::TooLarge);
    }
    let cd_end = cd_offset
        .checked_add(cd_size)
        .ok_or(ZipError::Corrupt)?
        .min(bytes.len());
    let mut entries = BTreeMap::new();
    let mut cursor = cd_offset;
    let mut total_uncompressed = 0u64;
    while cursor + 46 <= cd_end {
        if bytes.get(cursor..cursor + 4) != Some(b"PK\x01\x02") {
            break;
        }
        let method = u16_at(bytes, cursor + 10)?;
        let compressed_size = u32_at(bytes, cursor + 20)? as usize;
        let uncompressed_size = u32_at(bytes, cursor + 24)? as usize;
        let name_len = u16_at(bytes, cursor + 28)? as usize;
        let extra_len = u16_at(bytes, cursor + 30)? as usize;
        let comment_len = u16_at(bytes, cursor + 32)? as usize;
        let local_offset = u32_at(bytes, cursor + 42)? as usize;
        let name_start = cursor + 46;
        let name_end = name_start.checked_add(name_len).ok_or(ZipError::Corrupt)?;
        let name = bytes
            .get(name_start..name_end)
            .and_then(|slice| std::str::from_utf8(slice).ok())
            .ok_or(ZipError::Corrupt)?
            .to_owned();
        total_uncompressed = total_uncompressed
            .checked_add(uncompressed_size as u64)
            .ok_or(ZipError::TooLarge)?;
        if total_uncompressed > options.max_docx_uncompressed_bytes {
            return Err(ZipError::TooLarge);
        }
        let ratio = uncompressed_size as u64 / (compressed_size.max(1) as u64);
        if ratio > u64::from(options.max_docx_compression_ratio) {
            return Err(ZipError::TooLarge);
        }
        entries.insert(
            name,
            Entry {
                method,
                compressed_size,
                uncompressed_size,
                local_offset,
            },
        );
        cursor = name_end
            .checked_add(extra_len)
            .and_then(|value| value.checked_add(comment_len))
            .ok_or(ZipError::Corrupt)?;
    }
    if entries.len() > options.max_docx_entries {
        return Err(ZipError::TooLarge);
    }
    Ok(Zip { entries })
}

fn inflate(data: &[u8], expected: usize, options: &ParseOptions) -> Result<Vec<u8>, ZipError> {
    let limit = expected
        .max(1)
        .min(options.max_docx_uncompressed_bytes as usize)
        .saturating_add(1);
    let mut decoder = DeflateDecoder::new(data).take(limit as u64);
    let mut output = Vec::new();
    decoder
        .read_to_end(&mut output)
        .map_err(|_| ZipError::Corrupt)?;
    if output.len() > expected && expected != 0 {
        return Err(ZipError::TooLarge);
    }
    Ok(output)
}

fn find_eocd(bytes: &[u8]) -> Option<usize> {
    let start = bytes.len().saturating_sub(65_536);
    bytes
        .get(start..)?
        .windows(4)
        .rposition(|window| window == b"PK\x05\x06")
        .map(|position| start + position)
}

fn u16_at(bytes: &[u8], offset: usize) -> Result<u16, ZipError> {
    let slice = bytes.get(offset..offset + 2).ok_or(ZipError::Corrupt)?;
    Ok(u16::from_le_bytes([slice[0], slice[1]]))
}

fn u32_at(bytes: &[u8], offset: usize) -> Result<u32, ZipError> {
    let slice = bytes.get(offset..offset + 4).ok_or(ZipError::Corrupt)?;
    Ok(u32::from_le_bytes([slice[0], slice[1], slice[2], slice[3]]))
}
