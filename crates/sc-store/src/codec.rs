//! 零依赖编解码：密封载荷 trait、字节布局与 `fnv1a64`。

use crate::registry::TableId;

const MAGIC: [u8; 4] = *b"SCST";
const FORMAT_VERSION: u8 = 1;
const MAX_PAYLOAD_BYTES: usize = 64 * 1024;

mod sealed {
    pub trait Sealed {}
}

/// 可编码载荷；外部无法实现（密封 trait）。
pub trait StorePayload: sealed::Sealed {
    /// 所属表。
    fn table(&self) -> TableId;
    /// 写入载荷字节。
    fn write_payload(&self, out: &mut Vec<u8>);
}

/// 编码为存储字节：魔数 + 版本 + 字段数 + 字段块。
pub fn encode(payload: &dyn StorePayload) -> Vec<u8> {
    let mut body = Vec::new();
    payload.write_payload(&mut body);
    let mut out = Vec::with_capacity(4 + 1 + 2 + body.len());
    out.extend_from_slice(&MAGIC);
    out.push(FORMAT_VERSION);
    out.extend_from_slice(&1u16.to_be_bytes());
    out.push(0);
    out.extend_from_slice(&(body.len() as u32).to_be_bytes());
    out.extend_from_slice(&body);
    out
}

/// 解码为载荷字节；失败返回 `None`，由调用方转 `CorruptRow`（错误码 `store.codec`）。
pub fn decode(_table: TableId, bytes: &[u8]) -> Option<Vec<u8>> {
    if bytes.len() < 12
        || bytes[..4] != MAGIC
        || bytes[4] != FORMAT_VERSION
        || bytes.len() > MAX_PAYLOAD_BYTES
    {
        return None;
    }
    let declared = u32::from_be_bytes(bytes[8..12].try_into().ok()?) as usize;
    if bytes.len() != 12 + declared {
        return None;
    }
    Some(bytes[12..].to_vec())
}

/// FNV-1a 64 位指纹（U-06）。
pub fn fnv1a64(bytes: &[u8]) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for byte in bytes {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

macro_rules! define_payload {
    ($name:ident, $table:expr) => {
        /// 载荷包装（骨架期仅承载原始字节）。
        pub struct $name(pub Vec<u8>);

        impl sealed::Sealed for $name {}

        impl StorePayload for $name {
            fn table(&self) -> TableId {
                $table
            }

            fn write_payload(&self, out: &mut Vec<u8>) {
                out.extend_from_slice(&self.0);
            }
        }
    };
}

define_payload!(KpPayload, TableId::Kp);
define_payload!(SourcePayload, TableId::Source);
define_payload!(NodePayload, TableId::Node);
define_payload!(EdgePayload, TableId::Edge);
define_payload!(LedgerPayload, TableId::CreditLedger);
define_payload!(BalancePayload, TableId::CreditBalance);
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_roundtrip_magic() {
        let payload = KpPayload(vec![1, 2, 3]);
        let bytes = encode(&payload);
        assert_eq!(decode(TableId::Kp, &bytes), Some(vec![1, 2, 3]));
    }

    #[test]
    fn test_decode_rejects_bad_magic() {
        assert_eq!(
            decode(TableId::Kp, b"XXXX\x01\x00\x01\x00\x00\x00\x00"),
            None
        );
    }

    #[test]
    fn test_decode_rejects_truncated() {
        assert_eq!(decode(TableId::Kp, &[1, 2, 3]), None);
    }

    #[test]
    fn test_fnv1a64_stable() {
        assert_eq!(fnv1a64(b""), 0xcbf2_9ce4_8422_2325);
        assert_eq!(fnv1a64(b"a"), 0xaf63_dc4c_8601_ec8c);
    }

    #[test]
    fn test_six_payload_impls() {
        assert_eq!(KpPayload(vec![]).table(), TableId::Kp);
        assert_eq!(SourcePayload(vec![]).table(), TableId::Source);
        assert_eq!(NodePayload(vec![]).table(), TableId::Node);
        assert_eq!(EdgePayload(vec![]).table(), TableId::Edge);
        assert_eq!(LedgerPayload(vec![]).table(), TableId::CreditLedger);
        assert_eq!(BalancePayload(vec![]).table(), TableId::CreditBalance);
    }
}
