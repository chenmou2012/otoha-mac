<script setup lang="ts">
/**
 * 官方模型选型与归档卡片组件：
 * - 上半区呈现 Otoha V2 Flash（轻快主力）vs V2 Pro（旗舰精度）两档定位与核心规格；
 * - 补充 OMP v2 + OLP v1 + ORP v1 + SAE 四项模块化扩展条；
 * - 下半区折叠收纳当前线上签名目录中全部可下载 .omp 归档、SHA-256 与 CLI 导入命令。
 * 许可证：GPL-3.0-or-later
 */

import { ArrowRight, Check, ChevronRight, Copy, Download, Terminal } from "lucide-vue-next";
import { computed, ref } from "vue";
import { benchmarks, type V2ModelTierSpec } from "../../../data/benchmarks";
import { formatMiB, releases, type ModelRelease } from "../../../data/releases";

const copiedId = ref<string>("");
const activeOpen = ref(true);
const retiredOpen = ref(false);

interface TierEditorialCopy {
  sub: string;
  desc: string;
  bullets: string[];
}

const tierCopy: Record<V2ModelTierSpec["id"], TierEditorialCopy> = {
  flash: {
    sub: "7E5D d=256 · 55.0 MiB 自包含包",
    desc: "随包内置的默认档位，覆盖绝大多数桌面与笔记本电脑。",
    bullets: [
      "单核 1T 尾键 4.59 ms，低于 144Hz 单帧线（6.94 ms）",
      "真实前文 93.46%，反事实最小对双翻 75.34%",
      "开放配套 BatchTopK SAE 特征包，支持 CPU 低成本定制",
    ],
  },
  pro: {
    sub: "9E5D d=512 · 94 MiB 自包含包",
    desc: "面向内存充裕桌面开发机与重度长文写作的高速旗舰。",
    bullets: [
      "4T 尾键 7.43 ms，单核 1T 16.28 ms 压在 60Hz 帧线内",
      "真实前文 95.39%，纯单句 86.44%，反事实双翻 76.71%",
      "共享全部 OLP / ORP 扩展，同步开放 98.7M SAE 特征包",
    ],
  },
};

const activeModels = computed<ModelRelease[]>(() =>
  releases.models.filter((m) => !m.deprecated),
);

const retiredModels = computed<ModelRelease[]>(() =>
  releases.models.filter((m) => Boolean(m.deprecated)),
);

function replacementLabel(model: ModelRelease): string {
  if (!model.superseded_by) return "";
  const hit = releases.models.find((m) => m.model_id === model.superseded_by);
  return hit ? hit.display_name : model.superseded_by;
}

async function copyValue(key: string, text: string) {
  try {
    await navigator.clipboard.writeText(text);
    copiedId.value = key;
    window.setTimeout(() => {
      if (copiedId.value === key) copiedId.value = "";
    }, 1800);
  } catch {
    // 剪贴板不可用时静默忽略
  }
}

function importCmd(m: ModelRelease): string {
  return `otohactl model import ${m.filename} --switch`;
}

function p50ThreadSuffix(modelId: string): string {
  if (modelId === "otoha-v2-flash-1217-w4dec-i8") return " (3T)";
  if (modelId === "otoha-v2-pro-1215-w4i8") return " (4T)";
  return "";
}
</script>

<template>
  <div class="mc-root">
    <!-- V2 双档位选型对照（Flash vs Pro） -->
    <div class="mc-duo-grid">
      <article
        v-for="tier in benchmarks.v2_tiers"
        :key="tier.id"
        class="mc-card"
        :class="{ 'is-preferred': tier.recommended }"
      >
        <div class="mc-card-top">
          <span class="mc-pill" :class="tier.recommended ? 'is-signal' : 'is-neutral'">
            <span v-if="tier.recommended" class="mc-pill-dot" aria-hidden="true" />
            <span>{{ tier.badge }}</span>
          </span>
          <span class="mc-size otoha-num">{{ tier.params }}</span>
        </div>

        <h3 class="mc-card-title">{{ tier.name }}</h3>
        <p class="mc-card-sub otoha-num">{{ tierCopy[tier.id].sub }}</p>
        <p class="mc-card-desc">{{ tierCopy[tier.id].desc }}</p>

        <div class="mc-key-stats">
          <div class="mc-stat-cell">
            <span class="mc-stat-label">综合 P@1</span>
            <strong class="mc-stat-val otoha-num">{{ tier.accuracy_display }}</strong>
          </div>
          <div class="mc-stat-cell">
            <span class="mc-stat-label">尾键 P50 (3T)</span>
            <strong class="mc-stat-val otoha-num">{{ tier.latency_display }}</strong>
          </div>
          <div class="mc-stat-cell">
            <span class="mc-stat-label">常驻内存</span>
            <strong class="mc-stat-val otoha-num">{{ tier.memory_display }}</strong>
          </div>
        </div>

        <ul class="mc-points">
          <li v-for="pt in tierCopy[tier.id].bullets" :key="pt">{{ pt }}</li>
        </ul>
      </article>
    </div>

    <!-- 模块化生态条（凹槽轻底，2×2 单行均衡排布） -->
    <div class="mc-eco-bar">
      <div class="mc-eco-item">
        <div class="mc-eco-info">
          <strong class="otoha-num">OMP v2</strong>
          <span>Rust SIMD 模型包</span>
        </div>
        <a href="/spec/omp-v2" class="mc-eco-link">
          <span>规范</span>
          <ArrowRight :size="13" :stroke-width="1.7" />
        </a>
      </div>
      <div class="mc-eco-item">
        <div class="mc-eco-info">
          <strong class="otoha-num">OLP v1</strong>
          <span>独立领域词库包</span>
        </div>
        <a href="/spec/olp-v1" class="mc-eco-link">
          <span>规范</span>
          <ArrowRight :size="13" :stroke-width="1.7" />
        </a>
      </div>
      <div class="mc-eco-item">
        <div class="mc-eco-info">
          <strong class="otoha-num">ORP v1</strong>
          <span>离线规则工具包</span>
        </div>
        <a href="/spec/orp-v1" class="mc-eco-link">
          <span>规范</span>
          <ArrowRight :size="13" :stroke-width="1.7" />
        </a>
      </div>
      <div class="mc-eco-item">
        <div class="mc-eco-info">
          <strong class="otoha-num">SAE 特征补丁</strong>
          <span>Agent 个性化定制</span>
        </div>
        <a href="/guide/sae-customization" class="mc-eco-link">
          <span>定制</span>
          <ArrowRight :size="13" :stroke-width="1.7" />
        </a>
      </div>
    </div>

    <!-- WinUI 3 SettingsExpander：当前签名更新目录中的现役 .omp 包 -->
    <section class="mc-expander" :class="{ 'is-open': activeOpen }">
      <button
        type="button"
        class="mc-expander-trigger"
        :aria-expanded="activeOpen"
        aria-controls="mc-active-list"
        @click="activeOpen = !activeOpen"
      >
        <ChevronRight :size="16" :stroke-width="1.7" class="mc-chevron" />
        <span class="mc-expander-title">
          当前线上目录可离线下载的 {{ activeModels.length }} 个现役 .omp 模型包与 SHA-256 校验
        </span>
      </button>

      <div id="mc-active-list" class="mc-expander-panel" :class="{ 'is-open': activeOpen }">
        <div class="mc-expander-inner">
          <div class="mc-details-body">
            <div
              v-for="model in activeModels"
              :key="model.model_id"
              class="mc-detail-row"
            >
              <div class="mc-detail-head">
                <div class="mc-detail-title-wrap">
                  <strong class="mc-detail-name">{{ model.display_name }}</strong>
                  <span class="mc-detail-id otoha-num">{{ model.model_id }} · {{ formatMiB(model.size_bytes) }}</span>
                </div>
                <div class="mc-detail-actions">
                  <a
                    v-if="model.mirrors[0]"
                    :href="model.mirrors[0].url"
                    class="mc-btn-primary"
                    rel="noopener noreferrer"
                  >
                    <Download :size="13" :stroke-width="1.7" />
                    <span>下载 .omp</span>
                  </a>
                  <button
                    type="button"
                    class="mc-copy-btn"
                    :class="{ 'is-copied': copiedId === `${model.model_id}-sha` }"
                    @click="copyValue(`${model.model_id}-sha`, model.sha256)"
                  >
                    <Check v-if="copiedId === `${model.model_id}-sha`" :size="13" :stroke-width="1.7" />
                    <Copy v-else :size="13" :stroke-width="1.7" />
                    <span>{{ copiedId === `${model.model_id}-sha` ? "已复制" : "SHA-256" }}</span>
                  </button>
                  <button
                    type="button"
                    class="mc-copy-btn"
                    :class="{ 'is-copied': copiedId === `${model.model_id}-cli` }"
                    @click="copyValue(`${model.model_id}-cli`, importCmd(model))"
                  >
                    <Check v-if="copiedId === `${model.model_id}-cli`" :size="13" :stroke-width="1.7" />
                    <Terminal v-else :size="13" :stroke-width="1.7" />
                    <span>{{ copiedId === `${model.model_id}-cli` ? "已复制" : "CLI 导入" }}</span>
                  </button>
                </div>
              </div>

              <div class="mc-detail-metrics otoha-num">
                <span v-if="model.metrics?.ob_challenge_p1 != null">Challenge {{ model.metrics.ob_challenge_p1.toFixed(2) }}%</span>
                <span v-if="model.metrics?.ob_natural_p1 != null">Natural {{ model.metrics.ob_natural_p1.toFixed(2) }}%</span>
                <span v-if="model.metrics?.pd_p1 != null">PD {{ model.metrics.pd_p1.toFixed(2) }}%</span>
                <span v-if="model.metrics?.tp_p1 != null">TP {{ model.metrics.tp_p1.toFixed(2) }}%</span>
                <span v-if="model.metrics?.p50_ms != null">
                  P50 {{ model.metrics.p50_ms.toFixed(2) }} ms{{ p50ThreadSuffix(model.model_id) }}
                </span>
                <span>运行时 &gt;= {{ model.min_runtime_version }}</span>
              </div>

              <p v-if="model.summary" class="mc-detail-summary">
                {{ model.summary }}
              </p>

              <div class="mc-detail-sha otoha-num">
                <div>SHA-256：{{ model.sha256 }}</div>
                <div class="mc-detail-license">许可：{{ model.license }}</div>
              </div>
            </div>
          </div>
        </div>
      </div>
    </section>

    <!-- 默认折叠：已退役历史模型归档（凹槽容器 + 平滑展开） -->
    <section
      v-if="retiredModels.length > 0"
      class="mc-expander mc-expander-retired"
      :class="{ 'is-open': retiredOpen }"
    >
      <button
        type="button"
        class="mc-expander-trigger"
        :aria-expanded="retiredOpen"
        aria-controls="mc-retired-list"
        @click="retiredOpen = !retiredOpen"
      >
        <ChevronRight :size="16" :stroke-width="1.7" class="mc-chevron" />
        <span class="mc-expander-title">
          已退役模型归档（{{ retiredModels.length }} 个历史版本，仅用于旧版客户端回溯）
        </span>
      </button>

      <div id="mc-retired-list" class="mc-expander-panel" :class="{ 'is-open': retiredOpen }">
        <div class="mc-expander-inner">
          <div class="mc-details-body">
            <div
              v-for="model in retiredModels"
              :key="model.model_id"
              class="mc-detail-row is-retired"
            >
              <div class="mc-detail-head">
                <div class="mc-retired-title-wrap">
                  <strong class="mc-detail-name">{{ model.display_name }}</strong>
                  <span class="mc-retired-badge">已退役</span>
                  <span v-if="model.superseded_by" class="mc-superseded-hint">
                    已由 {{ replacementLabel(model) }} 替代
                  </span>
                  <span class="mc-detail-id otoha-num">{{ model.model_id }} · {{ formatMiB(model.size_bytes) }}</span>
                </div>
                <div class="mc-detail-actions">
                  <a
                    v-if="model.mirrors[0]"
                    :href="model.mirrors[0].url"
                    class="mc-copy-btn"
                    rel="noopener noreferrer"
                  >
                    <Download :size="13" :stroke-width="1.7" />
                    <span>下载 .omp</span>
                  </a>
                  <button
                    type="button"
                    class="mc-copy-btn"
                    :class="{ 'is-copied': copiedId === `${model.model_id}-sha` }"
                    @click="copyValue(`${model.model_id}-sha`, model.sha256)"
                  >
                    <Check v-if="copiedId === `${model.model_id}-sha`" :size="13" :stroke-width="1.7" />
                    <Copy v-else :size="13" :stroke-width="1.7" />
                    <span>{{ copiedId === `${model.model_id}-sha` ? "已复制" : "SHA-256" }}</span>
                  </button>
                </div>
              </div>

              <div class="mc-detail-metrics otoha-num">
                <span v-if="model.metrics?.ob_challenge_p1 != null">Challenge {{ model.metrics.ob_challenge_p1.toFixed(2) }}%</span>
                <span v-if="model.metrics?.ob_natural_p1 != null">Natural {{ model.metrics.ob_natural_p1.toFixed(2) }}%</span>
                <span v-if="model.metrics?.pd_p1 != null">PD {{ model.metrics.pd_p1.toFixed(2) }}%</span>
                <span v-if="model.metrics?.tp_p1 != null">TP {{ model.metrics.tp_p1.toFixed(2) }}%</span>
                <span v-if="model.metrics?.p50_ms != null">
                  P50 {{ model.metrics.p50_ms.toFixed(2) }} ms{{ p50ThreadSuffix(model.model_id) }}
                </span>
                <span>运行时 &gt;= {{ model.min_runtime_version }}</span>
              </div>

              <p v-if="model.summary" class="mc-detail-summary">
                {{ model.summary }}
              </p>

              <div class="mc-detail-sha otoha-num">
                <div>SHA-256：{{ model.sha256 }}</div>
                <div class="mc-detail-license">许可：{{ model.license }}</div>
              </div>
            </div>
          </div>
        </div>
      </div>
    </section>
  </div>
</template>

<style scoped>
.mc-root {
  display: flex;
  flex-direction: column;
  gap: 16px;
  margin: 20px 0;
  min-width: 0;
}

.mc-duo-grid {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  column-gap: 16px;
  row-gap: 10px;
}

@media (max-width: 760px) {
  .mc-duo-grid {
    grid-template-columns: 1fr;
    row-gap: 14px;
  }
}

.mc-card {
  border: 1px solid var(--otoha-border);
  border-top-color: var(--otoha-border-elevation-top);
  border-bottom-color: var(--otoha-border-elevation-bottom);
  border-radius: var(--otoha-radius-lg);
  background-color: var(--otoha-surface);
  box-shadow: var(--otoha-shadow-card);
  padding: 20px;
  display: flex;
  flex-direction: column;
  gap: 11px;
  min-width: 0;
  transition:
    border-color 180ms var(--otoha-ease-fluent),
    box-shadow 180ms var(--otoha-ease-fluent),
    transform 180ms var(--otoha-ease-fluent);
}

@supports (grid-template-rows: subgrid) {
  @media (min-width: 761px) {
    .mc-card {
      display: grid;
      grid-template-rows: subgrid;
      grid-row: span 6;
      row-gap: 11px;
    }
  }
}

.mc-card:hover {
  border-color: var(--otoha-border-strong);
  box-shadow: var(--otoha-shadow-card-hover);
  transform: translateY(-1px);
}

.mc-card.is-preferred {
  border-color: var(--otoha-accent-border);
  box-shadow: var(--otoha-shadow-card), inset 0 2px 0 var(--otoha-accent);
}

.mc-card.is-preferred:hover {
  box-shadow: var(--otoha-shadow-card-hover), inset 0 2px 0 var(--otoha-accent);
}

.mc-card-top {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
  flex-wrap: wrap;
}

.mc-pill {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  padding: 2px 9px;
  border-radius: 999px;
  font-size: 11.5px;
  font-weight: 600;
  line-height: 1.45;
  border: 1px solid transparent;
}

.mc-pill-dot {
  width: 6px;
  height: 6px;
  border-radius: 999px;
  background-color: var(--otoha-signal);
}

.mc-pill.is-signal {
  color: var(--otoha-signal-text);
  background-color: var(--otoha-signal-soft);
  border-color: color-mix(in srgb, var(--otoha-signal) 28%, transparent);
}

.mc-pill.is-neutral {
  color: var(--vp-c-text-2);
  background-color: var(--otoha-surface-subtle);
  border-color: var(--otoha-border);
}

.mc-size {
  font-size: 12px;
  font-weight: 600;
  color: var(--vp-c-text-3);
}

.mc-card-title {
  margin: 0 !important;
  font-size: 18px !important;
  font-weight: 700;
  letter-spacing: -0.015em;
  color: var(--vp-c-text-1);
}

.mc-card-sub {
  margin: -6px 0 0 !important;
  font-size: 12px;
  color: var(--vp-c-text-3);
}

.mc-card-desc {
  margin: 0 !important;
  font-size: 13.5px;
  line-height: 1.65;
  color: var(--vp-c-text-2);
  max-width: none !important;
  flex: 1;
}

/* 凹槽指标区 */
.mc-key-stats {
  display: grid;
  grid-template-columns: auto auto auto;
  justify-content: space-between;
  gap: 6px;
  padding: 10px 10px;
  border-radius: var(--otoha-radius-md);
  background-color: var(--otoha-surface-subtle);
  border: 1px solid var(--otoha-border-subtle);
}

.mc-stat-cell {
  min-width: 0;
}

.mc-stat-cell + .mc-stat-cell {
  padding-left: 8px;
  border-left: 1px solid var(--otoha-border-subtle);
}

@media (max-width: 520px) {
  .mc-key-stats {
    grid-template-columns: 1fr;
    gap: 10px;
  }

  .mc-stat-cell + .mc-stat-cell {
    padding-left: 0;
    padding-top: 8px;
    border-left: none;
    border-top: 1px solid var(--otoha-border-subtle);
  }
}

.mc-stat-label {
  display: block;
  font-size: 10.5px;
  white-space: nowrap;
  color: var(--vp-c-text-3);
}

.mc-stat-val {
  display: block;
  font-size: 12.5px;
  font-weight: 700;
  white-space: nowrap;
  color: var(--vp-c-text-1);
}

.mc-points {
  margin: 0 !important;
  padding-left: 1.15rem !important;
  display: flex;
  flex-direction: column;
  gap: 5px;
  font-size: 13px;
  color: var(--vp-c-text-2);
}

.mc-points li {
  margin: 0 !important;
  max-width: none !important;
}

/* 凹槽生态条 */
.mc-eco-bar {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 10px;
}

@media (max-width: 640px) {
  .mc-eco-bar {
    grid-template-columns: 1fr;
  }
}

.mc-eco-item {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
  padding: 11px 12px;
  border-radius: var(--otoha-radius-md);
  border: 1px solid var(--otoha-border-subtle);
  background-color: var(--otoha-surface-subtle);
  font-size: 12.5px;
  color: var(--vp-c-text-2);
  flex-wrap: nowrap;
  min-width: 0;
  transition: border-color 160ms var(--otoha-ease-fluent);
}

.mc-eco-item:hover {
  border-color: var(--otoha-border-strong);
}

.mc-eco-info {
  display: flex;
  align-items: baseline;
  gap: 7px;
  flex-wrap: nowrap;
  min-width: 0;
  white-space: nowrap;
}

.mc-eco-info strong {
  color: var(--otoha-accent-text);
  font-size: 12.5px;
  font-weight: 700;
  flex-shrink: 0;
}

.mc-eco-info span {
  overflow: hidden;
  text-overflow: ellipsis;
}

.mc-eco-link {
  display: inline-flex;
  align-items: center;
  gap: 3px;
  font-size: 12.5px;
  font-weight: 600;
  color: var(--otoha-accent-text) !important;
  text-decoration: none !important;
  white-space: nowrap;
}

.mc-eco-link:hover {
  text-decoration: underline !important;
  text-underline-offset: 3px;
}

/* WinUI 3 SettingsExpander 折叠面板（CSS Grid 0fr -> 1fr 平滑展开） */
.mc-expander {
  border: 1px solid var(--otoha-border);
  border-top-color: var(--otoha-border-elevation-top);
  border-bottom-color: var(--otoha-border-elevation-bottom);
  border-radius: var(--otoha-radius-lg);
  background-color: var(--otoha-surface);
  box-shadow: var(--otoha-shadow-card);
  overflow: hidden;
  min-width: 0;
}

.mc-expander-retired {
  border-top-color: var(--otoha-border-subtle);
  border-bottom-color: var(--otoha-border-subtle);
  border-color: var(--otoha-border-subtle);
  background-color: var(--otoha-surface-subtle);
  box-shadow: none;
}

.mc-expander-trigger {
  width: 100%;
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 13px 16px;
  font-size: 13.5px;
  font-weight: 600;
  line-height: 1.45;
  text-align: left;
  color: var(--vp-c-text-1);
  background: transparent;
  border: none;
  cursor: pointer;
  transition: background-color 150ms var(--otoha-ease-fluent);
}

.mc-expander-retired .mc-expander-trigger {
  color: var(--vp-c-text-2);
}

.mc-expander-trigger:hover {
  background-color: var(--otoha-nav-hover);
}

.mc-expander-title {
  min-width: 0;
}

.mc-chevron {
  flex-shrink: 0;
  color: var(--vp-c-text-3);
  transition: transform 200ms var(--otoha-ease-fluent);
}

.mc-expander.is-open .mc-chevron {
  transform: rotate(90deg);
}

.mc-expander-panel {
  display: grid;
  grid-template-rows: 0fr;
  opacity: 0;
  visibility: hidden;
  transition:
    grid-template-rows 220ms var(--otoha-ease-fluent),
    opacity 180ms var(--otoha-ease-fluent),
    visibility 0ms linear 220ms;
}

.mc-expander-panel.is-open {
  grid-template-rows: 1fr;
  opacity: 1;
  visibility: visible;
  transition:
    grid-template-rows 220ms var(--otoha-ease-fluent),
    opacity 200ms var(--otoha-ease-fluent),
    visibility 0ms linear 0ms;
}

.mc-expander-inner {
  overflow: hidden;
  min-height: 0;
}

.mc-details-body {
  border-top: 1px solid var(--otoha-border-subtle);
  display: flex;
  flex-direction: column;
}

.mc-detail-row {
  padding: 15px 16px;
  border-bottom: 1px solid var(--otoha-border-subtle);
  display: flex;
  flex-direction: column;
  gap: 8px;
  background-color: transparent;
  min-width: 0;
  transition: background-color 140ms var(--otoha-ease-fluent);
}

.mc-detail-row:hover {
  background-color: var(--otoha-nav-hover);
}

.mc-detail-row:last-child {
  border-bottom: none;
}

.mc-detail-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px 14px;
  flex-wrap: wrap;
}

.mc-detail-title-wrap,
.mc-retired-title-wrap {
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 4px 8px;
  min-width: 0;
}

.mc-detail-name {
  font-size: 14px;
  font-weight: 600;
  color: var(--vp-c-text-1);
}

.mc-detail-row.is-retired .mc-detail-name {
  color: var(--vp-c-text-2);
}

.mc-detail-id {
  font-size: 12px;
  color: var(--vp-c-text-3);
  word-break: break-all;
}

.mc-detail-actions {
  display: flex;
  align-items: center;
  gap: 8px;
  flex-wrap: wrap;
}

.mc-btn-primary {
  display: inline-flex;
  align-items: center;
  gap: 5px;
  padding: 5px 11px;
  border-radius: var(--otoha-radius-sm);
  border: 1px solid transparent;
  background-color: var(--otoha-accent-btn);
  color: var(--otoha-on-accent) !important;
  font-size: 12px;
  font-weight: 600;
  text-decoration: none !important;
  white-space: nowrap;
  box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.16), 0 1px 2px rgba(0, 0, 0, 0.14);
  transition:
    background-color 150ms var(--otoha-ease-fluent),
    transform 120ms var(--otoha-ease-fluent);
}

.mc-btn-primary:hover {
  background-color: var(--otoha-accent-btn-hover);
}

.mc-btn-primary:active {
  transform: scale(0.975);
}

.mc-copy-btn {
  display: inline-flex;
  align-items: center;
  gap: 5px;
  padding: 5px 10px;
  border-radius: var(--otoha-radius-sm);
  border: 1px solid var(--otoha-border);
  border-top-color: var(--otoha-border-elevation-top);
  border-bottom-color: var(--otoha-border-elevation-bottom);
  background-color: var(--otoha-surface-elevated);
  color: var(--vp-c-text-2) !important;
  font-size: 12px;
  font-weight: 500;
  text-decoration: none !important;
  cursor: pointer;
  white-space: nowrap;
  box-shadow: var(--otoha-shadow-card);
  transition:
    background-color 150ms var(--otoha-ease-fluent),
    border-color 150ms var(--otoha-ease-fluent),
    color 150ms var(--otoha-ease-fluent),
    transform 120ms var(--otoha-ease-fluent);
}

.mc-copy-btn:hover {
  border-color: var(--otoha-border-strong);
  color: var(--vp-c-text-1) !important;
}

.mc-copy-btn:active {
  transform: scale(0.98);
}

.mc-copy-btn.is-copied {
  background-color: var(--otoha-signal-soft);
  border-color: color-mix(in srgb, var(--otoha-signal) 34%, transparent);
  color: var(--otoha-signal-text) !important;
}

.mc-detail-metrics {
  display: flex;
  flex-wrap: wrap;
  gap: 4px 14px;
  font-size: 12.2px;
  color: var(--vp-c-text-2);
}

.mc-detail-summary {
  margin: 0 !important;
  font-size: 12.5px;
  line-height: 1.55;
  color: var(--vp-c-text-2);
  max-width: none !important;
}

/* 凹槽校验码块 */
.mc-detail-sha {
  display: flex;
  flex-direction: column;
  gap: 3px;
  font-size: 11.5px;
  line-height: 1.55;
  color: var(--vp-c-text-3);
  background-color: var(--otoha-surface-subtle);
  border: 1px solid var(--otoha-border-subtle);
  border-radius: var(--otoha-radius-xs);
  padding: 6px 10px;
  word-break: break-all;
}

.mc-detail-license {
  font-family: var(--vp-font-family-base);
  color: var(--vp-c-text-2);
  word-break: normal;
}

.mc-detail-row.is-retired .mc-detail-sha {
  background-color: var(--otoha-bg-page);
}

.mc-retired-badge {
  display: inline-flex;
  align-items: center;
  padding: 1px 8px;
  border-radius: 999px;
  font-size: 11px;
  font-weight: 600;
  line-height: 1.45;
  color: var(--otoha-warning);
  background-color: var(--otoha-warning-soft);
  border: 1px solid var(--otoha-warning-border);
}

.mc-superseded-hint {
  font-size: 12px;
  color: var(--vp-c-text-3);
}

@media (prefers-reduced-motion: reduce) {
  .mc-card,
  .mc-eco-item,
  .mc-expander-trigger,
  .mc-chevron,
  .mc-expander-panel,
  .mc-detail-row,
  .mc-btn-primary,
  .mc-copy-btn {
    transition-duration: 0.01ms !important;
  }
}
</style>
