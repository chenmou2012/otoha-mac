<script setup lang="ts">
/**
 * 评测基准展示组件（用于 /models/benchmarks 完整页与首页紧凑模式）。
 * 基于原生 SVG 交互式 ParetoChart 与 OtohaBench v1.5 完整明细表。
 * 许可证：GPL-3.0-or-later
 */

import { computed, onBeforeUnmount, onMounted, ref } from "vue";
import { benchmarks } from "../../../data/benchmarks";
import ParetoChart from "./ParetoChart.vue";

withDefaults(
  defineProps<{
    compact?: boolean;
  }>(),
  {
    compact: false,
  },
);

const sortedSystems = computed(() =>
  [...benchmarks.systems].sort((a, b) => b.compositeP1 - a.compositeP1),
);

const tableScrollRef = ref<HTMLElement | null>(null);
const canScrollLeft = ref(false);
const canScrollRight = ref(false);
let scrollObserver: ResizeObserver | null = null;

function updateScrollCue() {
  const el = tableScrollRef.value;
  if (!el) return;
  const maxScroll = Math.max(0, el.scrollWidth - el.clientWidth);
  canScrollLeft.value = el.scrollLeft > 4;
  canScrollRight.value = maxScroll > 4 && el.scrollLeft < maxScroll - 4;
}

onMounted(() => {
  updateScrollCue();
  if (typeof ResizeObserver !== "undefined" && tableScrollRef.value) {
    scrollObserver = new ResizeObserver(() => updateScrollCue());
    scrollObserver.observe(tableScrollRef.value);
  }
});

onBeforeUnmount(() => {
  scrollObserver?.disconnect();
  scrollObserver = null;
});
</script>

<template>
  <div class="bench-block">
    <ParetoChart />

    <div
      v-if="!compact"
      class="bench-table-shell"
      :class="{ 'has-scroll-left': canScrollLeft, 'has-scroll-right': canScrollRight }"
    >
      <div class="bench-table-viewport">
        <div
          ref="tableScrollRef"
          class="bench-table-wrap"
          @scroll="updateScrollCue"
        >
          <table class="bench-table">
            <thead>
              <tr>
                <th class="is-sticky-col">评测系统</th>
                <th class="is-center">上下文</th>
                <th class="is-num">综合 P@1</th>
                <th class="is-num">真实前文</th>
                <th class="is-num">上下文消歧</th>
                <th class="is-num">纯单句</th>
                <th class="is-num">尾键 P50</th>
                <th class="is-num">峰值内存</th>
                <th class="is-num">包体积</th>
              </tr>
            </thead>
            <tbody>
              <tr
                v-for="s in sortedSystems"
                :key="s.id"
                :class="{ 'is-v2-row': s.family === 'otoha_v2_1t' || s.family === 'otoha_v2_4t' }"
              >
                <td class="is-sticky-col">
                  <span class="bench-model-name">{{ s.label }}</span>
                  <span
                    v-if="s.family === 'otoha_v2_1t' || s.family === 'otoha_v2_4t'"
                    class="bench-preferred-pill"
                  >
                    V2 原生
                  </span>
                </td>
                <td class="is-center">
                  <span
                    class="bench-ctx-badge"
                    :class="s.contextCapable ? 'is-supported' : 'is-none'"
                  >
                    {{ s.contextCapable ? "支持" : "无" }}
                  </span>
                </td>
                <td class="otoha-num is-num is-highlight">{{ s.compositeP1.toFixed(2) }}%</td>
                <td class="otoha-num is-num">{{ s.realCtxP1.toFixed(2) }}%</td>
                <td class="otoha-num is-num">{{ s.ctxDisambigP1.toFixed(2) }}%</td>
                <td class="otoha-num is-num">{{ s.singleCoreP1.toFixed(2) }}%</td>
                <td class="otoha-num is-num">{{ s.latP50Ms.toFixed(2) }} ms</td>
                <td class="otoha-num is-num">{{ s.peakRssMib.toFixed(0) }} MiB</td>
                <td class="otoha-num is-num">{{ s.packageMib.toFixed(1) }} MiB</td>
              </tr>
            </tbody>
          </table>
        </div>
        <div class="bench-scroll-fade is-right" aria-hidden="true" />
      </div>
      <div class="bench-scroll-hint" aria-hidden="true">可横向滑动查看更多指标 →</div>
    </div>

    <p class="bench-footnote">
      {{ benchmarks.protocol }}
    </p>
  </div>
</template>

<style scoped>
.bench-block {
  display: flex;
  flex-direction: column;
  gap: 18px;
  min-width: 0;
}

.bench-table-shell {
  position: relative;
  border: 1px solid var(--otoha-border);
  border-top-color: var(--otoha-border-elevation-top);
  border-bottom-color: var(--otoha-border-elevation-bottom);
  border-radius: var(--otoha-radius-lg);
  background-color: var(--otoha-surface);
  box-shadow: var(--otoha-shadow-card);
  overflow: hidden;
  min-width: 0;
}

.bench-table-viewport {
  position: relative;
}

.bench-table-wrap {
  overflow-x: auto;
  max-width: 100%;
  -webkit-overflow-scrolling: touch;
}

.bench-scroll-fade.is-right {
  position: absolute;
  top: 0;
  right: 0;
  bottom: 0;
  width: 28px;
  background: linear-gradient(to left, var(--otoha-surface) 8%, transparent 100%);
  pointer-events: none;
  opacity: 0;
  transition: opacity 160ms var(--otoha-ease-fluent);
}

.bench-table-shell.has-scroll-right .bench-scroll-fade.is-right {
  opacity: 1;
}

.bench-scroll-hint {
  display: none;
  padding: 6px 12px;
  font-size: 11.5px;
  text-align: right;
  color: var(--vp-c-text-3);
  background-color: var(--otoha-surface-subtle);
  border-top: 1px solid var(--otoha-border-subtle);
}

.bench-table-shell.has-scroll-right .bench-scroll-hint,
.bench-table-shell.has-scroll-left .bench-scroll-hint {
  display: block;
}

.bench-table {
  width: 100%;
  border-collapse: separate;
  border-spacing: 0;
  font-size: 12.2px;
  margin: 0 !important;
  border: none !important;
  display: table !important;
}

.bench-table thead tr {
  background-color: var(--otoha-surface-subtle) !important;
}

.bench-table th,
.bench-table td {
  padding: 8px 9px;
  border: none !important;
  border-bottom: 1px solid var(--otoha-border-subtle) !important;
  white-space: nowrap;
  vertical-align: middle;
}

.bench-table th {
  font-size: 11.5px;
  font-weight: 600;
  color: var(--vp-c-text-2);
  background-color: var(--otoha-surface-subtle) !important;
}

.bench-table .is-sticky-col {
  position: sticky;
  left: 0;
  z-index: 2;
  background-color: var(--otoha-surface);
  background-clip: padding-box;
  transition: box-shadow 150ms var(--otoha-ease-fluent);
}

.bench-table thead .is-sticky-col {
  z-index: 3;
  background-color: var(--otoha-surface-subtle) !important;
}

.bench-table-shell.has-scroll-left .bench-table .is-sticky-col {
  box-shadow: 6px 0 10px -6px rgba(15, 23, 42, 0.16);
}

.bench-table .is-center {
  text-align: center;
}

.bench-table .is-num {
  text-align: right;
  font-variant-numeric: tabular-nums;
}

.bench-table tbody tr {
  background-color: transparent !important;
  transition: background-color 140ms var(--otoha-ease-fluent);
}

.bench-table tbody tr:hover {
  background-color: var(--otoha-nav-hover) !important;
}

.bench-table tbody tr:hover td.is-sticky-col {
  background-color: var(--otoha-surface);
  background-image: linear-gradient(var(--otoha-nav-hover), var(--otoha-nav-hover));
}

.bench-table tbody tr:last-child td {
  border-bottom: none !important;
}

.bench-table tbody tr.is-v2-row {
  background-color: var(--otoha-accent-soft) !important;
}

.bench-table tbody tr.is-v2-row td.is-sticky-col {
  background-color: var(--otoha-surface);
  background-image: linear-gradient(var(--otoha-accent-soft), var(--otoha-accent-soft));
  box-shadow: inset 3px 0 0 var(--otoha-accent);
}

.bench-table-shell.has-scroll-left .bench-table tbody tr.is-v2-row td.is-sticky-col {
  box-shadow: inset 3px 0 0 var(--otoha-accent), 6px 0 10px -6px rgba(15, 23, 42, 0.18);
}

.bench-table tbody tr.is-v2-row:hover {
  background-color: var(--otoha-accent-hover-bg) !important;
}

.bench-table tbody tr.is-v2-row:hover td.is-sticky-col {
  background-image: linear-gradient(var(--otoha-accent-hover-bg), var(--otoha-accent-hover-bg));
}

.bench-model-name {
  font-weight: 600;
  color: var(--vp-c-text-1);
}

.bench-preferred-pill {
  display: inline-flex;
  align-items: center;
  margin-left: 6px;
  padding: 1px 6px;
  border-radius: 999px;
  font-size: 10.5px;
  font-weight: 600;
  line-height: 1.4;
  color: var(--otoha-accent-text);
  border: 1px solid var(--otoha-accent-border);
  background-color: var(--otoha-surface);
}

.bench-ctx-badge {
  display: inline-flex;
  align-items: center;
  padding: 1px 7px;
  border-radius: 999px;
  font-size: 11px;
  font-weight: 500;
  line-height: 1.45;
  border: 1px solid transparent;
}

.bench-ctx-badge.is-supported {
  color: var(--otoha-signal-text);
  background-color: var(--otoha-signal-soft);
  border-color: color-mix(in srgb, var(--otoha-signal) 28%, transparent);
}

.bench-ctx-badge.is-none {
  color: var(--vp-c-text-3);
  background-color: var(--otoha-surface-subtle);
  border-color: var(--otoha-border-subtle);
}

@media (max-width: 640px) {
  .bench-table th,
  .bench-table td {
    padding: 7px 8px;
    font-size: 11.8px;
  }

  .bench-table .is-sticky-col {
    white-space: normal;
    min-width: 130px;
    max-width: 162px;
    line-height: 1.35;
  }

  .bench-preferred-pill {
    margin-left: 0;
    margin-top: 2px;
  }
}

.is-highlight {
  color: var(--otoha-accent-text);
  font-weight: 700;
}

.bench-footnote {
  margin: 0 !important;
  font-size: 12.5px;
  line-height: 1.65;
  color: var(--vp-c-text-3);
  max-width: none !important;
}

@media (prefers-reduced-motion: reduce) {
  .bench-table tbody tr,
  .bench-scroll-fade.is-right,
  .bench-table .is-sticky-col {
    transition-duration: 0.01ms !important;
  }
}
</style>
