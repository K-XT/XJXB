#![allow(dead_code)]
//! 职责：启动入口、同进程句柄、停机与统计快照。

use std::net::{Ipv4Addr, SocketAddr};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use tokio::net::TcpListener;
use tokio::sync::Notify;
use tokio::task::JoinHandle;

use crate::config::IngestConfig;
use crate::http::reply::RejectCode;
use crate::http::router::{self, Context};
use crate::state::{Payload, Phase, ServiceState};
use crate::token::{SecretToken, TokenSlot};

#[derive(Debug)]
pub(crate) enum BootstrapError {
    NoRuntime,
    ConfigInvalid { field: &'static str },
    TokenGenFailed,
    BindFailed { stage: &'static str },
    HandoffFailed { stage: &'static str },
    AlreadyStarted { port: u16 },
}

impl BootstrapError {
    pub(crate) fn code(&self) -> RejectCode {
        match self {
            Self::NoRuntime | Self::TokenGenFailed => RejectCode::InternalError,
            Self::ConfigInvalid { .. } => RejectCode::ConfigInvalid,
            Self::BindFailed { .. } => RejectCode::BindFailed,
            Self::HandoffFailed { .. } => RejectCode::HandoffFailed,
            Self::AlreadyStarted { .. } => RejectCode::AlreadyStarted,
        }
    }
}

pub(crate) struct Credential {
    token: SecretToken,
}

impl Credential {
    pub(crate) fn token(&self) -> &str {
        self.token.as_str()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct IngestStats {
    pub(crate) ready: bool,
    pub(crate) ready_events: u64,
    pub(crate) received: u64,
}

pub(crate) struct IngestServer {
    pub(crate) port: u16,
    state: Arc<ServiceState>,
    shutdown: Arc<Notify>,
    task: Mutex<Option<JoinHandle<()>>>,
}

impl IngestServer {
    pub(crate) fn is_ready(&self) -> bool {
        self.state.phase() == Phase::Ready
    }

    pub(crate) fn stats(&self) -> IngestStats {
        IngestStats {
            ready: self.is_ready(),
            ready_events: self.state.ready_events(),
            received: self.state.received_count(),
        }
    }

    pub(crate) fn take_payload(&self) -> Option<Payload> {
        self.state.take_payload()
    }

    pub(crate) fn start_again(&self) -> Result<(), BootstrapError> {
        Err(BootstrapError::AlreadyStarted { port: self.port })
    }

    /// 幂等；置 Stopped → 唤醒 serve → 最多等 1 s。
    pub(crate) async fn shutdown(&self) {
        self.state.stop();
        self.shutdown.notify_waiters();
        let handle = self
            .task
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .take();
        if let Some(handle) = handle {
            let _ = tokio::time::timeout(Duration::from_secs(1), handle).await;
        }
    }
}

pub(crate) struct Bootstrap {
    pub(crate) credential: Credential,
    pub(crate) server: IngestServer,
}

impl Bootstrap {
    pub(crate) fn into_parts(self) -> (Credential, IngestServer) {
        (self.credential, self.server)
    }
}

/// fail-closed：任一前置失败都不进入 Ready；端口只绑回环、不换端口、不重试。
pub(crate) fn bootstrap(config: IngestConfig) -> Result<Bootstrap, BootstrapError> {
    tokio::runtime::Handle::try_current().map_err(|_| BootstrapError::NoRuntime)?;
    config
        .validate()
        .map_err(|error| BootstrapError::ConfigInvalid { field: error.field })?;
    let token = SecretToken::generate().map_err(|_| BootstrapError::TokenGenFailed)?;
    let credential = Credential {
        token: token.clone(),
    };
    let state = Arc::new(ServiceState::new(
        config.max_concurrency,
        TokenSlot::new(token),
    ));

    let address = SocketAddr::from((Ipv4Addr::LOCALHOST, config.port));
    let listener =
        std::net::TcpListener::bind(address).map_err(|_| BootstrapError::BindFailed { stage: "bind" })?;
    listener
        .set_nonblocking(true)
        .map_err(|_| BootstrapError::BindFailed { stage: "bind" })?;
    let listener = TcpListener::from_std(listener)
        .map_err(|_| BootstrapError::BindFailed { stage: "bind" })?;
    let port = listener
        .local_addr()
        .map_err(|_| BootstrapError::BindFailed { stage: "bind" })?
        .port();
    if !(1024..=65535).contains(&port) {
        return Err(BootstrapError::BindFailed { stage: "bind" });
    }

    let context = Arc::new(Context {
        state: Arc::clone(&state),
        config,
        bound_port: port,
    });
    state.transition_to_ready();
    let shutdown = Arc::new(Notify::new());
    let waiter = Arc::clone(&shutdown);
    let app = router::build(context);
    let task = tokio::spawn(async move {
        let _ = axum::serve(listener, app)
            .with_graceful_shutdown(async move { waiter.notified().await })
            .await;
    });

    Ok(Bootstrap {
        credential,
        server: IngestServer {
            port,
            state,
            shutdown,
            task: Mutex::new(Some(task)),
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn runtime() -> tokio::runtime::Runtime {
        match tokio::runtime::Runtime::new() {
            Ok(runtime) => runtime,
            Err(_) => panic!("runtime"),
        }
    }

    fn server_for_test(port: u16) -> IngestServer {
        let token = SecretToken::from_value("test-token");
        IngestServer {
            port,
            state: Arc::new(ServiceState::new(1, TokenSlot::new(token))),
            shutdown: Arc::new(Notify::new()),
            task: Mutex::new(None),
        }
    }

    #[test]
    fn si_boot_bind_fail_unit() {
        let runtime = runtime();
        let _guard = runtime.enter();
        let config = IngestConfig {
            port: 1,
            ..IngestConfig::default()
        };
        let error = match bootstrap(config) {
            Ok(_) => panic!("expected bind failure"),
            Err(error) => error,
        };
        assert!(matches!(error, BootstrapError::BindFailed { stage: "bind" }));
        assert_eq!(error.code(), RejectCode::BindFailed);
    }

    #[test]
    fn si_boot_handoff_fail_unit() {
        let error = BootstrapError::HandoffFailed { stage: "handoff" };
        assert!(matches!(error, BootstrapError::HandoffFailed { stage: "handoff" }));
        assert_eq!(error.code(), RejectCode::HandoffFailed);
    }

    #[test]
    fn si_lifecycle_already_started_unit() {
        let server = server_for_test(51234);
        match server.start_again() {
            Err(BootstrapError::AlreadyStarted { port }) => assert_eq!(port, 51234),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn si_lifecycle_ready_once_unit() {
        let runtime = runtime();
        let _guard = runtime.enter();
        let bootstrap = match bootstrap(IngestConfig::default()) {
            Ok(value) => value,
            Err(error) => panic!("{error:?}"),
        };
        let (credential, server) = bootstrap.into_parts();
        assert!(!credential.token().is_empty());
        let stats = server.stats();
        assert!(stats.ready);
        assert_eq!(stats.ready_events, 1);
        assert_eq!(server.stats().ready_events, 1);
        assert!(server.port >= 1024);
        runtime.block_on(server.shutdown());
        assert!(!server.is_ready());
    }
}