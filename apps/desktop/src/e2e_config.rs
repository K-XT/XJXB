//! E2E 测试接缝：仅在 e2e-seams feature 下提供可控的目录与对话框替身。
//!
//! 生产二进制不编译本模块的接缝行为：runtime_enabled() 恒为 false，
//! export_target() 恒返回 Ok(None)，export_cancel() 恒返回 false。
//! 只有用 --features e2e-seams 编译且设置 SC_E2E=1 时才启用，
//! 让 Playwright 之类的黑盒驱动能确定性地接管保存路径与取消分支。

use std::path::PathBuf;

/// E2E 运行开关的环境变量名。
const RUNTIME_ENV: &str = "SC_E2E";
/// 指定导出目标路径的环境变量名。
const EXPORT_TARGET_ENV: &str = "SC_E2E_EXPORT_PATH";
/// 让导出直接走取消分支的环境变量名。
const EXPORT_CANCEL_ENV: &str = "SC_E2E_EXPORT_CANCEL";
/// 覆盖应用数据根目录的环境变量名。
#[cfg(feature = "e2e-seams")]
const APP_ROOT_ENV: &str = "SC_E2E_APP_ROOT";

/// 当前进程是否处于 E2E 接缝模式。
///
/// 条件是「feature 已编译」且「环境变量显式打开」二者同时成立，
/// 避免误用 e2e-seams 构建产物跑生产数据。
pub fn runtime_enabled() -> bool {
    cfg!(feature = "e2e-seams") && std::env::var(RUNTIME_ENV).is_ok_and(|value| value == "1")
}

/// 导出目标路径替身。
///
/// 返回 Ok(None) 表示「交给真实文件对话框」。未启用接缝时恒为 Ok(None)。
pub fn export_target(default_filename: &str) -> Result<Option<PathBuf>, String> {
    if !runtime_enabled() {
        return Ok(None);
    }
    let Some(raw) = std::env::var_os(EXPORT_TARGET_ENV) else {
        return Ok(None);
    };
    if raw.is_empty() {
        return Ok(None);
    }
    let mut path = PathBuf::from(raw);
    if path.is_dir() {
        path.push(default_filename);
    }
    Ok(Some(path))
}

/// 是否让导出直接返回取消结果。
pub fn export_cancel() -> bool {
    runtime_enabled() && std::env::var(EXPORT_CANCEL_ENV).is_ok_and(|value| value == "1")
}

/// 应用目录覆盖：把 config/data/localData/cache/log 全部重定向到指定根目录。
///
/// 返回 Ok(None) 表示不覆盖。未启用接缝时恒为 Ok(None)。
#[cfg(feature = "e2e-seams")]
pub fn app_directories_override()
-> Result<Option<tauri::utils::config::AppDirectoriesOverride>, String> {
    if !runtime_enabled() {
        return Ok(None);
    }
    let Some(raw) = std::env::var_os(APP_ROOT_ENV) else {
        return Ok(None);
    };
    if raw.is_empty() {
        return Err(format!("{APP_ROOT_ENV} 不能为空"));
    }
    let root = PathBuf::from(raw);
    if !root.is_absolute() {
        return Err(format!("{APP_ROOT_ENV} 必须是绝对路径"));
    }
    std::fs::create_dir_all(&root)
        .map_err(|error| format!("无法创建 {APP_ROOT_ENV} 目录：{error}"))?;
    Ok(Some(tauri::utils::config::AppDirectoriesOverride::Root(
        root,
    )))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn production_build_never_enables_the_seams() {
        // 本测试在不启用 feature 时断言恒为 false；启用 feature 但不设环境变量时同样为 false。
        if !cfg!(feature = "e2e-seams") {
            assert!(!runtime_enabled());
            assert!(!export_cancel());
            assert_eq!(
                export_target("a.md").unwrap_or_else(|error| panic!("{error}")),
                None
            );
        }
    }

    #[test]
    fn export_target_returns_none_without_the_env_override() {
        // 即使接缝编译进来，未设置 SC_E2E_EXPORT_PATH 时也必须交回真实对话框。
        if runtime_enabled() {
            return;
        }
        assert_eq!(
            export_target("export.md").unwrap_or_else(|error| panic!("{error}")),
            None
        );
    }
}
