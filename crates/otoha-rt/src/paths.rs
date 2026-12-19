//! 纯本地目录路径与私有原子写盘辅助（零网络、零 SQLite）。
//!
//! 许可证：GPL-3.0-or-later

use anyhow::Result;
use serde::Serialize;
use std::path::{Path, PathBuf};

/// 返回默认配置文件路径（`~/.config/otoha/config.json`，支持 `OTOHA_CONFIG_PATH`）。
pub fn default_config_path() -> PathBuf {
    if let Ok(p) = std::env::var("OTOHA_CONFIG_PATH")
        && !p.is_empty()
    {
        return PathBuf::from(p);
    }
    if let Ok(xdg) = std::env::var("XDG_CONFIG_HOME")
        && !xdg.is_empty()
    {
        return PathBuf::from(xdg).join("otoha/config.json");
    }
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
    PathBuf::from(home).join(".config/otoha/config.json")
}

/// 返回默认数据目录路径（`~/.local/share/otoha`）。
pub fn default_data_dir() -> PathBuf {
    if let Ok(xdg) = std::env::var("XDG_DATA_HOME")
        && !xdg.is_empty()
    {
        return PathBuf::from(xdg).join("otoha");
    }
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
    PathBuf::from(home).join(".local/share/otoha")
}

/// 返回按优先级排列的只读系统/内置模型目录。
pub fn system_models_dirs() -> Vec<PathBuf> {
    if std::env::var("OTOHA_NO_SYSTEM_MODELS").as_deref() == Ok("1") {
        return Vec::new();
    }
    let mut dirs = Vec::new();
    if let Ok(exe) = std::env::current_exe()
        && let Some(exe_dir) = exe.parent()
    {
        dirs.push(exe_dir.join("../models"));
        dirs.push(exe_dir.join("../../../models"));
        dirs.push(exe_dir.join("../share/otoha/models"));
    }
    if let Ok(home_override) = std::env::var("OTOHA_HOME")
        && !home_override.trim().is_empty()
    {
        dirs.push(PathBuf::from(home_override.trim()).join("models"));
    } else if let Ok(home) = std::env::var("HOME")
        && !home.is_empty()
    {
        dirs.push(PathBuf::from(home).join(".otoha/models"));
    }
    dirs.push(PathBuf::from("/usr/share/otoha/models"));
    dirs.push(PathBuf::from("/usr/local/share/otoha/models"));
    dirs
}

/// 创建用户私有目录（拒绝符号链接，Unix `0700`）。
pub fn ensure_private_dir(dir: &Path) -> Result<()> {
    otoha_protocol::fs_util::ensure_private_dir_no_symlink(dir)
}

/// 以原子临时文件替换方式写入 JSON 并限制为仅当前用户可读写（Unix `0600`）。
pub fn write_atomic_json_private<T: Serialize>(path: &Path, value: &T) -> Result<()> {
    otoha_protocol::fs_util::atomic_write_json_private(path, value)
}

/// 原子更新历史 `~/.local/share/otoha/model` 软链指向目标模型目录。
pub fn update_model_symlink(link: &Path, target: &Path) {
    if let Err(e) = otoha_protocol::fs_util::atomic_swap_symlink(link, target) {
        eprintln!(
            "otoha-rt: 原子切换模型软链失败（{} -> {}）：{e}",
            link.display(),
            target.display()
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn write_atomic_json_private_is_safe_under_concurrent_writes() {
        let dir = std::env::temp_dir().join(format!(
            "otoha-atomic-json-test-{}",
            uuid::Uuid::new_v4()
        ));
        let target = dir.join("state.json");
        let mut handles = Vec::new();
        for tid in 0..8usize {
            let p = target.clone();
            handles.push(std::thread::spawn(move || {
                for iter in 0..16usize {
                    let payload = serde_json::json!({ "tid": tid, "iter": iter });
                    write_atomic_json_private(&p, &payload).unwrap();
                }
            }));
        }
        for h in handles {
            h.join().unwrap();
        }
        let content = fs::read_to_string(&target).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&content).unwrap();
        assert!(parsed.get("tid").is_some());
        let stray_tmp: Vec<_> = fs::read_dir(&dir)
            .unwrap()
            .flatten()
            .filter(|e| e.file_name().to_string_lossy().contains(".tmp."))
            .collect();
        assert!(stray_tmp.is_empty(), "不应残留临时文件：{stray_tmp:?}");
        let _ = fs::remove_dir_all(&dir);
    }
}
