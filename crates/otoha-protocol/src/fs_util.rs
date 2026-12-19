//! 跨 crate 复用的纯 `std` 私有目录防护与原子文件写入原语（零新增外部依赖）。
//!
//! 许可证：GPL-3.0-or-later

use anyhow::{Context, Result, ensure};
use serde::Serialize;
use std::{
    fs::{self, OpenOptions},
    io::{self, Write},
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

static ATOMIC_TMP_SEQ: AtomicU64 = AtomicU64::new(0);

fn unique_tmp_path(target: &Path, tag: &str) -> PathBuf {
    let seq = ATOMIC_TMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let base = target
        .file_name()
        .and_then(|s| s.to_str())
        .filter(|s| !s.is_empty())
        .unwrap_or("file");
    let tmp_name = format!(".{base}.{tag}.{}.{nanos}.{seq}.tmp", std::process::id());
    match target.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent.join(tmp_name),
        _ => PathBuf::from(tmp_name),
    }
}

fn rename_with_windows_retry(tmp: &Path, dst: &Path) -> io::Result<()> {
    for attempt in 0..5 {
        match fs::rename(tmp, dst) {
            Ok(()) => return Ok(()),
            Err(e)
                if cfg!(windows)
                    && (e.kind() == io::ErrorKind::PermissionDenied
                        || matches!(e.raw_os_error(), Some(5) | Some(32)))
                    && attempt < 4 =>
            {
                std::thread::sleep(Duration::from_millis(25));
            }
            Err(e) => return Err(e),
        }
    }
    unreachable!()
}

/// 校验并创建用户私有目录：拒绝符号链接或非目录路径，并在 Unix 下收紧为 `0o700`。
pub fn ensure_private_dir_no_symlink(dir: &Path) -> Result<()> {
    if let Ok(meta) = fs::symlink_metadata(dir) {
        ensure!(
            !meta.file_type().is_symlink() && meta.is_dir(),
            "拒绝写入符号链接或非目录路径：{}",
            dir.display()
        );
    } else {
        fs::create_dir_all(dir)
            .with_context(|| format!("创建私有目录失败：{}", dir.display()))?;
        let meta = fs::symlink_metadata(dir)
            .with_context(|| format!("读取新建目录元数据失败：{}", dir.display()))?;
        ensure!(
            !meta.file_type().is_symlink() && meta.is_dir(),
            "拒绝写入符号链接或非目录路径：{}",
            dir.display()
        );
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(dir, fs::Permissions::from_mode(0o700));
    }
    Ok(())
}

/// 以排他创建临时文件（open-time 权限）+ `sync_all` + 原子重命名写入字节流，消除权限暴露窗口与并发竞态。
///
/// 当 `private_parent` 为 `true` 时，自动调用 [`ensure_private_dir_no_symlink`] 防护父目录。
pub fn atomic_write_bytes(
    dst: &Path,
    bytes: &[u8],
    mode: u32,
    private_parent: bool,
) -> Result<()> {
    if let Some(parent) = dst.parent()
        && !parent.as_os_str().is_empty()
    {
        if private_parent {
            ensure_private_dir_no_symlink(parent)?;
        } else {
            fs::create_dir_all(parent)
                .with_context(|| format!("创建目标目录失败：{}", parent.display()))?;
        }
    }
    let tmp = unique_tmp_path(dst, "w");
    let write_res: Result<()> = (|| {
        let mut opts = OpenOptions::new();
        opts.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            opts.mode(mode);
        }
        let mut f = opts
            .open(&tmp)
            .with_context(|| format!("创建原子临时文件失败：{}", tmp.display()))?;
        f.write_all(bytes)?;
        f.flush()?;
        f.sync_all()?;
        drop(f);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&tmp, fs::Permissions::from_mode(mode))
                .with_context(|| format!("设置临时文件权限失败：{}", tmp.display()))?;
        }
        #[cfg(not(unix))]
        let _ = mode;
        rename_with_windows_retry(&tmp, dst)
            .with_context(|| format!("原子替换文件失败：{} -> {}", tmp.display(), dst.display()))?;
        Ok(())
    })();
    if write_res.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    write_res
}

/// 原子写入格式化的私有 JSON 文件（父目录防符号链接 + `0o700`，文件 open-time `0o600` + `sync_all`）。
pub fn atomic_write_json_private<T: Serialize>(path: &Path, value: &T) -> Result<()> {
    let mut bytes = serde_json::to_vec_pretty(value)?;
    bytes.push(b'\n');
    atomic_write_bytes(path, &bytes, 0o600, true)
}

/// 流式原子复制文件（open-time 权限 + `sync_all` + 原子重命名），适用于二进制与插件部署。
pub fn atomic_copy_file(src: &Path, dst: &Path, mode: u32) -> Result<()> {
    if let Some(parent) = dst.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)
            .with_context(|| format!("创建目标目录失败：{}", parent.display()))?;
    }
    let tmp = unique_tmp_path(dst, "cp");
    let copy_res: Result<()> = (|| {
        let mut reader = fs::File::open(src)
            .with_context(|| format!("打开源文件失败：{}", src.display()))?;
        let mut opts = OpenOptions::new();
        opts.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            opts.mode(mode);
        }
        let mut writer = opts
            .open(&tmp)
            .with_context(|| format!("创建复制临时文件失败：{}", tmp.display()))?;
        io::copy(&mut reader, &mut writer)
            .with_context(|| format!("复制文件失败：{}", src.display()))?;
        writer.flush()?;
        writer.sync_all()?;
        drop(writer);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&tmp, fs::Permissions::from_mode(mode))
                .with_context(|| format!("设置文件权限失败：{}", tmp.display()))?;
        }
        #[cfg(not(unix))]
        let _ = mode;
        rename_with_windows_retry(&tmp, dst)
            .with_context(|| format!("原子替换文件失败：{}", dst.display()))?;
        Ok(())
    })();
    if copy_res.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    copy_res
}

/// 原子替换符号链接（线程/进程安全唯一临时软链 + `rename`）。
pub fn atomic_swap_symlink(link: &Path, target: &Path) -> Result<()> {
    #[cfg(unix)]
    {
        if let Some(parent) = link.parent()
            && !parent.as_os_str().is_empty()
        {
            fs::create_dir_all(parent)
                .with_context(|| format!("创建软链父目录失败：{}", parent.display()))?;
        }
        let tmp = unique_tmp_path(link, "ln");
        std::os::unix::fs::symlink(target, &tmp).with_context(|| {
            format!(
                "创建临时软链失败：{} -> {}",
                tmp.display(),
                target.display()
            )
        })?;
        if let Err(e) = fs::rename(&tmp, link) {
            let _ = fs::remove_file(&tmp);
            return Err(e).with_context(|| {
                format!(
                    "原子切换软链失败：{} -> {}",
                    link.display(),
                    target.display()
                )
            });
        }
        Ok(())
    }
    #[cfg(not(unix))]
    {
        let _ = (link, target);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_test_dir(tag: &str) -> PathBuf {
        let seq = ATOMIC_TMP_SEQ.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!(
            "otoha-fs-util-{tag}-{}-{seq}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn atomic_write_json_private_concurrent_and_mode() {
        let dir = temp_test_dir("concurrent");
        let target = dir.join("state.json");
        let mut handles = Vec::new();
        for tid in 0..8usize {
            let p = target.clone();
            handles.push(std::thread::spawn(move || {
                for iter in 0..16usize {
                    let payload = serde_json::json!({ "tid": tid, "iter": iter });
                    atomic_write_json_private(&p, &payload).unwrap();
                }
            }));
        }
        for h in handles {
            h.join().unwrap();
        }
        let content = fs::read_to_string(&target).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&content).unwrap();
        assert!(parsed.get("tid").is_some());
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let file_mode = fs::metadata(&target).unwrap().permissions().mode() & 0o777;
            let dir_mode = fs::metadata(&dir).unwrap().permissions().mode() & 0o777;
            assert_eq!(file_mode, 0o600);
            assert_eq!(dir_mode, 0o700);
        }
        let stray: Vec<_> = fs::read_dir(&dir)
            .unwrap()
            .flatten()
            .filter(|e| e.file_name().to_string_lossy().ends_with(".tmp"))
            .collect();
        assert!(stray.is_empty(), "不应残留临时文件：{stray:?}");
        let _ = fs::remove_dir_all(&dir);
    }

    #[cfg(unix)]
    #[test]
    fn ensure_private_dir_rejects_symlink_dir() {
        let dir = temp_test_dir("symlink-dir");
        let real = dir.join("real");
        let link = dir.join("link");
        fs::create_dir_all(&real).unwrap();
        std::os::unix::fs::symlink(&real, &link).unwrap();
        let err = ensure_private_dir_no_symlink(&link).unwrap_err();
        assert!(err.to_string().contains("拒绝写入符号链接"));
        let _ = fs::remove_dir_all(&dir);
    }

    #[cfg(unix)]
    #[test]
    fn atomic_swap_symlink_updates_target() {
        let dir = temp_test_dir("swap-link");
        let a = dir.join("a");
        let b = dir.join("b");
        let link = dir.join("current");
        fs::create_dir_all(&a).unwrap();
        fs::create_dir_all(&b).unwrap();
        atomic_swap_symlink(&link, &a).unwrap();
        assert_eq!(fs::read_link(&link).unwrap(), a);
        atomic_swap_symlink(&link, &b).unwrap();
        assert_eq!(fs::read_link(&link).unwrap(), b);
        let _ = fs::remove_dir_all(&dir);
    }
}
