//! ULID 零依赖实现：Crockford Base32 编解码、128 位值类型与单调生成器。
//!
//! 时间与随机数由调用方注入，本模块不读取时钟、不访问熵源（Q-10 / SC-E-54）。

use crate::error::{DomainError, InvalidIdKind};

/// ULID 文本长度（26 个 ASCII 字符）。
pub const ULID_TEXT_LEN: usize = 26;

/// Crockford Base32 字符表（缺 `I`/`L`/`O`/`U`）。
pub const CROCKFORD_ALPHABET: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";

/// 48 位时间戳上限（`2^48 - 1`）。
pub const ULID_TIMESTAMP_MAX: u64 = 0x0000_FFFF_FFFF_FFFF;

const ULID_RANDOM_BITS: u32 = 80;
const ULID_RANDOM_MAX: u128 = (1u128 << ULID_RANDOM_BITS) - 1;
const ULID_TEXT_SHIFT_BASE: usize = 125;

/// 128 位 ULID 值；不派生 `Default`，避免与"实体 ID 禁 Nil"混淆。
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Ulid {
    value: u128,
}

impl Ulid {
    /// Nil 值（全 0，文本为 26 个 `0`）。
    pub const NIL: Ulid = Ulid { value: 0 };

    /// 从原始 128 位整数构造。
    pub const fn from_u128(value: u128) -> Ulid {
        Ulid { value }
    }

    /// 取原始 128 位整数。
    pub const fn to_u128(self) -> u128 {
        self.value
    }

    /// 是否为 Nil。
    pub const fn is_nil(self) -> bool {
        self.value == 0
    }

    /// 取高 48 位时间戳。
    pub const fn timestamp_ms(self) -> u64 {
        (self.value >> ULID_RANDOM_BITS) as u64
    }

    /// 取低 80 位随机数。
    pub const fn randomness(self) -> u128 {
        self.value & ULID_RANDOM_MAX
    }

    /// 用外部注入的时间戳与随机值编码。
    pub fn from_parts(timestamp_ms: u64, randomness: [u8; 10]) -> Result<Ulid, DomainError> {
        if timestamp_ms > ULID_TIMESTAMP_MAX {
            return Err(DomainError::InvalidId {
                kind: InvalidIdKind::TimestampOverflow {
                    injected_ms: timestamp_ms,
                },
            });
        }
        let random = randomness_to_u128(randomness);
        Ok(Ulid {
            value: ((timestamp_ms as u128) << ULID_RANDOM_BITS) | random,
        })
    }

    /// 解析 26 字符文本；大小写混合可接受。
    pub fn parse(text: &str) -> Result<Ulid, DomainError> {
        if text.len() != ULID_TEXT_LEN {
            return Err(DomainError::InvalidId {
                kind: InvalidIdKind::Length { actual: text.len() },
            });
        }
        let mut digits = [0u8; ULID_TEXT_LEN];
        for (position, byte) in text.as_bytes().iter().enumerate() {
            match decode_digit(*byte) {
                Some(digit) => digits[position] = digit,
                None => {
                    return Err(DomainError::InvalidId {
                        kind: InvalidIdKind::Charset { position },
                    });
                }
            }
        }
        let first = digits[0];
        if first > 7 {
            return Err(DomainError::InvalidId {
                kind: InvalidIdKind::Overflow {
                    first_char: text.chars().next().unwrap_or('0'),
                },
            });
        }
        let mut value = (first as u128) << ULID_TEXT_SHIFT_BASE;
        for (index, digit) in digits.iter().enumerate().skip(1) {
            let shift = ULID_TEXT_SHIFT_BASE - 5 * index;
            value |= (*digit as u128) << shift;
        }
        Ok(Ulid { value })
    }

    /// 输出 26 个 ASCII 大写字符。
    pub fn to_text(self) -> String {
        let mut out = String::with_capacity(ULID_TEXT_LEN);
        for index in 0..ULID_TEXT_LEN {
            let shift = ULID_TEXT_SHIFT_BASE - 5 * index;
            let digit = ((self.value >> shift) & 0x1F) as usize;
            out.push(CROCKFORD_ALPHABET[digit] as char);
        }
        out
    }
}

impl core::fmt::Display for Ulid {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        formatter.write_str(&self.to_text())
    }
}

impl core::fmt::Debug for Ulid {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        core::fmt::Display::fmt(self, formatter)
    }
}

impl core::str::FromStr for Ulid {
    type Err = DomainError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        Ulid::parse(text)
    }
}

/// 单调 ULID 生成器；状态由调用方持有。
#[derive(Clone, Debug)]
pub struct UlidGenerator {
    last_ms: Option<u64>,
    last_random: u128,
}

impl UlidGenerator {
    /// 创建尚未发出任何值的生成器。
    pub const fn new() -> UlidGenerator {
        UlidGenerator {
            last_ms: None,
            last_random: 0,
        }
    }

    /// 已发出的最大毫秒时间戳。
    pub fn last_timestamp_ms(&self) -> Option<u64> {
        self.last_ms
    }

    /// 同毫秒内严格递增地生成 ULID。
    pub fn generate(
        &mut self,
        timestamp_ms: u64,
        randomness: [u8; 10],
    ) -> Result<Ulid, DomainError> {
        if timestamp_ms > ULID_TIMESTAMP_MAX {
            return Err(DomainError::InvalidId {
                kind: InvalidIdKind::TimestampOverflow {
                    injected_ms: timestamp_ms,
                },
            });
        }
        let random = randomness_to_u128(randomness);
        let Some(last_ms) = self.last_ms else {
            self.last_ms = Some(timestamp_ms);
            self.last_random = random;
            return Ok(Ulid {
                value: ((timestamp_ms as u128) << ULID_RANDOM_BITS) | random,
            });
        };
        if timestamp_ms < last_ms {
            return Err(DomainError::ClockWentBackwards {
                last_ms,
                injected_ms: timestamp_ms,
            });
        }
        if timestamp_ms > last_ms {
            self.last_ms = Some(timestamp_ms);
            self.last_random = random;
            return Ok(Ulid {
                value: ((timestamp_ms as u128) << ULID_RANDOM_BITS) | random,
            });
        }
        if self.last_random == ULID_RANDOM_MAX {
            let next_ms = last_ms + 1;
            if next_ms > ULID_TIMESTAMP_MAX {
                return Err(DomainError::InvalidId {
                    kind: InvalidIdKind::TimestampOverflow {
                        injected_ms: last_ms,
                    },
                });
            }
            self.last_ms = Some(next_ms);
            self.last_random = random;
            return Ok(Ulid {
                value: ((next_ms as u128) << ULID_RANDOM_BITS) | random,
            });
        }
        let next_random = random.max(self.last_random + 1);
        self.last_random = next_random;
        Ok(Ulid {
            value: ((last_ms as u128) << ULID_RANDOM_BITS) | next_random,
        })
    }
}

impl Default for UlidGenerator {
    fn default() -> Self {
        Self::new()
    }
}

const fn randomness_to_u128(randomness: [u8; 10]) -> u128 {
    let mut value = 0u128;
    let mut index = 0;
    while index < 10 {
        value = (value << 8) | (randomness[index] as u128);
        index += 1;
    }
    value
}

const fn decode_digit(byte: u8) -> Option<u8> {
    let upper = if byte >= b'a' && byte <= b'z' {
        byte - (b'a' - b'A')
    } else {
        byte
    };
    let mut index = 0;
    while index < CROCKFORD_ALPHABET.len() {
        if CROCKFORD_ALPHABET[index] == upper {
            return Some(index as u8);
        }
        index += 1;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn timestamp_zero_is_nil_text() {
        let value = Ulid::from_parts(0, [0u8; 10]).expect("valid");
        assert_eq!(value, Ulid::NIL);
        assert_eq!(value.to_text(), "0".repeat(ULID_TEXT_LEN));
    }

    #[test]
    fn timestamp_max_roundtrip() {
        let value = Ulid::from_parts(ULID_TIMESTAMP_MAX, [0u8; 10]).expect("valid");
        assert_eq!(value.timestamp_ms(), ULID_TIMESTAMP_MAX);
        assert_eq!(Ulid::parse(&value.to_text()).expect("roundtrip"), value);
    }

    #[test]
    fn randomness_all_ff_roundtrip() {
        let value = Ulid::from_parts(1, [0xFF; 10]).expect("valid");
        assert_eq!(value.randomness(), ULID_RANDOM_MAX);
        assert_eq!(Ulid::parse(&value.to_text()).expect("roundtrip"), value);
    }

    #[test]
    fn first_char_at_max_timestamp_is_seven() {
        let value = Ulid::from_parts(ULID_TIMESTAMP_MAX, [0xFF; 10]).expect("valid");
        assert_eq!(value.to_text().as_bytes()[0], b'7');
    }
}
