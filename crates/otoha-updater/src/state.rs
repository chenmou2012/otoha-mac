//! 更新器独占运行态与验签目录缓存（`updater_state.json`）。
//!
//! 职责边界：
//! - 用户可编辑的更新偏好持久化在主配置 `config.json::updater`（直接通过共享 `ConfigStore` 访问）；
//! - 本文件仅持久化与单台设备绑定或周期性变动的运行态（签名目录缓存、防回放序号、本机匿名 UUID、回滚记录、失败退避、待装包信息）；
//! - 因 `otoha-updater` 常驻于单一 `otoha-runtime` 守护进程内部，进程内互斥即可保证并发安全，不再依赖跨进程文件锁。
//!
//! 许可证：GPL-3.0-or-later

use crate::types::{SignedCatalogEnvelope, StagedAppUpdate, UpdaterSettingsView};
use anyhow::Result;
use otoha_protocol::types::UpdaterConfig;
use otoha_storage::paths::write_atomic_json_private;
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, fs, path::Path, sync::Mutex};

/// 持久化到 `updater_state.json` 的易变运行态与验签缓存。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct UpdaterPersistedState {
    #[serde(default)]
    pub client_id: Option<String>,
    #[serde(default)]
    pub last_telemetry_utc_day: Option<String>,
    #[serde(default)]
    pub previous_model_id: Option<String>,
    #[serde(default)]
    pub last_auto_updated_model_id: Option<String>,
    #[serde(default)]
    pub last_verified_seq: u64,
    #[serde(default)]
    pub last_verified_published_at: Option<String>,
    #[serde(default)]
    pub last_checked_at: Option<String>,
    #[serde(default)]
    pub last_etag: Option<String>,
    #[serde(default)]
    pub dismissed_announcement_ids: Vec<String>,
    #[serde(default)]
    pub failed_model_attempts: BTreeMap<String, u32>,
    #[serde(default)]
    pub cached_envelope: Option<SignedCatalogEnvelope>,
    #[serde(default)]
    pub staged_app_update: Option<StagedAppUpdate>,
    #[serde(default)]
    pub last_error: Option<String>,
}

impl UpdaterPersistedState {
    /// 归一化运行态字段并强制执行平台安全约束。
    pub fn sanitize(&mut self, telemetry_enabled: bool) {
        if !crate::platform::can_auto_update_app() {
            self.staged_app_update = None;
        }
        if telemetry_enabled && self.client_id.is_none() {
            self.client_id = Some(uuid::Uuid::new_v4().to_string());
        }
        if !telemetry_enabled {
            self.client_id = None;
            self.last_telemetry_utc_day = None;
        }
        if self.dismissed_announcement_ids.len() > 256 {
            let keep_from = self.dismissed_announcement_ids.len() - 256;
            self.dismissed_announcement_ids.drain(0..keep_from);
        }
    }

    /// 结合主配置 `UpdaterConfig` 生成面向 UI 与 CLI 的完整视图。
    pub fn to_settings_view(&self, cfg: &UpdaterConfig) -> UpdaterSettingsView {
        UpdaterSettingsView {
            consent_decided: cfg.consent_decided,
            update_check_enabled: cfg.update_check_enabled,
            telemetry_enabled: cfg.telemetry_enabled,
            client_id: self.client_id.clone(),
            last_telemetry_utc_day: self.last_telemetry_utc_day.clone(),
            auto_update_model: cfg.auto_update_model,
            auto_update_packs: cfg.auto_update_packs,
            model_update_scope: cfg.model_update_scope.clone(),
            auto_download_app_update: cfg.auto_download_app_update,
            channel: cfg.channel.clone(),
            pinned_model_id: cfg.pinned_model_id.clone(),
            previous_model_id: self.previous_model_id.clone(),
            last_auto_updated_model_id: self.last_auto_updated_model_id.clone(),
            custom_endpoint: cfg.custom_endpoint.clone(),
        }
    }
}

/// 仅从磁盘加载 `updater_state.json`（不修改文件）。
pub fn load_state_from_disk(state_path: &Path, telemetry_enabled: bool) -> UpdaterPersistedState {
    let mut st = fs::read(state_path)
        .ok()
        .and_then(|b| serde_json::from_slice::<UpdaterPersistedState>(&b).ok())
        .unwrap_or_default();
    st.sanitize(telemetry_enabled);
    st
}

/// 进程内序列化持久化 `updater_state.json`。
pub fn mutate_persisted_state<F>(
    state_io_lock: &Mutex<()>,
    state_path: &Path,
    telemetry_enabled: bool,
    f: F,
) -> Result<UpdaterPersistedState>
where
    F: FnOnce(&mut UpdaterPersistedState),
{
    let _guard = state_io_lock.lock().unwrap();
    let mut state = load_state_from_disk(state_path, telemetry_enabled);
    f(&mut state);
    state.sanitize(telemetry_enabled);
    write_atomic_json_private(state_path, &state)?;
    Ok(state)
}
