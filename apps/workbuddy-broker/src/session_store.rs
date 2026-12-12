use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::Serialize;
use serde::de::DeserializeOwned;

const SESSION_FILE: &str = "workbuddy-broker-sessions.v1.bin";
/// DPAPI 附加熵；只在 Windows 加密分支使用。
#[cfg(windows)]
const DPAPI_ENTROPY: &[u8] = b"com.xjxb.stellar-companion/workbuddy-broker-sessions/v1";

pub struct SessionStore {
    path: PathBuf,
}

impl SessionStore {
    pub fn discover() -> Result<Self, String> {
        if let Some(path) = std::env::var_os("WORKBUDDY_BROKER_SESSION_PATH") {
            if path.is_empty() {
                return Err("WORKBUDDY_BROKER_SESSION_PATH 不能为空".to_owned());
            }
            return Ok(Self {
                path: PathBuf::from(path),
            });
        }
        Ok(Self {
            path: default_store_path()?.join(SESSION_FILE),
        })
    }

    #[cfg(test)]
    pub(crate) fn at(path: PathBuf) -> Self {
        Self { path }
    }

    pub fn load<T: DeserializeOwned>(&self) -> Result<Option<T>, String> {
        let bytes = match fs::read(&self.path) {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(error) => {
                return Err(format!(
                    "无法读取 WorkBuddy 会话存储 {}：{error}",
                    self.path.display()
                ));
            }
        };
        let plain = unprotect(&bytes)?;
        serde_json::from_slice(&plain)
            .map(Some)
            .map_err(|error| format!("WorkBuddy 会话存储格式无效：{error}"))
    }

    pub fn save<T: Serialize>(&self, value: &T) -> Result<(), String> {
        let plain = serde_json::to_vec(value)
            .map_err(|error| format!("无法序列化 WorkBuddy 会话：{error}"))?;
        let protected = protect(&plain)?;
        let parent = self
            .path
            .parent()
            .ok_or_else(|| "WorkBuddy 会话存储路径缺少父目录".to_owned())?;
        fs::create_dir_all(parent)
            .map_err(|error| format!("无法创建 WorkBuddy 会话目录：{error}"))?;
        let temp = temporary_path(&self.path);
        write_private_file(&temp, &protected)?;
        if let Err(error) = replace_file(&temp, &self.path) {
            let _ = fs::remove_file(&temp);
            return Err(error);
        }
        Ok(())
    }

    pub fn clear(&self) -> Result<(), String> {
        match fs::remove_file(&self.path) {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(error) => Err(format!("无法删除 WorkBuddy 会话存储：{error}")),
        }
    }

    pub fn quarantine(&self) -> Result<(), String> {
        if !self.path.exists() {
            return Ok(());
        }
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_millis())
            .unwrap_or_default();
        let backup = self.path.with_extension(format!("corrupt-{stamp}.bin"));
        fs::rename(&self.path, &backup)
            .map_err(|error| format!("无法隔离损坏的 WorkBuddy 会话存储：{error}"))
    }
}

fn default_store_path() -> Result<PathBuf, String> {
    #[cfg(target_os = "windows")]
    {
        let root = std::env::var_os("LOCALAPPDATA")
            .or_else(|| std::env::var_os("APPDATA"))
            .map(PathBuf::from)
            .ok_or_else(|| "无法确定 Windows 本地应用数据目录".to_owned())?;
        Ok(root.join("com.xjxb.stellar-companion").join("broker"))
    }
    #[cfg(target_os = "macos")]
    {
        let root = std::env::var_os("HOME")
            .map(PathBuf::from)
            .ok_or_else(|| "无法确定用户目录".to_owned())?;
        Ok(root
            .join("Library")
            .join("Application Support")
            .join("com.xjxb.stellar-companion")
            .join("broker"))
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let root = std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .or_else(|| {
                std::env::var_os("HOME")
                    .map(PathBuf::from)
                    .map(|home| home.join(".local").join("share"))
            })
            .ok_or_else(|| "无法确定用户数据目录".to_owned())?;
        Ok(root.join("com.xjxb.stellar-companion").join("broker"))
    }
}

fn temporary_path(target: &Path) -> PathBuf {
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_nanos())
        .unwrap_or_default();
    let name = target
        .file_name()
        .and_then(|value| value.to_str())
        .unwrap_or(SESSION_FILE);
    target.with_file_name(format!("{name}.tmp-{}-{nonce}", std::process::id()))
}

fn write_private_file(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let mut options = OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options
        .open(path)
        .map_err(|error| format!("无法创建 WorkBuddy 会话临时文件：{error}"))?;
    file.write_all(bytes)
        .map_err(|error| format!("无法写入 WorkBuddy 会话临时文件：{error}"))?;
    file.sync_all()
        .map_err(|error| format!("无法同步 WorkBuddy 会话临时文件：{error}"))
}

#[cfg(target_os = "windows")]
fn replace_file(source: &Path, target: &Path) -> Result<(), String> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Storage::FileSystem::{
        MOVEFILE_REPLACE_EXISTING, MOVEFILE_WRITE_THROUGH, MoveFileExW,
    };

    let source = source
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect::<Vec<_>>();
    let target = target
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect::<Vec<_>>();
    let result = unsafe {
        MoveFileExW(
            source.as_ptr(),
            target.as_ptr(),
            MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH,
        )
    };
    if result == 0 {
        return Err(format!(
            "无法替换 WorkBuddy 会话存储：{}",
            std::io::Error::last_os_error()
        ));
    }
    Ok(())
}

#[cfg(not(target_os = "windows"))]
fn replace_file(source: &Path, target: &Path) -> Result<(), String> {
    fs::rename(source, target).map_err(|error| format!("无法替换 WorkBuddy 会话存储：{error}"))
}

#[cfg(target_os = "windows")]
fn protect(bytes: &[u8]) -> Result<Vec<u8>, String> {
    use std::ptr;
    use windows_sys::Win32::Security::Cryptography::{
        CRYPT_INTEGER_BLOB, CRYPTPROTECT_UI_FORBIDDEN, CryptProtectData,
    };

    let input = blob(bytes);
    let entropy = blob(DPAPI_ENTROPY);
    let mut output = CRYPT_INTEGER_BLOB::default();
    let result = unsafe {
        CryptProtectData(
            &input,
            ptr::null(),
            &entropy,
            ptr::null(),
            ptr::null(),
            CRYPTPROTECT_UI_FORBIDDEN,
            &mut output,
        )
    };
    take_output(result, output, "加密")
}

#[cfg(target_os = "windows")]
fn unprotect(bytes: &[u8]) -> Result<Vec<u8>, String> {
    use std::ptr;
    use windows_sys::Win32::Security::Cryptography::{
        CRYPT_INTEGER_BLOB, CRYPTPROTECT_UI_FORBIDDEN, CryptUnprotectData,
    };

    let input = blob(bytes);
    let entropy = blob(DPAPI_ENTROPY);
    let mut output = CRYPT_INTEGER_BLOB::default();
    let result = unsafe {
        CryptUnprotectData(
            &input,
            ptr::null_mut(),
            &entropy,
            ptr::null(),
            ptr::null(),
            CRYPTPROTECT_UI_FORBIDDEN,
            &mut output,
        )
    };
    take_output(result, output, "解密")
}

#[cfg(target_os = "windows")]
fn blob(bytes: &[u8]) -> windows_sys::Win32::Security::Cryptography::CRYPT_INTEGER_BLOB {
    windows_sys::Win32::Security::Cryptography::CRYPT_INTEGER_BLOB {
        cbData: bytes.len().try_into().unwrap_or(u32::MAX),
        pbData: bytes.as_ptr().cast_mut(),
    }
}

#[cfg(target_os = "windows")]
fn take_output(
    success: i32,
    output: windows_sys::Win32::Security::Cryptography::CRYPT_INTEGER_BLOB,
    action: &str,
) -> Result<Vec<u8>, String> {
    use windows_sys::Win32::Foundation::LocalFree;

    if success == 0 {
        return Err(format!(
            "Windows DPAPI 无法{action} WorkBuddy 会话：{}",
            std::io::Error::last_os_error()
        ));
    }
    if output.pbData.is_null() || output.cbData == 0 {
        return Err(format!("Windows DPAPI 返回了空的{action}结果"));
    }
    let bytes = unsafe {
        std::slice::from_raw_parts(output.pbData.cast_const(), output.cbData as usize).to_vec()
    };
    unsafe {
        LocalFree(output.pbData.cast());
    }
    Ok(bytes)
}

#[cfg(not(target_os = "windows"))]
fn protect(bytes: &[u8]) -> Result<Vec<u8>, String> {
    Ok(bytes.to_vec())
}

#[cfg(not(target_os = "windows"))]
fn unprotect(bytes: &[u8]) -> Result<Vec<u8>, String> {
    Ok(bytes.to_vec())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encrypted_store_round_trips_and_clears() {
        let root = std::env::temp_dir().join(format!(
            "xjxb-session-store-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|duration| duration.as_nanos())
                .unwrap_or_default()
        ));
        let path = root.join("sessions.bin");
        let store = SessionStore::at(path);
        let value = serde_json::json!({
            "version": 1,
            "sessions": {
                "session": {
                    "accessToken": "access",
                    "refreshToken": "refresh"
                }
            }
        });
        if let Err(error) = store.save(&value) {
            panic!("{error}");
        }
        let loaded = match store.load::<serde_json::Value>() {
            Ok(Some(value)) => value,
            Ok(None) => panic!("session file unexpectedly missing"),
            Err(error) => panic!("{error}"),
        };
        assert_eq!(loaded, value);
        if let Err(error) = store.clear() {
            panic!("{error}");
        }
        assert!(matches!(store.load::<serde_json::Value>(), Ok(None)));
        let _ = fs::remove_dir_all(root);
    }
}
