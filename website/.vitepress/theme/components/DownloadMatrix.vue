<script setup lang="ts">
/**
 * 下载中心组件：
 * - 聚焦官方维护的 Linux（Fcitx5）便携安装命令与源码构建入口；
 * - 折叠区展示当前正式版 Linux 便携包 SHA-256、镜像直链与 OpenPGP 双密钥指纹。
 * 许可证：GPL-3.0-or-later
 */

import {
  Check,
  ChevronRight,
  Copy,
  Download,
  ExternalLink,
  ShieldCheck,
  Terminal,
} from "lucide-vue-next";
import { onMounted, ref } from "vue";
import { formatFingerprint, formatMiB, releases } from "../../../data/releases";

type DownloadTab = "linux" | "source";
type InstallVariant = "standard" | "nosudo" | "offline";

const activeTab = ref<DownloadTab>("linux");
const activeVariant = ref<InstallVariant>("standard");
const copiedKey = ref<string>("");

const installScriptUrl = `${releases.r2_mirror_base}/install.sh`;
const linuxAsset = releases.app.linux;
const linuxVerifyCmd = linuxAsset ? `sha256sum ${linuxAsset.filename}` : "";

const installGuides: Record<
  InstallVariant,
  { label: string; summary: string; command: string }
> = {
  standard: {
    label: "默认安装（推荐）",
    summary:
      "适用于 Ubuntu 24.04+、Debian 13+、Fedora 40+、Arch / Manjaro、openSUSE 等主流 x86_64 发行版；自带纯 Rust 原生推理引擎、默认模型与 Fcitx5 插件。",
    command: `curl -fsSL ${installScriptUrl} | sh`,
  },
  nosudo: {
    label: "无 root / 不可变系统",
    summary:
      "全程不调用 sudo，适配 Fedora Silverblue / Bazzite / SteamOS / NixOS；插件写入 ~/.otoha/fcitx5 并配置 environment.d，注销重登一次生效。",
    command: `curl -fsSL ${installScriptUrl} | sh -s -- --no-sudo`,
  },
  offline: {
    label: "纯离线模式",
    summary: "仅安装内置基础模型，禁用启动后自动联网检查与模型追新。",
    command: `curl -fsSL ${installScriptUrl} | sh -s -- --offline`,
  },
};

function syncTabFromHash() {
  if (typeof window === "undefined") return;
  const h = window.location.hash.replace("#", "").toLowerCase();
  if (h === "linux" || h === "source") {
    activeTab.value = h;
  }
}

onMounted(() => {
  syncTabFromHash();
});

async function copyText(key: string, text: string) {
  try {
    await navigator.clipboard.writeText(text);
    copiedKey.value = key;
    window.setTimeout(() => {
      if (copiedKey.value === key) copiedKey.value = "";
    }, 1800);
  } catch {
    // 浏览器剪贴板受限时静默忽略
  }
}
</script>

<template>
  <div class="dl-root">
    <!-- 双轨切换：Linux 便携安装 / 从源码构建 -->
    <div class="dl-tabs" role="tablist" aria-label="选择获取方式">
      <button
        type="button"
        role="tab"
        :aria-selected="activeTab === 'linux'"
        class="dl-tab"
        :class="{ 'is-active': activeTab === 'linux' }"
        @click="activeTab = 'linux'"
      >
        <span>Linux（Fcitx5）</span>
      </button>
      <button
        type="button"
        role="tab"
        :aria-selected="activeTab === 'source'"
        class="dl-tab"
        :class="{ 'is-active': activeTab === 'source' }"
        @click="activeTab = 'source'"
      >
        <span>从源码构建</span>
      </button>
    </div>

    <!-- Linux 便携安装面板 -->
    <div v-if="activeTab === 'linux'" id="linux" class="dl-panel is-linux">
      <div class="dl-panel-head">
        <div class="dl-title-wrap">
          <h3 class="dl-title">Otoha v{{ releases.app.version }} · Linux x86_64 便携包</h3>
          <span v-if="linuxAsset" class="dl-size-pill otoha-num">{{ formatMiB(linuxAsset.size_bytes) }}</span>
        </div>
        <div class="dl-distro-pills" role="tablist" aria-label="选择安装方式">
          <button
            v-for="(item, key) in installGuides"
            :key="key"
            type="button"
            role="tab"
            :aria-selected="activeVariant === key"
            class="dl-distro-pill"
            :class="{ 'is-active': activeVariant === key }"
            @click="activeVariant = key as InstallVariant"
          >
            {{ item.label }}
          </button>
        </div>
      </div>

      <p class="dl-desc">
        {{ installGuides[activeVariant].summary }}
      </p>

      <div class="dl-script-box">
        <div class="dl-script-head">
          <span class="dl-cmd-line">
            <Terminal :size="14" :stroke-width="1.9" class="dl-cmd-icon" />
            <span>{{ installGuides[activeVariant].label }}命令</span>
          </span>
          <button
            type="button"
            class="dl-copy-btn"
            @click="copyText(`linux-${activeVariant}`, installGuides[activeVariant].command)"
          >
            <Check v-if="copiedKey === `linux-${activeVariant}`" :size="14" />
            <Copy v-else :size="14" />
            <span>{{ copiedKey === `linux-${activeVariant}` ? "已复制" : "复制命令" }}</span>
          </button>
        </div>
        <pre class="dl-script-pre"><code class="otoha-num">{{ installGuides[activeVariant].command }}</code></pre>
      </div>

      <div v-if="linuxAsset" class="dl-actions">
        <a
          v-if="linuxAsset.mirrors[0]"
          :href="linuxAsset.mirrors[0].url"
          class="dl-btn is-primary"
          rel="noopener noreferrer"
        >
          <Download :size="15" :stroke-width="2" />
          <span>手动下载便携包（Cloudflare R2）</span>
        </a>
        <a
          v-if="linuxAsset.mirrors[1]"
          :href="linuxAsset.mirrors[1].url"
          class="dl-btn is-secondary"
          target="_blank"
          rel="noopener noreferrer"
        >
          <span>GitHub Releases 镜像</span>
          <ExternalLink :size="13" :stroke-width="1.9" />
        </a>
      </div>

      <p class="dl-footnote">
        脚本会自动校验 SHA-256、部署内置模型与用户级服务；详细步骤见 <a href="/guide/install-linux">Linux 安装指南</a>。需要 macOS（社区持续推进中）或 Windows 历史源码骨架，请查看 <a href="/guide/platform-support">平台支持与社区共建</a>。
      </p>
    </div>

    <!-- 源码构建面板 -->
    <div v-else id="source" class="dl-panel">
      <h3 class="dl-title">从开源仓库自行构建</h3>
      <p class="dl-desc">
        适用于 ARM64 / 小众发行版、希望自行审计 8-Crate 零网络依赖并本地编译的开发者，以及 macOS 社区构建用户。
      </p>
      <div class="dl-actions">
        <a href="/spec/building-from-source" class="dl-btn is-primary">
          <span>阅读源码构建指南</span>
        </a>
        <a
          :href="releases.app.release_page_url"
          class="dl-btn is-secondary"
          target="_blank"
          rel="noopener noreferrer"
        >
          <ExternalLink :size="15" :stroke-width="1.8" />
          <span>GitHub Release v{{ releases.app.version }}</span>
        </a>
      </div>
    </div>

    <!-- 渐进披露：SHA-256 与 OpenPGP 签名核验默认折叠 -->
    <details class="dl-verify-details">
      <summary class="dl-verify-summary">
        <ChevronRight :size="16" class="dl-chevron" />
        <ShieldCheck :size="15" class="dl-shield" />
        <span>校验文件 SHA-256 与 OpenPGP 签名指纹</span>
      </summary>

      <div class="dl-verify-body">
        <div v-if="linuxAsset" class="dl-verify-box">
          <div class="dl-verify-row">
            <span class="dl-verify-label">Linux SHA-256</span>
            <code class="dl-hash otoha-num">{{ linuxAsset.sha256 }}</code>
            <button type="button" class="dl-copy-btn" @click="copyText('linux-sha', linuxAsset.sha256)">
              <Check v-if="copiedKey === 'linux-sha'" :size="13" />
              <Copy v-else :size="13" />
              <span>{{ copiedKey === "linux-sha" ? "已复制" : "复制" }}</span>
            </button>
          </div>
          <div class="dl-verify-row">
            <span class="dl-verify-label">终端核验命令</span>
            <code class="dl-hash otoha-num">{{ linuxVerifyCmd }}</code>
            <button type="button" class="dl-copy-btn" @click="copyText('linux-cmd', linuxVerifyCmd)">
              <Check v-if="copiedKey === 'linux-cmd'" :size="13" />
              <Copy v-else :size="13" />
              <span>{{ copiedKey === "linux-cmd" ? "已复制" : "复制" }}</span>
            </button>
          </div>
          <div class="dl-verify-meta">
            <span>精确体积：<strong class="otoha-num">{{ linuxAsset.size_bytes.toLocaleString("zh-CN") }}</strong> 字节</span>
            <a :href="`${releases.r2_mirror_base}/releases/v${releases.app.version}/${linuxAsset.filename}.sha256`" rel="noopener noreferrer">下载 .sha256 文件</a>
            <a href="https://github.com/sakura-madoromi/otoha-ime/blob/main/packaging/otoha-release-keys.json" target="_blank" rel="noopener noreferrer">查看官方 OpenPGP 公钥环</a>
            <a href="/security/verification">独立 GPG 验签教程</a>
          </div>
        </div>

        <div class="dl-keys-grid">
          <div v-for="k in releases.pgp_keys" :key="k.fingerprint" class="dl-key-item">
            <div class="dl-key-top">
              <span class="dl-key-role">{{ k.role }}</span>
              <button
                type="button"
                class="dl-copy-btn"
                @click="copyText(k.fingerprint, k.fingerprint)"
              >
                <Check v-if="copiedKey === k.fingerprint" :size="13" />
                <Copy v-else :size="13" />
                <span>{{ copiedKey === k.fingerprint ? "已复制" : "复制" }}</span>
              </button>
            </div>
            <code class="dl-key-fpr otoha-num">{{ formatFingerprint(k.fingerprint) }}</code>
          </div>
        </div>
      </div>
    </details>
  </div>
</template>

<style scoped>
.dl-root {
  display: flex;
  flex-direction: column;
  gap: 16px;
  margin-top: 20px;
}

.dl-tabs {
  display: inline-flex;
  align-self: flex-start;
  padding: 4px;
  gap: 4px;
  border-radius: 9px;
  border: 1px solid var(--otoha-border);
  background-color: var(--otoha-surface-subtle);
  flex-wrap: wrap;
}

.dl-tab {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  padding: 7px 13px;
  border-radius: 6px;
  border: 1px solid transparent;
  background: transparent;
  color: var(--vp-c-text-2);
  font-size: 13.5px;
  font-weight: 500;
  cursor: pointer;
  transition:
    background-color 150ms var(--otoha-ease),
    border-color 150ms var(--otoha-ease),
    color 150ms var(--otoha-ease);
}

.dl-tab:hover {
  color: var(--vp-c-text-1);
}

.dl-tab.is-active {
  background-color: var(--otoha-surface);
  border-color: var(--otoha-border-strong);
  color: var(--vp-c-text-1);
  font-weight: 650;
}

.dl-tier-dot {
  font-size: 10.5px;
  font-weight: 700;
  padding: 1px 6px;
  border-radius: 4px;
}

.dl-tier-dot.is-t1 {
  background-color: var(--otoha-accent-soft);
  color: var(--otoha-accent);
}

.dl-tier-dot.is-t2 {
  background-color: var(--otoha-warning-soft);
  color: var(--otoha-warning);
}

.dl-tier-dot.is-t3 {
  background-color: var(--otoha-surface);
  border: 1px solid var(--otoha-border);
  color: var(--vp-c-text-3);
}

.dl-panel {
  border: 1px solid var(--otoha-border);
  border-radius: 10px;
  background-color: var(--otoha-surface);
  padding: 24px;
  display: flex;
  flex-direction: column;
  gap: 14px;
}

.dl-panel.is-linux {
  border-color: var(--otoha-accent-border);
}

.dl-panel.is-windows {
  border-color: var(--otoha-warning-border);
}

.dl-panel.is-macos {
  border-style: dashed;
  border-color: var(--otoha-border-strong);
}

.dl-notice {
  display: flex;
  align-items: flex-start;
  gap: 10px;
  padding: 12px 14px;
  border-radius: 8px;
  border: 1px solid;
  font-size: 13px;
  line-height: 1.6;
}

.dl-notice.is-warning {
  background-color: var(--otoha-warning-soft);
  border-color: var(--otoha-warning-border);
  color: var(--vp-c-text-2);
}

.dl-notice.is-warning .dl-notice-icon,
.dl-notice.is-warning strong {
  color: var(--otoha-warning);
}

.dl-notice.is-neutral {
  background-color: var(--otoha-surface-subtle);
  border-color: var(--otoha-border-strong);
  color: var(--vp-c-text-2);
}

.dl-notice.is-neutral .dl-notice-icon,
.dl-notice.is-neutral strong {
  color: var(--vp-c-text-1);
}

.dl-notice-icon {
  flex-shrink: 0;
  margin-top: 2px;
}

.dl-notice-body {
  display: flex;
  flex-direction: column;
  gap: 3px;
}

.dl-panel-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  flex-wrap: wrap;
}

.dl-title-wrap {
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.dl-tier-pill {
  align-self: flex-start;
  font-size: 11.5px;
  font-weight: 700;
  padding: 2px 8px;
  border-radius: 5px;
}

.dl-tier-pill.is-t1 {
  background-color: var(--otoha-accent);
  color: var(--otoha-on-accent);
}

.dl-tier-pill.is-t2 {
  background-color: var(--otoha-warning-soft);
  border: 1px solid var(--otoha-warning-border);
  color: var(--otoha-warning);
}

.dl-tier-pill.is-t3 {
  background-color: var(--otoha-surface-subtle);
  border: 1px solid var(--otoha-border-strong);
  color: var(--vp-c-text-3);
}

.dl-title {
  margin: 0 !important;
  font-size: 18px !important;
  font-weight: 650;
  color: var(--vp-c-text-1);
}

.dl-size-pill {
  padding: 3px 9px;
  border-radius: 6px;
  border: 1px solid var(--otoha-border);
  background-color: var(--otoha-surface-subtle);
  font-size: 12.5px;
  color: var(--vp-c-text-2);
}

.dl-desc {
  margin: 0 !important;
  font-size: 14.5px;
  line-height: 1.65;
  color: var(--vp-c-text-2);
  max-width: 66ch;
}

.dl-actions {
  display: flex;
  align-items: center;
  gap: 10px;
  flex-wrap: wrap;
  margin-top: 4px;
}

.dl-btn {
  display: inline-flex;
  align-items: center;
  gap: 7px;
  padding: 9px 16px;
  border-radius: 7px;
  font-size: 14px;
  font-weight: 600;
  text-decoration: none !important;
  border: 1px solid transparent;
  transition:
    background-color 160ms var(--otoha-ease),
    border-color 160ms var(--otoha-ease),
    transform 160ms var(--otoha-ease);
}

.dl-btn:hover {
  transform: translateY(-1px);
}

.dl-btn:active {
  transform: translateY(0);
}

.dl-btn.is-primary {
  background-color: var(--otoha-accent);
  color: var(--otoha-on-accent) !important;
}

.dl-btn.is-primary:hover {
  background-color: var(--otoha-accent-hover);
}

.dl-btn.is-secondary {
  background-color: var(--otoha-surface-subtle);
  border-color: var(--otoha-border-strong);
  color: var(--vp-c-text-1) !important;
}

.dl-btn.is-secondary:hover {
  border-color: var(--otoha-accent);
  color: var(--otoha-accent) !important;
}

.dl-btn.is-amber {
  background-color: var(--otoha-warning-soft);
  border-color: var(--otoha-warning-border);
  color: var(--otoha-warning) !important;
}

.dl-btn.is-amber:hover {
  border-color: var(--otoha-warning);
}

.dl-distro-pills {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  flex-wrap: wrap;
}

.dl-distro-pill {
  padding: 5px 11px;
  border-radius: 6px;
  border: 1px solid var(--otoha-border);
  background-color: var(--otoha-surface-subtle);
  color: var(--vp-c-text-2);
  font-size: 12.5px;
  font-weight: 500;
  cursor: pointer;
}

.dl-distro-pill.is-active {
  border-color: var(--otoha-accent);
  background-color: var(--otoha-accent-soft);
  color: var(--otoha-accent);
  font-weight: 600;
}

.dl-script-box {
  border: 1px solid var(--otoha-border-strong);
  border-radius: 8px;
  background-color: var(--otoha-surface-subtle);
  overflow: hidden;
}

.dl-script-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  padding: 9px 14px;
  border-bottom: 1px solid var(--otoha-border);
  font-size: 13px;
  font-weight: 600;
  color: var(--vp-c-text-2);
}

.dl-script-pre {
  margin: 0 !important;
  padding: 12px 14px;
  overflow-x: auto;
  font-size: 13px;
  line-height: 1.65;
  color: var(--vp-c-text-1);
  background: transparent;
}

.dl-script-pre code {
  background: transparent !important;
  padding: 0 !important;
  color: inherit;
  white-space: pre;
}

.dl-cmd-line {
  display: inline-flex;
  align-items: center;
  gap: 8px;
  font-size: 13px;
  color: var(--vp-c-text-1);
}

.dl-cmd-icon {
  color: var(--otoha-accent);
}

.dl-feature-strip {
  list-style: none !important;
  margin: 0 !important;
  padding: 0 !important;
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
}

.dl-feature-strip li {
  margin: 0 !important;
  padding: 4px 10px;
  border-radius: 5px;
  border: 1px solid var(--otoha-border);
  background-color: var(--otoha-surface-subtle);
  font-size: 12px;
  color: var(--vp-c-text-2);
}

.dl-footnote {
  margin: 0 !important;
  font-size: 13.5px;
  color: var(--vp-c-text-2);
  max-width: none !important;
}

/* 折叠校验区 */
.dl-verify-details {
  border: 1px solid var(--otoha-border);
  border-radius: 10px;
  background-color: var(--otoha-surface-subtle);
  overflow: hidden;
}

.dl-verify-summary {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 13px 16px;
  font-size: 13.5px;
  font-weight: 600;
  color: var(--vp-c-text-2);
  cursor: pointer;
  list-style: none;
  user-select: none;
}

.dl-verify-summary::-webkit-details-marker {
  display: none;
}

.dl-verify-summary:hover {
  color: var(--vp-c-text-1);
}

.dl-chevron {
  transition: transform 160ms var(--otoha-ease);
}

.dl-verify-details[open] .dl-chevron {
  transform: rotate(90deg);
}

.dl-shield {
  color: var(--otoha-signal);
}

.dl-verify-body {
  padding: 14px 16px 16px;
  display: flex;
  flex-direction: column;
  gap: 12px;
  border-top: 1px solid var(--otoha-border);
}

.dl-verify-box {
  display: flex;
  flex-direction: column;
  gap: 10px;
}

.dl-verify-row {
  display: grid;
  grid-template-columns: 122px minmax(0, 1fr) auto;
  align-items: center;
  gap: 10px;
}

@media (max-width: 680px) {
  .dl-verify-row {
    grid-template-columns: 1fr;
    align-items: flex-start;
  }
}

.dl-verify-label {
  font-size: 12.5px;
  font-weight: 600;
  color: var(--vp-c-text-2);
}

.dl-hash {
  font-size: 12px;
  overflow-x: auto;
  white-space: nowrap;
  padding: 5px 8px;
  border-radius: 5px;
  background-color: var(--otoha-surface);
  border: 1px solid var(--otoha-border);
  color: var(--vp-c-text-1);
}

.dl-verify-meta {
  display: flex;
  align-items: center;
  gap: 16px;
  flex-wrap: wrap;
  font-size: 12.5px;
  color: var(--vp-c-text-3);
}

.dl-copy-btn {
  display: inline-flex;
  align-items: center;
  gap: 5px;
  padding: 5px 10px;
  border-radius: 6px;
  border: 1px solid var(--otoha-border-strong);
  background-color: var(--otoha-surface);
  color: var(--vp-c-text-2);
  font-size: 12px;
  font-weight: 500;
  cursor: pointer;
  white-space: nowrap;
}

.dl-copy-btn:hover {
  border-color: var(--otoha-accent);
  color: var(--otoha-accent);
}

.dl-keys-grid {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 10px;
}

@media (max-width: 760px) {
  .dl-keys-grid {
    grid-template-columns: 1fr;
  }
}

.dl-key-item {
  padding: 12px;
  border-radius: 8px;
  border: 1px solid var(--otoha-border);
  background-color: var(--otoha-surface);
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.dl-key-top {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
}

.dl-key-role {
  font-size: 12.5px;
  font-weight: 600;
  color: var(--vp-c-text-2);
}

.dl-key-fpr {
  font-size: 11.5px;
  line-height: 1.5;
  color: var(--vp-c-text-1);
  word-break: break-all;
}
</style>
