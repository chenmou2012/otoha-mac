//! `otoha-updater` 结构化错误类型（复用 `otoha_protocol::error_code::ErrorCode` 单源错误码与分类器）。
//!
//! 许可证：GPL-3.0-or-later

pub use otoha_protocol::error_code::ErrorCode as UpdaterErrorCode;
use std::fmt;

/// 携带机器可读错误码的更新服务错误。
#[derive(Debug, Clone)]
pub struct UpdaterError {
    pub code: UpdaterErrorCode,
    pub message: String,
}

impl UpdaterError {
    pub fn new(code: UpdaterErrorCode, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }

    pub fn invalid_argument(msg: impl Into<String>) -> Self {
        Self::new(UpdaterErrorCode::InvalidArgument, msg)
    }

    pub fn task_busy(msg: impl Into<String>) -> Self {
        Self::new(UpdaterErrorCode::TaskBusy, msg)
    }

    pub fn consent_required(msg: impl Into<String>) -> Self {
        Self::new(UpdaterErrorCode::ConsentRequired, msg)
    }

    pub fn signature_invalid(msg: impl Into<String>) -> Self {
        Self::new(UpdaterErrorCode::SignatureInvalid, msg)
    }

    pub fn network(msg: impl Into<String>) -> Self {
        Self::new(UpdaterErrorCode::NetworkError, msg)
    }

    pub fn unsupported(msg: impl Into<String>) -> Self {
        Self::new(UpdaterErrorCode::UnsupportedPlatform, msg)
    }

    pub fn internal(msg: impl Into<String>) -> Self {
        Self::new(UpdaterErrorCode::InternalError, msg)
    }

    pub fn from_anyhow(err: &anyhow::Error) -> Self {
        if let Some(ue) = err.downcast_ref::<UpdaterError>() {
            return ue.clone();
        }
        if let Some(ue) = err.chain().find_map(|c| c.downcast_ref::<UpdaterError>()) {
            return Self::new(ue.code, err.to_string());
        }
        let msg = err.to_string();
        Self::new(UpdaterErrorCode::classify_message(&msg), msg)
    }
}

impl fmt::Display for UpdaterError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for UpdaterError {}
