//! 与本地 `otoha-runtime` 守护进程通信的薄型 Unix Socket IPC 封装（含流式进度）。
//!
//! 许可证：GPL-3.0-or-later

use crate::error::{CtlError, CtlResult, ErrorCode};
use anyhow::Result;
use otoha_protocol::types::UpdateProgressEvent;
use serde_json::{Value, json};
use std::time::Duration;

pub use otoha_protocol::client::{
    client_roundtrip as roundtrip, client_roundtrip_stream as roundtrip_stream, default_endpoint,
};

pub fn get_status(endpoint: &str) -> Result<Value> {
    roundtrip(endpoint, &json!({"type": "status"}), Duration::from_secs(2))
}

pub fn shutdown_worker(endpoint: &str) -> Result<Value> {
    roundtrip(
        endpoint,
        &json!({"type": "shutdown"}),
        Duration::from_secs(3),
    )
}

/// 将单次 RPC 请求发送至 `otoha-runtime` 并将连接失败统一映射为 `RUNTIME_OFFLINE`，业务失败保留结构化错误码。
pub fn call_rpc(endpoint: &str, req: &Value, timeout: Duration) -> CtlResult<Value> {
    let val = roundtrip(endpoint, req, timeout).map_err(|e| {
        CtlError::runtime_offline(format!(
            "无法连接本地 otoha-runtime 守护进程（{endpoint}）：{e}"
        ))
    })?;
    check_reply_ok(val)
}

/// 发送支持流式进度回推的 RPC 请求（每条 `progress` 事件反序列化为强类型 `UpdateProgressEvent`）。
pub fn call_rpc_stream<F>(
    endpoint: &str,
    req: &Value,
    timeout: Duration,
    mut on_progress: F,
) -> CtlResult<Value>
where
    F: FnMut(UpdateProgressEvent),
{
    call_rpc_stream_raw(endpoint, req, timeout, |ev| {
        if let Ok(parsed) = serde_json::from_value::<UpdateProgressEvent>(ev) {
            on_progress(parsed);
        }
    })
}

/// 发送支持流式进度回推的 RPC 请求并直接透传原始 JSON 进度事件（供 Tauri 前端事件转发使用）。
pub fn call_rpc_stream_raw<F>(
    endpoint: &str,
    req: &Value,
    timeout: Duration,
    on_progress: F,
) -> CtlResult<Value>
where
    F: FnMut(Value),
{
    let val = roundtrip_stream(endpoint, req, timeout, on_progress).map_err(|e| {
        CtlError::runtime_offline(format!(
            "无法连接本地 otoha-runtime 守护进程（{endpoint}）：{e}"
        ))
    })?;
    check_reply_ok(val)
}

fn check_reply_ok(val: Value) -> CtlResult<Value> {
    if val.get("ok").and_then(Value::as_bool) == Some(false) {
        let msg = val
            .get("error")
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
            .unwrap_or("守护进程返回未知错误")
            .to_owned();
        let code = ErrorCode::from_json_value(val.get("code"));
        return Err(CtlError::new(code, msg));
    }
    Ok(val)
}
