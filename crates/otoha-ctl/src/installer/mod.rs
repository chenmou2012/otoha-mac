//! Linux 便携程序包统一安装与原子升级执行器（`install.sh`、`otohactl` 与 Otoha Studio 唯一共享核心）。
//!
//! 职责边界：
//! - 零网络依赖：仅处理本地已下载并完成签名/哈希校验的 `.tar.gz` 便携包或已解压目录；
//! - 在用户前台会话（GUI 或 TTY）中执行，不受 `otoha-worker.service` `NoNewPrivileges=true` 沙箱阻断；
//! - 单次提权（GUI 下 `pkexec`、终端下 `sudo`）原子替换全部发生变更的系统 Fcitx5 插件
//!   （`libotoha.so` 与 `libotohaui.so`），零变更时完全免提权；
//! - 统一维护 `~/.otoha/current` 原子软链、`~/.local/bin` 入口、Fcitx5 配置文件/主题、
//!   桌面快捷方式/图标、`install-manifest.json`、服务重启与 5 秒健康检查自动回滚。
//!
//! 许可证：GPL-3.0-or-later

#[cfg(unix)]
use anyhow::{Context, Result, bail, ensure};
#[cfg(unix)]
use chrono::Utc;
#[cfg(unix)]
use flate2::read::GzDecoder;
#[cfg(unix)]
use serde::{Deserialize, Serialize};
#[cfg(unix)]
use sha2::{Digest, Sha256};
#[cfg(unix)]
use std::{
    fs::{self, File, OpenOptions},
    io::{self, BufReader, Read, Write},
    os::unix::fs::PermissionsExt,
    path::{Component, Path, PathBuf},
    process::{Command, Stdio},
    time::{Duration, Instant},
};
#[cfg(unix)]
use tar::{Archive, EntryType};

#[cfg(unix)]
const MAX_ARCHIVE_ENTRIES: usize = 2048;
#[cfg(unix)]
const MAX_SINGLE_FILE_BYTES: u64 = 128 * 1024 * 1024;
#[cfg(unix)]
const MAX_TOTAL_UNCOMPRESSED_BYTES: u64 = 384 * 1024 * 1024;
#[cfg(unix)]
const DELEGATED_ENV: &str = "OTOHA_APPLY_BUNDLE_DELEGATED";

/// Fcitx5 共享插件文件名清单（唯一事实源：按序差分检测并单次提权原子替换）。
#[cfg(unix)]
const FCITX5_ADDON_SO_NAMES: &[&str] = &["libotoha.so", "libotohaui.so"];

/// 安装模式偏好。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InstallModePref {
    /// 升级时沿用 `install-manifest.json`；全新安装时优先 `system_addon`，失败回退 `user_only`。
    Auto,
    /// 强制系统 Fcitx5 插件目录模式。
    System,
    /// 强制纯用户态模式（`~/.otoha/fcitx5` + `environment.d`）。
    User,
}

/// 统一便携包落盘与升级选项。
#[derive(Debug, Clone)]
pub struct ApplyBundleOptions {
    /// 待安装的 `.tar.gz` 路径（与 `staged_dir` 二选一）。
    pub archive_path: Option<PathBuf>,
    /// 已安全解压并展开根目录的临时暂存目录（用于新版 `otohactl` 自举委托）。
    pub staged_dir: Option<PathBuf>,
    pub version: String,
    pub expected_sha256: Option<String>,
    pub expected_size_bytes: Option<u64>,
    pub mode: InstallModePref,
    /// 由 GUI（Otoha Studio）触发：提权优先走 `pkexec` 唤起桌面认证框。
    pub gui: bool,
    /// 首次安装 / 覆盖重装引导模式（`install.sh` 调用）：无旧版本时不执行回滚，sudo 拒绝时自动回退 `user_only`。
    pub bootstrap: bool,
    /// 升级完成后自动拉起新版 `otoha-studio`。
    pub relaunch_studio: bool,
    /// 跳过服务重启与健康检查（供 `install.sh` 在基础模型就绪后再统一启动服务）。
    pub skip_service_restart: bool,
    /// 覆盖默认本地守护进程 IPC 端点（用于健康检查与清理暂存标记）。
    pub endpoint: String,
    /// 覆盖默认命令软链暴露目录（默认 `~/.local/bin`）。
    pub bin_dir: Option<PathBuf>,
}

/// 统一落盘/升级执行结果。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApplyBundleOutcome {
    pub version: String,
    pub install_mode: String,
    pub fcitx5_addon_dir: String,
    pub addon_updated: bool,
    pub updated_addons: Vec<String>,
    pub need_relogin: bool,
    pub message: String,
}

/// 自托管安装清单（与 `otoha-updater` 保持完全兼容的 JSON 格式）。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstallManifest {
    pub schema_version: u32,
    pub install_mode: String,
    pub current_version: String,
    #[serde(default)]
    pub fcitx5_addon_dir: Option<String>,
    #[serde(default)]
    pub updated_at: String,
}

#[cfg(not(unix))]
pub fn apply_linux_bundle(_opts: &ApplyBundleOptions) -> anyhow::Result<ApplyBundleOutcome> {
    anyhow::bail!("apply-bundle 仅支持 Linux 便携安装环境")
}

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

#[cfg(unix)]
fn default_bin_dir() -> Option<PathBuf> {
    if let Ok(custom) = std::env::var("OTOHA_BIN_DIR")
        && !custom.trim().is_empty()
    {
        return Some(PathBuf::from(custom.trim()));
    }
    let home = std::env::var("HOME").ok()?;
    if home.is_empty() {
        return None;
    }
    Some(PathBuf::from(home).join(".local/bin"))
}

#[cfg(unix)]
fn validate_release_version(version: &str) -> Result<()> {
    ensure!(
        !version.is_empty()
            && version.len() <= 64
            && !version.starts_with('.')
            && version
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_')),
        "版本号包含非法字符：{version}"
    );
    Ok(())
}

#[cfg(unix)]
fn sanitize_rel_path(path: &Path) -> Result<PathBuf> {
    let mut clean = PathBuf::new();
    for comp in path.components() {
        match comp {
            Component::Normal(part) => {
                let s = part.to_string_lossy();
                ensure!(!s.is_empty() && !s.contains('\\'), "归档内包含非法文件名：{s}");
                clean.push(part);
            }
            Component::CurDir => {}
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                bail!("归档内检测到非法路径穿越：{}", path.display());
            }
        }
    }
    Ok(clean)
}

#[cfg(unix)]
fn ensure_no_symlink_ancestors(dest_dir: &Path, rel: &Path, check_leaf: bool) -> Result<()> {
    let comps: Vec<_> = rel.components().collect();
    let limit = if check_leaf {
        comps.len()
    } else {
        comps.len().saturating_sub(1)
    };
    let mut cur = dest_dir.to_path_buf();
    for comp in comps.into_iter().take(limit) {
        cur.push(comp);
        if let Ok(meta) = fs::symlink_metadata(&cur) {
            ensure!(
                !meta.file_type().is_symlink(),
                "升级归档路径穿越已有符号链接：{}",
                rel.display()
            );
        }
    }
    Ok(())
}

/// 流式安全解压 `.tar.gz` 到空目录 `dest_dir`，拒绝路径穿越、解压炸弹与越界链接。
#[cfg(unix)]
pub fn safe_extract_tar_gz(
    archive_path: &Path,
    dest_dir: &Path,
    allow_rel_symlinks: bool,
) -> Result<()> {
    ensure!(
        archive_path.is_file(),
        "升级归档文件不存在：{}",
        archive_path.display()
    );
    fs::create_dir_all(dest_dir)?;

    let file = File::open(archive_path)
        .with_context(|| format!("无法打开升级归档：{}", archive_path.display()))?;
    let gz = GzDecoder::new(BufReader::new(file));
    let mut archive = Archive::new(gz);

    let mut entry_count: usize = 0;
    let mut total_bytes: u64 = 0;

    for entry_res in archive.entries().context("读取升级归档条目失败")? {
        let mut entry = entry_res.context("解析升级归档条目失败")?;
        entry_count += 1;
        ensure!(
            entry_count <= MAX_ARCHIVE_ENTRIES,
            "升级归档条目数超过安全上限（最多 {MAX_ARCHIVE_ENTRIES} 项）"
        );

        let etype = entry.header().entry_type();
        let raw_path = entry.path().context("读取归档条目路径失败")?.into_owned();
        let rel = sanitize_rel_path(&raw_path)?;
        if rel.as_os_str().is_empty() {
            continue;
        }
        let target = dest_dir.join(&rel);

        match etype {
            EntryType::Directory => {
                ensure_no_symlink_ancestors(dest_dir, &rel, true)?;
                fs::create_dir_all(&target)?;
            }
            EntryType::Regular => {
                ensure_no_symlink_ancestors(dest_dir, &rel, true)?;
                let declared_size = entry.size();
                ensure!(
                    declared_size <= MAX_SINGLE_FILE_BYTES,
                    "升级归档单文件体积超限：{} ({declared_size} 字节)",
                    rel.display()
                );
                if let Some(parent) = target.parent() {
                    fs::create_dir_all(parent)?;
                }
                let mut out_file = OpenOptions::new()
                    .write(true)
                    .create_new(true)
                    .open(&target)
                    .with_context(|| format!("创建解压文件失败：{}", target.display()))?;
                let remaining = MAX_TOTAL_UNCOMPRESSED_BYTES.saturating_sub(total_bytes);
                let cap = remaining.min(MAX_SINGLE_FILE_BYTES);
                let mut limited = (&mut entry).take(cap.saturating_add(1));
                let written = io::copy(&mut limited, &mut out_file)?;
                ensure!(
                    written <= cap,
                    "升级归档解压总体积超过安全上限（最多 {} MiB）",
                    MAX_TOTAL_UNCOMPRESSED_BYTES / (1024 * 1024)
                );
                total_bytes = total_bytes.saturating_add(written);
                if let Ok(mode) = entry.header().mode() {
                    let safe_mode = mode & 0o777;
                    let _ = fs::set_permissions(&target, fs::Permissions::from_mode(safe_mode));
                }
            }
            EntryType::Symlink if allow_rel_symlinks => {
                ensure_no_symlink_ancestors(dest_dir, &rel, false)?;
                ensure!(
                    fs::symlink_metadata(&target).is_err(),
                    "升级归档重复写入符号链接路径：{}",
                    rel.display()
                );
                let link_target = entry
                    .link_name()
                    .context("读取符号链接目标失败")?
                    .context("符号链接目标为空")?
                    .into_owned();
                ensure!(
                    !link_target.is_absolute(),
                    "升级归档拒绝绝对路径符号链接：{}",
                    link_target.display()
                );
                let parent_rel = rel.parent().unwrap_or_else(|| Path::new(""));
                let mut depth: i32 = parent_rel
                    .components()
                    .filter(|c| matches!(c, Component::Normal(_)))
                    .count() as i32;
                for c in link_target.components() {
                    match c {
                        Component::Normal(_) => depth += 1,
                        Component::CurDir => {}
                        Component::ParentDir => {
                            depth -= 1;
                            ensure!(
                                depth >= 0,
                                "升级归档符号链接越界：{} -> {}",
                                rel.display(),
                                link_target.display()
                            );
                        }
                        Component::RootDir | Component::Prefix(_) => {
                            bail!("升级归档符号链接非法：{}", link_target.display());
                        }
                    }
                }
                if let Some(parent) = target.parent() {
                    fs::create_dir_all(parent)?;
                }
                std::os::unix::fs::symlink(&link_target, &target)?;
            }
            other => {
                bail!("升级归档包含不支持的条目类型：{other:?}（{}）", rel.display());
            }
        }
    }

    Ok(())
}

#[cfg(unix)]
fn unwrap_single_root_if_needed(dir: &Path, anchor_rel: &str) -> Result<()> {
    if dir.join(anchor_rel).exists() {
        return Ok(());
    }
    let mut entries = Vec::new();
    for item in fs::read_dir(dir)? {
        entries.push(item?.path());
    }
    if entries.len() == 1 && entries[0].is_dir() && entries[0].join(anchor_rel).exists() {
        let inner = entries.pop().unwrap();
        let tmp_inner = dir.join(format!(".otoha-unwrap-stage-{}", uuid::Uuid::new_v4()));
        fs::rename(&inner, &tmp_inner)?;
        for child in fs::read_dir(&tmp_inner)? {
            let src = child?.path();
            let name = src.file_name().context("无效子条目名")?;
            fs::rename(&src, dir.join(name))?;
        }
        fs::remove_dir_all(&tmp_inner)?;
    }
    Ok(())
}

#[cfg(unix)]
fn sha256_file_hex(path: &Path) -> Result<(String, u64)> {
    let f = File::open(path)?;
    let mut reader = BufReader::with_capacity(64 * 1024, f);
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 64 * 1024];
    let mut total = 0u64;
    loop {
        let n = reader.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
        total = total.saturating_add(n as u64);
    }
    Ok((format!("{:x}", hasher.finalize()), total))
}

#[cfg(unix)]
fn verify_archive_if_requested(
    archive: &Path,
    expected_sha256: Option<&str>,
    expected_size: Option<u64>,
) -> Result<()> {
    if expected_sha256.is_none() && expected_size.is_none() {
        return Ok(());
    }
    let (actual_sha, actual_size) = sha256_file_hex(archive)
        .with_context(|| format!("计算升级包哈希失败：{}", archive.display()))?;
    if let Some(size) = expected_size {
        ensure!(
            actual_size == size,
            "升级包字节长度不匹配：预期 {size}，实际 {actual_size}"
        );
    }
    if let Some(sha) = expected_sha256 {
        let expect = sha.trim().to_ascii_lowercase();
        ensure!(
            actual_sha == expect,
            "升级包 SHA-256 校验失败：预期 {expect}，实际 {actual_sha}"
        );
    }
    Ok(())
}

#[cfg(unix)]
fn atomic_swap_symlink(link_path: &Path, target: &Path) -> Result<()> {
    if let Some(parent) = link_path.parent() {
        fs::create_dir_all(parent)?;
    }
    let tmp_link = link_path.with_extension(format!("tmp-{}", uuid::Uuid::new_v4()));
    let _ = fs::remove_file(&tmp_link);
    std::os::unix::fs::symlink(target, &tmp_link)
        .with_context(|| format!("创建临时软链失败：{}", tmp_link.display()))?;
    if let Err(e) = fs::rename(&tmp_link, link_path) {
        let _ = fs::remove_file(&tmp_link);
        return Err(e).with_context(|| format!("原子切换软链失败：{}", link_path.display()));
    }
    Ok(())
}

#[cfg(unix)]
fn atomic_copy_file(src: &Path, dst: &Path, mode: u32) -> Result<()> {
    if let Some(parent) = dst.parent() {
        fs::create_dir_all(parent)?;
    }
    let tmp = dst.with_extension(format!("tmp-{}", uuid::Uuid::new_v4()));
    if let Err(e) = fs::copy(src, &tmp)
        .with_context(|| format!("复制文件失败：{}", src.display()))
        .and_then(|_| {
            fs::set_permissions(&tmp, fs::Permissions::from_mode(mode))
                .with_context(|| format!("设置文件权限失败：{}", tmp.display()))
        })
    {
        let _ = fs::remove_file(&tmp);
        return Err(e);
    }
    if let Err(e) = fs::rename(&tmp, dst) {
        let _ = fs::remove_file(&tmp);
        return Err(e).with_context(|| format!("原子替换文件失败：{}", dst.display()));
    }
    Ok(())
}

#[cfg(unix)]
fn atomic_write_bytes(dst: &Path, bytes: &[u8], mode: u32) -> Result<()> {
    if let Some(parent) = dst.parent() {
        fs::create_dir_all(parent)?;
    }
    let tmp = dst.with_extension(format!("tmp-{}", uuid::Uuid::new_v4()));
    let write_res = (|| -> Result<()> {
        let mut f = OpenOptions::new().write(true).create_new(true).open(&tmp)?;
        f.write_all(bytes)?;
        f.sync_all()?;
        fs::set_permissions(&tmp, fs::Permissions::from_mode(mode))?;
        Ok(())
    })();
    if let Err(e) = write_res {
        let _ = fs::remove_file(&tmp);
        return Err(e);
    }
    if let Err(e) = fs::rename(&tmp, dst) {
        let _ = fs::remove_file(&tmp);
        return Err(e).with_context(|| format!("原子写入文件失败：{}", dst.display()));
    }
    Ok(())
}

#[cfg(unix)]
fn command_in_path(name: &str) -> bool {
    let Some(path_var) = std::env::var_os("PATH") else {
        return false;
    };
    for dir in std::env::split_paths(&path_var) {
        let cand = dir.join(name);
        if let Ok(meta) = fs::metadata(&cand)
            && meta.is_file()
            && (meta.permissions().mode() & 0o111) != 0
        {
            return true;
        }
    }
    false
}

#[cfg(unix)]
fn is_dir_writable(dir: &Path) -> bool {
    if !dir.is_dir() {
        return false;
    }
    let probe = dir.join(format!(".otoha-write-probe-{}", uuid::Uuid::new_v4()));
    match OpenOptions::new().write(true).create_new(true).open(&probe) {
        Ok(_) => {
            let _ = fs::remove_file(&probe);
            true
        }
        Err(_) => false,
    }
}

/// 探测系统级 Fcitx5 插件目录（与历史 `install.sh` 口径完全一致）。
#[cfg(unix)]
pub fn detect_fcitx5_sys_addondir() -> Option<PathBuf> {
    if command_in_path("pkg-config")
        && let Ok(out) = Command::new("pkg-config")
            .args(["--variable=addondir", "Fcitx5Core"])
            .stderr(Stdio::null())
            .output()
        && out.status.success()
    {
        let s = String::from_utf8_lossy(&out.stdout).trim().to_owned();
        if !s.is_empty() && Path::new(&s).is_dir() {
            return Some(PathBuf::from(s));
        }
    }
    for cand in [
        "/usr/lib/fcitx5",
        "/usr/lib64/fcitx5",
        "/usr/lib/x86_64-linux-gnu/fcitx5",
        "/usr/lib/aarch64-linux-gnu/fcitx5",
        "/usr/local/lib/fcitx5",
    ] {
        let p = Path::new(cand);
        if p.is_dir() {
            return Some(p.to_path_buf());
        }
    }
    None
}

/// 单次提权原子安装全部变更的系统 Fcitx5 `.so` 插件：
/// - 目标目录当前用户可直接写入（如 root 或测试目录）时免提权原子替换；
/// - 否则合并为**单次** `pkexec`（GUI 模式）或 `sudo`（TTY 模式）调用，逐个写临时文件再 `mv -f` 原子覆盖，
///   既避免多次弹窗/输密，也消除覆盖正在 mmap 的共享库可能引发的 `SIGBUS`。
#[cfg(unix)]
fn install_system_fcitx5_addons(pairs: &[(PathBuf, PathBuf)], gui: bool) -> Result<()> {
    if pairs.is_empty() {
        return Ok(());
    }
    if pairs
        .iter()
        .all(|(_, dst)| dst.parent().is_some_and(is_dir_writable))
    {
        for (src, dst) in pairs {
            atomic_copy_file(src, dst, 0o755)?;
        }
        return Ok(());
    }

    const ATOMIC_INSTALL_SCRIPT: &str = r#"set -eu
while [ "$#" -ge 2 ]; do
  src="$1"
  dst="$2"
  shift 2
  dir="$(dirname "$dst")"
  mkdir -p "$dir"
  tmp="${dst}.otoha-new.$$"
  install -m 755 "$src" "$tmp"
  mv -f "$tmp" "$dst"
done
"#;

    let has_gui = std::env::var("DISPLAY").is_ok_and(|v| !v.is_empty())
        || std::env::var("WAYLAND_DISPLAY").is_ok_and(|v| !v.is_empty());
    let is_tty = unsafe { libc::isatty(libc::STDIN_FILENO) == 1 };
    let prefer_pkexec = gui || (has_gui && !is_tty);

    let names: Vec<String> = pairs
        .iter()
        .filter_map(|(_, dst)| dst.file_name().map(|n| n.to_string_lossy().into_owned()))
        .collect();
    let names_joined = names.join(" / ");

    if prefer_pkexec {
        ensure!(
            command_in_path("pkexec"),
            "更新系统 Fcitx5 插件（{names_joined}）需要管理员权限，但系统未安装 pkexec（Polkit）。请改在终端运行 otohactl update apply 或 install.sh"
        );
        let mut cmd = Command::new("pkexec");
        cmd.args(["/bin/sh", "-c", ATOMIC_INSTALL_SCRIPT, "otoha-addon-install"]);
        for (src, dst) in pairs {
            cmd.arg(src).arg(dst);
        }
        let output = cmd
            .stdin(Stdio::null())
            .output()
            .context("调用 pkexec 申请管理员授权失败")?;
        if !output.status.success() {
            let code = output.status.code().unwrap_or(-1);
            let stderr = String::from_utf8_lossy(&output.stderr).trim().to_owned();
            if code == 126 {
                bail!("已取消管理员授权，未更新系统 Fcitx5 插件（{names_joined}）");
            }
            if code == 127 && stderr.to_ascii_lowercase().contains("agent") {
                bail!(
                    "未检测到桌面 Polkit 认证代理，无法弹出授权框。请在终端运行 otohactl update apply 完成升级"
                );
            }
            if stderr.is_empty() {
                bail!("通过 pkexec 更新系统 Fcitx5 插件失败（{names_joined}，退出码 {code}）");
            }
            bail!("通过 pkexec 更新系统 Fcitx5 插件失败（{names_joined}）：{stderr}");
        }
        return Ok(());
    }

    ensure!(
        command_in_path("sudo"),
        "更新系统 Fcitx5 插件（{names_joined}）需要 sudo 或 pkexec 权限"
    );
    let mut cmd = Command::new("sudo");
    cmd.args(["/bin/sh", "-c", ATOMIC_INSTALL_SCRIPT, "otoha-addon-install"]);
    for (src, dst) in pairs {
        cmd.arg(src).arg(dst);
    }
    let status = cmd
        .status()
        .context("调用 sudo 更新系统 Fcitx5 插件失败")?;
    ensure!(
        status.success(),
        "通过 sudo 更新系统 Fcitx5 插件失败（{names_joined}），可能取消了管理员授权"
    );
    Ok(())
}

#[cfg(unix)]
fn sync_theme_dir_files(src_dir: &Path, dst_dir: &Path) -> Result<bool> {
    if !src_dir.is_dir() {
        return Ok(false);
    }
    fs::create_dir_all(dst_dir)?;
    let mut updated = false;
    for entry in fs::read_dir(src_dir)? {
        let entry = entry?;
        let src_path = entry.path();
        if !src_path.is_file() {
            continue;
        }
        let dst_path = dst_dir.join(entry.file_name());
        let changed = !dst_path.is_file()
            || sha256_file_hex(&dst_path).ok().map(|x| x.0)
                != sha256_file_hex(&src_path).ok().map(|x| x.0);
        if changed {
            atomic_copy_file(&src_path, &dst_path, 0o644)?;
            updated = true;
        }
    }
    Ok(updated)
}

#[cfg(unix)]
fn collect_bundle_addons(release_dir: &Path) -> Vec<(String, PathBuf)> {
    let mut out = Vec::new();
    for name in FCITX5_ADDON_SO_NAMES {
        let p1 = release_dir.join("lib/fcitx5").join(name);
        let p2 = release_dir.join("fcitx5").join(name);
        if p1.is_file() {
            out.push(((*name).to_owned(), p1));
        } else if p2.is_file() {
            out.push(((*name).to_owned(), p2));
        }
    }
    out
}

#[cfg(unix)]
fn sync_user_desktop_and_fcitx5_files(
    release_dir: &Path,
    otoha_home: &Path,
    bin_dir: Option<&Path>,
    xdg_data: &Path,
) -> bool {
    // 1. 暴露命令软链至 ~/.local/bin
    if let Some(bdir) = bin_dir {
        let current = otoha_home.join("current/bin");
        for bin_name in ["otoha-runtime", "otohactl", "otoha-studio"] {
            if release_dir.join("bin").join(bin_name).is_file() {
                let _ = atomic_swap_symlink(&bdir.join(bin_name), &current.join(bin_name));
            }
        }
    }

    // 2. Fcitx5 用户级 addon（含 otoha.conf 与 otohaui.conf）与输入法清单
    for (src_rel, dst_rel) in [
        ("share/fcitx5/addon/otoha.conf", "fcitx5/addon/otoha.conf"),
        ("share/fcitx5/addon/otohaui.conf", "fcitx5/addon/otohaui.conf"),
        (
            "share/fcitx5/inputmethod/otoha.conf",
            "fcitx5/inputmethod/otoha.conf",
        ),
    ] {
        let src = release_dir.join(src_rel);
        if src.is_file() {
            let _ = atomic_copy_file(&src, &xdg_data.join(dst_rel), 0o644);
        }
    }

    // 3. 官方候选主题
    let mut themes_updated = false;
    for theme_name in ["otoha-light", "otoha-dark"] {
        let src_theme = release_dir.join("share/fcitx5/themes").join(theme_name);
        let dst_theme = xdg_data.join("fcitx5/themes").join(theme_name);
        if sync_theme_dir_files(&src_theme, &dst_theme).unwrap_or(false) {
            themes_updated = true;
        }
    }

    // 4. Otoha Studio 桌面快捷方式与图标
    let desktop_src = release_dir.join("share/applications/otoha-studio.desktop");
    if desktop_src.is_file()
        && let Ok(raw) = fs::read_to_string(&desktop_src)
    {
        let studio_exec = bin_dir
            .map(|b| b.join("otoha-studio"))
            .unwrap_or_else(|| otoha_home.join("current/bin/otoha-studio"));
        let exec_line = format!("Exec={}", studio_exec.display());
        let patched: String = raw
            .lines()
            .map(|line| {
                if line.starts_with("Exec=") {
                    exec_line.as_str()
                } else {
                    line
                }
            })
            .collect::<Vec<_>>()
            .join("\n")
            + "\n";
        let _ = atomic_write_bytes(
            &xdg_data.join("applications/otoha-studio.desktop"),
            patched.as_bytes(),
            0o644,
        );
    }
    let icon_src = release_dir.join("share/icons/hicolor/scalable/apps/otoha-studio.svg");
    if icon_src.is_file() {
        let _ = atomic_copy_file(
            &icon_src,
            &xdg_data.join("icons/hicolor/scalable/apps/otoha-studio.svg"),
            0o644,
        );
    }

    themes_updated
}

#[cfg(unix)]
fn write_user_only_env_conf(xdg_config: &Path, user_addon_dir: &Path, sys_dir: Option<&Path>) {
    let fallback_sys = sys_dir
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_else(|| "/usr/lib/fcitx5".to_owned());
    let content = format!(
        "FCITX_ADDON_DIRS={}:{}\n",
        user_addon_dir.display(),
        fallback_sys
    );
    let _ = atomic_write_bytes(
        &xdg_config.join("environment.d/60-otoha-fcitx5.conf"),
        content.as_bytes(),
        0o644,
    );
}

#[cfg(unix)]
fn write_manifest_atomic(path: &Path, manifest: &InstallManifest) -> Result<()> {
    let mut bytes = serde_json::to_vec_pretty(manifest)?;
    bytes.push(b'\n');
    atomic_write_bytes(path, &bytes, 0o644)
}

/// 尝试将落盘任务委托给新解压包内自带的新版 `bin/otohactl apply-bundle`（自举升级），
/// 使未来新版本新增的插件/配置均由新版自身负责部署；若目标包过旧不支持 `apply-bundle` 则无缝回落当前实现。
#[cfg(unix)]
fn try_delegate_to_extracted_ctl(
    staged_dir: &Path,
    opts: &ApplyBundleOptions,
) -> Option<Result<ApplyBundleOutcome>> {
    if std::env::var(DELEGATED_ENV).as_deref() == Ok("1") {
        return None;
    }
    let new_ctl = staged_dir.join("bin/otohactl");
    if !new_ctl.is_file() {
        return None;
    }
    // 探测新版 otohactl 是否具备 apply-bundle 子命令
    let probe = Command::new(&new_ctl)
        .args(["apply-bundle", "--help"])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .ok()?;
    if !probe.success() {
        return None;
    }

    let mut cmd = Command::new(&new_ctl);
    cmd.env(DELEGATED_ENV, "1")
        .args(["--json", "--endpoint", &opts.endpoint, "apply-bundle"])
        .arg("--staged-dir")
        .arg(staged_dir)
        .arg("--version")
        .arg(&opts.version)
        .arg("--mode")
        .arg(match opts.mode {
            InstallModePref::Auto => "auto",
            InstallModePref::System => "system",
            InstallModePref::User => "user",
        });
    if opts.gui {
        cmd.arg("--gui");
    }
    if opts.bootstrap {
        cmd.arg("--bootstrap");
    }
    if opts.relaunch_studio {
        cmd.arg("--relaunch-studio");
    }
    if opts.skip_service_restart {
        cmd.arg("--skip-service-restart");
    }
    if let Some(bdir) = &opts.bin_dir {
        cmd.arg("--bin-dir").arg(bdir);
    }

    // TTY 模式下保持 stdin/stderr 继承以允许 sudo 正常输入密码，仅捕获 stdout JSON
    let out = match cmd.stdout(Stdio::piped()).output() {
        Ok(o) => o,
        Err(e) => return Some(Err(e).context("委托新版 otohactl apply-bundle 执行失败")),
    };
    let stdout = String::from_utf8_lossy(&out.stdout).trim().to_owned();
    if out.status.success()
        && let Ok(val) = serde_json::from_str::<serde_json::Value>(&stdout)
        && let Ok(outcome) = serde_json::from_value::<ApplyBundleOutcome>(val["outcome"].clone())
    {
        return Some(Ok(outcome));
    }
    if let Ok(val) = serde_json::from_str::<serde_json::Value>(&stdout)
        && let Some(err_msg) = val["error"].as_str()
    {
        return Some(Err(anyhow::anyhow!("{err_msg}")));
    }
    let stderr = String::from_utf8_lossy(&out.stderr).trim().to_owned();
    Some(Err(anyhow::anyhow!(
        "新版 otohactl apply-bundle 返回异常（{}）{}",
        out.status,
        if stderr.is_empty() {
            String::new()
        } else {
            format!("：{stderr}")
        }
    )))
}

#[cfg(unix)]
struct ApplyEnvPaths {
    otoha_home: PathBuf,
    bin_dir: Option<PathBuf>,
    xdg_data: PathBuf,
    xdg_config: PathBuf,
}

#[cfg(unix)]
impl ApplyEnvPaths {
    fn from_env(bin_dir_override: Option<&Path>) -> Result<Self> {
        let otoha_home = otoha_home_dir().context("无法确定 ~/.otoha 安装目录")?;
        let home = std::env::var("HOME")
            .ok()
            .filter(|s| !s.is_empty())
            .context("无法确定 HOME 目录")?;
        let xdg_data = std::env::var("XDG_DATA_HOME")
            .ok()
            .filter(|s| !s.is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from(&home).join(".local/share"));
        let xdg_config = std::env::var("XDG_CONFIG_HOME")
            .ok()
            .filter(|s| !s.is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from(&home).join(".config"));
        let bin_dir = bin_dir_override
            .map(Path::to_path_buf)
            .or_else(default_bin_dir);
        Ok(Self {
            otoha_home,
            bin_dir,
            xdg_data,
            xdg_config,
        })
    }
}

/// 可注入系统插件安装与健康检查回调的核心执行引擎（供生产路径与离线单元测试共用）。
#[cfg(unix)]
#[allow(clippy::too_many_arguments)]
fn apply_linux_bundle_with<I, F, R, N>(
    env_paths: &ApplyEnvPaths,
    opts: &ApplyBundleOptions,
    sys_addon_dir_override: Option<PathBuf>,
    install_sys_addons: I,
    restart_and_verify: F,
    rollback_restart: R,
    on_success_reload: N,
) -> Result<ApplyBundleOutcome>
where
    I: FnOnce(&[(PathBuf, PathBuf)], bool) -> Result<()>,
    F: FnOnce(&Path) -> Result<()>,
    R: FnOnce(),
    N: FnOnce(bool, bool),
{
    validate_release_version(&opts.version)?;
    let releases_dir = env_paths.otoha_home.join("releases");
    fs::create_dir_all(&releases_dir)?;

    let manifest_path = env_paths.otoha_home.join("install-manifest.json");
    let existing_manifest: Option<InstallManifest> = fs::read_to_string(&manifest_path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok());
    if !opts.bootstrap && existing_manifest.is_none() {
        bail!(
            "未找到自托管安装清单 {}；请通过 install.sh 安装后再使用自动更新",
            manifest_path.display()
        );
    }

    // 1. 准备暂存目录（外部已解压目录或流式安全解压 .tar.gz）
    let (staging_dir, own_staging) = if let Some(sd) = &opts.staged_dir {
        ensure!(sd.is_dir(), "暂存目录不存在：{}", sd.display());
        (sd.clone(), false)
    } else {
        let archive = opts
            .archive_path
            .as_deref()
            .context("必须指定 --archive <路径> 或 --staged-dir <目录>")?;
        verify_archive_if_requested(
            archive,
            opts.expected_sha256.as_deref(),
            opts.expected_size_bytes,
        )?;
        let tmp_dir =
            releases_dir.join(format!(".staging-{}-{}", opts.version, uuid::Uuid::new_v4()));
        if let Err(e) = safe_extract_tar_gz(archive, &tmp_dir, false)
            .and_then(|()| unwrap_single_root_if_needed(&tmp_dir, "bin/otoha-runtime"))
        {
            let _ = fs::remove_dir_all(&tmp_dir);
            return Err(e);
        }
        (tmp_dir, true)
    };

    for rel in ["bin/otoha-runtime", "bin/otohactl"] {
        if !staging_dir.join(rel).is_file() {
            if own_staging {
                let _ = fs::remove_dir_all(&staging_dir);
            }
            bail!("升级归档缺少必需二进制：{rel}");
        }
    }

    // 2. 放置目标版本槽位 `<otoha_home>/releases/<version>`（支持同版本重装回退备份）
    let release_dir = releases_dir.join(&opts.version);
    let mut replaced_backup: Option<PathBuf> = None;
    if release_dir.exists() {
        let backup =
            releases_dir.join(format!(".replaced-{}-{}", opts.version, uuid::Uuid::new_v4()));
        fs::rename(&release_dir, &backup)?;
        if let Err(e) = fs::rename(&staging_dir, &release_dir) {
            let _ = fs::rename(&backup, &release_dir);
            if own_staging {
                let _ = fs::remove_dir_all(&staging_dir);
            }
            return Err(e).context("放置新版本目录失败");
        }
        replaced_backup = Some(backup);
    } else if let Err(e) = fs::rename(&staging_dir, &release_dir) {
        if own_staging {
            let _ = fs::remove_dir_all(&staging_dir);
        }
        return Err(e).context("放置新版本目录失败");
    }

    // 确保主二进制可执行权限
    for bin_rel in ["bin/otoha-runtime", "bin/otohactl", "bin/otoha-studio"] {
        let p = release_dir.join(bin_rel);
        if p.is_file() {
            let _ = fs::set_permissions(&p, fs::Permissions::from_mode(0o755));
        }
    }

    // 3. 决定安装模式并按 SHA-256 差分同步全部 Fcitx5 共享插件（libotoha.so + libotohaui.so）
    let detected_sys_dir = sys_addon_dir_override.or_else(detect_fcitx5_sys_addondir);
    let (mut install_mode, mut addon_dir) = match opts.mode {
        InstallModePref::User => ("user_only".to_owned(), env_paths.otoha_home.join("fcitx5")),
        InstallModePref::System => {
            let dir = detected_sys_dir
                .clone()
                .context("未检测到系统 Fcitx5 插件目录，无法以 system 模式安装")?;
            ("system_addon".to_owned(), dir)
        }
        InstallModePref::Auto => {
            if let Some(m) = &existing_manifest {
                let mode_str = m.install_mode.clone();
                let dir = m
                    .fcitx5_addon_dir
                    .as_deref()
                    .filter(|s| !s.is_empty())
                    .map(PathBuf::from)
                    .or_else(|| {
                        if mode_str == "system_addon" {
                            detected_sys_dir.clone()
                        } else {
                            None
                        }
                    })
                    .unwrap_or_else(|| env_paths.otoha_home.join("fcitx5"));
                (mode_str, dir)
            } else if let Some(dir) = &detected_sys_dir {
                ("system_addon".to_owned(), dir.clone())
            } else {
                ("user_only".to_owned(), env_paths.otoha_home.join("fcitx5"))
            }
        }
    };

    let bundle_addons = collect_bundle_addons(&release_dir);
    let mut updated_addons: Vec<String> = Vec::new();
    let mut user_only_updated_dsts: Vec<(String, PathBuf)> = Vec::new();
    let mut need_relogin = false;

    if !bundle_addons.is_empty() {
        if install_mode == "system_addon" {
            let mut changed_pairs: Vec<(PathBuf, PathBuf)> = Vec::new();
            let mut changed_names: Vec<String> = Vec::new();
            for (name, src) in &bundle_addons {
                let dst = addon_dir.join(name);
                let changed = !dst.is_file()
                    || sha256_file_hex(&dst).ok().map(|x| x.0)
                        != sha256_file_hex(src).ok().map(|x| x.0);
                if changed {
                    changed_pairs.push((src.clone(), dst));
                    changed_names.push(name.clone());
                }
            }
            if !changed_pairs.is_empty() {
                match install_sys_addons(&changed_pairs, opts.gui) {
                    Ok(()) => {
                        updated_addons.extend(changed_names);
                    }
                    Err(err) if opts.bootstrap && opts.mode == InstallModePref::Auto => {
                        // 首次引导安装且用户跳过/拒绝提权时自动回退至纯用户态模式
                        eprintln!("警告：{err}，自动切换为纯用户态模式（--no-sudo）。");
                        install_mode = "user_only".to_owned();
                        addon_dir = env_paths.otoha_home.join("fcitx5");
                    }
                    Err(err) => {
                        // 恢复同版本备份避免留下残缺状态
                        if let Some(backup) = replaced_backup.take() {
                            let _ = fs::remove_dir_all(&release_dir);
                            let _ = fs::rename(&backup, &release_dir);
                        }
                        return Err(err);
                    }
                }
            }
        }

        if install_mode == "user_only" {
            for (name, src) in &bundle_addons {
                let dst = addon_dir.join(name);
                let changed = !dst.is_file()
                    || sha256_file_hex(&dst).ok().map(|x| x.0)
                        != sha256_file_hex(src).ok().map(|x| x.0);
                if changed {
                    atomic_copy_file(src, &dst, 0o755)?;
                    updated_addons.push(name.clone());
                    user_only_updated_dsts.push((name.clone(), dst));
                }
            }
            write_user_only_env_conf(
                &env_paths.xdg_config,
                &addon_dir,
                detected_sys_dir.as_deref(),
            );
            if opts.bootstrap {
                need_relogin = true;
            }
        }
    }

    let addon_updated = !updated_addons.is_empty();

    // 4. 原子翻转 current -> releases/<version> 并同步用户级元数据/软链/主题/桌面入口
    let current_link = env_paths.otoha_home.join("current");
    let previous_target = fs::read_link(&current_link).ok();
    let new_rel_target = PathBuf::from("releases").join(&opts.version);
    atomic_swap_symlink(&current_link, &new_rel_target)?;

    let themes_updated = sync_user_desktop_and_fcitx5_files(
        &release_dir,
        &env_paths.otoha_home,
        env_paths.bin_dir.as_deref(),
        &env_paths.xdg_data,
    );

    // 5. 同步服务重启与健康检查；失败则立即原子回滚至上一版本槽位
    if !opts.skip_service_restart
        && let Err(err) = restart_and_verify(&release_dir)
    {
        if let Some(backup) = replaced_backup.take() {
            let failed_dir =
                releases_dir.join(format!(".failed-{}-{}", opts.version, uuid::Uuid::new_v4()));
            if fs::rename(&release_dir, &failed_dir).is_ok() {
                if fs::rename(&backup, &release_dir).is_ok() {
                    let _ = fs::remove_dir_all(&failed_dir);
                } else {
                    let _ = fs::rename(&failed_dir, &release_dir);
                    let _ = fs::remove_dir_all(&backup);
                }
            } else {
                let _ = fs::remove_dir_all(&backup);
            }
        }
        if let Some(prev) = &previous_target {
            let _ = atomic_swap_symlink(&current_link, prev);
            let prev_dir = if prev.is_absolute() {
                prev.clone()
            } else {
                env_paths.otoha_home.join(prev)
            };
            for (name, dst) in &user_only_updated_dsts {
                let p1 = prev_dir.join("lib/fcitx5").join(name);
                let p2 = prev_dir.join("fcitx5").join(name);
                let prev_so = if p1.is_file() {
                    Some(p1)
                } else if p2.is_file() {
                    Some(p2)
                } else {
                    None
                };
                if let Some(old_so) = prev_so {
                    let _ = atomic_copy_file(&old_so, dst, 0o755);
                }
            }
            rollback_restart();
            bail!("升级至 v{} 后健康检查失败（{err}），已自动回滚至上一版本", opts.version);
        }
        bail!("升级至 v{} 后健康检查失败：{err}", opts.version);
    }

    if let Some(backup) = replaced_backup.take() {
        let _ = fs::remove_dir_all(&backup);
    }

    // 6. 刷新 install-manifest.json 并裁剪多余历史版本槽位（保留当前 + 上一版本）
    let manifest = InstallManifest {
        schema_version: 1,
        install_mode: install_mode.clone(),
        current_version: opts.version.clone(),
        fcitx5_addon_dir: Some(addon_dir.to_string_lossy().into_owned()),
        updated_at: Utc::now().to_rfc3339(),
    };
    write_manifest_atomic(&manifest_path, &manifest)?;

    let prev_name = previous_target
        .as_ref()
        .and_then(|p| p.file_name())
        .and_then(|s| s.to_str())
        .map(ToOwned::to_owned);
    if let Ok(entries) = fs::read_dir(&releases_dir) {
        for entry in entries.flatten() {
            let name = entry.file_name();
            let Some(name_str) = name.to_str() else {
                continue;
            };
            if name_str == opts.version || prev_name.as_deref() == Some(name_str) {
                continue;
            }
            let _ = fs::remove_dir_all(entry.path());
        }
    }

    if addon_updated || themes_updated {
        on_success_reload(addon_updated, themes_updated);
    }

    if opts.relaunch_studio {
        let studio_bin = current_link.join("bin/otoha-studio");
        if studio_bin.is_file() {
            let _ = Command::new(&studio_bin)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn();
        }
    }

    let message = if opts.bootstrap {
        format!(
            "已部署 Otoha v{}（模式：{install_mode}{}）",
            opts.version,
            if addon_updated {
                format!("，已同步 {}", updated_addons.join("、"))
            } else {
                String::new()
            }
        )
    } else if addon_updated {
        format!(
            "已原子升级至 Linux v{}（已同步 {}）并完成后台服务重启与健康验证",
            opts.version,
            updated_addons.join("、")
        )
    } else {
        format!(
            "已原子升级至 Linux v{}（Fcitx5 插件无变化，免提权）并完成后台服务重启与健康验证",
            opts.version
        )
    };

    Ok(ApplyBundleOutcome {
        version: opts.version.clone(),
        install_mode,
        fcitx5_addon_dir: addon_dir.to_string_lossy().into_owned(),
        addon_updated,
        updated_addons,
        need_relogin,
        message,
    })
}

/// 生产入口：执行 Linux 便携程序包的统一安装或原子升级（带新版自举委托 + 同步重启健康检查回滚）。
#[cfg(unix)]
pub fn apply_linux_bundle(opts: &ApplyBundleOptions) -> Result<ApplyBundleOutcome> {
    let env_paths = ApplyEnvPaths::from_env(opts.bin_dir.as_deref())?;

    // 当传入的是 `.tar.gz` 且尚未委托过时，先安全解压并尝试交由新版 `bin/otohactl apply-bundle` 自举执行
    if opts.staged_dir.is_none()
        && std::env::var(DELEGATED_ENV).as_deref() != Ok("1")
        && let Some(archive) = opts.archive_path.as_deref()
    {
        validate_release_version(&opts.version)?;
        verify_archive_if_requested(
            archive,
            opts.expected_sha256.as_deref(),
            opts.expected_size_bytes,
        )?;
        let releases_dir = env_paths.otoha_home.join("releases");
        fs::create_dir_all(&releases_dir)?;
        let tmp_dir =
            releases_dir.join(format!(".staging-{}-{}", opts.version, uuid::Uuid::new_v4()));
        if let Err(e) = safe_extract_tar_gz(archive, &tmp_dir, false)
            .and_then(|()| unwrap_single_root_if_needed(&tmp_dir, "bin/otoha-runtime"))
        {
            let _ = fs::remove_dir_all(&tmp_dir);
            return Err(e);
        }
        if let Some(delegated_res) = try_delegate_to_extracted_ctl(&tmp_dir, opts) {
            if tmp_dir.exists() {
                let _ = fs::remove_dir_all(&tmp_dir);
            }
            return delegated_res;
        }
        // 目标包不支持自举（如回退旧版）：沿用本次解压目录在当前进程继续执行
        let mut local_opts = opts.clone();
        local_opts.staged_dir = Some(tmp_dir.clone());
        let res = apply_linux_bundle_in_process(&env_paths, &local_opts);
        if tmp_dir.exists() {
            let _ = fs::remove_dir_all(&tmp_dir);
        }
        return res;
    }

    apply_linux_bundle_in_process(&env_paths, opts)
}

#[cfg(unix)]
fn apply_linux_bundle_in_process(
    env_paths: &ApplyEnvPaths,
    opts: &ApplyBundleOptions,
) -> Result<ApplyBundleOutcome> {
    let endpoint_verify = opts.endpoint.clone();
    let endpoint_rollback = opts.endpoint.clone();
    let version_for_clear = opts.version.clone();
    let archive_to_cleanup = if opts.bootstrap {
        None
    } else {
        opts.archive_path.clone()
    };

    let outcome = apply_linux_bundle_with(
        env_paths,
        opts,
        None,
        install_system_fcitx5_addons,
        move |release_dir| {
            // 1. 预检新版二进制可执行性
            let new_rt = release_dir.join("bin/otoha-runtime");
            let status = Command::new(&new_rt)
                .arg("--version")
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status()
                .with_context(|| format!("无法执行新版二进制：{}", new_rt.display()))?;
            ensure!(status.success(), "新版 otoha-runtime --version 预检失败");

            // 2. 同步平滑重启后台守护进程并在 5 秒内通过本地 IPC 校验就绪
            crate::service::restart_runtime(&endpoint_verify)
                .context("重启 otoha-runtime 服务失败")?;
            let deadline = Instant::now() + Duration::from_secs(5);
            while Instant::now() < deadline {
                if crate::ipc::call_rpc(
                    &endpoint_verify,
                    &serde_json::json!({"type": "status"}),
                    Duration::from_secs(1),
                )
                .is_ok()
                {
                    return Ok(());
                }
                std::thread::sleep(Duration::from_millis(200));
            }
            bail!("新版 otoha-runtime 重启后 5 秒内未通过健康检查")
        },
        move || {
            let _ = crate::service::restart_runtime(&endpoint_rollback);
        },
        move |addon_updated, _themes_updated| {
            #[cfg(target_os = "linux")]
            {
                let _ = crate::service::linux::reload_fcitx5_frontend(addon_updated);
            }
            #[cfg(not(target_os = "linux"))]
            {
                let _ = addon_updated;
            }
        },
    )?;

    // 升级成功后通知新版守护进程清除暂存更新记录并回收暂存包
    if !opts.bootstrap && !opts.skip_service_restart {
        let _ = crate::ipc::call_rpc(
            &opts.endpoint,
            &serde_json::json!({
                "type": "updater_clear_staged_app",
                "version": version_for_clear,
            }),
            Duration::from_secs(3),
        );
        if let Some(p) = archive_to_cleanup {
            let _ = fs::remove_file(p);
        }
    }

    Ok(outcome)
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    };

    fn unique_tmp_dir(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("otoha-ctl-inst-{tag}-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn build_test_tar_gz(path: &Path, files: &[(&str, &[u8], u32)]) {
        use flate2::{Compression, write::GzEncoder};
        let file = File::create(path).unwrap();
        let gz = GzEncoder::new(file, Compression::fast());
        let mut builder = tar::Builder::new(gz);
        for (rel, data, mode) in files {
            let mut header = tar::Header::new_gnu();
            header.set_size(data.len() as u64);
            header.set_mode(*mode);
            header.set_cksum();
            builder.append_data(&mut header, *rel, *data).unwrap();
        }
        let gz = builder.into_inner().unwrap();
        gz.finish().unwrap();
    }

    fn make_env(root: &Path) -> ApplyEnvPaths {
        ApplyEnvPaths {
            otoha_home: root.join("otoha_home"),
            bin_dir: Some(root.join("local_bin")),
            xdg_data: root.join("xdg_data"),
            xdg_config: root.join("xdg_config"),
        }
    }

    #[test]
    fn unchanged_addons_skip_elevation_flip_symlink_and_prune_old() {
        let root = unique_tmp_dir("skip-elev");
        let env = make_env(&root);
        let fake_sys = root.join("sys_fcitx5");
        fs::create_dir_all(env.otoha_home.join("releases/0.3.0/bin")).unwrap();
        fs::create_dir_all(env.otoha_home.join("releases/0.5.0-rc.1/bin")).unwrap();
        fs::create_dir_all(&fake_sys).unwrap();

        let so1 = b"same-libotoha-elf";
        let so2 = b"same-libotohaui-elf";
        fs::write(fake_sys.join("libotoha.so"), so1).unwrap();
        fs::write(fake_sys.join("libotohaui.so"), so2).unwrap();
        std::os::unix::fs::symlink("releases/0.5.0-rc.1", env.otoha_home.join("current")).unwrap();
        write_manifest_atomic(
            &env.otoha_home.join("install-manifest.json"),
            &InstallManifest {
                schema_version: 1,
                install_mode: "system_addon".into(),
                current_version: "0.5.0-rc.1".into(),
                fcitx5_addon_dir: Some(fake_sys.to_string_lossy().into_owned()),
                updated_at: "2026-12-18T00:00:00Z".into(),
            },
        )
        .unwrap();

        let tar_path = root.join("otoha-0.5.0-rc.2.tar.gz");
        build_test_tar_gz(
            &tar_path,
            &[
                ("otoha-0.5.0-rc.2/bin/otoha-runtime", b"rt-new", 0o755),
                ("otoha-0.5.0-rc.2/bin/otohactl", b"ctl-new", 0o755),
                ("otoha-0.5.0-rc.2/bin/otoha-studio", b"studio-new", 0o755),
                ("otoha-0.5.0-rc.2/lib/fcitx5/libotoha.so", so1, 0o755),
                ("otoha-0.5.0-rc.2/lib/fcitx5/libotohaui.so", so2, 0o755),
                ("otoha-0.5.0-rc.2/share/fcitx5/addon/otoha.conf", b"[Addon]", 0o644),
                ("otoha-0.5.0-rc.2/share/fcitx5/addon/otohaui.conf", b"[AddonUI]", 0o644),
                (
                    "otoha-0.5.0-rc.2/share/applications/otoha-studio.desktop",
                    b"[Desktop Entry]\nExec=otoha-studio\n",
                    0o644,
                ),
            ],
        );

        let opts = ApplyBundleOptions {
            archive_path: Some(tar_path),
            staged_dir: None,
            version: "0.5.0-rc.2".into(),
            expected_sha256: None,
            expected_size_bytes: None,
            mode: InstallModePref::Auto,
            gui: true,
            bootstrap: false,
            relaunch_studio: false,
            skip_service_restart: false,
            endpoint: String::new(),
            bin_dir: None,
        };

        let out = apply_linux_bundle_with(
            &env,
            &opts,
            Some(fake_sys.clone()),
            |_, _| panic!("插件哈希一致时绝不应调用提权安装"),
            |rel| {
                assert!(rel.join("bin/otoha-runtime").is_file());
                Ok(())
            },
            || panic!("正常升级不应回滚"),
            |_, _| {},
        )
        .unwrap();

        assert!(!out.addon_updated);
        assert!(out.message.contains("免提权"));
        assert_eq!(
            fs::read_link(env.otoha_home.join("current")).unwrap(),
            PathBuf::from("releases/0.5.0-rc.2")
        );
        assert!(env.otoha_home.join("releases/0.5.0-rc.1").is_dir());
        assert!(!env.otoha_home.join("releases/0.3.0").exists());
        assert!(env.xdg_data.join("fcitx5/addon/otohaui.conf").is_file());
        let desktop = fs::read_to_string(env.xdg_data.join("applications/otoha-studio.desktop")).unwrap();
        assert!(desktop.contains(&format!("Exec={}/otoha-studio", env.bin_dir.as_ref().unwrap().display())));

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn system_mode_batches_both_libotoha_and_libotohaui_in_single_elevation() {
        let root = unique_tmp_dir("single-elev");
        let env = make_env(&root);
        let fake_sys = root.join("sys_fcitx5");
        fs::create_dir_all(env.otoha_home.join("releases/0.5.0-rc.1/bin")).unwrap();
        fs::create_dir_all(&fake_sys).unwrap();
        fs::write(fake_sys.join("libotoha.so"), b"old-im").unwrap();
        fs::write(fake_sys.join("libotohaui.so"), b"old-ui").unwrap();
        std::os::unix::fs::symlink("releases/0.5.0-rc.1", env.otoha_home.join("current")).unwrap();
        write_manifest_atomic(
            &env.otoha_home.join("install-manifest.json"),
            &InstallManifest {
                schema_version: 1,
                install_mode: "system_addon".into(),
                current_version: "0.5.0-rc.1".into(),
                fcitx5_addon_dir: Some(fake_sys.to_string_lossy().into_owned()),
                updated_at: "2026-12-18T00:00:00Z".into(),
            },
        )
        .unwrap();

        let tar_path = root.join("otoha-0.5.0-rc.2.tar.gz");
        build_test_tar_gz(
            &tar_path,
            &[
                ("bin/otoha-runtime", b"rt", 0o755),
                ("bin/otohactl", b"ctl", 0o755),
                ("lib/fcitx5/libotoha.so", b"new-im", 0o755),
                ("lib/fcitx5/libotohaui.so", b"new-ui", 0o755),
            ],
        );

        let elev_calls = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let elev_calls_cb = Arc::clone(&elev_calls);
        let opts = ApplyBundleOptions {
            archive_path: Some(tar_path),
            staged_dir: None,
            version: "0.5.0-rc.2".into(),
            expected_sha256: None,
            expected_size_bytes: None,
            mode: InstallModePref::Auto,
            gui: true,
            bootstrap: false,
            relaunch_studio: false,
            skip_service_restart: false,
            endpoint: String::new(),
            bin_dir: None,
        };

        let out = apply_linux_bundle_with(
            &env,
            &opts,
            Some(fake_sys.clone()),
            move |pairs, gui| {
                elev_calls_cb.fetch_add(1, Ordering::SeqCst);
                assert!(gui);
                assert_eq!(pairs.len(), 2, "两个变更的 .so 必须合并为单次提权安装");
                for (src, dst) in pairs {
                    atomic_copy_file(src, dst, 0o755)?;
                }
                Ok(())
            },
            |_| Ok(()),
            || panic!("不应回滚"),
            |addon_updated, _| assert!(addon_updated),
        )
        .unwrap();

        assert_eq!(elev_calls.load(Ordering::SeqCst), 1);
        assert_eq!(out.updated_addons, vec!["libotoha.so", "libotohaui.so"]);
        assert_eq!(fs::read(fake_sys.join("libotoha.so")).unwrap(), b"new-im");
        assert_eq!(fs::read(fake_sys.join("libotohaui.so")).unwrap(), b"new-ui");

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn user_only_rollback_restores_both_addons_and_current_symlink() {
        let root = unique_tmp_dir("rb-both");
        let env = make_env(&root);
        let old_rel = env.otoha_home.join("releases/0.5.0-rc.1");
        let user_addons = env.otoha_home.join("fcitx5");
        fs::create_dir_all(old_rel.join("lib/fcitx5")).unwrap();
        fs::create_dir_all(&user_addons).unwrap();
        fs::write(old_rel.join("lib/fcitx5/libotoha.so"), b"OLD-IM").unwrap();
        fs::write(old_rel.join("lib/fcitx5/libotohaui.so"), b"OLD-UI").unwrap();
        fs::write(user_addons.join("libotoha.so"), b"OLD-IM").unwrap();
        fs::write(user_addons.join("libotohaui.so"), b"OLD-UI").unwrap();
        std::os::unix::fs::symlink("releases/0.5.0-rc.1", env.otoha_home.join("current")).unwrap();
        write_manifest_atomic(
            &env.otoha_home.join("install-manifest.json"),
            &InstallManifest {
                schema_version: 1,
                install_mode: "user_only".into(),
                current_version: "0.5.0-rc.1".into(),
                fcitx5_addon_dir: Some(user_addons.to_string_lossy().into_owned()),
                updated_at: "2026-12-18T00:00:00Z".into(),
            },
        )
        .unwrap();

        let tar_path = root.join("otoha-0.5.0-rc.2.tar.gz");
        build_test_tar_gz(
            &tar_path,
            &[
                ("bin/otoha-runtime", b"bad-rt", 0o755),
                ("bin/otohactl", b"bad-ctl", 0o755),
                ("lib/fcitx5/libotoha.so", b"NEW-IM", 0o755),
                ("lib/fcitx5/libotohaui.so", b"NEW-UI", 0o755),
            ],
        );

        let rolled_back = Arc::new(AtomicBool::new(false));
        let rb_cb = Arc::clone(&rolled_back);
        let opts = ApplyBundleOptions {
            archive_path: Some(tar_path),
            staged_dir: None,
            version: "0.5.0-rc.2".into(),
            expected_sha256: None,
            expected_size_bytes: None,
            mode: InstallModePref::Auto,
            gui: false,
            bootstrap: false,
            relaunch_studio: false,
            skip_service_restart: false,
            endpoint: String::new(),
            bin_dir: None,
        };

        let err = apply_linux_bundle_with(
            &env,
            &opts,
            None,
            |_, _| panic!("user_only 不应触发系统提权"),
            |_| bail!("模拟健康检查失败"),
            move || rb_cb.store(true, Ordering::SeqCst),
            |_, _| panic!("失败时不应触发成功重载"),
        )
        .unwrap_err();

        assert!(err.to_string().contains("自动回滚"));
        assert!(rolled_back.load(Ordering::SeqCst));
        assert_eq!(
            fs::read_link(env.otoha_home.join("current")).unwrap(),
            PathBuf::from("releases/0.5.0-rc.1")
        );
        assert_eq!(fs::read(user_addons.join("libotoha.so")).unwrap(), b"OLD-IM");
        assert_eq!(fs::read(user_addons.join("libotohaui.so")).unwrap(), b"OLD-UI");

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn safe_extract_rejects_traversal_and_symlink_escape() {
        let root = unique_tmp_dir("evil-tar");
        let evil_tar = root.join("evil.tar.gz");
        {
            use flate2::{Compression, write::GzEncoder};
            let file = File::create(&evil_tar).unwrap();
            let gz = GzEncoder::new(file, Compression::fast());
            let mut builder = tar::Builder::new(gz);
            let mut header = tar::Header::new_gnu();
            let payload = b"pwned";
            header.set_size(payload.len() as u64);
            header.set_mode(0o644);
            let raw_name = b"../escape.txt";
            header.as_gnu_mut().unwrap().name[..raw_name.len()].copy_from_slice(raw_name);
            header.set_cksum();
            builder.append(&header, &payload[..]).unwrap();
            builder.into_inner().unwrap().finish().unwrap();
        }
        assert!(safe_extract_tar_gz(&evil_tar, &root.join("out"), false).is_err());

        let chain_tar = root.join("chain.tar.gz");
        {
            use flate2::{Compression, write::GzEncoder};
            let file = File::create(&chain_tar).unwrap();
            let gz = GzEncoder::new(file, Compression::fast());
            let mut builder = tar::Builder::new(gz);
            let mut h1 = tar::Header::new_gnu();
            h1.set_entry_type(EntryType::Symlink);
            h1.set_size(0);
            builder.append_link(&mut h1, "a", "b").unwrap();
            let mut h2 = tar::Header::new_gnu();
            h2.set_size(1);
            h2.set_mode(0o644);
            builder.append_data(&mut h2, "a/pwn.txt", &b"x"[..]).unwrap();
            builder.into_inner().unwrap().finish().unwrap();
        }
        assert!(safe_extract_tar_gz(&chain_tar, &root.join("out2"), true).is_err());

        let _ = fs::remove_dir_all(&root);
    }
}
