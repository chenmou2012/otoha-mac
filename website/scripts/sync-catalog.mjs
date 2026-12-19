#!/usr/bin/env node
/**
 * 将本地 catalog.prod.json 或线上签名更新目录（/v1/catalog）同步至 website/data/releases.json。
 * - 从线上拉取时强制调用 sign-catalog.mjs verify-gpg，基于仓库固定公钥清单 packaging/otoha-release-keys.json 验签；
 * - 校验目录载荷完整通过 services/update-server/src/validation.ts；
 * - 动态读取 packaging/otoha-release-keys.json 生成 pgp_keys，同步 linux-x86_64、windows、models、lexicons 与 rules。
 *
 * 用法：
 *   node scripts/sync-catalog.mjs --from ../packaging/dist/catalog.prod.json
 *   node scripts/sync-catalog.mjs --endpoint https://api.otoha.madoromi.dev/v1/catalog
 *
 * 许可证：GPL-3.0-or-later
 */

import { spawnSync } from "node:child_process";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { validateCatalogPayload } from "../../services/update-server/src/validation.ts";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const websiteRoot = path.resolve(__dirname, "..");
const repoRoot = path.resolve(websiteRoot, "..");
const outPath = path.join(websiteRoot, "data", "releases.json");
const releaseKeysPath = path.join(repoRoot, "packaging", "otoha-release-keys.json");
const signToolPath = path.join(repoRoot, "services", "update-server", "tools", "sign-catalog.mjs");

const PGP_KEY_METADATA = {
  "4C844E3116EB18AF66259AB8F9DA9C74D4FC34D0": {
    role: "发版主签名密钥",
    label: "Otoha Release Signing Key",
  },
  A44733CFF7E1E7F0E8BD18BD8FD936DEB084DF7B: {
    role: "离线冷备应急密钥",
    label: "Sakura Madoromi (Backup)",
  },
};

function parseArgs(argv) {
  const args = {};
  for (let i = 0; i < argv.length; i += 1) {
    const key = argv[i];
    if (key === "--from" || key === "--endpoint") {
      args[key.slice(2)] = argv[i + 1];
      i += 1;
    } else if (key === "--check-mirrors") {
      args.checkMirrors = true;
    }
  }
  return args;
}

function loadPinnedPgpKeys(existingKeys = []) {
  const rawMap = JSON.parse(fs.readFileSync(releaseKeysPath, "utf8"));
  const existingByFpr = new Map(
    (Array.isArray(existingKeys) ? existingKeys : []).map((k) => [
      String(k.fingerprint ?? "").toUpperCase(),
      k,
    ]),
  );
  return Object.keys(rawMap).map((rawFpr, index) => {
    const fingerprint = rawFpr.toUpperCase();
    const known = PGP_KEY_METADATA[fingerprint] ?? existingByFpr.get(fingerprint);
    return {
      role: known?.role ?? (index === 0 ? "发版主签名密钥" : "备用签名密钥"),
      fingerprint,
      label: known?.label ?? `Otoha Key ${fingerprint.slice(-8)}`,
    };
  });
}

function verifyOnlineEnvelopeWithGpg(envelope) {
  if (envelope.sig_format !== "openpgp") {
    throw new Error(
      `拒绝同步非 OpenPGP 签名的线上更新目录（sig_format=${String(envelope.sig_format ?? "unknown")}）`,
    );
  }
  const tmpDir = fs.mkdtempSync(path.join(os.tmpdir(), "otoha-sync-verify-"));
  try {
    const envPath = path.join(tmpDir, "envelope.json");
    fs.writeFileSync(envPath, `${JSON.stringify(envelope)}\n`, "utf8");
    const res = spawnSync(
      process.execPath,
      [signToolPath, "verify-gpg", "--in", envPath, "--keyring-json", releaseKeysPath],
      { encoding: "utf8" },
    );
    if (res.error) {
      throw new Error(`调用 sign-catalog.mjs 验签失败：${res.error.message}`);
    }
    if (res.status !== 0) {
      throw new Error(
        `线上更新目录 OpenPGP 验签失败（退出码 ${res.status}）：${(res.stderr || res.stdout || "").trim()}`,
      );
    }
  } finally {
    fs.rmSync(tmpDir, { recursive: true, force: true });
  }
}

async function loadCatalog(args) {
  if (args.from) {
    const resolved = path.resolve(process.cwd(), args.from);
    const rawText = fs.readFileSync(resolved, "utf8");
    const parsed = JSON.parse(rawText);
    const payloadStr = typeof parsed.payload === "string" ? parsed.payload : JSON.stringify(parsed);
    if (typeof parsed.payload === "string" && parsed.sig_format === "openpgp") {
      verifyOnlineEnvelopeWithGpg(parsed);
    }
    const checked = validateCatalogPayload(payloadStr);
    if (!checked.ok) {
      throw new Error(`本地目录校验失败：${checked.error}`);
    }
    return checked.catalog;
  }
  const url = args.endpoint ?? "https://api.otoha.madoromi.dev/v1/catalog";
  const resp = await fetch(url, { headers: { Accept: "application/json" } });
  if (!resp.ok) {
    throw new Error(`拉取更新目录失败（HTTP ${resp.status}）：${url}`);
  }
  const envelope = await resp.json();
  if (typeof envelope.payload !== "string") {
    throw new Error("线上响应缺少有效的签名目录 payload 字段");
  }
  verifyOnlineEnvelopeWithGpg(envelope);
  const checked = validateCatalogPayload(envelope.payload);
  if (!checked.ok) {
    throw new Error(`线上目录载荷校验失败：${checked.error}`);
  }
  return checked.catalog;
}

async function isReachable(url) {
  try {
    const resp = await fetch(url, { method: "HEAD", redirect: "follow" });
    return resp.ok;
  } catch {
    return false;
  }
}

async function filterMirrors(mirrors, shouldCheck) {
  const sorted = [...(mirrors ?? [])]
    .filter((m) => typeof m?.url === "string" && m.url.startsWith("https://"))
    .sort((a, b) => (a.priority ?? 99) - (b.priority ?? 99));
  if (!shouldCheck) {
    return sorted;
  }
  const alive = [];
  for (const m of sorted) {
    if (await isReachable(m.url)) {
      alive.push(m);
    }
  }
  return alive;
}

async function main() {
  const args = parseArgs(process.argv.slice(2));
  const catalog = await loadCatalog(args);
  const existing = fs.existsSync(outPath)
    ? JSON.parse(fs.readFileSync(outPath, "utf8"))
    : {};

  const appRelease =
    catalog.apps.releases.find((r) => r.preferred) ?? catalog.apps.releases[0];
  const linuxAsset = appRelease?.assets?.["linux-x86_64"];
  const winAsset = appRelease?.assets?.["windows-x86_64"];
  const r2Base = existing.r2_mirror_base ?? "https://dl.otoha.madoromi.dev";
  const linuxInstallCmd =
    appRelease.linux_hint ?? `curl -fsSL ${r2Base}/install.sh | sh`;

  const nextData = {
    catalog_seq: catalog.catalog_seq,
    published_at: catalog.published_at,
    update_api_base:
      existing.update_api_base ?? "https://api.otoha.madoromi.dev",
    r2_mirror_base: r2Base,
    pgp_keys: loadPinnedPgpKeys(existing.pgp_keys),
    app: {
      version: appRelease.version,
      channel: appRelease.channel,
      published_at: appRelease.published_at,
      notes: appRelease.notes_md,
      release_page_url: appRelease.release_page_url,
      linux_install_cmd: linuxInstallCmd,
      linux_aur_cmd: linuxInstallCmd,
      linux: linuxAsset
        ? {
            filename: linuxAsset.filename,
            size_bytes: linuxAsset.size_bytes,
            sha256: linuxAsset.sha256,
            mirrors: await filterMirrors(linuxAsset.mirrors, Boolean(args.checkMirrors)),
          }
        : null,
      windows: winAsset
        ? {
            filename: winAsset.filename,
            size_bytes: winAsset.size_bytes,
            sha256: winAsset.sha256,
            sha256_url: `${r2Base}/releases/v${appRelease.version}/${winAsset.filename.replace(/\.exe$/i, ".sha256")}`,
            mirrors: await filterMirrors(winAsset.mirrors, Boolean(args.checkMirrors)),
          }
        : null,
    },
    models: await Promise.all(
      catalog.models.releases.map(async (m) => ({
        model_id: m.model_id,
        display_name: m.display_name,
        version: m.version,
        track: m.track,
        preferred: Boolean(m.preferred),
        recommended_for_track: Boolean(m.recommended_for_track),
        deprecated: Boolean(m.deprecated),
        superseded_by: m.superseded_by ?? null,
        published_at: m.published_at,
        min_runtime_version: m.min_runtime_version,
        required_capabilities: m.required_capabilities ?? [],
        license: m.license,
        summary: m.summary,
        metrics: m.metrics,
        filename: m.filename,
        size_bytes: m.size_bytes,
        sha256: m.sha256,
        mirrors: await filterMirrors(m.mirrors, Boolean(args.checkMirrors)),
      })),
    ),
    lexicons: await Promise.all(
      (catalog.lexicons?.releases ?? []).map(async (l) => ({
        lexicon_id: l.lexicon_id,
        display_name: l.display_name,
        version: l.version,
        role: l.role,
        published_at: l.published_at,
        min_runtime_version: l.min_runtime_version,
        max_runtime_version: l.max_runtime_version ?? null,
        domain_tags: l.domain_tags ?? [],
        entry_count: l.entry_count ?? null,
        recommended_load_mode: l.recommended_load_mode ?? null,
        deprecated: Boolean(l.deprecated),
        superseded_by: l.superseded_by ?? null,
        license: l.license,
        summary: l.summary ?? "",
        filename: l.filename,
        size_bytes: l.size_bytes,
        sha256: l.sha256,
        mirrors: await filterMirrors(l.mirrors, Boolean(args.checkMirrors)),
      })),
    ),
    rules: await Promise.all(
      (catalog.rules?.releases ?? []).map(async (r) => ({
        rule_id: r.rule_id,
        display_name: r.display_name,
        version: r.version,
        published_at: r.published_at,
        min_runtime_version: r.min_runtime_version,
        max_runtime_version: r.max_runtime_version ?? null,
        rhai_api_version: r.rhai_api_version ?? 1,
        permissions: r.permissions ?? [],
        hooks: r.hooks ?? [],
        deprecated: Boolean(r.deprecated),
        superseded_by: r.superseded_by ?? null,
        license: r.license,
        summary: r.summary ?? "",
        filename: r.filename,
        size_bytes: r.size_bytes,
        sha256: r.sha256,
        mirrors: await filterMirrors(r.mirrors, Boolean(args.checkMirrors)),
      })),
    ),
  };

  fs.mkdirSync(path.dirname(outPath), { recursive: true });
  fs.writeFileSync(outPath, `${JSON.stringify(nextData, null, 2)}\n`, "utf8");
  console.log(
    `已更新 ${outPath}（catalog_seq=${nextData.catalog_seq}，模型=${nextData.models.length}，词库=${nextData.lexicons.length}，规则=${nextData.rules.length}）`,
  );
}

main().catch((err) => {
  console.error(err);
  process.exit(1);
});
