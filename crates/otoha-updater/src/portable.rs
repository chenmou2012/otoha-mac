//! Linux 自托管便携安装目录探测。
//!
//! 实际的便携包安全解压、单次提权原子安装系统 Fcitx5 插件（`libotoha.so` + `libotohaui.so`）、
//! 原子软链切换、服务重启与 5 秒健康回滚已统一收口至无网络前台执行器
//! `crates/otoha-ctl/src/installer/mod.rs`（`otohactl apply-bundle`），
//! 从而在不放松 `otoha-worker.service` `NoNewPrivileges=true` 沙箱的前提下由桌面会话或 TTY 正确提权。
//!
//! 许可证：GPL-3.0-or-later

#[cfg(unix)]
use std::path::PathBuf;

/// 返回自托管安装根目录（优先 `OTOHA_HOME`，否则 `~/.otoha`）。
#[cfg(unix)]
pub fn otoha_home_dir() -> Option<PathBuf> {
    if let Ok(custom) = std::env::var("OTOHA_HOME")
        && !custom.trim().is_empty()
    {
        return Some(PathBuf::from(custom.trim()));
    }
    let home = std::env::var("HOME").ok()?;
    if home.is_empty() {
        return None;
    }
    Some(PathBuf::from(home).join(".otoha"))
}

/// 检测当前 Linux 环境是否为 `install.sh` 管理的自托管安装（存在 `install-manifest.json`）。
#[cfg(target_os = "linux")]
pub fn is_self_managed_linux_install() -> bool {
    otoha_home_dir().is_some_and(|dir| dir.join("install-manifest.json").is_file())
}
