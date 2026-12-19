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
import { nextTick, onBeforeUnmount, onMounted, ref } from "vue";
import { formatFingerprint, formatMiB, releases } from "../../../data/releases";

type DownloadTab = "linux" | "source";
type InstallVariant = "standard" | "nosudo" | "offline";

const activeTab = ref<DownloadTab>("linux");
const activeVariant = ref<InstallVariant>("standard");
const copiedKey = ref<string>("");
const verifyOpen = ref(false);

const tabTrackRef = ref<HTMLElement | null>(null);
const tabRefs = ref<Partial<Record<DownloadTab, HTMLButtonElement>>>({});
const tabIndicatorReady = ref(false);
const tabIndicatorStyle = ref<Record<string, string>>({});

const variantTrackRef = ref<HTMLElement | null>(null);
const variantRefs = ref<Partial<Record<InstallVariant, HTMLButtonElement>>>({});
const variantIndicatorReady = ref(false);
const variantIndicatorStyle = ref<Record<string, string>>({});

let resizeObserver: ResizeObserver | null = null;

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

function setTabRef(id: DownloadTab, el: unknown) {
  if (el instanceof HTMLButtonElement) tabRefs.value[id] = el;
}

function setVariantRef(id: InstallVariant, el: unknown) {
  if (el instanceof HTMLButtonElement) variantRefs.value[id] = el;
}

function updateTabIndicator() {
  const el = tabRefs.value[activeTab.value];
  if (!el || !tabTrackRef.value) return;
  tabIndicatorStyle.value = {
    width: `${el.offsetWidth}px`,
    height: `${el.offsetHeight}px`,
    transform: `translate3d(${el.offsetLeft}px, ${el.offsetTop}px, 0)`,
  };
  tabIndicatorReady.value = true;
}

function updateVariantIndicator() {
  const el = variantRefs.value[activeVariant.value];
  if (!el || !variantTrackRef.value) {
    variantIndicatorReady.value = false;
    return;
  }
  variantIndicatorStyle.value = {
    width: `${el.offsetWidth}px`,
    height: `${el.offsetHeight}px`,
    transform: `translate3d(${el.offsetLeft}px, ${el.offsetTop}px, 0)`,
  };
  variantIndicatorReady.value = true;
}

function selectTab(tab: DownloadTab) {
  activeTab.value = tab;
  nextTick(() => updateTabIndicator());
}

function onPanelEntered() {
  if (activeTab.value === "linux" && variantTrackRef.value) {
    resizeObserver?.observe(variantTrackRef.value);
    updateVariantIndicator();
  }
}

function selectVariant(variant: InstallVariant) {
  activeVariant.value = variant;
  nextTick(() => updateVariantIndicator());
}

function syncTabFromHash() {
  if (typeof window === "undefined") return;
  const h = window.location.hash.replace("#", "").toLowerCase();
  if (h === "linux" || h === "source") {
    activeTab.value = h;
  }
}

onMounted(() => {
  syncTabFromHash();
  nextTick(() => {
    updateTabIndicator();
    updateVariantIndicator();
    if (typeof ResizeObserver !== "undefined") {
      resizeObserver = new ResizeObserver(() => {
        updateTabIndicator();
        updateVariantIndicator();
      });
      if (tabTrackRef.value) resizeObserver.observe(tabTrackRef.value);
      if (variantTrackRef.value) resizeObserver.observe(variantTrackRef.value);
    }
    if (typeof document !== "undefined" && "fonts" in document) {
      document.fonts.ready.then(() => {
        updateTabIndicator();
        updateVariantIndicator();
      }).catch(() => {});
    }
  });
});

onBeforeUnmount(() => {
  resizeObserver?.disconnect();
  resizeObserver = null;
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
    <!-- Fluent 2 分段切换：Linux 便携安装 / 从源码构建 -->
    <div
      ref="tabTrackRef"
      class="dl-tabs"
      :class="{ 'has-indicator': tabIndicatorReady }"
      role="tablist"
      aria-label="选择获取方式"
    >
      <span
        v-show="tabIndicatorReady"
        class="dl-seg-indicator"
        :style="tabIndicatorStyle"
        aria-hidden="true"
      />
      <button
        :ref="(el) => setTabRef('linux', el)"
        type="button"
        role="tab"
        :aria-selected="activeTab === 'linux'"
        class="dl-tab"
        :class="{ 'is-active': activeTab === 'linux' }"
        @click="selectTab('linux')"
      >
        <span>Linux（Fcitx5）</span>
      </button>
      <button
        :ref="(el) => setTabRef('source', el)"
        type="button"
        role="tab"
        :aria-selected="activeTab === 'source'"
        class="dl-tab"
        :class="{ 'is-active': activeTab === 'source' }"
        @click="selectTab('source')"
      >
        <span>从源码构建</span>
      </button>
    </div>

    <Transition name="dl-panel-switch" mode="out-in" @after-enter="onPanelEntered">
      <!-- Linux 便携安装面板 -->
      <div v-if="activeTab === 'linux'" id="linux" key="linux" class="dl-panel is-linux">
        <div class="dl-panel-head">
          <div class="dl-title-wrap">
            <h3 class="dl-title">Otoha v{{ releases.app.version }} · Linux x86_64 便携包</h3>
            <span v-if="linuxAsset" class="dl-size-pill otoha-num">{{ formatMiB(linuxAsset.size_bytes) }}</span>
          </div>

          <div
            ref="variantTrackRef"
            class="dl-distro-pills"
            :class="{ 'has-indicator': variantIndicatorReady }"
            role="tablist"
            aria-label="选择安装方式"
          >
            <span
              v-show="variantIndicatorReady"
              class="dl-variant-indicator"
              :style="variantIndicatorStyle"
              aria-hidden="true"
            />
            <button
              v-for="(item, key) in installGuides"
              :key="key"
              :ref="(el) => setVariantRef(key as InstallVariant, el)"
              type="button"
              role="tab"
              :aria-selected="activeVariant === key"
              class="dl-distro-pill"
              :class="{ 'is-active': activeVariant === key }"
              @click="selectVariant(key as InstallVariant)"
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
              <Terminal :size="14" :stroke-width="1.7" class="dl-cmd-icon" />
              <span>{{ installGuides[activeVariant].label }}命令</span>
            </span>
            <button
              type="button"
              class="dl-copy-btn"
              :class="{ 'is-copied': copiedKey === `linux-${activeVariant}` }"
              @click="copyText(`linux-${activeVariant}`, installGuides[activeVariant].command)"
            >
              <Check v-if="copiedKey === `linux-${activeVariant}`" :size="13" :stroke-width="1.7" />
              <Copy v-else :size="13" :stroke-width="1.7" />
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
            <Download :size="15" :stroke-width="1.7" />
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
            <ExternalLink :size="13" :stroke-width="1.7" />
          </a>
        </div>

        <p class="dl-footnote">
          脚本会自动校验 SHA-256、部署内置模型与用户级服务；详细步骤见 <a href="/guide/install-linux">Linux 安装指南</a>。需要 macOS（社区持续推进中）或 Windows 历史源码骨架，请查看 <a href="/guide/platform-support">平台支持与社区共建</a>。
        </p>
      </div>

      <!-- 源码构建面板 -->
      <div v-else id="source" key="source" class="dl-panel">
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
            <ExternalLink :size="14" :stroke-width="1.7" />
            <span>GitHub Release v{{ releases.app.version }}</span>
          </a>
        </div>
      </div>
    </Transition>

    <!-- 渐进披露：SHA-256 与 OpenPGP 签名核验（CSS Grid 0fr -> 1fr 展开） -->
    <section class="dl-verify-details" :class="{ 'is-open': verifyOpen }">
      <button
        type="button"
        class="dl-verify-summary"
        :aria-expanded="verifyOpen"
        aria-controls="dl-verify-content"
        @click="verifyOpen = !verifyOpen"
      >
        <ChevronRight :size="16" :stroke-width="1.7" class="dl-chevron" />
        <ShieldCheck :size="15" :stroke-width="1.7" class="dl-shield" />
        <span>校验文件 SHA-256 与 OpenPGP 签名指纹</span>
      </button>

      <div id="dl-verify-content" class="dl-verify-expander" :class="{ 'is-open': verifyOpen }">
        <div class="dl-verify-inner">
          <div class="dl-verify-body">
            <div v-if="linuxAsset" class="dl-verify-box">
              <div class="dl-verify-row">
                <span class="dl-verify-label">Linux SHA-256</span>
                <code class="dl-hash otoha-num">{{ linuxAsset.sha256 }}</code>
                <button
                  type="button"
                  class="dl-copy-btn"
                  :class="{ 'is-copied': copiedKey === 'linux-sha' }"
                  @click="copyText('linux-sha', linuxAsset.sha256)"
                >
                  <Check v-if="copiedKey === 'linux-sha'" :size="13" :stroke-width="1.7" />
                  <Copy v-else :size="13" :stroke-width="1.7" />
                  <span>{{ copiedKey === "linux-sha" ? "已复制" : "复制" }}</span>
                </button>
              </div>
              <div class="dl-verify-row">
                <span class="dl-verify-label">终端核验命令</span>
                <code class="dl-hash otoha-num">{{ linuxVerifyCmd }}</code>
                <button
                  type="button"
                  class="dl-copy-btn"
                  :class="{ 'is-copied': copiedKey === 'linux-cmd' }"
                  @click="copyText('linux-cmd', linuxVerifyCmd)"
                >
                  <Check v-if="copiedKey === 'linux-cmd'" :size="13" :stroke-width="1.7" />
                  <Copy v-else :size="13" :stroke-width="1.7" />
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
                    :class="{ 'is-copied': copiedKey === k.fingerprint }"
                    @click="copyText(k.fingerprint, k.fingerprint)"
                  >
                    <Check v-if="copiedKey === k.fingerprint" :size="13" :stroke-width="1.7" />
                    <Copy v-else :size="13" :stroke-width="1.7" />
                    <span>{{ copiedKey === k.fingerprint ? "已复制" : "复制" }}</span>
                  </button>
                </div>
                <code class="dl-key-fpr otoha-num">{{ formatFingerprint(k.fingerprint) }}</code>
              </div>
            </div>
          </div>
        </div>
      </div>
    </section>
  </div>
</template>

<style scoped>
.dl-root {
  display: flex;
  flex-direction: column;
  gap: 16px;
  margin-top: 20px;
  min-width: 0;
}

/* Fluent 2 凹槽分段轨道 + 滑动胶囊 */
.dl-tabs {
  position: relative;
  display: inline-flex;
  align-self: flex-start;
  padding: 3px;
  gap: 2px;
  border-radius: var(--otoha-radius-md);
  border: 1px solid var(--otoha-border-subtle);
  background-color: var(--otoha-surface-subtle);
  flex-wrap: wrap;
  max-width: 100%;
}

.dl-seg-indicator,
.dl-variant-indicator {
  position: absolute;
  top: 0;
  left: 0;
  border-radius: var(--otoha-radius-sm);
  background-color: var(--otoha-surface-elevated);
  border: 1px solid var(--otoha-border);
  border-top-color: var(--otoha-border-elevation-top);
  border-bottom-color: var(--otoha-border-elevation-bottom);
  box-shadow: var(--otoha-shadow-segment);
  pointer-events: none;
  transition:
    transform 220ms var(--otoha-ease),
    width 220ms var(--otoha-ease),
    height 220ms var(--otoha-ease);
}

.dl-tab {
  position: relative;
  z-index: 1;
  display: inline-flex;
  align-items: center;
  gap: 6px;
  padding: 6px 14px;
  border-radius: var(--otoha-radius-sm);
  border: 1px solid transparent;
  background: transparent;
  color: var(--vp-c-text-2);
  font-size: 13.5px;
  font-weight: 500;
  cursor: pointer;
  white-space: nowrap;
  transition: color 160ms var(--otoha-ease-fluent);
}

.dl-tab:hover {
  color: var(--vp-c-text-1);
}

.dl-tab.is-active {
  color: var(--vp-c-text-1);
  font-weight: 600;
}

.dl-tabs:not(.has-indicator) .dl-tab.is-active {
  background-color: var(--otoha-surface-elevated);
  border-color: var(--otoha-border);
  border-top-color: var(--otoha-border-elevation-top);
  border-bottom-color: var(--otoha-border-elevation-bottom);
  box-shadow: var(--otoha-shadow-segment);
}

/* 面板切换动效（WinUI 3 入场减速 + 短退场） */
.dl-panel-switch-enter-active {
  transition:
    opacity 190ms var(--otoha-ease-fluent),
    transform 200ms var(--otoha-ease-fluent);
}
.dl-panel-switch-leave-active {
  transition: opacity 85ms var(--otoha-ease-exit);
}
.dl-panel-switch-enter-from {
  opacity: 0;
  transform: translateY(8px);
}
.dl-panel-switch-leave-to {
  opacity: 0;
}

/* 顶层 Fluent 2 控制面卡片 */
.dl-panel {
  border: 1px solid var(--otoha-border);
  border-top-color: var(--otoha-border-elevation-top);
  border-bottom-color: var(--otoha-border-elevation-bottom);
  border-radius: var(--otoha-radius-lg);
  background-color: var(--otoha-surface);
  box-shadow: var(--otoha-shadow-card);
  padding: 24px;
  display: flex;
  flex-direction: column;
  gap: 14px;
  min-width: 0;
}

.dl-panel.is-linux {
  box-shadow: var(--otoha-shadow-card), inset 0 2px 0 var(--otoha-accent);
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
  align-items: center;
  gap: 10px;
  flex-wrap: wrap;
  min-width: 0;
}

.dl-title {
  margin: 0 !important;
  font-size: 18px !important;
  font-weight: 650;
  letter-spacing: -0.015em;
  color: var(--vp-c-text-1);
}

.dl-size-pill {
  display: inline-flex;
  align-items: center;
  padding: 2px 9px;
  border-radius: 999px;
  border: 1px solid var(--otoha-border-subtle);
  background-color: var(--otoha-surface-subtle);
  font-size: 12px;
  font-weight: 600;
  line-height: 1.45;
  color: var(--vp-c-text-2);
  white-space: nowrap;
}

/* 安装模式凹槽分段器 */
.dl-distro-pills {
  position: relative;
  display: inline-flex;
  align-items: center;
  padding: 3px;
  gap: 2px;
  border-radius: var(--otoha-radius-md);
  border: 1px solid var(--otoha-border-subtle);
  background-color: var(--otoha-surface-subtle);
  flex-wrap: wrap;
  max-width: 100%;
}

.dl-distro-pill {
  position: relative;
  z-index: 1;
  padding: 5px 11px;
  border-radius: var(--otoha-radius-sm);
  border: 1px solid transparent;
  background: transparent;
  color: var(--vp-c-text-2);
  font-size: 12.5px;
  font-weight: 500;
  cursor: pointer;
  white-space: nowrap;
  transition: color 160ms var(--otoha-ease-fluent);
}

.dl-distro-pill:hover {
  color: var(--vp-c-text-1);
}

.dl-distro-pill.is-active {
  color: var(--otoha-accent-text);
  font-weight: 600;
}

.dl-distro-pills:not(.has-indicator) .dl-distro-pill.is-active {
  background-color: var(--otoha-surface-elevated);
  border-color: var(--otoha-border);
  border-top-color: var(--otoha-border-elevation-top);
  border-bottom-color: var(--otoha-border-elevation-bottom);
  box-shadow: var(--otoha-shadow-segment);
}

.dl-desc {
  margin: 0 !important;
  font-size: 14px;
  line-height: 1.65;
  color: var(--vp-c-text-2);
  max-width: 68ch;
}

/* 凹槽命令井 */
.dl-script-box {
  border: 1px solid var(--otoha-border-subtle);
  border-radius: var(--otoha-radius-md);
  background-color: var(--otoha-surface-subtle);
  overflow: hidden;
  min-width: 0;
}

.dl-script-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  padding: 8px 12px;
  border-bottom: 1px solid var(--otoha-border-subtle);
  font-size: 12.5px;
  font-weight: 600;
  color: var(--vp-c-text-2);
  flex-wrap: wrap;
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
  gap: 7px;
  font-size: 12.5px;
  color: var(--vp-c-text-1);
}

.dl-cmd-icon {
  color: var(--otoha-accent-text);
}

.dl-actions {
  display: flex;
  align-items: center;
  gap: 10px;
  flex-wrap: wrap;
  margin-top: 2px;
}

/* WinUI 3 主/次按钮 */
.dl-btn {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 7px;
  padding: 8px 15px;
  border-radius: var(--otoha-radius-sm);
  font-size: 13.5px;
  font-weight: 600;
  text-decoration: none !important;
  border: 1px solid transparent;
  transition:
    background-color 150ms var(--otoha-ease-fluent),
    border-color 150ms var(--otoha-ease-fluent),
    box-shadow 180ms var(--otoha-ease-fluent),
    color 150ms var(--otoha-ease-fluent),
    transform 120ms var(--otoha-ease-fluent);
}

.dl-btn.is-primary {
  background-color: var(--otoha-accent-btn);
  color: var(--otoha-on-accent) !important;
  box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.16), 0 1px 2px rgba(0, 0, 0, 0.14);
}

.dl-btn.is-primary:hover {
  background-color: var(--otoha-accent-btn-hover);
}

.dl-btn.is-primary:active {
  transform: scale(0.975);
}

.dl-btn.is-secondary {
  background-color: var(--otoha-surface-elevated);
  border-color: var(--otoha-border);
  border-top-color: var(--otoha-border-elevation-top);
  border-bottom-color: var(--otoha-border-elevation-bottom);
  box-shadow: var(--otoha-shadow-card);
  color: var(--vp-c-text-1) !important;
}

.dl-btn.is-secondary:hover {
  border-color: var(--otoha-border-strong);
  box-shadow: var(--otoha-shadow-card-hover);
}

.dl-btn.is-secondary:active {
  transform: scale(0.98);
}

.dl-footnote {
  margin: 0 !important;
  font-size: 13px;
  line-height: 1.65;
  color: var(--vp-c-text-2);
  max-width: none !important;
}

/* 凹槽折叠校验区（CSS Grid 0fr -> 1fr 平滑展开） */
.dl-verify-details {
  border: 1px solid var(--otoha-border-subtle);
  border-radius: var(--otoha-radius-lg);
  background-color: var(--otoha-surface-subtle);
  overflow: hidden;
  min-width: 0;
}

.dl-verify-summary {
  width: 100%;
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 13px 16px;
  font-size: 13.5px;
  font-weight: 600;
  text-align: left;
  color: var(--vp-c-text-2);
  background: transparent;
  border: none;
  cursor: pointer;
  transition:
    background-color 150ms var(--otoha-ease-fluent),
    color 150ms var(--otoha-ease-fluent);
}

.dl-verify-summary:hover {
  background-color: var(--otoha-nav-hover);
  color: var(--vp-c-text-1);
}

.dl-chevron {
  flex-shrink: 0;
  color: var(--vp-c-text-3);
  transition: transform 200ms var(--otoha-ease-fluent);
}

.dl-verify-details.is-open .dl-chevron {
  transform: rotate(90deg);
}

.dl-shield {
  flex-shrink: 0;
  color: var(--otoha-signal);
}

.dl-verify-expander {
  display: grid;
  grid-template-rows: 0fr;
  opacity: 0;
  visibility: hidden;
  transition:
    grid-template-rows 220ms var(--otoha-ease-fluent),
    opacity 180ms var(--otoha-ease-fluent),
    visibility 0ms linear 220ms;
}

.dl-verify-expander.is-open {
  grid-template-rows: 1fr;
  opacity: 1;
  visibility: visible;
  transition:
    grid-template-rows 220ms var(--otoha-ease-fluent),
    opacity 200ms var(--otoha-ease-fluent),
    visibility 0ms linear 0ms;
}

.dl-verify-inner {
  overflow: hidden;
  min-height: 0;
}

.dl-verify-body {
  padding: 14px 16px 16px;
  display: flex;
  flex-direction: column;
  gap: 12px;
  border-top: 1px solid var(--otoha-border-subtle);
}

.dl-verify-box {
  display: flex;
  flex-direction: column;
  gap: 10px;
}

.dl-verify-row {
  display: grid;
  grid-template-columns: 116px minmax(0, 1fr) auto;
  align-items: center;
  gap: 10px;
}

@media (max-width: 680px) {
  .dl-panel {
    padding: 18px 16px;
  }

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
  max-width: 100%;
  padding: 6px 9px;
  border-radius: var(--otoha-radius-xs);
  background-color: var(--otoha-bg-page);
  border: 1px solid var(--otoha-border-subtle);
  color: var(--vp-c-text-1);
}

.dl-verify-meta {
  display: flex;
  align-items: center;
  gap: 8px 16px;
  flex-wrap: wrap;
  font-size: 12.5px;
  color: var(--vp-c-text-3);
}

.dl-copy-btn {
  display: inline-flex;
  align-items: center;
  gap: 5px;
  padding: 5px 10px;
  border-radius: var(--otoha-radius-sm);
  border: 1px solid var(--otoha-border);
  border-top-color: var(--otoha-border-elevation-top);
  border-bottom-color: var(--otoha-border-elevation-bottom);
  background-color: var(--otoha-surface-elevated);
  color: var(--vp-c-text-2);
  font-size: 12px;
  font-weight: 500;
  cursor: pointer;
  white-space: nowrap;
  box-shadow: var(--otoha-shadow-card);
  transition:
    background-color 150ms var(--otoha-ease-fluent),
    border-color 150ms var(--otoha-ease-fluent),
    color 150ms var(--otoha-ease-fluent),
    transform 120ms var(--otoha-ease-fluent);
}

.dl-copy-btn:hover {
  border-color: var(--otoha-border-strong);
  color: var(--vp-c-text-1);
}

.dl-copy-btn:active {
  transform: scale(0.98);
}

.dl-copy-btn.is-copied {
  background-color: var(--otoha-signal-soft);
  border-color: color-mix(in srgb, var(--otoha-signal) 34%, transparent);
  color: var(--otoha-signal-text);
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
  border-radius: var(--otoha-radius-md);
  border: 1px solid var(--otoha-border-subtle);
  background-color: var(--otoha-bg-page);
  display: flex;
  flex-direction: column;
  gap: 6px;
  min-width: 0;
}

.dl-key-top {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
  flex-wrap: wrap;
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

@media (prefers-reduced-motion: reduce) {
  .dl-seg-indicator,
  .dl-variant-indicator,
  .dl-tab,
  .dl-distro-pill,
  .dl-panel-switch-enter-active,
  .dl-panel-switch-leave-active,
  .dl-btn,
  .dl-verify-summary,
  .dl-chevron,
  .dl-verify-expander,
  .dl-copy-btn {
    transition-duration: 0.01ms !important;
  }
}
</style>
