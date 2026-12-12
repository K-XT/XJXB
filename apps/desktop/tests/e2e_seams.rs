//! E2E 构建必须如实暴露接缝状态。
//!
//! 本文件由 Cargo.toml 的 required-features = ["e2e-seams"] 守卫，只在
//! cargo test -p sc-desktop --features e2e-seams 时编译运行。
//!
//! 断言：
//! 1. 构建档位是 e2e-seams 且 e2eSeams 为 true；
//! 2. runtime 开关默认关闭，只有 SC_E2E=1 才打开；
//! 3. SC_E2E 取其他值时不激活。

use std::process::Command;

fn build_profile(e2e_env: Option<&str>) -> serde_json::Value {
    let mut command = Command::new(env!("CARGO_BIN_EXE_sc-desktop"));
    command.arg("--check-build-profile=e2e");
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
fn e2e_build_reports_its_profile() {
    let value = build_profile(None);
    assert_eq!(value["profile"], "e2e-seams");
    assert_eq!(value["e2eSeams"], true);
}

#[test]
fn runtime_stays_off_without_the_env_switch() {
    // feature 已编译，但没有 SC_E2E=1 时不得启用运行时接缝。
    let value = build_profile(None);
    assert_eq!(value["e2eRuntimeEnabled"], false);
}

#[test]
fn runtime_turns_on_only_for_exactly_one() {
    let value = build_profile(Some("1"));
    assert_eq!(value["e2eSeams"], true);
    assert_eq!(value["e2eRuntimeEnabled"], true);

    // 其他取值一律不激活，避免 "true" / "yes" / "0" 之类的歧义。
    for value in ["0", "true", "yes", "", "11"] {
        let reported = build_profile(Some(value));
        assert_eq!(
            reported["e2eRuntimeEnabled"], false,
            "SC_E2E={value} 不应激活运行时接缝"
        );
    }
}
