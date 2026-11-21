//! 边界用例与 harness canary（骨架期仅 canary）。

mod support;

#[test]
fn test_canary_harness_ok() {
    assert_eq!(
        support::sha256::hex(b""),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
    assert_eq!(
        support::sha256::hex(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    let value = support::json::parse(r#"{"a":[1,true,"x"],"b":{"c":false}}"#);
    assert!(value.is_some());
}
