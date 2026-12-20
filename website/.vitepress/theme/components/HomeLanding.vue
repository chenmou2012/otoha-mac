<script setup lang="ts">
/**
 * Otoha V2 官方网站首页（四屏产品体验优先排版）：
 * 1. 首屏：平实定位 + 可直接复制的 Linux 安装命令条 + 1:1 Fluent 2 实时打字演示候选窗
 * 2. 核心特色：2×2 等高 Fluent 2 特色卡片（含 AI Agent + SAE 模型定制）
 * 3. 真实表现：Pareto 支配前沿（斩杀线）+ Flash / Pro 选型卡 + Benchmark 局限性说明
 * 4. Otoha Studio：随主题切换 Dark / Light 的 v0.5.0 实拍界面
 *
 * 许可证：GPL-3.0-or-later
 */

import {
  ArrowRight,
  Check,
  Copy,
  Gauge,
  ShieldCheck,
  SlidersHorizontal,
  TextCursorInput,
} from "lucide-vue-next";
import { computed, ref } from "vue";
import { benchmarks } from "../../../data/benchmarks";
import { releases } from "../../../data/releases";
import HomeMetricsStrip from "./HomeMetricsStrip.vue";
import ImeDemoWidget from "./ImeDemoWidget.vue";
import ParetoChart from "./ParetoChart.vue";
import StudioShowcase from "./StudioShowcase.vue";

const installCmd = `curl -fsSL ${releases.r2_mirror_base}/install.sh | sh`;
const copied = ref<boolean>(false);

async function copyInstallCmd() {
  try {
    await navigator.clipboard.writeText(installCmd);
    copied.value = true;
    window.setTimeout(() => {
      copied.value = false;
    }, 1800);
  } catch {
    // 浏览器剪贴板受限时静默忽略
  }
}

const flashStats = computed(() => {
  const tier = benchmarks.v2_tiers.find((t) => t.id === "flash") ?? benchmarks.v2_tiers[0];
  const pkgMatch = tier?.quant_note.match(/(\d+(?:\.\d+)?)\s*MiB/);
  const memMatch = tier?.memory_display.match(/(\d+(?:\.\d+)?)/);
  const pkgLabel = pkgMatch ? `${Math.round(Number(pkgMatch[1]))} MiB` : "55 MiB";
  const memLabel = memMatch ? `${Math.round(Number(memMatch[1]))} MiB` : "111 MiB";
  return {
    pkgLabel,
    latencyLabel: tier?.latency_display ?? "2.79 ms",
    memLabel,
  };
});

const ADVANTAGE_CARDS = computed(() => [
  {
    id: "context",
    icon: TextCursorInput,
    title: "顺着前文打整句",
    badge: "",
    body: "读取光标前文，长难句一次直出并随语境自动纠偏；遇到「他 / 她」或轻微同音歧义，按 Tab 原地切换，不必退格重打。",
    linkLabel: "了解输入体验",
    href: "/guide/studio-and-models",
  },
  {
    id: "speed",
    icon: Gauge,
    title: "普通 CPU 毫秒响应",
    badge: "",
    body: `原生 SIMD 本地推理，无需显卡或重型运行时；默认模型 ${flashStats.value.pkgLabel}、尾键 ${flashStats.value.latencyLabel}、常驻约 ${flashStats.value.memLabel}。`,
    linkLabel: "查看模型选型",
    href: "/models/catalog",
  },
  {
    id: "sae",
    icon: SlidersHorizontal,
    title: "用 AI Agent + SAE 定制模型",
    badge: "高阶定制",
    body: "随两款官方模型公开对齐的 BatchTopK SAE 特征包。将 5–20 条个人同音痛点交给 Coding Agent，纯 CPU 分钟级编译几十 KB 稀疏补丁并在 Studio 热挂载；端侧开销 < 0.02 ms，未命中语境零扰动。",
    linkLabel: "阅读 SAE 定制指南",
    href: "/guide/sae-customization",
  },
  {
    id: "privacy",
    icon: ShieldCheck,
    title: "打字引擎编译期断网",
    badge: "",
    body: "核心推理、候选框渲染、习惯库与控制面板均经 CI 审计零网络依赖，可选更新独立隔离；支持按需挂载 OLP 词库与 ORP 离线工具箱。",
    linkLabel: "查看隐私边界",
    href: "/security/privacy-architecture",
  },
]);
</script>

<template>
  <div class="otoha-home">
    <!-- 1. 首屏：简洁定位 + 安装命令 + 精简交互候选窗 -->
    <section class="home-hero">
      <div class="home-wrap hero-grid">
        <div class="hero-copy">
          <div class="hero-id-row">
            <img
              src="/assets/otoha-logo.svg"
              alt="Otoha 音羽输入法标识"
              class="hero-logo"
              width="30"
              height="30"
            />
            <span class="hero-id-text">Otoha 音羽 · Linux Fcitx5</span>
          </div>

          <h1 class="hero-title">本地上下文中文输入法</h1>

          <p class="hero-lead">
            根据光标前文在本地 CPU 实时切出整句，不联网、无需显卡，默认面向 Linux（Fcitx5）官方维护。
          </p>

          <div class="hero-cmd-block">
            <div class="hero-cmd-bar">
              <code class="hero-cmd-code otoha-num">
                <span class="hero-cmd-prompt" aria-hidden="true">$</span>
                <span>{{ installCmd }}</span>
              </code>
              <button
                type="button"
                class="hero-copy-btn"
                :class="{ 'is-copied': copied }"
                :aria-label="copied ? '已复制安装命令' : '复制 Linux 安装命令'"
                @click="copyInstallCmd"
              >
                <Check v-if="copied" :size="14" :stroke-width="1.9" />
                <Copy v-else :size="14" :stroke-width="1.7" />
                <span>{{ copied ? "已复制" : "复制" }}</span>
              </button>
            </div>
            <p class="hero-cmd-hint">
              适用于主流 x86_64 发行版；支持 <code>--no-sudo</code> 与 <code>--offline</code>。
            </p>
          </div>

          <div class="hero-links">
            <a href="/download" class="hero-btn-secondary">
              <span>下载中心与离线校验</span>
              <ArrowRight :size="14" :stroke-width="1.7" />
            </a>
            <a href="/guide/platform-support" class="hero-link">
              <span>平台支持与社区共建</span>
              <ArrowRight :size="14" :stroke-width="1.7" />
            </a>
          </div>
        </div>

        <div class="hero-visual">
          <ImeDemoWidget compact />
        </div>
      </div>
    </section>

    <!-- 2. 核心特色：2×2 等高 Fluent 2 卡片（含 AI Agent + SAE 模型定制） -->
    <section class="home-section has-rule">
      <div class="home-wrap">
        <div class="section-head">
          <h2 class="section-title">为日常长句输入而设计</h2>
          <p class="section-lead">
            把复杂工程留在幕后，把连贯、跟手且可定制的本地打字体验交给日常桌面。
          </p>
        </div>

        <div class="adv-grid">
          <article
            v-for="card in ADVANTAGE_CARDS"
            :key="card.id"
            class="adv-card"
            :class="{ 'is-featured': Boolean(card.badge) }"
          >
            <div class="adv-card-head">
              <component :is="card.icon" :size="20" :stroke-width="1.7" class="adv-icon" aria-hidden="true" />
              <span v-if="card.badge" class="otoha-status-badge is-accent">{{ card.badge }}</span>
            </div>
            <h3 class="adv-title">{{ card.title }}</h3>
            <p class="adv-body">{{ card.body }}</p>
            <a :href="card.href" class="adv-link">
              <span>{{ card.linkLabel }}</span>
              <ArrowRight :size="13" :stroke-width="1.7" />
            </a>
          </article>
        </div>
      </div>
    </section>

    <!-- 3. 真实表现：Pareto 支配前沿（斩杀线） + Flash / Pro 选型卡 + Benchmark 局限性说明 -->
    <section class="home-section is-band">
      <div class="home-wrap">
        <div class="section-head-split">
          <div>
            <h2 class="section-title">在普通 CPU 上的真实表现</h2>
            <p class="section-lead">
              {{ benchmarks.hardware }} 离线冷启动实测，关闭云端联想、个人词频学习与模糊音。
            </p>
          </div>
          <a href="/models/benchmarks" class="section-action-link">
            <span>查看完整 {{ benchmarks.suite }} 明细表与口径</span>
            <ArrowRight :size="14" :stroke-width="1.7" />
          </a>
        </div>

        <ParetoChart />

        <div class="home-metrics-below">
          <HomeMetricsStrip />
        </div>
      </div>
    </section>

    <!-- 4. Otoha Studio：随深浅主题切换实拍截图 -->
    <section class="home-section home-close">
      <div class="home-wrap">
        <div class="section-head">
          <h2 class="section-title">按需打开，关窗即释放内存</h2>
          <p class="section-lead">
            可视化切换模型、双拼键位、候选框外观与隐私模式，无需手改配置文件或重启输入法。
          </p>
        </div>

        <StudioShowcase />
      </div>
    </section>
  </div>
</template>

<style scoped>
.otoha-home {
  width: 100%;
  color: var(--vp-c-text-1);
}

.home-wrap {
  max-width: 1200px;
  margin: 0 auto;
  padding: 0 24px;
}

.home-section {
  padding: 76px 0;
}

.home-section.has-rule {
  border-top: 1px solid var(--otoha-border-subtle);
}

.home-section.is-band {
  background-color: var(--otoha-band);
  border-top: 1px solid var(--otoha-border-subtle);
  border-bottom: 1px solid var(--otoha-border-subtle);
}

.home-section.home-close {
  border-bottom: none;
  padding-bottom: 88px;
}

/* 1. 首屏 */
.home-hero {
  padding: 48px 0 64px;
  background-image: var(--otoha-mica-sheen);
  background-repeat: no-repeat;
}

@media (min-width: 961px) {
  .home-hero {
    min-height: calc(100vh - var(--vp-nav-height, 64px));
    display: flex;
    align-items: center;
    padding: 36px 0 56px;
  }
}

.hero-grid {
  display: grid;
  grid-template-columns: minmax(0, 1.02fr) minmax(0, 1.08fr);
  gap: 40px;
  align-items: center;
}

@media (max-width: 960px) {
  .hero-grid {
    grid-template-columns: minmax(0, 1fr);
    gap: 32px;
  }

  .home-section {
    padding: 56px 0;
  }

  .home-hero {
    padding: 32px 0 44px;
  }
}

.hero-copy,
.hero-visual {
  min-width: 0;
  max-width: 100%;
  animation: otoha-entrance-rise 220ms var(--otoha-ease-fluent) both;
}

.hero-visual {
  animation-delay: 45ms;
}

@keyframes otoha-entrance-rise {
  from {
    opacity: 0;
    transform: translateY(10px);
  }
  to {
    opacity: 1;
    transform: translateY(0);
  }
}

.hero-id-row {
  display: flex;
  align-items: center;
  gap: 10px;
  margin-bottom: 18px;
}

.hero-logo {
  border-radius: var(--otoha-radius-sm);
  display: block;
}

.hero-id-text {
  font-size: 13.5px;
  font-weight: 600;
  color: var(--vp-c-text-2);
}

.hero-title {
  margin: 0 0 16px;
  font-size: clamp(2.1rem, 3.8vw, 3rem);
  font-weight: 700;
  line-height: 1.15;
  letter-spacing: -0.032em;
  color: var(--vp-c-text-1);
}

.hero-lead {
  margin: 0 0 26px;
  font-size: 16px;
  line-height: 1.72;
  color: var(--vp-c-text-2);
  max-width: 44ch;
}

.hero-cmd-block {
  display: flex;
  flex-direction: column;
  gap: 8px;
  margin-bottom: 22px;
  min-width: 0;
  max-width: 100%;
}

.hero-cmd-bar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
  padding: 7px 7px 7px 14px;
  border-radius: var(--otoha-radius-md);
  border: 1px solid var(--otoha-border-strong);
  border-bottom-color: var(--otoha-border-elevation-bottom);
  background-color: var(--otoha-surface-subtle);
  min-width: 0;
  max-width: 100%;
  transition:
    border-color 160ms var(--otoha-ease-fluent),
    box-shadow 160ms var(--otoha-ease-fluent);
}

.hero-cmd-bar:focus-within {
  border-color: var(--otoha-accent);
  box-shadow: inset 0 -1px 0 var(--otoha-accent);
}

.hero-cmd-code {
  display: flex;
  align-items: center;
  gap: 7px;
  flex: 1 1 auto;
  font-size: 12px;
  line-height: 1.5;
  color: var(--vp-c-text-1);
  overflow-x: auto;
  white-space: nowrap;
  min-width: 0;
  scrollbar-width: thin;
}

@media (max-width: 560px) {
  .hero-cmd-bar {
    flex-direction: column;
    align-items: stretch;
    gap: 8px;
    padding: 10px 12px;
  }

  .hero-cmd-code {
    white-space: normal;
    overflow-wrap: anywhere;
    align-items: flex-start;
    font-size: 11.5px;
    overflow-x: visible;
  }

  .hero-copy-btn {
    align-self: flex-end;
  }
}

.hero-cmd-prompt {
  color: var(--otoha-accent-text);
  user-select: none;
  font-weight: 700;
}

.hero-copy-btn {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 5px;
  padding: 6px 12px;
  border-radius: var(--otoha-radius-sm);
  border: 1px solid transparent;
  background-color: var(--otoha-accent-btn);
  color: var(--otoha-on-accent);
  font-size: 12.5px;
  font-weight: 600;
  cursor: pointer;
  white-space: nowrap;
  flex-shrink: 0;
  box-shadow:
    inset 0 1px 0 rgba(255, 255, 255, 0.16),
    0 1px 2px rgba(0, 0, 0, 0.14);
  transition:
    background-color 150ms var(--otoha-ease-fluent),
    border-color 150ms var(--otoha-ease-fluent),
    color 150ms var(--otoha-ease-fluent),
    box-shadow 150ms var(--otoha-ease-fluent),
    transform 120ms var(--otoha-ease-fluent);
}

.hero-copy-btn:hover {
  background-color: var(--otoha-accent-btn-hover);
}

.hero-copy-btn:active {
  transform: scale(0.975);
}

.hero-copy-btn.is-copied {
  background-color: var(--otoha-surface-elevated);
  border-color: var(--otoha-border);
  border-top-color: var(--otoha-border-elevation-top);
  border-bottom-color: var(--otoha-border-elevation-bottom);
  color: var(--vp-c-text-1);
  box-shadow: var(--otoha-shadow-card);
}

.hero-copy-btn.is-copied :deep(svg) {
  color: var(--otoha-signal);
}

.hero-cmd-hint {
  margin: 0;
  font-size: 12.5px;
  line-height: 1.55;
  color: var(--vp-c-text-3);
}

.hero-cmd-hint code {
  font-family: var(--vp-font-family-mono);
  font-size: 0.92em;
  color: var(--vp-c-text-2);
}

.hero-links {
  display: flex;
  align-items: center;
  gap: 16px;
  flex-wrap: wrap;
}

.hero-btn-secondary {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 6px;
  padding: 7px 14px;
  border-radius: var(--otoha-radius-sm);
  border: 1px solid var(--otoha-border);
  border-top-color: var(--otoha-border-elevation-top);
  border-bottom-color: var(--otoha-border-elevation-bottom);
  background-color: var(--otoha-surface);
  color: var(--vp-c-text-1);
  font-size: 13.5px;
  font-weight: 500;
  text-decoration: none;
  box-shadow: var(--otoha-shadow-card);
  transition:
    background-color 150ms var(--otoha-ease-fluent),
    border-color 150ms var(--otoha-ease-fluent),
    box-shadow 180ms var(--otoha-ease-fluent),
    transform 120ms var(--otoha-ease-fluent);
}

.hero-btn-secondary:hover {
  background-color: var(--otoha-surface-elevated);
  border-color: var(--otoha-border-strong);
  box-shadow: var(--otoha-shadow-card-hover);
  color: var(--vp-c-text-1);
}

.hero-btn-secondary:active {
  transform: scale(0.98);
}

.hero-btn-secondary :deep(svg) {
  color: var(--vp-c-text-2);
  transition: transform 150ms var(--otoha-ease-fluent), color 150ms ease;
}

.hero-btn-secondary:hover :deep(svg) {
  color: var(--otoha-accent-text);
  transform: translateX(2px);
}

.hero-link {
  display: inline-flex;
  align-items: center;
  gap: 5px;
  padding: 6px 8px;
  border-radius: var(--otoha-radius-sm);
  font-size: 13.5px;
  font-weight: 500;
  color: var(--vp-c-text-2);
  text-decoration: none;
  transition:
    background-color 140ms var(--otoha-ease-fluent),
    color 140ms var(--otoha-ease-fluent),
    transform 120ms var(--otoha-ease-fluent);
}

.hero-link:hover {
  background-color: var(--otoha-nav-hover);
  color: var(--vp-c-text-1);
}

.hero-link:active {
  background-color: var(--otoha-nav-active);
  transform: scale(0.975);
}

.hero-link :deep(svg) {
  transition: transform 150ms var(--otoha-ease-fluent);
}

.hero-link:hover :deep(svg) {
  transform: translateX(2px);
}

/* 通用标题 */
.section-head {
  margin-bottom: 28px;
}

.section-head-split {
  display: flex;
  align-items: flex-end;
  justify-content: space-between;
  gap: 20px;
  margin-bottom: 28px;
  flex-wrap: wrap;
}

.section-title {
  margin: 0 0 10px;
  font-size: clamp(1.5rem, 2.5vw, 2rem);
  font-weight: 650;
  letter-spacing: -0.028em;
  line-height: 1.22;
  color: var(--vp-c-text-1);
}

.section-lead {
  margin: 0;
  font-size: 15px;
  line-height: 1.68;
  color: var(--vp-c-text-2);
  max-width: 60ch;
}

.section-action-link {
  display: inline-flex;
  align-items: center;
  gap: 5px;
  font-size: 13.5px;
  font-weight: 600;
  color: var(--otoha-accent-text);
  text-decoration: none;
  white-space: nowrap;
  transition: color 150ms var(--otoha-ease-fluent);
}

@media (max-width: 520px) {
  .section-action-link {
    white-space: normal;
  }
}

.section-action-link:hover {
  text-decoration: underline;
  text-underline-offset: 4px;
}

.section-action-link :deep(svg) {
  flex-shrink: 0;
  transition: transform 150ms var(--otoha-ease-fluent);
}

.section-action-link:hover :deep(svg) {
  transform: translateX(2px);
}

.home-metrics-below {
  margin-top: 20px;
}

/* 2. 2×2 等高特色卡片 */
.adv-grid {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 16px;
}

@media (max-width: 760px) {
  .adv-grid {
    grid-template-columns: minmax(0, 1fr);
  }
}

.adv-card {
  display: flex;
  flex-direction: column;
  gap: 10px;
  padding: 22px 24px 20px;
  border-radius: var(--otoha-radius-md);
  border: 1px solid var(--otoha-border);
  border-top-color: var(--otoha-border-elevation-top);
  border-bottom-color: var(--otoha-border-elevation-bottom);
  background-color: var(--otoha-surface);
  box-shadow: var(--otoha-shadow-card);
  min-width: 0;
  transition:
    border-color 160ms var(--otoha-ease-fluent),
    box-shadow 180ms var(--otoha-ease-fluent);
}

.adv-card:hover {
  border-color: var(--otoha-border-strong);
  box-shadow: var(--otoha-shadow-card-hover);
}

.adv-card.is-featured {
  border-color: var(--otoha-accent-border);
}

.adv-card-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
  min-height: 24px;
}

.adv-icon {
  color: var(--otoha-accent-text);
  flex-shrink: 0;
}

.adv-title {
  margin: 0;
  font-size: 16.5px;
  font-weight: 650;
  letter-spacing: -0.015em;
  color: var(--vp-c-text-1);
}

.adv-body {
  margin: 0;
  font-size: 14px;
  line-height: 1.68;
  color: var(--vp-c-text-2);
  flex: 1 1 auto;
}

.adv-link {
  display: inline-flex;
  align-items: center;
  gap: 4px;
  margin-top: 6px;
  font-size: 13px;
  font-weight: 600;
  color: var(--otoha-accent-text);
  text-decoration: none;
  align-self: flex-start;
  transition: color 140ms var(--otoha-ease-fluent);
}

.adv-link:hover {
  text-decoration: underline;
  text-underline-offset: 4px;
}

.adv-link :deep(svg) {
  transition: transform 150ms var(--otoha-ease-fluent);
}

.adv-link:hover :deep(svg) {
  transform: translateX(2px);
}

@media (prefers-reduced-motion: reduce) {
  .hero-copy,
  .hero-visual {
    animation: none;
    opacity: 1;
    transform: none;
  }

  .hero-copy-btn,
  .hero-btn-secondary,
  .hero-btn-secondary :deep(svg),
  .hero-link,
  .hero-link :deep(svg),
  .section-action-link,
  .section-action-link :deep(svg),
  .adv-card,
  .adv-link,
  .adv-link :deep(svg) {
    transition: none;
  }
}
</style>
