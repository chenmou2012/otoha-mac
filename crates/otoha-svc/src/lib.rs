//! Otoha 宿主机服务托管、本地 Unix Socket IPC 与桌面通知公共库（零网络、零 `pgp`、零 `clap`）。
//!
//! 供 `otoha-ctl` 与 `otoha-studio` 平级复用，保证 CLI 与图形面板在服务启停、自定义 Socket 隔离、
//! 二进制定位与结构化错误码语义上完全一致。
//!
//! 许可证：GPL-3.0-or-later

pub mod error;
pub mod ipc;
pub mod notify;
pub mod service;
