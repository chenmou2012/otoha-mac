//! `otoha-ctl` 薄型 CLI 控制面库（零网络依赖，复用 `otoha-svc` 直连 `otoha-runtime` 与管理 `systemd --user`）。
//!
//! 许可证：GPL-3.0-or-later

pub mod cli;
pub mod installer;

pub use otoha_svc::{error, ipc, notify, service};
