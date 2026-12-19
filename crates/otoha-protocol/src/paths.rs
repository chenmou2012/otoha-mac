//! 跨 crate 统一的纯 `std` XDG 与 `OTOHA_HOME` 目录解析原语。
//!
//! 许可证：GPL-3.0-or-later

use std::path::PathBuf;

/// 判断开关型环境变量是否显式设置为 `"1"`。
pub fn env_flag_enabled(name: &str) -> bool {
    std::env::var(name).is_ok_and(|v| v == "1")
}

/// 读取非空用户主目录（Unix `HOME` / Windows `USERPROFILE`）。
pub fn home_dir() -> Option<PathBuf> {
    #[cfg(windows)]
    {
        std::env::var("USERPROFILE")
            .or_else(|_| std::env::var("HOME"))
            .ok()
            .filter(|s| !s.trim().is_empty())
            .map(PathBuf::from)
    }
    #[cfg(not(windows))]
    {
        std::env::var("HOME")
            .ok()
            .filter(|s| !s.trim().is_empty())
            .map(PathBuf::from)
    }
}

/// 返回 Otoha 便携安装根目录（支持 `OTOHA_HOME`，默认 `$HOME/.otoha`）。
pub fn otoha_home_dir() -> Option<PathBuf> {
    if let Ok(custom) = std::env::var("OTOHA_HOME")
        && !custom.trim().is_empty()
    {
        return Some(PathBuf::from(custom.trim()));
    }
    home_dir().map(|h| h.join(".otoha"))
}

/// 返回 XDG 配置根目录（`$XDG_CONFIG_HOME` 或 `$HOME/.config`）。
pub fn xdg_config_home() -> Option<PathBuf> {
    if let Ok(xdg) = std::env::var("XDG_CONFIG_HOME")
        && !xdg.trim().is_empty()
    {
        return Some(PathBuf::from(xdg.trim()));
    }
    home_dir().map(|h| h.join(".config"))
}

/// 返回 XDG 数据根目录（`$XDG_DATA_HOME` 或 `$HOME/.local/share`）。
pub fn xdg_data_home() -> Option<PathBuf> {
    if let Ok(xdg) = std::env::var("XDG_DATA_HOME")
        && !xdg.trim().is_empty()
    {
        return Some(PathBuf::from(xdg.trim()));
    }
    home_dir().map(|h| h.join(".local/share"))
}

/// 返回 XDG 状态根目录（`$XDG_STATE_HOME` 或 `$HOME/.local/state`）。
pub fn xdg_state_home() -> Option<PathBuf> {
    if let Ok(xdg) = std::env::var("XDG_STATE_HOME")
        && !xdg.trim().is_empty()
    {
        return Some(PathBuf::from(xdg.trim()));
    }
    home_dir().map(|h| h.join(".local/state"))
}

/// 返回 XDG 缓存根目录（`$XDG_CACHE_HOME` 或 `$HOME/.cache`）。
pub fn xdg_cache_home() -> Option<PathBuf> {
    if let Ok(xdg) = std::env::var("XDG_CACHE_HOME")
        && !xdg.trim().is_empty()
    {
        return Some(PathBuf::from(xdg.trim()));
    }
    home_dir().map(|h| h.join(".cache"))
}

/// 返回默认 Otoha 配置目录（`$XDG_CONFIG_HOME/otoha` 或 `~/.config/otoha`）。
pub fn default_config_dir() -> PathBuf {
    xdg_config_home()
        .unwrap_or_else(|| PathBuf::from(".config"))
        .join("otoha")
}

/// 返回默认 Otoha 数据目录（`$XDG_DATA_HOME/otoha` 或 `~/.local/share/otoha`）。
pub fn default_data_dir() -> PathBuf {
    xdg_data_home()
        .unwrap_or_else(|| PathBuf::from(".local/share"))
        .join("otoha")
}

/// 返回默认 Otoha 运行态目录（支持 `OTOHA_STATE_DIR`，默认 `$XDG_STATE_HOME/otoha`）。
pub fn default_state_dir() -> PathBuf {
    if let Ok(p) = std::env::var("OTOHA_STATE_DIR")
        && !p.trim().is_empty()
    {
        return PathBuf::from(p.trim());
    }
    xdg_state_home()
        .unwrap_or_else(|| PathBuf::from(".local/state"))
        .join("otoha")
}

/// 返回默认 Otoha 缓存目录（`$XDG_CACHE_HOME/otoha` 或 `~/.cache/otoha`）。
pub fn default_cache_dir() -> PathBuf {
    xdg_cache_home()
        .unwrap_or_else(|| PathBuf::from(".cache"))
        .join("otoha")
}
