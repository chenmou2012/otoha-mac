<script setup lang="ts">
/**
 * 首页实测下方补充面板（配合 ParetoChart 呈现，单一数据来源：data/benchmarks.ts）：
 * - Flash 1217（默认轻快）与 Pro 1215（旗舰精度）两张精简 Fluent 2 选型卡，显式标注线程口径；
 * - 坦诚说明「关于 Benchmark 的局限性」的凹槽信息块。
 *
 * 许可证：GPL-3.0-or-later
 */

import { ArrowRight, Info } from "lucide-vue-next";
import { computed } from "vue";
import { benchmarks, type V2ModelTierSpec } from "../../../data/benchmarks";

interface TierCardCopy {
  subtitle: string;
  audience: string;
}

const TIER_COPY: Record<V2ModelTierSpec["id"], TierCardCopy> = {
  flash: {
    subtitle: "随包内置的轻快主力，体积小且单核响应充裕。",
    audience: "适合绝大多数桌面与笔记本用户，日常聊天、办公与代码混输。",
  },
  pro: {
    subtitle: "更大容量旗舰档位，复杂长句消歧更稳。",
    audience: "适合内存充裕的桌面开发机、重度长文写作与专业场景。",
  },
};

const pro4tLatencyText = computed(() => {
  const hit = benchmarks.systems.find((s) => s.id === "otoha-v2-pro-w4i8-4t-b3");
  return hit ? `${hit.latP50Ms.toFixed(2)} ms` : "";
});

const tierCards = computed(() =>
  benchmarks.v2_tiers.map((tier) => ({
    id: tier.id,
    displayName: tier.name.replace(/\s*\([^)]*\)$/, ""),
    badge: tier.badge.includes("·") ? tier.badge.split("·")[1].trim() : tier.badge,
    params: tier.params,
    recommended: tier.recommended,
    accuracy: tier.accuracy_display,
    latency: tier.latency_display,
    memory: tier.memory_display,
    copy: TIER_COPY[tier.id],
    altThreadNote:
      tier.id === "pro" && pro4tLatencyText.value ? `4T ${pro4tLatencyText.value}` : "",
  })),
);
</script>

<template>
  <div class="hms-root">
    <!-- Flash vs Pro 两张精简选型卡 -->
    <div class="hms-tiers-grid">
      <article
        v-for="tier in tierCards"
        :key="tier.id"
        class="hms-tier-card"
        :class="{ 'is-recommended': tier.recommended }"
      >
        <div class="hms-tier-head">
          <div class="hms-tier-title-wrap">
            <h3 class="hms-tier-name">{{ tier.displayName }}</h3>
            <span class="hms-tier-params otoha-num">{{ tier.params }}</span>
          </div>
          <span
            class="otoha-status-badge"
            :class="tier.recommended ? 'is-signal' : 'is-muted'"
          >
            {{ tier.badge }}
          </span>
        </div>

        <p class="hms-tier-sub">{{ tier.copy.subtitle }}</p>

        <dl class="hms-tier-stats otoha-num">
          <div>
            <dt>综合 P@1</dt>
            <dd>{{ tier.accuracy }}</dd>
          </div>
          <div>
            <dt>尾键 P50 (3T)</dt>
            <dd>
              {{ tier.latency }}
              <span v-if="tier.altThreadNote" class="hms-stat-alt">{{ tier.altThreadNote }}</span>
            </dd>
          </div>
          <div>
            <dt>常驻内存</dt>
            <dd>{{ tier.memory }}</dd>
          </div>
        </dl>

        <div class="hms-tier-foot">
          <p class="hms-tier-audience">{{ tier.copy.audience }}</p>
          <a href="/models/catalog" class="hms-tier-link">
            <span>查看选型与下载</span>
            <ArrowRight :size="13" :stroke-width="1.7" />
          </a>
        </div>
      </article>
    </div>

    <!-- 坦诚说明：Benchmark 的局限性（凹槽容器） -->
    <aside class="hms-limits" aria-labelledby="hms-limits-title">
      <div class="hms-limits-head">
        <Info :size="16" :stroke-width="1.7" class="hms-limits-icon" aria-hidden="true" />
        <h3 id="hms-limits-title" class="hms-limits-title">关于 Benchmark 的局限性</h3>
      </div>

      <ul class="hms-limits-list">
        <li>
          <strong>离线冷启动不等于日常养成手感：</strong>评测关闭了个人词频学习、模糊音与云端联想，衡量的是模型底座能力；传统词库方案在长期养成的高频词和固定短语上依然很顺手。
        </li>
        <li>
          <strong>冷门专名与垂直术语边界：</strong>训练语料未覆盖的极冷门人名、内部代号或垂直专业词，纯神经底座仍不如超大型静态词库，建议按需叠加 <code>OLP</code> 词库或配合本地纠错学习。
        </li>
        <li>
          <strong>实测延迟随 CPU 微架构波动：</strong>图中数据在 AMD Ryzen 5 3500X（纯 AVX2、无 AVX-512/VNNI）上采集；更新架构或带 VNNI 的处理器会更快，高负载下多核调度延迟也会波动。
        </li>
        <li>
          <strong>标准音节评测与实时输入链路：</strong>评测直接输入规范音节串，衡量的是模型底座的解码能力；实际打字还会经过按键状态机与实时音节切分。日常全拼与双拼输入已流畅可用，少数复杂全拼切分等边界情况仍在持续打磨（遇歧义可直接按 <code>Tab</code> 切换或用 <code>'</code> 分隔）。
        </li>
      </ul>
    </aside>
  </div>
</template>

<style scoped>
.hms-root {
  display: flex;
  flex-direction: column;
  gap: 16px;
}

/* Flash vs Pro 双档选型卡 */
.hms-tiers-grid {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 16px;
}

@media (max-width: 780px) {
  .hms-tiers-grid {
    grid-template-columns: minmax(0, 1fr);
  }
}

.hms-tier-card {
  display: flex;
  flex-direction: column;
  gap: 12px;
  padding: 20px 22px;
  border-radius: var(--otoha-radius-md);
  border: 1px solid var(--otoha-border);
  border-top-color: var(--otoha-border-elevation-top);
  border-bottom-color: var(--otoha-border-elevation-bottom);
  background-color: var(--otoha-surface);
  box-shadow: var(--otoha-shadow-card);
  min-width: 0;
}

.hms-tier-card.is-recommended {
  border-color: var(--otoha-accent-border);
}

.hms-tier-head {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 10px;
  flex-wrap: wrap;
}

.hms-tier-title-wrap {
  display: flex;
  align-items: baseline;
  gap: 8px;
  flex-wrap: wrap;
}

.hms-tier-name {
  margin: 0;
  font-size: 16px;
  font-weight: 650;
  letter-spacing: -0.015em;
  color: var(--vp-c-text-1);
}

.hms-tier-params {
  font-size: 12px;
  color: var(--vp-c-text-3);
  white-space: nowrap;
}

.hms-tier-sub {
  margin: 0;
  font-size: 13.5px;
  line-height: 1.55;
  color: var(--vp-c-text-2);
}

.hms-tier-stats {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: 10px;
  margin: 0;
  padding: 12px 14px;
  border-radius: var(--otoha-radius-sm);
  border: 1px solid var(--otoha-border-subtle);
  background-color: var(--otoha-surface-subtle);
}

.hms-tier-stats > div {
  min-width: 0;
}

.hms-tier-stats dt {
  font-size: 11.5px;
  color: var(--vp-c-text-3);
  margin-bottom: 2px;
  white-space: nowrap;
}

.hms-tier-stats dd {
  margin: 0;
  font-size: 15px;
  font-weight: 650;
  color: var(--vp-c-text-1);
  line-height: 1.35;
}

.hms-stat-alt {
  display: block;
  margin-top: 2px;
  font-size: 11px;
  font-weight: 500;
  color: var(--vp-c-text-3);
  white-space: nowrap;
}

@media (max-width: 460px) {
  .hms-tier-stats {
    padding: 10px 12px;
    gap: 8px;
  }

  .hms-tier-stats dd {
    font-size: 13.5px;
  }
}

.hms-tier-foot {
  margin-top: auto;
  display: flex;
  align-items: flex-end;
  justify-content: space-between;
  gap: 12px;
  flex-wrap: wrap;
}

.hms-tier-audience {
  margin: 0;
  font-size: 12.5px;
  line-height: 1.55;
  color: var(--vp-c-text-3);
  flex: 1 1 200px;
}

.hms-tier-link {
  display: inline-flex;
  align-items: center;
  gap: 4px;
  font-size: 13px;
  font-weight: 600;
  color: var(--otoha-accent-text);
  text-decoration: none;
  white-space: nowrap;
  flex-shrink: 0;
  transition: color 140ms var(--otoha-ease-fluent);
}

.hms-tier-link:hover {
  text-decoration: underline;
  text-underline-offset: 4px;
}

.hms-tier-link :deep(svg) {
  transition: transform 150ms var(--otoha-ease-fluent);
}

.hms-tier-link:hover :deep(svg) {
  transform: translateX(2px);
}

/* 凹槽信息块：关于 Benchmark 的局限性 */
.hms-limits {
  padding: 16px 20px;
  border-radius: var(--otoha-radius-md);
  border: 1px solid var(--otoha-border-subtle);
  background-color: var(--otoha-surface-subtle);
}

.hms-limits-head {
  display: flex;
  align-items: center;
  gap: 7px;
  margin-bottom: 10px;
}

.hms-limits-icon {
  color: var(--otoha-accent-text);
  flex-shrink: 0;
}

.hms-limits-title {
  margin: 0;
  font-size: 13.5px;
  font-weight: 650;
  color: var(--vp-c-text-1);
}

.hms-limits-list {
  margin: 0;
  padding-left: 18px;
  display: flex;
  flex-direction: column;
  gap: 6px;
  font-size: 13px;
  line-height: 1.62;
  color: var(--vp-c-text-2);
}

.hms-limits-list strong {
  color: var(--vp-c-text-1);
  font-weight: 600;
}

.hms-limits-list code {
  font-family: var(--vp-font-family-mono);
  font-size: 0.92em;
  padding: 0.08rem 0.32rem;
  border-radius: var(--otoha-radius-xs);
  border: 1px solid var(--otoha-border-subtle);
  background-color: var(--otoha-surface);
  color: var(--otoha-accent-text);
}

@media (prefers-reduced-motion: reduce) {
  .hms-tier-link,
  .hms-tier-link :deep(svg) {
    transition: none;
  }
}
</style>
