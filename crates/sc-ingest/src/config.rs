#![allow(dead_code)]
//! 职责：配置封闭集合与越界校验。

/// 配置校验失败：只暴露字段名，不回显非法值。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ConfigError {
    pub(crate) field: &'static str,
}

/// 接收服务配置；`bind_addr` 固定回环、无 TTL、无 localhost 别名开关。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct IngestConfig {
    pub(crate) port: u16,
    pub(crate) token_length: usize,
    pub(crate) max_body_bytes: usize,
    pub(crate) max_header_bytes: usize,
    pub(crate) request_timeout_ms: u64,
    pub(crate) max_concurrency: usize,
    pub(crate) origin_allowlist: Vec<String>,
    pub(crate) allow_missing_origin: bool,
}

impl Default for IngestConfig {
    fn default() -> Self {
        Self {
            port: 0,
            token_length: 43,
            max_body_bytes: 5_242_880,
            max_header_bytes: 16_384,
            request_timeout_ms: 10_000,
            max_concurrency: 1,
            origin_allowlist: Vec::new(),
            allow_missing_origin: true,
        }
    }
}

impl IngestConfig {
    /// 越界即失败；字段名用于错误定位。
    pub(crate) fn validate(&self) -> Result<(), ConfigError> {
        let fail = |field: &'static str| Err(ConfigError { field });
        if !(22..=128).contains(&self.token_length) {
            return fail("token_length");
        }
        if !(1_024..=33_554_432).contains(&self.max_body_bytes) {
            return fail("max_body_bytes");
        }
        if !(1_024..=65_536).contains(&self.max_header_bytes) {
            return fail("max_header_bytes");
        }
        if !(100..=60_000).contains(&self.request_timeout_ms) {
            return fail("request_timeout_ms");
        }
        if !(1..=32).contains(&self.max_concurrency) {
            return fail("max_concurrency");
        }
        for origin in &self.origin_allowlist {
            if !origin.starts_with("chrome-extension://") {
                return fail("origin_allowlist");
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn field(config: &IngestConfig) -> &'static str {
        match config.validate() {
            Ok(()) => "",
            Err(error) => error.field,
        }
    }

    #[test]
    fn si_config_bounds_matrix() {
        let config = IngestConfig::default();
        assert!(config.validate().is_ok());

        for (value, expected) in [
            (21, "token_length"),
            (22, ""),
            (128, ""),
            (129, "token_length"),
        ] {
            let probe = IngestConfig {
                token_length: value,
                ..IngestConfig::default()
            };
            assert_eq!(field(&probe), expected);
        }
        for (value, expected) in [
            (1_023, "max_body_bytes"),
            (1_024, ""),
            (33_554_432, ""),
            (33_554_433, "max_body_bytes"),
        ] {
            let probe = IngestConfig {
                max_body_bytes: value,
                ..IngestConfig::default()
            };
            assert_eq!(field(&probe), expected);
        }
        for (value, expected) in [
            (1_023, "max_header_bytes"),
            (1_024, ""),
            (65_536, ""),
            (65_537, "max_header_bytes"),
        ] {
            let probe = IngestConfig {
                max_header_bytes: value,
                ..IngestConfig::default()
            };
            assert_eq!(field(&probe), expected);
        }
        for (value, expected) in [
            (99, "request_timeout_ms"),
            (100, ""),
            (60_000, ""),
            (60_001, "request_timeout_ms"),
        ] {
            let probe = IngestConfig {
                request_timeout_ms: value,
                ..IngestConfig::default()
            };
            assert_eq!(field(&probe), expected);
        }
        for (value, expected) in [
            (0, "max_concurrency"),
            (1, ""),
            (32, ""),
            (33, "max_concurrency"),
        ] {
            let probe = IngestConfig {
                max_concurrency: value,
                ..IngestConfig::default()
            };
            assert_eq!(field(&probe), expected);
        }
    }

    #[test]
    fn si_config_origin_allowlist_shape() {
        let config = IngestConfig {
            origin_allowlist: vec!["https://example.invalid".to_owned()],
            ..IngestConfig::default()
        };
        assert_eq!(field(&config), "origin_allowlist");
        let config = IngestConfig::default();
        assert!(config.validate().is_ok());
        let config = IngestConfig {
            origin_allowlist: vec!["chrome-extension://abcdef".to_owned()],
            ..IngestConfig::default()
        };
        assert!(config.validate().is_ok());
    }
}
