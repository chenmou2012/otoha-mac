//! OpenPGP 公钥指纹格式化、主钥自签名筛选、过期判定与子钥绑定/吊销公共原语（零网络）。
//!
//! 供 `otoha-storage::trace::pgp_crypto` 与 `otoha-updater::verify` 共用，
//! 保证加密公钥校验与签名目录验签遵循完全一致的密码学策略。
//!
//! 许可证：GPL-3.0-or-later

use pgp::{
    composed::SignedPublicKey,
    packet::{Signature, SignatureType},
    types::KeyDetails,
};

/// 将原始指纹字节格式化为大写十六进制字符串（40 位 V4 指纹）。
pub fn format_fingerprint_hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02X}")).collect()
}

/// 计算密钥或签名的过期 Unix 时间戳（秒）；无过期设置或时长为 0 返回 `None`。
pub fn key_expiration_ts(created_secs: u32, key_exp: Option<pgp::types::Duration>) -> Option<u64> {
    let dur = key_exp?;
    if dur.as_secs() == 0 {
        return None;
    }
    Some(u64::from(created_secs).saturating_add(u64::from(dur.as_secs())))
}

/// 判断密钥或签名在给定当前时刻 `now_secs` 下是否已过期。
pub fn is_key_expired(
    created_secs: u32,
    key_exp: Option<pgp::types::Duration>,
    now_secs: u64,
) -> bool {
    key_expiration_ts(created_secs, key_exp).is_some_and(|exp_ts| exp_ts < now_secs)
}

/// 筛选主密钥自身签发的最新自签名（过滤外部第三方背书签名，避免绕过过期或污染能力标志位）。
pub fn latest_primary_self_sig(pubkey: &SignedPublicKey) -> Option<&Signature> {
    let primary_fp = pubkey.primary_key.fingerprint();
    let primary_kid = pubkey.primary_key.legacy_key_id();

    let is_primary_self_sig = |sig: &Signature| -> bool {
        let valid_type = matches!(
            sig.typ(),
            Some(
                SignatureType::Key
                    | SignatureType::CertGeneric
                    | SignatureType::CertPersona
                    | SignatureType::CertCasual
                    | SignatureType::CertPositive
            )
        );
        if !valid_type {
            return false;
        }
        let fprs = sig.issuer_fingerprint();
        if !fprs.is_empty() {
            return fprs.iter().any(|fp| fp.as_bytes() == primary_fp.as_bytes());
        }
        sig.issuer_key_id().iter().any(|kid| **kid == primary_kid)
    };

    pubkey
        .details
        .direct_signatures
        .iter()
        .chain(pubkey.details.users.iter().flat_map(|u| u.signatures.iter()))
        .filter(|s| is_primary_self_sig(s))
        .max_by_key(|s| s.created().map_or(0, |t| t.as_secs()))
}

/// 判断子密钥是否包含吊销签名。
pub fn is_subkey_revoked(sigs: &[Signature]) -> bool {
    sigs.iter()
        .any(|s| s.typ() == Some(SignatureType::SubkeyRevocation))
}

/// 查找子密钥最新的绑定签名。
pub fn latest_subkey_binding(sigs: &[Signature]) -> Option<&Signature> {
    sigs.iter()
        .filter(|s| s.typ() == Some(SignatureType::SubkeyBinding))
        .max_by_key(|s| s.created().map_or(0, |t| t.as_secs()))
}
