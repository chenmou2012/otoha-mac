//! Otoha Studio 异步 IPC 与宿主机服务托管桥接层（零网络，底层复用 `otoha-svc`）。
//!
//! 与 `otohactl` 共享同一套 `systemd --user`（Linux）/ `launchd`（macOS）托管、自定义
//! `OTOHA_WORKER_SOCKET` 隔离、可执行位探测与结构化错误码解析，杜绝 CLI 与图形面板行为漂移。
//!
//! 许可证：GPL-3.0-or-later

use anyhow::{Result, anyhow, bail};
use otoha_protocol::types::ServiceStatus;
use otoha_svc::{ipc, service};
use serde_json::Value;
use std::time::Duration;

/// 返回当前生效的本地 Unix Socket 地址（支持 `OTOHA_WORKER_SOCKET` 覆盖）。
pub fn endpoint() -> String {
    ipc::default_endpoint()
}

/// 同步向指定端点发送单次 JSON RPC 并校验响应（供托盘与端到端测试使用）。
pub fn rpc_at_blocking(ep: &str, req: &Value, timeout: Duration) -> Result<Value> {
    ipc::call_rpc(ep, req, timeout).map_err(anyhow::Error::new)
}

/// 同步向默认端点发送单次 JSON RPC。
pub fn rpc_blocking(req: &Value, timeout: Duration) -> Result<Value> {
    rpc_at_blocking(&endpoint(), req, timeout)
}

/// 异步向默认端点发送单次 JSON RPC（在阻塞线程池执行 Unix Socket 往返，不阻塞 Tauri 主循环）。
pub async fn rpc(req: Value, timeout: Duration) -> Result<Value> {
    let ep = endpoint();
    tokio::task::spawn_blocking(move || rpc_at_blocking(&ep, &req, timeout))
        .await
        .map_err(|e| anyhow!("IPC 任务执行异常：{e}"))?
}

/// 异步向默认端点发送支持流式进度回推的 JSON RPC（每条 `progress` 事件实时回调 `on_progress`）。
pub async fn rpc_stream<F>(req: Value, timeout: Duration, on_progress: F) -> Result<Value>
where
    F: FnMut(Value) + Send + 'static,
{
    let ep = endpoint();
    tokio::task::spawn_blocking(move || {
        ipc::call_rpc_stream_raw(&ep, &req, timeout, on_progress).map_err(anyhow::Error::new)
    })
    .await
    .map_err(|e| anyhow!("IPC 流式任务执行异常：{e}"))?
}

/// 构造离线状态下的本地服务状态快照（复用 `otoha-svc` 统一探测）。
pub fn offline_service_status() -> ServiceStatus {
    service::query_service_status_with_online(false)
}

/// 确保本地 `otoha-runtime` 在线（遵循 `OTOHA_WORKER_SOCKET` / `OTOHA_RUNTIME_BIN` 隔离规则）。
pub async fn ensure_runtime_online() -> Result<()> {
    let ep = endpoint();
    tokio::task::spawn_blocking(move || {
        if ipc::get_status(&ep).is_ok() {
            return Ok(());
        }
        service::spawn_platform_worker(&ep)
    })
    .await
    .map_err(|e| anyhow!("拉起守护进程任务异常：{e}"))?
}

/// 平滑重启本地 `otoha-runtime` 守护进程（遵循自定义端点隔离，优先平台服务托管，回退 IPC shutdown + 拉起）。
pub async fn restart_runtime_service() -> Result<String> {
    let ep = endpoint();
    tokio::task::spawn_blocking(move || service::restart_runtime(&ep))
        .await
        .map_err(|e| anyhow!("重启守护进程任务异常：{e}"))?
}

/// 供离线诊断或自定义错误格式化时保留结构化 `CtlError` 语义校验。
#[allow(dead_code)]
pub fn ensure_runtime_or_err(ep: &str) -> Result<()> {
    match service::ensure_runtime(ep, true) {
        service::BootstrapOutcome::AlreadyOnline | service::BootstrapOutcome::Started { .. } => {
            Ok(())
        }
        service::BootstrapOutcome::FailedNotified { last_error, .. } => {
            bail!("无法拉起本地 otoha-runtime 守护进程：{last_error}")
        }
    }
}
