//! T-10 PDF 用例（任务 4.6 起：KAT 先行；后续任务 9 补齐 11 例）。

#[test]
#[ignore]
fn sc4_pdf_encrypted_empty_password() {
    sc_parser::api_documents::crypto_kat_selftest()
        .unwrap_or_else(|primitive| panic!("KAT failed: {primitive}"));
}
