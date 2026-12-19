/**
 * OpenPGP (GPG) 指纹白名单、分离签名格式校验、恒定时间鉴权与 ETag 计算工具。
 * 许可证：GPL-3.0-or-later
 */

const TEXT_ENCODER = new TextEncoder();

/** 恒定时间字符串比对，防止 Bearer Token 时序侧信道泄露。 */
export function constantTimeEqual(a: string, b: string): boolean {
  const ab = TEXT_ENCODER.encode(a);
  const bb = TEXT_ENCODER.encode(b);
  const maxLen = Math.max(ab.length, bb.length);
  let diff = ab.length ^ bb.length;
  for (let i = 0; i < maxLen; i++) {
    diff |= (ab[i] ?? 0) ^ (bb[i] ?? 0);
  }
  return diff === 0;
}

const PGP_FPR_RE = /^[0-9A-Fa-f]{40}$/;

/** 解析受信任的 OpenPGP 40 位主密钥指纹列表（统一转大写十六进制）。 */
export function parseTrustedPgpFingerprints(rawJson: string | undefined): Set<string> {
  if (!rawJson || !rawJson.trim()) {
    return new Set();
  }
  const parsed: unknown = JSON.parse(rawJson);
  if (!Array.isArray(parsed)) {
    throw new Error("TRUSTED_PGP_FINGERPRINTS_JSON 必须是 JSON 字符串数组");
  }
  const out = new Set<string>();
  for (const item of parsed) {
    if (typeof item === "string") {
      const cleaned = item.replace(/\s+/g, "").toUpperCase();
      if (PGP_FPR_RE.test(cleaned)) {
        out.add(cleaned);
      }
    }
  }
  return out;
}

/** 校验 ASCII Armored OpenPGP 分离签名块结构是否合法。 */
export function isValidArmoredPgpSignature(signature: string): boolean {
  const normalized = signature.replace(/\r\n/g, "\n").trim();
  if (normalized.length < 80 || normalized.length > 16384) {
    return false;
  }
  if (
    !normalized.startsWith("-----BEGIN PGP SIGNATURE-----\n") ||
    !normalized.endsWith("\n-----END PGP SIGNATURE-----")
  ) {
    return false;
  }
  // 防止多个拼接块注入
  const beginCount = (normalized.match(/-----BEGIN PGP SIGNATURE-----/g) ?? []).length;
  const endCount = (normalized.match(/-----END PGP SIGNATURE-----/g) ?? []).length;
  return beginCount === 1 && endCount === 1;
}

/** 计算目录信封的强 ETag（用于 GET /v1/catalog 边缘条件缓存）。 */
export async function computeEtag(seq: number, signature: string): Promise<string> {
  const digest = await crypto.subtle.digest(
    "SHA-256",
    TEXT_ENCODER.encode(`${seq}:${signature}`),
  );
  const hex = Array.from(new Uint8Array(digest))
    .slice(0, 8)
    .map((b) => b.toString(16).padStart(2, "0"))
    .join("");
  return `"otoha-cat-${seq}-${hex}"`;
}
