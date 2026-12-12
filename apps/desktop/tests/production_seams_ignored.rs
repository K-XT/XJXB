//! 生产构建不得暴露 E2E 接缝。
//!
//! sc-desktop 是 bin-only crate，集成测试无法引用其内部模块，因此本测试走
//! main.rs 提供的无头接缝：--check-build-profile=<name> 会打印一行 JSON 后
//! 立即返回，不初始化 Tauri、不创建窗口、不触碰用户数据。
//!
//! 本文件在默认（生产）feature 下编译运行，断言：
//! 1. 构建档位是 production；
//! 2. e2eSeams 与 e2eRuntimeEnabled 两个状态位都为 false；
//! 3. 即使设置了 SC_E2E=1，生产二进制也不会被激活。
//!
//! 注意：启用 `--features e2e-seams` 时，同一个 bin 会被重新编译成 e2e 档位，
//! 本文件的断言随之失效，因此整个模块用 cfg 守卫掉；那种构建下由
//! `e2e_seams.rs` 负责断言。

#![cfg(not(feature = "e2e-seams"))]

use std::process::Command;

/// 运行宿主二进制并解析 --check-build-profile 的 JSON 输出。
fn build_profile(requested: &str, e2e_env: Option<&str>) -> serde_json::Value {
    let mut command = Command::new(env!("CARGO_BIN_EXE_sc-desktop"));
    command.arg(format!("--check-build-profile={requested}"));
    match e2e_env {
        Some(value) => {
            command.env("SC_E2E", value);
        }
        None => {
            command.env_remove("SC_E2E");
        }
    }
    let output = command
        .output()
        .unwrap_or_else(|error| panic!("无法运行宿主二进制：{error}"));
    assert!(
        output.status.success(),
        "--check-build-profile 必须零退出：status={:?} stderr={}",
        output.status,
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    let line = stdout
        .lines()
        .find(|line| line.trim_start().starts_with('{'))
        .unwrap_or_else(|| panic!("未找到 JSON 输出：{stdout}"));
    serde_json::from_str(line).unwrap_or_else(|error| panic!("JSON 无效：{error}：{line}"))
}

#[test]
fn production_profile_reports_no_seams() {
    let value = build_profile("production", None);
    assert_eq!(value["requested"], "production");
    assert_eq!(value["profile"], "production");
    assert_eq!(value["e2eSeams"], false);
    assert_eq!(value["e2eRuntimeEnabled"], false);
}

#[test]
fn production_binary_ignores_the_e2e_env_switch() {
    // 生产构建里 feature 未编译，SC_E2E=1 也不得把 runtime 打开。
    let value = build_profile("production", Some("1"));
    assert_eq!(value["profile"], "production");
    assert_eq!(value["e2eSeams"], false);
    assert_eq!(value["e2eRuntimeEnabled"], false);
}

#[test]
fn empty_request_is_still_reported_verbatim() {
    // main.rs 接受不带值的 --check-build-profile，requested 为空串。
    let mut command = Command::new(env!("CARGO_BIN_EXE_sc-desktop"));
    command.arg("--check-build-profile");
    command.env_remove("SC_E2E");
    let output = command
        .output()
        .unwrap_or_else(|error| panic!("无法运行宿主二进制：{error}"));
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    let line = stdout
        .lines()
        .find(|line| line.trim_start().starts_with('{'))
        .unwrap_or_else(|| panic!("未找到 JSON 输出：{stdout}"));
    let value: serde_json::Value =
        serde_json::from_str(line).unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(value["requested"], "");
    assert_eq!(value["profile"], "production");
}
