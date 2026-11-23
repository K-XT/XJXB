#![allow(dead_code)]
//! fixture 生成器：只做纯计算，返回 `(文件名, 字节)`；不写文件。
//!
//! 仅在 `fixture-gen` feature 下编译；写盘由 `sc-tools gen_docs` 负责。

use crate::internal::documents::pdf::stream::{
    aes_cbc_encrypt_raw, derive_key_legacy, md5, r6_material, rc4,
};

const ID: [u8; 16] = [0x42; 16];
const PADDING: [u8; 32] = [
    0x28, 0xBF, 0x4E, 0x5E, 0x4E, 0x75, 0x8A, 0x41, 0x64, 0x00, 0x4E, 0x56, 0xFF, 0xFA, 0x01, 0x08,
    0x2E, 0x2E, 0x00, 0xB6, 0xD0, 0x68, 0x3E, 0x80, 0x2F, 0x0C, 0xA9, 0xFE, 0x64, 0x53, 0x69, 0x7A,
];

/// 生成 3 个加密 PDF；任一步失败即向上抛错，绝不产出空壳字典。
pub fn encrypted_pdfs() -> Result<Vec<(String, Vec<u8>)>, String> {
    Ok(vec![
        ("encrypted_owner_only.pdf".to_owned(), owner_only()?),
        ("encrypted_r6.pdf".to_owned(), r6()?),
        ("encrypted_user_password.pdf".to_owned(), user_password()?),
    ])
}

fn owner_only() -> Result<Vec<u8>, String> {
    let owner = [0u8; 32];
    let file_key = derive_key_legacy(&owner, -4, &ID, 4, 128, true)
        .map_err(|_| "derive_key_legacy failed: owner_only".to_owned())?;
    let user = legacy_user(&file_key, b"", 4);
    let content = encrypt_r4(&file_key, 5)?;
    let dictionary = format!(
        "<< /Filter /Standard /V 4 /R 4 /Length 128 /P -4 /O <{}> /U <{}> /CF << /StdCF << /CFM /AESV2 /Length 16 >> >> /StmF /StdCF /StrF /StdCF >>",
        hex(&owner),
        hex(&user)
    );
    Ok(build_pdf(&content, &dictionary))
}

fn user_password() -> Result<Vec<u8>, String> {
    let owner = [0u8; 32];
    let file_key = derive_key_legacy(&owner, -4, &ID, 4, 128, true)
        .map_err(|_| "derive_key_legacy failed: user_password".to_owned())?;
    let user = legacy_user(&file_key, b"secret", 4);
    let content = encrypt_r4(&file_key, 5)?;
    let dictionary = format!(
        "<< /Filter /Standard /V 4 /R 4 /Length 128 /P -4 /O <{}> /U <{}> /CF << /StdCF << /CFM /AESV2 /Length 16 >> >> /StmF /StdCF /StrF /StdCF >>",
        hex(&owner),
        hex(&user)
    );
    Ok(build_pdf(&content, &dictionary))
}

fn r6() -> Result<Vec<u8>, String> {
    let file_key = [0x22u8; 32];
    let (user, encrypted_key) = r6_material(&file_key)
        .map_err(|_| "r6_material failed: hardened hash or AES-256 key wrap".to_owned())?;
    let content = encrypt_r6(&file_key)?;
    let dictionary = format!(
        "<< /Filter /Standard /V 5 /R 6 /Length 256 /P -4 /O <{}> /U <{}> /UE <{}> /OE <{}> /Perms <{}> /CF << /StdCF << /CFM /AESV3 /Length 32 >> >> /StmF /StdCF /StrF /StdCF >>",
        hex(&[0u8; 48]),
        hex(&user),
        hex(&encrypted_key),
        hex(&[0u8; 32]),
        hex(&[0u8; 16])
    );
    Ok(build_pdf(&content, &dictionary))
}

fn encrypt_r4(file_key: &[u8], number: u32) -> Result<Vec<u8>, String> {
    let mut data = file_key.to_vec();
    let bytes = number.to_le_bytes();
    data.extend_from_slice(bytes.get(..3).unwrap_or(&bytes));
    data.extend_from_slice(&0u16.to_le_bytes());
    data.extend_from_slice(b"sAlT");
    let digest = md5(&data);
    encrypt_with(&digest, &[0x11u8; 16])
}

fn encrypt_r6(file_key: &[u8]) -> Result<Vec<u8>, String> {
    encrypt_with(file_key, &[0x33u8; 16])
}

fn encrypt_with(key: &[u8], iv: &[u8]) -> Result<Vec<u8>, String> {
    let mut plain =
        b"BT /F1 12 Tf 72 700 Td (decrypted sample body with enough characters) Tj ET".to_vec();
    let padding = 16 - (plain.len() % 16);
    plain.extend(std::iter::repeat_n(padding as u8, padding));
    let encrypted = aes_cbc_encrypt_raw(key, &plain, iv)
        .map_err(|_| format!("aes_cbc_encrypt_raw failed: key={} bytes", key.len()))?;
    let mut output = iv.to_vec();
    output.extend_from_slice(&encrypted);
    Ok(output)
}

fn legacy_user(file_key: &[u8], password: &[u8], revision: i64) -> Vec<u8> {
    let mut data = padded(password);
    data.extend_from_slice(&ID);
    let mut output = rc4(file_key, &md5(&data));
    if revision >= 3 {
        for round in 1..=19u8 {
            let round_key: Vec<u8> = file_key.iter().map(|byte| byte ^ round).collect();
            output = rc4(&round_key, &output);
        }
    }
    output
}

fn padded(password: &[u8]) -> Vec<u8> {
    let mut output = password.iter().take(32).copied().collect::<Vec<u8>>();
    for byte in PADDING.iter().take(32 - output.len()) {
        output.push(*byte);
    }
    output
}

fn build_pdf(content: &[u8], encrypt: &str) -> Vec<u8> {
    let mut objects: Vec<Vec<u8>> = vec![
        b"<< /Type /Catalog /Pages 2 0 R >>".to_vec(),
        b"<< /Type /Pages /Kids [3 0 R] /Count 1 >>".to_vec(),
        b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Resources << /Font << /F1 4 0 R >> >> /Contents 5 0 R >>".to_vec(),
        b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>".to_vec(),
    ];
    let mut stream = format!("<< /Length {} >>\nstream\n", content.len()).into_bytes();
    stream.extend_from_slice(content);
    stream.extend_from_slice(b"\nendstream");
    objects.push(stream);
    objects.push(encrypt.as_bytes().to_vec());

    let mut output = b"%PDF-1.4\n%\xe2\xe3\xcf\xd3\n".to_vec();
    let mut offsets = Vec::new();
    for (index, object) in objects.iter().enumerate() {
        offsets.push(output.len());
        output.extend(format!("{} 0 obj\n", index + 1).into_bytes());
        output.extend_from_slice(object);
        output.extend_from_slice(b"\nendobj\n");
    }
    let xref = output.len();
    output.extend(format!("xref\n0 {}\n0000000000 65535 f \n", objects.len() + 1).into_bytes());
    for offset in offsets {
        output.extend(format!("{offset:010} 00000 n \n").into_bytes());
    }
    output.extend(
        format!(
            "trailer\n<< /Size {} /Root 1 0 R /Encrypt 6 0 R /ID [<{}><{}>] >>\nstartxref\n{xref}\n%%EOF\n",
            objects.len() + 1,
            hex(&ID),
            hex(&ID)
        )
        .into_bytes(),
    );
    output
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}
