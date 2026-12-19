//! SQLite WAL 安全打开、符号链接防护与旁路文件（`-wal`/`-shm`/`-journal`）公共原语。
//!
//! 供 `stats::db` 与 `learning::db` 共用，保证两个本地数据库具备完全一致的防符号链接与私有权限防护。
//!
//! 许可证：GPL-3.0-or-later

use anyhow::{Context, Result, bail};
use rusqlite::{Connection, OpenFlags};
use std::{
    fs,
    io::ErrorKind,
    path::{Path, PathBuf},
};

/// 旁路文件后缀列表：打开前检查、清除与隔离时一并处理，避免残留 WAL 复活已清空记录。
pub const DB_SIDECAR_SUFFIXES: [&str; 3] = ["-wal", "-shm", "-journal"];

/// 生成附带旁路后缀的路径（如 `user_learning.db-wal`）。
pub fn sidecar_path(db_path: &Path, suffix: &str) -> PathBuf {
    let mut os = db_path.as_os_str().to_os_string();
    os.push(suffix);
    PathBuf::from(os)
}

/// 校验目标路径不是符号链接且若存在则为普通文件。
pub fn reject_symlink_or_non_file(path: &Path, label: &str) -> Result<()> {
    match fs::symlink_metadata(path) {
        Ok(meta) if meta.file_type().is_symlink() => {
            bail!("拒绝访问符号链接{label}路径: {}", path.display());
        }
        Ok(meta) if !meta.file_type().is_file() => {
            bail!("{label}路径不是普通文件: {}", path.display());
        }
        Ok(_) => Ok(()),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(()),
        Err(e) => Err(e).with_context(|| format!("读取{label}路径元信息失败: {}", path.display())),
    }
}

/// 解析父目录真实路径并保留末级文件名原样，兼容 `$HOME` / `/tmp` 等合法祖先目录符号链接，
/// 同时让 `SQLITE_OPEN_NOFOLLOW` 严格拦截末级数据库文件本身为符号链接的情况。
pub fn resolve_safe_sqlite_path(path: &Path, label: &str) -> Result<PathBuf> {
    #[cfg(unix)]
    {
        let Some(file_name) = path.file_name() else {
            bail!("{label}路径缺少文件名: {}", path.display());
        };
        let parent = match path.parent() {
            Some(p) if !p.as_os_str().is_empty() => p,
            _ => Path::new("."),
        };
        let canon_parent = fs::canonicalize(parent)
            .with_context(|| format!("解析{label}父目录真实路径失败: {}", parent.display()))?;
        Ok(canon_parent.join(file_name))
    }
    #[cfg(not(unix))]
    {
        let _ = label;
        Ok(path.to_path_buf())
    }
}

/// 安全打开本地 SQLite 数据库：创建父目录、防符号链接校验主文件及全部旁路文件、`NOFOLLOW` 打开并收紧 `0600` 权限。
pub fn open_safe_sqlite_connection(path: &Path, label: &str) -> Result<Connection> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)?;
    }
    let safe_path = resolve_safe_sqlite_path(path, label)?;
    reject_symlink_or_non_file(&safe_path, label)?;
    for suffix in DB_SIDECAR_SUFFIXES {
        reject_symlink_or_non_file(&sidecar_path(&safe_path, suffix), label)?;
    }
    let conn = Connection::open_with_flags(
        &safe_path,
        OpenFlags::SQLITE_OPEN_READ_WRITE
            | OpenFlags::SQLITE_OPEN_CREATE
            | OpenFlags::SQLITE_OPEN_NOFOLLOW,
    )?;
    let _ = crate::paths::set_private_file_permissions(&safe_path);
    Ok(conn)
}
