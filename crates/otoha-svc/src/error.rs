//! 控制面与宿主机服务共享的结构化错误类型（错误码单源定义于 `otoha_protocol::error_code::ErrorCode`）。
//!
//! 许可证：GPL-3.0-or-later

pub use otoha_protocol::error_code::ErrorCode;
use std::fmt;

/// 携带错误码与人类可读说明的控制面错误类型。
#[derive(Debug, Clone)]
pub struct CtlError {
    pub code: ErrorCode,
    pub message: String,
}

impl CtlError {
    pub fn new(code: ErrorCode, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }

    pub fn invalid_argument(msg: impl Into<String>) -> Self {
        Self::new(ErrorCode::InvalidArgument, msg)
    }

    pub fn runtime_offline(msg: impl Into<String>) -> Self {
        Self::new(ErrorCode::RuntimeOffline, msg)
    }

    pub fn task_busy(msg: impl Into<String>) -> Self {
        Self::new(ErrorCode::TaskBusy, msg)
    }

    pub fn consent_required(msg: impl Into<String>) -> Self {
        Self::new(ErrorCode::ConsentRequired, msg)
    }

    pub fn signature_invalid(msg: impl Into<String>) -> Self {
        Self::new(ErrorCode::SignatureInvalid, msg)
    }

    pub fn network(msg: impl Into<String>) -> Self {
        Self::new(ErrorCode::NetworkError, msg)
    }

    pub fn unsupported(msg: impl Into<String>) -> Self {
        Self::new(ErrorCode::UnsupportedPlatform, msg)
    }

    pub fn internal(msg: impl Into<String>) -> Self {
        Self::new(ErrorCode::InternalError, msg)
    }

    /// 序列化为 `--json` 失败信封。
    pub fn to_json_value(&self) -> serde_json::Value {
        serde_json::json!({
            "ok": false,
            "code": self.code.as_str(),
            "error": self.message,
        })
    }

    /// 从 `anyhow::Error` 归类转换：优先保留错误链中内嵌的 `CtlError`，否则交由共享分类器归类。
    pub fn from_anyhow(err: anyhow::Error) -> Self {
        if let Some(ctl) = err.downcast_ref::<CtlError>() {
            return ctl.clone();
        }
        if let Some(ctl) = err.chain().find_map(|c| c.downcast_ref::<CtlError>()) {
            return Self::new(ctl.code, err.to_string());
        }
        let msg = err.to_string();
        Self::new(ErrorCode::classify_message(&msg), msg)
    }
}

impl fmt::Display for CtlError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for CtlError {}

pub type CtlResult<T> = std::result::Result<T, CtlError>;
