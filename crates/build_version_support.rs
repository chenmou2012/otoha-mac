// 跨顶层二进制 crate 共享的编译期版本号注入辅助（纯 `std`，供 `build.rs` 通过 `include!` 复用）。
//
// 仅在最顶层可执行 crate（`otoha-runtime`、`otoha-ctl`、`otoha-studio`）调用，
// 避免污染 `otoha-protocol` / `otoha-rt` / `otoha-storage` / `otoha-updater` 的增量编译缓存。
//
// 优先级：
// 1. `OTOHA_GIT_COMMIT` 环境变量（7–40 位十六进制；CI/源码包确定性构建使用，`OTOHA_GIT_DIRTY=1|true` 控制 `.dirty`）
// 2. 仓库 `.git`：`git rev-parse --short=7 HEAD` + `git status --porcelain --untracked-files=no`
// 3. 无 `.git` 回退：仅输出纯 `CARGO_PKG_VERSION`（不附带 `+g...`）

use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
};

fn normalize_commit_sha(raw: &str) -> Option<String> {
    let trimmed = raw.trim().to_ascii_lowercase();
    if !(7..=40).contains(&trimmed.len())
        || !trimmed.bytes().all(|b| b.is_ascii_hexdigit())
    {
        return None;
    }
    Some(trimmed[..7].to_owned())
}

fn find_repo_root(start: &Path) -> Option<PathBuf> {
    let mut cur = Some(start);
    while let Some(dir) = cur {
        if dir.join(".git").exists() {
            return Some(dir.to_path_buf());
        }
        cur = dir.parent();
    }
    None
}

fn resolve_git_dir(repo_root: &Path) -> Option<PathBuf> {
    let dot_git = repo_root.join(".git");
    if dot_git.is_dir() {
        return Some(dot_git);
    }
    if dot_git.is_file() {
        let content = fs::read_to_string(&dot_git).ok()?;
        let rel = content.trim().strip_prefix("gitdir:")?.trim();
        let path = PathBuf::from(rel);
        return Some(if path.is_absolute() {
            path
        } else {
            repo_root.join(path)
        });
    }
    None
}

fn emit_git_rerun_hints(git_dir: &Path) {
    let head_path = git_dir.join("HEAD");
    if head_path.exists() {
        println!("cargo:rerun-if-changed={}", head_path.display());
    }
    let index_path = git_dir.join("index");
    if index_path.exists() {
        println!("cargo:rerun-if-changed={}", index_path.display());
    }

    let common_dir = git_dir
        .join("commondir")
        .exists()
        .then(|| {
            fs::read_to_string(git_dir.join("commondir")).ok().map(|s| {
                let p = PathBuf::from(s.trim());
                if p.is_absolute() { p } else { git_dir.join(p) }
            })
        })
        .flatten();

    let packed = common_dir
        .as_deref()
        .unwrap_or(git_dir)
        .join("packed-refs");
    if packed.exists() {
        println!("cargo:rerun-if-changed={}", packed.display());
    }

    if let Ok(head_text) = fs::read_to_string(&head_path)
        && let Some(ref_rel) = head_text.trim().strip_prefix("ref:")
    {
        let ref_rel = ref_rel.trim();
        if !ref_rel.is_empty() {
            let direct = git_dir.join(ref_rel);
            if direct.exists() {
                println!("cargo:rerun-if-changed={}", direct.display());
            }
            if let Some(ref cdir) = common_dir {
                let common_ref = cdir.join(ref_rel);
                if common_ref.exists() && common_ref != direct {
                    println!("cargo:rerun-if-changed={}", common_ref.display());
                }
            }
        }
    }
}

fn run_git(repo_root: &Path, args: &[&str]) -> Option<String> {
    let out = Command::new("git")
        .args(args)
        .current_dir(repo_root)
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    String::from_utf8(out.stdout).ok()
}

pub fn emit_build_version() {
    println!("cargo:rerun-if-env-changed=OTOHA_GIT_COMMIT");
    println!("cargo:rerun-if-env-changed=OTOHA_GIT_DIRTY");

    let base_version = env::var("CARGO_PKG_VERSION").unwrap_or_else(|_| "0.0.0".to_owned());
    let manifest_dir = env::var("CARGO_MANIFEST_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("."));

    let repo_root = find_repo_root(&manifest_dir);
    if let Some(ref root) = repo_root
        && let Some(git_dir) = resolve_git_dir(root)
    {
        emit_git_rerun_hints(&git_dir);
    }

    let (short_sha, dirty) = match env::var("OTOHA_GIT_COMMIT")
        .ok()
        .and_then(|v| normalize_commit_sha(&v))
    {
        Some(sha) => {
            let dirty_env = env::var("OTOHA_GIT_DIRTY")
                .map(|v| matches!(v.trim().to_ascii_lowercase().as_str(), "1" | "true" | "yes"))
                .unwrap_or(false);
            (Some(sha), dirty_env)
        }
        None => {
            if let Some(ref root) = repo_root {
                let sha = run_git(root, &["rev-parse", "--short=7", "HEAD"])
                    .and_then(|s| normalize_commit_sha(&s));
                let is_dirty = sha.is_some()
                    && run_git(root, &["status", "--porcelain", "--untracked-files=no"])
                        .is_some_and(|s| !s.trim().is_empty());
                (sha, is_dirty)
            } else {
                (None, false)
            }
        }
    };

    let build_version = match short_sha.as_deref() {
        Some(sha) if dirty => format!("{base_version}+g{sha}.dirty"),
        Some(sha) => format!("{base_version}+g{sha}"),
        None => base_version,
    };

    println!("cargo:rustc-env=OTOHA_GIT_COMMIT={}", short_sha.as_deref().unwrap_or(""));
    println!("cargo:rustc-env=OTOHA_BUILD_VERSION={build_version}");
}
