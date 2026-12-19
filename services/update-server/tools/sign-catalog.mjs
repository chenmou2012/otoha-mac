#!/usr/bin/env node
/**
 * Otoha 更新目录 OpenPGP (GPG) 离线签名与发布工具（零第三方依赖）。
 * 许可证：GPL-3.0-or-later
 *
 * 用法（支持主密钥或独立签名子密钥与硬件密钥）：
 *   node tools/sign-catalog.mjs export-gpg-pub --local-user <主指纹或邮箱>
 *   node tools/sign-catalog.mjs sign-gpg --in ./catalog.example.json --local-user <主指纹或子密钥!> --out ./signed-catalog.json
 *   node tools/sign-catalog.mjs verify-gpg --in ./signed-catalog.json [--keyring-json ../../packaging/otoha-release-keys.json]
 *
 * 推送至线上：
 *   node tools/sign-catalog.mjs publish --in ./signed-catalog.json --endpoint https://api.otoha.madoromi.dev --token <ADMIN_API_TOKEN>
 */

import { spawnSync } from "node:child_process";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { validateCatalogPayload, validateSignedEnvelope } from "../src/validation.ts";

function parseArgs(argv) {
  const args = { _: [] };
  for (let i = 0; i < argv.length; i++) {
    const token = argv[i];
    if (token.startsWith("--")) {
      const key = token.slice(2);
      const next = argv[i + 1];
      if (!next || next.startsWith("--")) {
        args[key] = true;
      } else {
        args[key] = next;
        i++;
      }
    } else {
      args._.push(token);
    }
  }
  return args;
}

function validateAndCanonicalizeCatalog(inPath) {
  const rawText = fs.readFileSync(String(inPath), "utf8");
  const parsed = JSON.parse(rawText);
  const canonicalPayload = JSON.stringify(parsed);
  if (Buffer.byteLength(canonicalPayload, "utf8") > 512 * 1024) {
    throw new Error("规范化后的目录 payload 超过 512 KiB 上限");
  }
  const checked = validateCatalogPayload(canonicalPayload);
  if (!checked.ok) {
    throw new Error(`目录载荷未通过服务端校验（validation.ts）：${checked.error}`);
  }
  return { parsed: checked.catalog, canonicalPayload };
}

function runGpg(gpgArgs, inputBuffer, extraEnv = null) {
  const gpgBin = process.env.OTOHA_GPG_BIN || "gpg";
  const res = spawnSync(gpgBin, gpgArgs, {
    input: inputBuffer,
    encoding: "utf8",
    env: extraEnv ? { ...process.env, ...extraEnv } : process.env,
  });
  if (res.error) {
    throw new Error(`无法调用 ${gpgBin}：${res.error.message}`);
  }
  if (res.status !== 0) {
    throw new Error(`${gpgBin} 执行失败（退出码 ${res.status}）：${(res.stderr || "").trim()}`);
  }
  return res.stdout;
}

/** 解析给定 GPG 标识对应的 40 位主密钥指纹（即使传入带 `!` 后缀的签名子密钥也能准确回溯主指纹）。 */
function resolvePrimaryGpgFingerprint(localUser) {
  const queryId = String(localUser).replace(/!+$/, "");
  const out = runGpg(["--with-colons", "--fingerprint", queryId]);
  let inPub = false;
  for (const line of out.split(/\r?\n/)) {
    const fields = line.split(":");
    if (fields[0] === "pub") {
      inPub = true;
    } else if (fields[0] === "sub") {
      inPub = false;
    } else if (fields[0] === "fpr" && inPub && fields[9]) {
      const fpr = fields[9].trim().toUpperCase();
      if (/^[0-9A-F]{40}$/.test(fpr)) {
        return fpr;
      }
    }
  }
  throw new Error(`未在本地 GPG 密钥环中找到对应主密钥指纹：${localUser}`);
}

function cmdExportGpgPub(args) {
  const localUser = args["local-user"];
  if (!localUser) {
    throw new Error("缺少必填参数：--local-user <GPG 主指纹、邮箱或密钥 ID>");
  }
  const primaryFpr = resolvePrimaryGpgFingerprint(String(localUser));
  const armored = runGpg(["--armor", "--export", primaryFpr]).trim();
  const clientJson = JSON.stringify({ [primaryFpr]: armored });
  const serverJson = JSON.stringify([primaryFpr]);
  console.log("OpenPGP (GPG) 主指纹与公钥导出完成：");
  console.log(`  主密钥指纹 (key_id)：${primaryFpr}`);
  console.log(`  1. wrangler.toml TRUSTED_PGP_FINGERPRINTS_JSON = '${serverJson}'`);
  console.log(`  2. 客户端构建注入 OTOHA_UPDATE_PGP_KEYS_JSON = '${clientJson}'`);
}

function cmdSignGpg(args) {
  const inPath = args.in;
  const localUser = args["local-user"];
  const outPath = String(args.out ?? "./signed-catalog.json");
  if (!inPath || !localUser) {
    throw new Error("缺少必填参数：--in <目录JSON> --local-user <GPG 指纹或签名子密钥!>");
  }

  const { parsed, canonicalPayload } = validateAndCanonicalizeCatalog(inPath);
  const primaryFpr = resolvePrimaryGpgFingerprint(String(localUser));
  const payloadBuf = Buffer.from(canonicalPayload, "utf8");

  const gpgArgs = ["--armor", "--detach-sign", "--local-user", String(localUser)];
  if (args.batch) {
    gpgArgs.unshift("--batch", "--yes");
  }
  const armoredSig = runGpg(gpgArgs, payloadBuf).trim();

  // 落盘前立刻用本机 gpg --status-fd 1 --verify 自检并核对主指纹一致，确保离线签名无误
  verifyGpgDetached(payloadBuf, armoredSig, primaryFpr);

  const envelope = {
    sig_format: "openpgp",
    key_id: primaryFpr,
    signature: armoredSig,
    payload: canonicalPayload,
  };

  fs.mkdirSync(path.dirname(path.resolve(outPath)), { recursive: true });
  fs.writeFileSync(outPath, `${JSON.stringify(envelope, null, 2)}\n`, "utf8");
  console.log(`OpenPGP 签名并自检通过：${path.resolve(outPath)} (seq=${parsed.catalog_seq}, primary_fpr=${primaryFpr})`);
}

function verifyGpgDetached(payloadBuf, armoredSig, expectedPrimaryFpr, keyringJsonPath = null) {
  const tmpDir = fs.mkdtempSync(path.join(os.tmpdir(), "otoha-gpg-verify-"));
  try {
    const dataFile = path.join(tmpDir, "payload.json");
    const sigFile = path.join(tmpDir, "payload.json.asc");
    fs.writeFileSync(dataFile, payloadBuf);
    fs.writeFileSync(sigFile, `${armoredSig}\n`, "utf8");

    let extraEnv = null;
    let trustedFprs = null;
    if (keyringJsonPath) {
      const gnupgHome = path.join(tmpDir, "gnupg");
      fs.mkdirSync(gnupgHome, { mode: 0o700 });
      extraEnv = { GNUPGHOME: gnupgHome };
      const keyMap = JSON.parse(fs.readFileSync(String(keyringJsonPath), "utf8"));
      trustedFprs = new Set(Object.keys(keyMap).map((k) => k.toUpperCase()));
      if (expectedPrimaryFpr && !trustedFprs.has(expectedPrimaryFpr.toUpperCase())) {
        throw new Error(
          `信封 key_id (${expectedPrimaryFpr}) 不在受信公钥清单 ${keyringJsonPath} 中`,
        );
      }
      for (const armoredPub of Object.values(keyMap)) {
        runGpg(["--batch", "--import"], Buffer.from(String(armoredPub), "utf8"), extraEnv);
      }
    }

    const statusOut = runGpg(["--status-fd", "1", "--verify", sigFile, dataFile], undefined, extraEnv);
    const validLine = statusOut
      .split(/\r?\n/)
      .find((line) => line.startsWith("[GNUPG:] VALIDSIG "));
    if (!validLine) {
      throw new Error("gpg 未返回 VALIDSIG 状态行，验签失败");
    }
    // GnuPG VALIDSIG 格式：[GNUPG:] VALIDSIG <sig_fpr> <date> <ts> <exp> <version> <rsv> <pkalgo> <hashalgo> <sigclass> [<primary_fpr>]
    const parts = validLine.trim().split(/\s+/);
    const sigFpr = (parts[2] ?? "").toUpperCase();
    const primaryFpr = (parts[11] ?? sigFpr).toUpperCase();
    if (expectedPrimaryFpr && primaryFpr !== expectedPrimaryFpr.toUpperCase()) {
      throw new Error(
        `OpenPGP 签发主指纹与信封 key_id 不一致（预期 ${expectedPrimaryFpr}，实际 ${primaryFpr}）`,
      );
    }
    if (trustedFprs && !trustedFprs.has(primaryFpr)) {
      throw new Error(`OpenPGP 签发主指纹 ${primaryFpr} 不在受信公钥清单中`);
    }
  } finally {
    fs.rmSync(tmpDir, { recursive: true, force: true });
  }
}

function cmdVerifyGpg(args) {
  const inPath = args.in;
  if (!inPath) {
    throw new Error("缺少必填参数：--in <OpenPGP 签名信封JSON>");
  }
  const rawEnvelope = JSON.parse(fs.readFileSync(String(inPath), "utf8"));
  const envCheck = validateSignedEnvelope(rawEnvelope);
  if (!envCheck.ok) {
    throw new Error(`签名信封格式非法：${envCheck.error}`);
  }
  const envelope = envCheck.envelope;
  if (envelope.sig_format !== "openpgp") {
    throw new Error(`信封 sig_format 为 ${envelope.sig_format ?? "(missing)"}，非 openpgp`);
  }
  const payloadCheck = validateCatalogPayload(envelope.payload);
  if (!payloadCheck.ok) {
    throw new Error(`目录载荷校验失败：${payloadCheck.error}`);
  }
  verifyGpgDetached(
    Buffer.from(String(envelope.payload), "utf8"),
    String(envelope.signature),
    String(envelope.key_id ?? ""),
    args["keyring-json"] ? String(args["keyring-json"]) : null,
  );
  const cat = payloadCheck.catalog;
  console.log(
    `OpenPGP (gpg --verify) 验签通过：primary_fpr=${envelope.key_id}, seq=${cat.catalog_seq}, preferred_app=${cat.apps.preferred_version}, preferred_model=${cat.models.preferred_model_id}`,
  );
}

async function cmdPublish(args) {
  const inPath = args.in;
  const endpoint = String(args.endpoint ?? "").replace(/\/+$/, "");
  const token = String(args.token ?? process.env.OTOHA_ADMIN_TOKEN ?? "");
  if (!inPath || !endpoint || !token) {
    throw new Error("缺少必填参数：--in <签名信封JSON> --endpoint <服务基址> --token <ADMIN_API_TOKEN>");
  }
  const body = fs.readFileSync(String(inPath), "utf8");
  const resp = await fetch(`${endpoint}/v1/admin/catalog`, {
    method: "PUT",
    headers: {
      "Content-Type": "application/json; charset=utf-8",
      Authorization: `Bearer ${token}`,
    },
    body,
  });
  const text = await resp.text();
  if (!resp.ok) {
    throw new Error(`发布失败（HTTP ${resp.status}）：${text}`);
  }
  console.log(`发布成功：${text}`);
}

const args = parseArgs(process.argv.slice(2));
const cmd = args._[0];

try {
  if (cmd === "export-gpg-pub") {
    cmdExportGpgPub(args);
  } else if (cmd === "sign-gpg") {
    cmdSignGpg(args);
  } else if (cmd === "verify-gpg") {
    cmdVerifyGpg(args);
  } else if (cmd === "publish") {
    await cmdPublish(args);
  } else {
    console.log(
      "用法：node tools/sign-catalog.mjs <export-gpg-pub|sign-gpg|verify-gpg|publish> [选项]",
    );
    process.exit(1);
  }
} catch (err) {
  console.error(`错误：${err instanceof Error ? err.message : String(err)}`);
  process.exit(1);
}
