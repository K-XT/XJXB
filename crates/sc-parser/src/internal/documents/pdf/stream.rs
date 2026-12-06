#![allow(dead_code)]
//! PDF 流解码与标准安全处理器原语（自建、纯安全 Rust）。
//!
//! 只提供解密方向；密钥与中间值不离开本模块的返回值，不写日志。

use std::io::Read;

use flate2::read::ZlibDecoder;

/// 单流解码上限。
pub(crate) const MAX_STREAM_BYTES: usize = 16 * 1024 * 1024;

/// 流错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum StreamError {
    /// 超过单流上限。
    TooLarge,
    /// 编码/填充非法。
    Invalid,
}

/// 按 PDF Filter 链解码（先列先解）。
pub(crate) fn decode_filters(data: &[u8], filters: &[String]) -> Result<Vec<u8>, StreamError> {
    let mut current = data.to_vec();
    for filter in filters {
        current = match filter.as_str() {
            "FlateDecode" | "Fl" => inflate(&current)?,
            "ASCIIHexDecode" | "AHx" => ascii_hex(&current)?,
            "ASCII85Decode" | "A85" => ascii85(&current)?,
            _ => return Err(StreamError::Invalid),
        };
        if current.len() > MAX_STREAM_BYTES {
            return Err(StreamError::TooLarge);
        }
    }
    Ok(current)
}

fn inflate(data: &[u8]) -> Result<Vec<u8>, StreamError> {
    let mut decoder = ZlibDecoder::new(data).take(MAX_STREAM_BYTES as u64 + 1);
    let mut out = Vec::new();
    decoder
        .read_to_end(&mut out)
        .map_err(|_| StreamError::Invalid)?;
    if out.len() > MAX_STREAM_BYTES {
        return Err(StreamError::TooLarge);
    }
    Ok(out)
}

fn ascii_hex(data: &[u8]) -> Result<Vec<u8>, StreamError> {
    let mut digits = Vec::new();
    for byte in data {
        if *byte == b'>' {
            break;
        }
        if byte.is_ascii_whitespace() {
            continue;
        }
        let value = (*byte as char).to_digit(16).ok_or(StreamError::Invalid)?;
        digits.push(value as u8);
    }
    if digits.len() % 2 == 1 {
        digits.push(0);
    }
    let mut out = Vec::with_capacity(digits.len() / 2);
    for pair in digits.chunks(2) {
        out.push(pair[0] * 16 + pair[1]);
    }
    Ok(out)
}

fn ascii85(data: &[u8]) -> Result<Vec<u8>, StreamError> {
    let mut out = Vec::new();
    let mut group = [0u8; 5];
    let mut count = 0usize;
    let mut index = 0usize;
    if data.get(0..2) == Some(b"<~") {
        index = 2;
    }
    while let Some(&byte) = data.get(index) {
        index += 1;
        if byte == b'~' {
            break;
        }
        if byte.is_ascii_whitespace() {
            continue;
        }
        if byte == b'z' && count == 0 {
            out.extend_from_slice(&[0, 0, 0, 0]);
            continue;
        }
        if !(b'!'..=b'u').contains(&byte) {
            return Err(StreamError::Invalid);
        }
        group[count] = byte - b'!';
        count += 1;
        if count == 5 {
            let value = group.iter().fold(0u32, |value, digit| {
                value.saturating_mul(85).saturating_add(u32::from(*digit))
            });
            out.extend_from_slice(&value.to_be_bytes());
            count = 0;
        }
    }
    if count > 1 {
        let original = count;
        while count < 5 {
            group[count] = 84;
            count += 1;
        }
        let value = group.iter().fold(0u32, |value, digit| {
            value.saturating_mul(85).saturating_add(u32::from(*digit))
        });
        let bytes = value.to_be_bytes();
        out.extend_from_slice(&bytes[..original - 1]);
    }
    Ok(out)
}

/// MD5（RFC 1321）。
pub(crate) fn md5(input: &[u8]) -> [u8; 16] {
    const SHIFT: [u32; 64] = [
        7, 12, 17, 22, 7, 12, 17, 22, 7, 12, 17, 22, 7, 12, 17, 22, 5, 9, 14, 20, 5, 9, 14, 20, 5,
        9, 14, 20, 5, 9, 14, 20, 4, 11, 16, 23, 4, 11, 16, 23, 4, 11, 16, 23, 4, 11, 16, 23, 6, 10,
        15, 21, 6, 10, 15, 21, 6, 10, 15, 21, 6, 10, 15, 21,
    ];
    const TABLE: [u32; 64] = [
        0xd76aa478, 0xe8c7b756, 0x242070db, 0xc1bdceee, 0xf57c0faf, 0x4787c62a, 0xa8304613,
        0xfd469501, 0x698098d8, 0x8b44f7af, 0xffff5bb1, 0x895cd7be, 0x6b901122, 0xfd987193,
        0xa679438e, 0x49b40821, 0xf61e2562, 0xc040b340, 0x265e5a51, 0xe9b6c7aa, 0xd62f105d,
        0x02441453, 0xd8a1e681, 0xe7d3fbc8, 0x21e1cde6, 0xc33707d6, 0xf4d50d87, 0x455a14ed,
        0xa9e3e905, 0xfcefa3f8, 0x676f02d9, 0x8d2a4c8a, 0xfffa3942, 0x8771f681, 0x6d9d6122,
        0xfde5380c, 0xa4beea44, 0x4bdecfa9, 0xf6bb4b60, 0xbebfbc70, 0x289b7ec6, 0xeaa127fa,
        0xd4ef3085, 0x04881d05, 0xd9d4d039, 0xe6db99e5, 0x1fa27cf8, 0xc4ac5665, 0xf4292244,
        0x432aff97, 0xab9423a7, 0xfc93a039, 0x655b59c3, 0x8f0ccc92, 0xffeff47d, 0x85845dd1,
        0x6fa87e4f, 0xfe2ce6e0, 0xa3014314, 0x4e0811a1, 0xf7537e82, 0xbd3af235, 0x2ad7d2bb,
        0xeb86d391,
    ];
    let mut state = [0x67452301u32, 0xefcdab89, 0x98badcfe, 0x10325476];
    let mut message = input.to_vec();
    let bits = (input.len() as u64).wrapping_mul(8);
    message.push(0x80);
    while message.len() % 64 != 56 {
        message.push(0);
    }
    message.extend_from_slice(&bits.to_le_bytes());
    for block in message.as_chunks::<64>().0 {
        let mut words = [0u32; 16];
        for (index, word) in words.iter_mut().enumerate() {
            let start = index * 4;
            *word = u32::from_le_bytes([
                block[start],
                block[start + 1],
                block[start + 2],
                block[start + 3],
            ]);
        }
        let (mut a, mut b, mut c, mut d) = (state[0], state[1], state[2], state[3]);
        for round in 0..64 {
            let (function, index) = match round {
                0..=15 => ((b & c) | (!b & d), round),
                16..=31 => ((d & b) | (!d & c), (5 * round + 1) % 16),
                32..=47 => (b ^ c ^ d, (3 * round + 5) % 16),
                _ => (c ^ (b | !d), (7 * round) % 16),
            };
            let temp = d;
            d = c;
            c = b;
            b = b.wrapping_add(
                a.wrapping_add(function)
                    .wrapping_add(TABLE[round])
                    .wrapping_add(words[index])
                    .rotate_left(SHIFT[round]),
            );
            a = temp;
        }
        state[0] = state[0].wrapping_add(a);
        state[1] = state[1].wrapping_add(b);
        state[2] = state[2].wrapping_add(c);
        state[3] = state[3].wrapping_add(d);
    }
    let mut out = [0u8; 16];
    for (index, word) in state.iter().enumerate() {
        out[index * 4..index * 4 + 4].copy_from_slice(&word.to_le_bytes());
    }
    out
}

const SHA256_K: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

/// SHA-256（FIPS 180-4）。
#[allow(clippy::needless_range_loop)]
pub(crate) fn sha256(input: &[u8]) -> [u8; 32] {
    let mut state = [
        0x6a09e667u32,
        0xbb67ae85,
        0x3c6ef372,
        0xa54ff53a,
        0x510e527f,
        0x9b05688c,
        0x1f83d9ab,
        0x5be0cd19,
    ];
    let mut message = input.to_vec();
    let bits = (input.len() as u64).wrapping_mul(8);
    message.push(0x80);
    while message.len() % 64 != 56 {
        message.push(0);
    }
    message.extend_from_slice(&bits.to_be_bytes());
    for block in message.as_chunks::<64>().0 {
        let mut words = [0u32; 64];
        for index in 0..16 {
            let start = index * 4;
            words[index] = u32::from_be_bytes([
                block[start],
                block[start + 1],
                block[start + 2],
                block[start + 3],
            ]);
        }
        for index in 16..64 {
            let s0 = words[index - 15].rotate_right(7)
                ^ words[index - 15].rotate_right(18)
                ^ (words[index - 15] >> 3);
            let s1 = words[index - 2].rotate_right(17)
                ^ words[index - 2].rotate_right(19)
                ^ (words[index - 2] >> 10);
            words[index] = words[index - 16]
                .wrapping_add(s0)
                .wrapping_add(words[index - 7])
                .wrapping_add(s1);
        }
        let mut working = state;
        for index in 0..64 {
            let s1 = working[4].rotate_right(6)
                ^ working[4].rotate_right(11)
                ^ working[4].rotate_right(25);
            let choice = (working[4] & working[5]) ^ (!working[4] & working[6]);
            let temp1 = working[7]
                .wrapping_add(s1)
                .wrapping_add(choice)
                .wrapping_add(SHA256_K[index])
                .wrapping_add(words[index]);
            let s0 = working[0].rotate_right(2)
                ^ working[0].rotate_right(13)
                ^ working[0].rotate_right(22);
            let majority =
                (working[0] & working[1]) ^ (working[0] & working[2]) ^ (working[1] & working[2]);
            let temp2 = s0.wrapping_add(majority);
            working[7] = working[6];
            working[6] = working[5];
            working[5] = working[4];
            working[4] = working[3].wrapping_add(temp1);
            working[3] = working[2];
            working[2] = working[1];
            working[1] = working[0];
            working[0] = temp1.wrapping_add(temp2);
        }
        for index in 0..8 {
            state[index] = state[index].wrapping_add(working[index]);
        }
    }
    let mut out = [0u8; 32];
    for (index, word) in state.iter().enumerate() {
        out[index * 4..index * 4 + 4].copy_from_slice(&word.to_be_bytes());
    }
    out
}

/// SHA-384（SHA-512 截断 48 字节）。
pub(crate) fn sha384(input: &[u8]) -> [u8; 48] {
    let full = digest512(input, &SHA384_IV);
    let mut out = [0u8; 48];
    out.copy_from_slice(&full[..48]);
    out
}

/// SHA-512（FIPS 180-4）。
pub(crate) fn sha512(input: &[u8]) -> [u8; 64] {
    digest512(input, &SHA512_IV)
}

const SHA512_IV: [u64; 8] = [
    0x6a09e667f3bcc908,
    0xbb67ae8584caa73b,
    0x3c6ef372fe94f82b,
    0xa54ff53a5f1d36f1,
    0x510e527fade682d1,
    0x9b05688c2b3e6c1f,
    0x1f83d9abfb41bd6b,
    0x5be0cd19137e2179,
];

const SHA384_IV: [u64; 8] = [
    0xcbbb9d5dc1059ed8,
    0x629a292a367cd507,
    0x9159015a3070dd17,
    0x152fecd8f70e5939,
    0x67332667ffc00b31,
    0x8eb44a8768581511,
    0xdb0c2e0d64f98fa7,
    0x47b5481dbefa4fa4,
];

const SHA512_K_HEX: &str = "428a2f98d728ae22,7137449123ef65cd,b5c0fbcfec4d3b2f,e9b5dba58189dbbc,3956c25bf348b538,59f111f1b605d019,923f82a4af194f9b,ab1c5ed5da6d8118,d807aa98a3030242,12835b0145706fbe,243185be4ee4b28c,550c7dc3d5ffb4e2,72be5d74f27b896f,80deb1fe3b1696b1,9bdc06a725c71235,c19bf174cf692694,e49b69c19ef14ad2,efbe4786384f25e3,0fc19dc68b8cd5b5,240ca1cc77ac9c65,2de92c6f592b0275,4a7484aa6ea6e483,5cb0a9dcbd41fbd4,76f988da831153b5,983e5152ee66dfab,a831c66d2db43210,b00327c898fb213f,bf597fc7beef0ee4,c6e00bf33da88fc2,d5a79147930aa725,06ca6351e003826f,142929670a0e6e70,27b70a8546d22ffc,2e1b21385c26c926,4d2c6dfc5ac42aed,53380d139d95b3df,650a73548baf63de,766a0abb3c77b2a8,81c2c92e47edaee6,92722c851482353b,a2bfe8a14cf10364,a81a664bbc423001,c24b8b70d0f89791,c76c51a30654be30,d192e819d6ef5218,d69906245565a910,f40e35855771202a,106aa07032bbd1b8,19a4c116b8d2d0c8,1e376c085141ab53,2748774cdf8eeb99,34b0bcb5e19b48a8,391c0cb3c5c95a63,4ed8aa4ae3418acb,5b9cca4f7763e373,682e6ff3d6b2b8a3,748f82ee5defb2fc,78a5636f43172f60,84c87814a1f0ab72,8cc702081a6439ec,90befffa23631e28,a4506cebde82bde9,bef9a3f7b2c67915,c67178f2e372532b,ca273eceea26619c,d186b8c721c0c207,eada7dd6cde0eb1e,f57d4f7fee6ed178,06f067aa72176fba,0a637dc5a2c898a6,113f9804bef90dae,1b710b35131c471b,28db77f523047d84,32caab7b40c72493,3c9ebe0a15c9bebc,431d67c49c100d4c,4cc5d4becb3e42b6,597f299cfc657e2a,5fcb6fab3ad6faec,6c44198c4a475817";

#[allow(clippy::needless_range_loop)]
fn digest512(input: &[u8], iv: &[u64; 8]) -> [u8; 64] {
    let mut table = [0u64; 80];
    for (index, part) in SHA512_K_HEX.split(',').enumerate().take(80) {
        table[index] = u64::from_str_radix(part, 16).unwrap_or(0);
    }
    let mut state = *iv;
    let mut message = input.to_vec();
    let bits = (input.len() as u128).wrapping_mul(8);
    message.push(0x80);
    while message.len() % 128 != 112 {
        message.push(0);
    }
    message.extend_from_slice(&bits.to_be_bytes());
    for block in message.as_chunks::<128>().0 {
        let mut words = [0u64; 80];
        for index in 0..16 {
            let start = index * 8;
            let mut bytes = [0u8; 8];
            bytes.copy_from_slice(&block[start..start + 8]);
            words[index] = u64::from_be_bytes(bytes);
        }
        for index in 16..80 {
            let s0 = words[index - 15].rotate_right(1)
                ^ words[index - 15].rotate_right(8)
                ^ (words[index - 15] >> 7);
            let s1 = words[index - 2].rotate_right(19)
                ^ words[index - 2].rotate_right(61)
                ^ (words[index - 2] >> 6);
            words[index] = words[index - 16]
                .wrapping_add(s0)
                .wrapping_add(words[index - 7])
                .wrapping_add(s1);
        }
        let mut working = state;
        for index in 0..80 {
            let s1 = working[4].rotate_right(14)
                ^ working[4].rotate_right(18)
                ^ working[4].rotate_right(41);
            let choice = (working[4] & working[5]) ^ (!working[4] & working[6]);
            let temp1 = working[7]
                .wrapping_add(s1)
                .wrapping_add(choice)
                .wrapping_add(table[index])
                .wrapping_add(words[index]);
            let s0 = working[0].rotate_right(28)
                ^ working[0].rotate_right(34)
                ^ working[0].rotate_right(39);
            let majority =
                (working[0] & working[1]) ^ (working[0] & working[2]) ^ (working[1] & working[2]);
            let temp2 = s0.wrapping_add(majority);
            working[7] = working[6];
            working[6] = working[5];
            working[5] = working[4];
            working[4] = working[3].wrapping_add(temp1);
            working[3] = working[2];
            working[2] = working[1];
            working[1] = working[0];
            working[0] = temp1.wrapping_add(temp2);
        }
        for index in 0..8 {
            state[index] = state[index].wrapping_add(working[index]);
        }
    }
    let mut out = [0u8; 64];
    for (index, word) in state.iter().enumerate() {
        out[index * 8..index * 8 + 8].copy_from_slice(&word.to_be_bytes());
    }
    out
}

const PASSWORD_PAD: [u8; 32] = [
    0x28, 0xBF, 0x4E, 0x5E, 0x4E, 0x75, 0x8A, 0x41, 0x64, 0x00, 0x4E, 0x56, 0xFF, 0xFA, 0x01, 0x08,
    0x2E, 0x2E, 0x00, 0xB6, 0xD0, 0x68, 0x3E, 0x80, 0x2F, 0x0C, 0xA9, 0xFE, 0x64, 0x53, 0x69, 0x7A,
];

/// 覆盖写清零密钥材料。
pub(crate) fn zeroize(bytes: &mut [u8]) {
    for byte in bytes {
        *byte = 0;
    }
}

/// 常量时间字节比较（长度不等直接失败）。
pub(crate) fn constant_time_eq(left: &[u8], right: &[u8]) -> bool {
    if left.len() != right.len() {
        return false;
    }
    let mut difference = 0u8;
    for (a, b) in left.iter().zip(right) {
        difference |= a ^ b;
    }
    difference == 0
}

/// 派生 R2–R4 文件密钥（空用户密码，算法 2）。
pub(crate) fn derive_key_legacy(
    owner: &[u8],
    permissions: i64,
    id: &[u8],
    revision: i64,
    length: i64,
    encrypt_metadata: bool,
) -> Result<Vec<u8>, StreamError> {
    let mut data = PASSWORD_PAD.to_vec();
    data.extend_from_slice(owner);
    data.extend_from_slice(&(permissions as i32).to_le_bytes());
    data.extend_from_slice(id);
    if revision >= 4 && !encrypt_metadata {
        data.extend_from_slice(&[0xFF, 0xFF, 0xFF, 0xFF]);
    }
    let mut digest = md5(&data);
    let key_len = (length / 8).clamp(5, 16) as usize;
    if revision >= 3 {
        for _ in 0..50 {
            digest = md5(digest.get(..key_len).ok_or(StreamError::Invalid)?);
        }
    }
    Ok(digest.get(..key_len).ok_or(StreamError::Invalid)?.to_vec())
}

/// 校验 R2–R4 的空用户密码 `/U`。
pub(crate) fn check_user_legacy(key: &[u8], user: &[u8], revision: i64, id: &[u8]) -> bool {
    if revision == 2 {
        return user.len() >= 32 && constant_time_eq(&rc4(key, &PASSWORD_PAD), &user[..32]);
    }
    let mut data = PASSWORD_PAD.to_vec();
    data.extend_from_slice(id);
    let mut output = rc4(key, &md5(&data));
    for round in 1..=19u8 {
        let round_key: Vec<u8> = key.iter().map(|byte| byte ^ round).collect();
        output = rc4(&round_key, &output);
    }
    user.len() >= 16 && constant_time_eq(&output, &user[..16])
}

/// 校验 R5 空用户密码并解出文件密钥（算法 2.A）。
pub(crate) fn derive_key_r5(user: &[u8], encrypted_key: &[u8]) -> Result<Vec<u8>, StreamError> {
    if user.len() < 48 || encrypted_key.len() != 32 {
        return Err(StreamError::Invalid);
    }
    let validation_salt = user.get(32..40).ok_or(StreamError::Invalid)?;
    let key_salt = user.get(40..48).ok_or(StreamError::Invalid)?;
    if !constant_time_eq(&sha256(validation_salt), &user[..32]) {
        return Err(StreamError::Invalid);
    }
    let hash = sha256(key_salt);
    let file_key = sha256(&hash);
    let zero_iv = [0u8; 16];
    aes_cbc_decrypt_raw(&file_key, encrypted_key, &zero_iv)
}

/// 对象密钥；AES-256 直接复用文件密钥。
pub(crate) fn object_key(file_key: &[u8], number: u32, generation: u16, aes: bool) -> Vec<u8> {
    if file_key.len() == 32 {
        return file_key.to_vec();
    }
    let mut data = file_key.to_vec();
    let number_bytes = number.to_le_bytes();
    data.extend_from_slice(number_bytes.get(..3).unwrap_or(&number_bytes));
    data.extend_from_slice(&generation.to_le_bytes());
    if aes {
        data.extend_from_slice(b"sAlT");
    }
    let digest = md5(&data);
    let length = (file_key.len() + 5).min(16);
    digest.get(..length).unwrap_or(&digest).to_vec()
}

/// AES-128-CBC 原始加密（不补/去填充，hardened hash 用）。
pub(crate) fn aes_cbc_encrypt_raw(
    key: &[u8],
    data: &[u8],
    iv: &[u8],
) -> Result<Vec<u8>, StreamError> {
    if !data.len().is_multiple_of(16) || iv.len() != 16 || !matches!(key.len(), 16 | 32) {
        return Err(StreamError::Invalid);
    }
    let schedule = aes_expand(key);
    let mut previous = [0u8; 16];
    previous.copy_from_slice(iv);
    let mut out = Vec::with_capacity(data.len());
    for chunk in data.as_chunks::<16>().0 {
        let mut block = [0u8; 16];
        for index in 0..16 {
            block[index] = chunk[index] ^ previous[index];
        }
        let encrypted = aes_encrypt_block(&schedule, key.len() / 4 + 6, block);
        out.extend_from_slice(&encrypted);
        previous = encrypted;
    }
    Ok(out)
}

#[allow(clippy::needless_range_loop)]
fn aes_encrypt_block(rounds: &[[u8; 16]], nr: usize, block: [u8; 16]) -> [u8; 16] {
    let table = sbox();
    let mut state = block;
    add_round_key(&mut state, &rounds[0]);
    for round in 1..nr {
        for byte in &mut state {
            *byte = table[*byte as usize];
        }
        shift_rows(&mut state);
        mix_columns(&mut state);
        add_round_key(&mut state, &rounds[round]);
    }
    for byte in &mut state {
        *byte = table[*byte as usize];
    }
    shift_rows(&mut state);
    add_round_key(&mut state, &rounds[nr]);
    state
}

fn shift_rows(state: &mut [u8; 16]) {
    let copy = *state;
    for row in 1..4 {
        for column in 0..4 {
            state[row + 4 * column] = copy[row + 4 * ((column + row) % 4)];
        }
    }
}

fn mix_columns(state: &mut [u8; 16]) {
    for column in 0..4 {
        let index = column * 4;
        let a = [
            state[index],
            state[index + 1],
            state[index + 2],
            state[index + 3],
        ];
        state[index] = gf_mul(a[0], 2) ^ gf_mul(a[1], 3) ^ a[2] ^ a[3];
        state[index + 1] = a[0] ^ gf_mul(a[1], 2) ^ gf_mul(a[2], 3) ^ a[3];
        state[index + 2] = a[0] ^ a[1] ^ gf_mul(a[2], 2) ^ gf_mul(a[3], 3);
        state[index + 3] = gf_mul(a[0], 3) ^ a[1] ^ a[2] ^ gf_mul(a[3], 2);
    }
}

fn hardened_hash(salt: &[u8], user_key: &[u8]) -> Result<Vec<u8>, StreamError> {
    let mut key = sha256(salt).to_vec();
    let mut round = 0u32;
    loop {
        let mut data = Vec::with_capacity(key.len() + user_key.len());
        data.extend_from_slice(&key);
        data.extend_from_slice(user_key);
        let aes_key = key.get(..16).ok_or(StreamError::Invalid)?.to_vec();
        let iv = key.get(16..32).ok_or(StreamError::Invalid)?.to_vec();
        for _ in 0..64 {
            data = aes_cbc_encrypt_raw(&aes_key, &data, &iv)?;
        }
        let mut value = 0u128;
        for byte in data.get(..16).ok_or(StreamError::Invalid)? {
            value = (value << 8) | u128::from(*byte);
        }
        key = match value % 3 {
            0 => sha256(&data).to_vec(),
            1 => sha384(&data).to_vec(),
            _ => sha512(&data).to_vec(),
        };
        round += 1;
        let last = *data.last().ok_or(StreamError::Invalid)? as u32;
        if round >= 64 && last <= round.saturating_sub(32) {
            break;
        }
    }
    Ok(key.get(..32).ok_or(StreamError::Invalid)?.to_vec())
}

/// 校验 R6 空用户密码并解出文件密钥（算法 2.B）。
pub(crate) fn derive_key_r6(user: &[u8], encrypted_key: &[u8]) -> Result<Vec<u8>, StreamError> {
    if user.len() < 48 || encrypted_key.len() != 32 {
        return Err(StreamError::Invalid);
    }
    let validation_salt = user.get(32..40).ok_or(StreamError::Invalid)?;
    let key_salt = user.get(40..48).ok_or(StreamError::Invalid)?;
    let mut probe = user.get(..48).ok_or(StreamError::Invalid)?.to_vec();
    probe[..32].fill(0);
    if !constant_time_eq(&hardened_hash(validation_salt, &probe)?, &user[..32]) {
        return Err(StreamError::Invalid);
    }
    let intermediate = hardened_hash(key_salt, user)?;
    aes_cbc_decrypt_raw(&intermediate, encrypted_key, &[0u8; 16])
}

/// 生成 R6 的 `/U` 与 `/UE`（仅 fixture 生成使用，复用 hardened hash）。
pub(crate) fn r6_material(file_key: &[u8]) -> Result<(Vec<u8>, Vec<u8>), StreamError> {
    if file_key.len() != 32 {
        return Err(StreamError::Invalid);
    }
    let validation = [1u8, 2, 3, 4, 5, 6, 7, 8];
    let key_salt = [9u8, 10, 11, 12, 13, 14, 15, 16];
    let mut user = [0u8; 48];
    user[32..40].copy_from_slice(&validation);
    user[40..48].copy_from_slice(&key_salt);
    let hash = hardened_hash(&validation, &user)?;
    user[..32].copy_from_slice(hash.get(..32).ok_or(StreamError::Invalid)?);
    let intermediate = hardened_hash(&key_salt, &user)?;
    let encrypted = aes_cbc_encrypt_raw(&intermediate, file_key, &[0u8; 16])?;
    Ok((user.to_vec(), encrypted))
}

/// 加密方法。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CryptMethod {
    /// 原样。
    Identity,
    /// RC4。
    Rc4,
    /// AES-128-CBC。
    Aes128,
    /// AES-256-CBC。
    Aes256,
}

/// 解密字符串/流字节（AES 的前 16 字节为 IV）。
pub(crate) fn decrypt_bytes(
    method: CryptMethod,
    key: &[u8],
    data: &[u8],
) -> Result<Vec<u8>, StreamError> {
    match method {
        CryptMethod::Identity => Ok(data.to_vec()),
        CryptMethod::Rc4 => Ok(rc4(key, data)),
        CryptMethod::Aes128 | CryptMethod::Aes256 => {
            if data.len() < 16 {
                return Err(StreamError::Invalid);
            }
            let (iv, body) = data.split_at(16);
            aes_cbc_decrypt(key, body, iv)
        }
    }
}

/// RC4 流加密（解密同构）。
pub(crate) fn rc4(key: &[u8], data: &[u8]) -> Vec<u8> {
    if key.is_empty() {
        return Vec::new();
    }
    let mut s: [u8; 256] = [0; 256];
    for (index, value) in s.iter_mut().enumerate() {
        *value = index as u8;
    }
    let mut j = 0usize;
    for index in 0..256 {
        j = (j + s[index] as usize + key[index % key.len().max(1)] as usize) & 0xFF;
        s.swap(index, j);
    }
    let mut out = Vec::with_capacity(data.len());
    let (mut i, mut j) = (0usize, 0usize);
    for byte in data {
        i = (i + 1) & 0xFF;
        j = (j + s[i] as usize) & 0xFF;
        s.swap(i, j);
        let k = s[(s[i] as usize + s[j] as usize) & 0xFF];
        out.push(byte ^ k);
    }
    out
}

/// AES-CBC 解密（128/256），PKCS#7 去填充。
pub(crate) fn aes_cbc_decrypt(key: &[u8], data: &[u8], iv: &[u8]) -> Result<Vec<u8>, StreamError> {
    let mut out = aes_cbc_decrypt_raw(key, data, iv)?;
    let pad = *out.last().ok_or(StreamError::Invalid)? as usize;
    if pad == 0 || pad > 16 || pad > out.len() {
        return Err(StreamError::Invalid);
    }
    if !out[out.len() - pad..]
        .iter()
        .all(|byte| *byte as usize == pad)
    {
        return Err(StreamError::Invalid);
    }
    out.truncate(out.len() - pad);
    Ok(out)
}

/// AES-CBC 原始解密（不去填充，KAT 用）。
pub(crate) fn aes_cbc_decrypt_raw(
    key: &[u8],
    data: &[u8],
    iv: &[u8],
) -> Result<Vec<u8>, StreamError> {
    if !data.len().is_multiple_of(16) || iv.len() != 16 || !matches!(key.len(), 16 | 32) {
        return Err(StreamError::Invalid);
    }
    let schedule = aes_expand(key);
    let mut previous = [0u8; 16];
    previous.copy_from_slice(iv);
    let mut out = Vec::with_capacity(data.len());
    for chunk in data.as_chunks::<16>().0 {
        let mut block = [0u8; 16];
        block.copy_from_slice(chunk);
        let decrypted = aes_decrypt_block(&schedule, key.len() / 4 + 6, block);
        for index in 0..16 {
            out.push(decrypted[index] ^ previous[index]);
        }
        previous.copy_from_slice(chunk);
    }
    Ok(out)
}

fn gf_mul(mut a: u8, mut b: u8) -> u8 {
    let mut result = 0u8;
    for _ in 0..8 {
        if b & 1 != 0 {
            result ^= a;
        }
        let high = a & 0x80;
        a <<= 1;
        if high != 0 {
            a ^= 0x1B;
        }
        b >>= 1;
    }
    result
}

fn gf_pow(mut base: u8, mut exp: u8) -> u8 {
    let mut result = 1u8;
    while exp > 0 {
        if exp & 1 != 0 {
            result = gf_mul(result, base);
        }
        base = gf_mul(base, base);
        exp >>= 1;
    }
    result
}

fn sbox() -> [u8; 256] {
    let mut table = [0u8; 256];
    for (index, value) in table.iter_mut().enumerate() {
        let inverse = if index == 0 {
            0
        } else {
            gf_pow(index as u8, 254)
        };
        *value = inverse
            ^ inverse.rotate_left(1)
            ^ inverse.rotate_left(2)
            ^ inverse.rotate_left(3)
            ^ inverse.rotate_left(4)
            ^ 0x63;
    }
    table
}

fn inv_sbox(table: &[u8; 256]) -> [u8; 256] {
    let mut inverse = [0u8; 256];
    for (index, value) in table.iter().enumerate() {
        inverse[*value as usize] = index as u8;
    }
    inverse
}

fn aes_expand(key: &[u8]) -> Vec<[u8; 16]> {
    let nk = key.len() / 4;
    let nr = nk + 6;
    let total = 4 * (nr + 1);
    let table = sbox();
    let mut words: Vec<[u8; 4]> = key
        .as_chunks::<4>()
        .0
        .iter()
        .map(|chunk| [chunk[0], chunk[1], chunk[2], chunk[3]])
        .collect();
    let mut rcon = 1u8;
    for index in nk..total {
        let mut temp = words[index - 1];
        if index % nk == 0 {
            temp = [
                table[temp[1] as usize] ^ rcon,
                table[temp[2] as usize],
                table[temp[3] as usize],
                table[temp[0] as usize],
            ];
            rcon = gf_mul(rcon, 2);
        } else if nk > 6 && index % nk == 4 {
            temp = [
                table[temp[0] as usize],
                table[temp[1] as usize],
                table[temp[2] as usize],
                table[temp[3] as usize],
            ];
        }
        let previous = words[index - nk];
        words.push([
            previous[0] ^ temp[0],
            previous[1] ^ temp[1],
            previous[2] ^ temp[2],
            previous[3] ^ temp[3],
        ]);
    }
    words
        .as_chunks::<4>()
        .0
        .iter()
        .map(|chunk| {
            let mut round = [0u8; 16];
            for (index, word) in chunk.iter().enumerate() {
                round[index * 4..index * 4 + 4].copy_from_slice(word);
            }
            round
        })
        .collect()
}

fn aes_decrypt_block(rounds: &[[u8; 16]], nr: usize, block: [u8; 16]) -> [u8; 16] {
    let table = sbox();
    let inverse = inv_sbox(&table);
    let mut state = block;
    add_round_key(&mut state, &rounds[nr]);
    for round in (1..nr).rev() {
        inv_shift_rows(&mut state);
        for byte in &mut state {
            *byte = inverse[*byte as usize];
        }
        add_round_key(&mut state, &rounds[round]);
        inv_mix_columns(&mut state);
    }
    inv_shift_rows(&mut state);
    for byte in &mut state {
        *byte = inverse[*byte as usize];
    }
    add_round_key(&mut state, &rounds[0]);
    state
}

fn add_round_key(state: &mut [u8; 16], key: &[u8; 16]) {
    for index in 0..16 {
        state[index] ^= key[index];
    }
}

fn inv_shift_rows(state: &mut [u8; 16]) {
    let copy = *state;
    for row in 1..4 {
        for column in 0..4 {
            state[row + 4 * column] = copy[row + 4 * ((column + 4 - row) % 4)];
        }
    }
}

fn inv_mix_columns(state: &mut [u8; 16]) {
    for column in 0..4 {
        let index = column * 4;
        let a = [
            state[index],
            state[index + 1],
            state[index + 2],
            state[index + 3],
        ];
        state[index] = gf_mul(a[0], 14) ^ gf_mul(a[1], 11) ^ gf_mul(a[2], 13) ^ gf_mul(a[3], 9);
        state[index + 1] = gf_mul(a[0], 9) ^ gf_mul(a[1], 14) ^ gf_mul(a[2], 11) ^ gf_mul(a[3], 13);
        state[index + 2] = gf_mul(a[0], 13) ^ gf_mul(a[1], 9) ^ gf_mul(a[2], 14) ^ gf_mul(a[3], 11);
        state[index + 3] = gf_mul(a[0], 11) ^ gf_mul(a[1], 13) ^ gf_mul(a[2], 9) ^ gf_mul(a[3], 14);
    }
}
/// 内部 KAT：原语与公开向量一致时返回 `Ok`；失败返回原语名。
pub(crate) fn crypto_kat() -> Result<(), &'static str> {
    fn hex(text: &str) -> Vec<u8> {
        let mut out = Vec::new();
        let mut chars = text.chars();
        while let (Some(high), Some(low)) = (chars.next(), chars.next()) {
            let value = high.to_digit(16).unwrap_or(0) * 16 + low.to_digit(16).unwrap_or(0);
            out.push(value as u8);
        }
        out
    }
    fn as_hex(bytes: &[u8]) -> String {
        bytes.iter().map(|byte| format!("{byte:02x}")).collect()
    }
    if as_hex(&md5(b"")) != "d41d8cd98f00b204e9800998ecf8427e" {
        return Err("md5-empty");
    }
    if as_hex(&md5(b"abc")) != "900150983cd24fb0d6963f7d28e17f72" {
        return Err("md5-abc");
    }
    if as_hex(&sha256(b"abc")) != "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    {
        return Err("sha256");
    }
    if as_hex(&sha384(b"abc"))
        != "cb00753f45a35e8bb5a03d699ac65007272c32ab0eded1631a8b605a43ff5bed8086072ba1e7cc2358baeca134c825a7"
    {
        return Err("sha384");
    }
    if as_hex(&sha512(b"abc"))
        != "ddaf35a193617abacc417349ae20413112e6fa4e89a97ea20a9eeee64b55d39a2192992a274fc1a836ba3c23a3feebbd454d4423643ce80e2a9ac94fa54ca49f"
    {
        return Err("sha512");
    }
    if as_hex(&rc4(&hex("0102030405"), &[0u8; 16])) != "b2396305f03dc027ccc3524a0a1118a8" {
        return Err("rc4");
    }
    let aes128 = aes_cbc_decrypt_raw(
        &hex("2b7e151628aed2a6abf7158809cf4f3c"),
        &hex("7649abac8119b246cee98e9b12e9197d"),
        &hex("000102030405060708090a0b0c0d0e0f"),
    )
    .map_err(|_| "aes128")?;
    if as_hex(&aes128) != "6bc1bee22e409f96e93d7e117393172a" {
        return Err("aes128-vector");
    }
    let aes256 = aes_cbc_decrypt_raw(
        &hex("603deb1015ca71be2b73aef0857d77811f352c073b6108d72d9810a30914dff4"),
        &hex("f58c4c04d6e5f1ba779eabfb5f7bfbd6"),
        &hex("000102030405060708090a0b0c0d0e0f"),
    )
    .map_err(|_| "aes256")?;
    if as_hex(&aes256) != "6bc1bee22e409f96e93d7e117393172a" {
        return Err("aes256-vector");
    }
    let encrypted = aes_cbc_encrypt_raw(
        &hex("2b7e151628aed2a6abf7158809cf4f3c"),
        &hex("6bc1bee22e409f96e93d7e117393172a"),
        &hex("000102030405060708090a0b0c0d0e0f"),
    )
    .map_err(|_| "aes128-encrypt")?;
    if as_hex(&encrypted) != "7649abac8119b246cee98e9b12e9197d" {
        return Err("aes128-encrypt-vector");
    }
    Ok(())
}
