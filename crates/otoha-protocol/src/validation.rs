//! 跨 crate 统一的纯 `std` 安全标识符与 SHA-256 格式校验原语。
//!
//! 供 `otoha-protocol`、`otoha-rt`、`otoha-storage` 与 `otoha-updater` 共享，
//! 消除模型 ID、扩展包 ID 与哈希格式在各 crate 中的校验漂移。
//!
//! 许可证：GPL-3.0-or-later

use std::path::{Component, Path};

fn is_windows_reserved_stem(id: &str) -> bool {
    let stem = id.split('.').next().unwrap_or(id).to_ascii_uppercase();
    matches!(
        stem.as_str(),
        "CON"
            | "PRN"
            | "AUX"
            | "NUL"
            | "COM1"
            | "COM2"
            | "COM3"
            | "COM4"
            | "COM5"
            | "COM6"
            | "COM7"
            | "COM8"
            | "COM9"
            | "LPT1"
            | "LPT2"
            | "LPT3"
            | "LPT4"
            | "LPT5"
            | "LPT6"
            | "LPT7"
            | "LPT8"
            | "LPT9"
    )
}

/// 校验 64 位小写十六进制 SHA-256 字符串格式。
pub fn is_valid_sha256_hex(s: &str) -> bool {
    s.len() == 64
        && s.bytes()
            .all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// 严格校验模型 ID 合法性（禁止路径分隔符、双点、首尾点/空白、控制字符、非法文件名字符及 Windows 保留设备名）。
pub fn is_valid_model_id(id: &str) -> bool {
    if id.is_empty() || id.len() > 128 {
        return false;
    }
    if id.starts_with('.')
        || id.ends_with('.')
        || id.starts_with(' ')
        || id.ends_with(' ')
        || id.contains("..")
    {
        return false;
    }
    if id.bytes().any(|b| {
        b < 0x20
            || b == 0x7f
            || matches!(
                b,
                b'/' | b'\\' | b':' | b'*' | b'?' | b'"' | b'<' | b'>' | b'|'
            )
    }) {
        return false;
    }
    let mut comps = Path::new(id).components();
    if !matches!(comps.next(), Some(Component::Normal(_))) || comps.next().is_some() {
        return false;
    }
    !is_windows_reserved_stem(id)
}

/// 严格校验 OLP / ORP 扩展包标识（`^[a-z0-9][a-z0-9._-]{1,63}$`，禁止双点、尾随点与 Windows 保留名）。
pub fn is_valid_pack_id(id: &str) -> bool {
    let bytes = id.as_bytes();
    if !(2..=64).contains(&bytes.len()) {
        return false;
    }
    if !matches!(bytes[0], b'a'..=b'z' | b'0'..=b'9') {
        return false;
    }
    if !bytes[1..]
        .iter()
        .all(|&b| matches!(b, b'a'..=b'z' | b'0'..=b'9' | b'.' | b'_' | b'-'))
    {
        return false;
    }
    is_valid_model_id(id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_model_pack_and_sha256() {
        assert!(is_valid_model_id("otoha-v2-flash-1217-w4dec-i8"));
        assert!(!is_valid_model_id(""));
        assert!(!is_valid_model_id("../escape"));
        assert!(!is_valid_model_id("bad..id"));
        assert!(!is_valid_model_id("trailing."));
        assert!(!is_valid_model_id("CON"));
        assert!(!is_valid_model_id("lpt1.omp"));

        assert!(is_valid_pack_id("otoha-base-zh-max"));
        assert!(!is_valid_pack_id("a"));
        assert!(!is_valid_pack_id("UpperCase"));
        assert!(!is_valid_pack_id("bad..pack"));
        assert!(!is_valid_pack_id("aux.olp"));

        assert!(is_valid_sha256_hex(&"a".repeat(64)));
        assert!(!is_valid_sha256_hex(&"A".repeat(64)));
        assert!(!is_valid_sha256_hex("deadbeef"));
    }
}
