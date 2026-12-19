//! Linux 自托管便携安装目录探测与自更新安全阀。
//!
//! 实际的便携包安全解压、单次提权原子安装系统 Fcitx5 插件（`libotoha.so` + `libotohaui.so`）、
//! 原子软链切换、服务重启与 5 秒健康回滚已统一收口至无网络前台执行器
//! `crates/otoha-ctl/src/installer/mod.rs`（`otohactl apply-bundle`），
//! 从而在不放松 `otoha-worker.service` `NoNewPrivileges=true` 沙箱的前提下由桌面会话或 TTY 正确提权。
//!
//! 许可证：GPL-3.0-or-later

#[cfg(unix)]
use std::path::PathBuf;
#[cfg(target_os = "linux")]
use std::{fs, path::Path};

/// 返回自托管安装根目录（优先 `OTOHA_HOME`，否则 `~/.otoha`，复用 `otoha-protocol` 单源解析）。
#[cfg(unix)]
pub fn otoha_home_dir() -> Option<PathBuf> {
    otoha_protocol::paths::otoha_home_dir()
}

/// 校验给定 `home` 与当前进程可执行路径是否属于受 `install.sh` 托管的便携安装。
///
/// 双重安全阀：
/// 1. 存在 `OTOHA_HOME/install-manifest.json`（保留社区包/只读 `/nix/store` 零补丁禁自更新语义）；
/// 2. 当前进程可执行文件的规范路径必须落在 `OTOHA_HOME` 目录内（防止源码 `target/release` 或系统包误触发自更新覆盖 `~/.otoha`）。
#[cfg(target_os = "linux")]
pub(crate) fn is_self_managed_linux_install_for(home: &Path, current_exe: &Path) -> bool {
    if !home.join("install-manifest.json").is_file() {
        return false;
    }
    let Ok(home_canon) = fs::canonicalize(home) else {
        return false;
    };
    let Ok(exe_canon) = fs::canonicalize(current_exe) else {
        return false;
    };
    exe_canon.starts_with(&home_canon)
}

/// 检测当前 Linux 进程是否为 `install.sh` 管理的自托管便携安装。
#[cfg(target_os = "linux")]
pub fn is_self_managed_linux_install() -> bool {
    let Some(home) = otoha_home_dir() else {
        return false;
    };
    let Ok(exe) = std::env::current_exe() else {
        return false;
    };
    is_self_managed_linux_install_for(&home, &exe)
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::*;

    #[test]
    fn self_managed_gate_requires_manifest_and_exe_inside_otoha_home() {
        let base = std::env::temp_dir().join(format!(
            "otoha-portable-gate-{}",
            uuid::Uuid::new_v4()
        ));
        let home = base.join("otoha-home");
        let bin_dir = home.join("releases/v0.5.0-rc.2/bin");
        let ext_dir = base.join("dev-target");
        fs::create_dir_all(&bin_dir).unwrap();
        fs::create_dir_all(&ext_dir).unwrap();

        let home_exe = bin_dir.join("otoha-runtime");
        let ext_exe = ext_dir.join("otoha-runtime");
        fs::write(&home_exe, b"bin").unwrap();
        fs::write(&ext_exe, b"bin").unwrap();

        // 1. 缺少 install-manifest.json 时即使可执行文件在 OTOHA_HOME 内也不允许自更新
        assert!(!is_self_managed_linux_install_for(&home, &home_exe));

        // 2. 存在 install-manifest.json 且进程位于 OTOHA_HOME 内（含 current 软链）允许自更新
        fs::write(home.join("install-manifest.json"), "{}\n").unwrap();
        assert!(is_self_managed_linux_install_for(&home, &home_exe));
        let cur_link = home.join("current");
        std::os::unix::fs::symlink(home.join("releases/v0.5.0-rc.2"), &cur_link).unwrap();
        assert!(is_self_managed_linux_install_for(
            &home,
            &cur_link.join("bin/otoha-runtime")
        ));

        // 3. 进程位于 OTOHA_HOME 之外（如源码构建或系统包）时，即使宿主曾装过 ~/.otoha 也拒绝自更新
        assert!(!is_self_managed_linux_install_for(&home, &ext_exe));

        let _ = fs::remove_dir_all(&base);
    }
}
