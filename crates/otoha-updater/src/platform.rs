//! Linux 平台更新能力探测（仅支持官方维护的 Linux 平台）。
//!
//! 许可证：GPL-3.0-or-later

/// 返回当前协议约定操作系统标识（Linux 官方维护版返回 `"linux"`）。
pub fn current_os() -> &'static str {
    #[cfg(target_os = "linux")]
    {
        "linux"
    }
    #[cfg(not(target_os = "linux"))]
    {
        std::env::consts::OS
    }
}

/// 返回当前协议约定 CPU 架构标识（`"x86_64"` 或 `"aarch64"`）。
pub fn current_arch() -> &'static str {
    #[cfg(target_arch = "x86_64")]
    {
        "x86_64"
    }
    #[cfg(target_arch = "aarch64")]
    {
        "aarch64"
    }
    #[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
    {
        std::env::consts::ARCH
    }
}

/// 当前平台是否允许自动下载并执行程序本体更新：
/// 仅当 Linux 环境通过 `install.sh` 安装到 `~/.otoha/`（存在 `install-manifest.json`）时支持原子槽位升级。
pub fn can_auto_update_app() -> bool {
    #[cfg(target_os = "linux")]
    {
        super::portable::is_self_managed_linux_install()
    }
    #[cfg(not(target_os = "linux"))]
    {
        false
    }
}

/// 返回 Linux 通用安装脚本升级提示命令。
pub fn linux_upgrade_command_hint() -> &'static str {
    "curl -fsSL https://dl.otoha.madoromi.dev/install.sh | sh"
}
