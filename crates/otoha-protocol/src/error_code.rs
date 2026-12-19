//! 跨 crate 共享的结构化机器错误码与基础分类器（纯 `std` + `serde`）。
//!
//! 供 `otoha-updater`、`otoha-svc`、`otoha-ctl`、`otoha-runtime` 与 Otoha Studio 共用，
//! 彻底消除多端手写字符串匹配和分类漂移。
//!
//! 许可证：GPL-3.0-or-later

use serde::{Deserialize, Serialize};
use std::fmt;

/// 稳定的机器可读错误码集合。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ErrorCode {
    /// 通用内部错误或未分类错误。
    InternalError,
    /// 命令参数、输入 JSON 或配置值不合法。
    InvalidArgument,
    /// 本地 `otoha-runtime` 守护进程离线或无法连接。
    RuntimeOffline,
    /// 另一项更新或下载任务正在执行，文件锁冲突。
    TaskBusy,
    /// 当前尚未完成首次联网授权或处于离线模式。
    ConsentRequired,
    /// 更新目录数字签名、防回放序号或文件哈希校验失败。
    SignatureInvalid,
    /// 网络连接、HTTP 响应或镜像下载失败。
    NetworkError,
    /// 当前平台不支持请求的动作。
    UnsupportedPlatform,
}

impl ErrorCode {
    /// 映射至稳定的进程退出码（非 0）。
    pub fn exit_code(self) -> i32 {
        match self {
            Self::InternalError => 1,
            Self::InvalidArgument => 2,
            Self::RuntimeOffline => 3,
            Self::TaskBusy => 4,
            Self::ConsentRequired => 5,
            Self::SignatureInvalid => 6,
            Self::NetworkError => 7,
            Self::UnsupportedPlatform => 8,
        }
    }

    /// 返回标准 `SCREAMING_SNAKE_CASE` 字符串标识。
    pub fn as_str(self) -> &'static str {
        match self {
            Self::InternalError => "INTERNAL_ERROR",
            Self::InvalidArgument => "INVALID_ARGUMENT",
            Self::RuntimeOffline => "RUNTIME_OFFLINE",
            Self::TaskBusy => "TASK_BUSY",
            Self::ConsentRequired => "CONSENT_REQUIRED",
            Self::SignatureInvalid => "SIGNATURE_INVALID",
            Self::NetworkError => "NETWORK_ERROR",
            Self::UnsupportedPlatform => "UNSUPPORTED_PLATFORM",
        }
    }

    /// 从 IPC JSON 的 `code` 字段直接反序列化错误码，缺失或未知值回退为 `InternalError`。
    pub fn from_json_value(val: Option<&serde_json::Value>) -> Self {
        val.and_then(|v| serde_json::from_value::<Self>(v.clone()).ok())
            .unwrap_or(Self::InternalError)
    }

    /// 当错误链中未携带显式结构化错误时，按统一语义对错误消息做兜底分类。
    pub fn classify_message(msg: &str) -> Self {
        if msg.contains("正在进行中") || msg.contains("正在执行") {
            return Self::TaskBusy;
        }
        if msg.contains("尚未授权") || msg.contains("离线模式") {
            return Self::ConsentRequired;
        }
        if msg.contains("尚未获取签名更新目录")
            || msg.contains("尚未加载经数字签名核验的目录")
            || msg.contains("必须为合法 https://")
        {
            return Self::InvalidArgument;
        }
        if msg.contains("签名")
            || msg.contains("验签")
            || msg.contains("SHA-256")
            || msg.contains("回放")
            || msg.contains("未信任的")
            || msg.contains("指纹不匹配")
        {
            return Self::SignatureInvalid;
        }
        if msg.contains("不支持") || msg.contains("暂不支持") {
            return Self::UnsupportedPlatform;
        }
        if msg.contains("连接更新服务失败") || msg.contains("HTTP") || msg.contains("镜像") {
            return Self::NetworkError;
        }
        Self::InternalError
    }
}

impl fmt::Display for ErrorCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn error_code_serde_and_classify_roundtrip() {
        for code in [
            ErrorCode::InternalError,
            ErrorCode::InvalidArgument,
            ErrorCode::RuntimeOffline,
            ErrorCode::TaskBusy,
            ErrorCode::ConsentRequired,
            ErrorCode::SignatureInvalid,
            ErrorCode::NetworkError,
            ErrorCode::UnsupportedPlatform,
        ] {
            let v = serde_json::to_value(code).unwrap();
            assert_eq!(v.as_str(), Some(code.as_str()));
            assert_eq!(ErrorCode::from_json_value(Some(&v)), code);
        }
        assert_eq!(
            ErrorCode::from_json_value(Some(&json!("UNKNOWN_FUTURE_CODE"))),
            ErrorCode::InternalError
        );
        assert_eq!(
            ErrorCode::classify_message("当前平台不支持自动覆盖安装"),
            ErrorCode::UnsupportedPlatform
        );
        assert_eq!(
            ErrorCode::classify_message("另一项下载任务正在执行"),
            ErrorCode::TaskBusy
        );
    }
}
