<script setup lang="ts">
/**
 * 跨平台维护状态台账与社区认领入口（供 /guide/platform-support 使用）。
 * 许可证：GPL-3.0-or-later
 */

import { ArrowRight, ArrowUpRight } from "lucide-vue-next";
import {
  buildMaintainerIssueUrl,
  PLATFORM_TIERS,
  SHARED_CORE_ADVANTAGE,
} from "../../../data/platforms";

function isExternal(href: string): boolean {
  return href.startsWith("http://") || href.startsWith("https://");
}
</script>

<template>
  <div class="ledger-root">
    <p class="ledger-shared">
      {{ SHARED_CORE_ADVANTAGE }}
    </p>

    <div class="ledger-list">
      <article
        v-for="tier in PLATFORM_TIERS"
        :key="tier.id"
        class="ledger-row"
        :class="`is-${tier.id}`"
      >
        <!-- 列 1：平台名 + 语义状态胶囊 + 技术栈 -->
        <div class="ledger-col-name">
          <div class="ledger-name-line">
            <h3 class="ledger-title">{{ tier.name }}</h3>
            <span class="ledger-tier otoha-num" :class="`is-${tier.id}`">
              <span v-if="tier.id === 'linux'" class="ledger-tier-dot" aria-hidden="true" />
              <span>{{ tier.statusTag }}</span>
            </span>
          </div>
          <p class="ledger-stack otoha-num">{{ tier.frontendStack }}</p>
        </div>

        <!-- 列 2：边界说明与要点 -->
        <div class="ledger-col-desc">
          <p class="ledger-summary">{{ tier.summary }}</p>
          <p class="ledger-guarantee">{{ tier.guarantee }}</p>
          <p v-if="tier.recruitingSkills?.length" class="ledger-skills">
            需要熟悉：{{ tier.recruitingSkills.join(" / ") }}
          </p>
        </div>

        <!-- 列 3：明确可执行入口 -->
        <div class="ledger-col-actions">
          <a
            v-if="tier.recruiting && tier.id !== 'linux'"
            :href="buildMaintainerIssueUrl(tier.id)"
            class="ledger-action is-recruit"
            :class="`is-${tier.id}`"
            target="_blank"
            rel="noopener noreferrer"
          >
            <span>{{ tier.recruitingCta }}</span>
            <ArrowUpRight :size="14" :stroke-width="1.7" />
          </a>

          <a
            :href="tier.primaryActionHref"
            class="ledger-action"
            :class="tier.id === 'linux' ? 'is-primary' : 'is-secondary'"
            :target="isExternal(tier.primaryActionHref) ? '_blank' : undefined"
            :rel="isExternal(tier.primaryActionHref) ? 'noopener noreferrer' : undefined"
          >
            <span>{{ tier.primaryActionLabel }}</span>
            <ArrowUpRight
              v-if="isExternal(tier.primaryActionHref)"
              :size="14"
              :stroke-width="1.7"
            />
            <ArrowRight v-else :size="14" :stroke-width="1.7" />
          </a>
        </div>
      </article>
    </div>
  </div>
</template>

<style scoped>
.ledger-root {
  display: flex;
  flex-direction: column;
  gap: 16px;
  min-width: 0;
}

/* 共享内核凹槽说明条 */
.ledger-shared {
  margin: 0 !important;
  padding: 13px 16px;
  border-radius: var(--otoha-radius-md);
  border: 1px solid var(--otoha-border-subtle);
  background-color: var(--otoha-surface-subtle);
  font-size: 13.5px;
  line-height: 1.65;
  color: var(--vp-c-text-2);
  max-width: none !important;
}

.ledger-list {
  display: flex;
  flex-direction: column;
  gap: 12px;
}

/* CLI Proxy API × Magpie 控制面资源卡片 */
.ledger-row {
  display: grid;
  grid-template-columns: minmax(210px, 0.9fr) minmax(0, 1.6fr) auto;
  gap: 20px;
  align-items: start;
  padding: 20px;
  border-radius: var(--otoha-radius-lg);
  border: 1px solid var(--otoha-border);
  border-top-color: var(--otoha-border-elevation-top);
  border-bottom-color: var(--otoha-border-elevation-bottom);
  background-color: var(--otoha-surface);
  box-shadow: var(--otoha-shadow-card);
  min-width: 0;
  transition:
    border-color 180ms var(--otoha-ease-fluent),
    box-shadow 180ms var(--otoha-ease-fluent),
    transform 180ms var(--otoha-ease-fluent);
}

.ledger-row:hover {
  border-color: var(--otoha-border-strong);
  box-shadow: var(--otoha-shadow-card-hover);
  transform: translateY(-1px);
}

.ledger-row.is-linux {
  border-color: var(--otoha-accent-border);
  box-shadow: var(--otoha-shadow-card), inset 3px 0 0 var(--otoha-accent);
}

.ledger-row.is-linux:hover {
  box-shadow: var(--otoha-shadow-card-hover), inset 3px 0 0 var(--otoha-accent);
}

@media (max-width: 860px) {
  .ledger-row {
    grid-template-columns: 1fr;
    gap: 12px;
    padding: 18px 16px;
  }
}

.ledger-col-name {
  display: flex;
  flex-direction: column;
  gap: 6px;
  min-width: 0;
}

.ledger-name-line {
  display: flex;
  align-items: center;
  gap: 8px;
  flex-wrap: wrap;
}

.ledger-title {
  margin: 0 !important;
  font-size: 16.5px !important;
  font-weight: 650;
  letter-spacing: -0.015em;
  color: var(--vp-c-text-1);
}

/* 克制语义状态胶囊 */
.ledger-tier {
  display: inline-flex;
  align-items: center;
  gap: 5px;
  padding: 2px 9px;
  border-radius: 999px;
  font-size: 11.5px;
  font-weight: 600;
  line-height: 1.45;
  border: 1px solid transparent;
  white-space: nowrap;
}

.ledger-tier-dot {
  width: 6px;
  height: 6px;
  border-radius: 999px;
  background-color: var(--otoha-signal);
}

.ledger-tier.is-linux {
  color: var(--otoha-signal-text);
  background-color: var(--otoha-signal-soft);
  border-color: color-mix(in srgb, var(--otoha-signal) 28%, transparent);
}

.ledger-tier.is-windows {
  color: var(--otoha-warning);
  background-color: var(--otoha-warning-soft);
  border-color: var(--otoha-warning-border);
}

.ledger-tier.is-macos {
  color: var(--vp-c-text-2);
  background-color: var(--otoha-surface-subtle);
  border-color: var(--otoha-border);
}

.ledger-stack {
  margin: 0 !important;
  font-size: 12px;
  line-height: 1.5;
  color: var(--vp-c-text-3);
  word-break: break-word;
}

.ledger-col-desc {
  display: flex;
  flex-direction: column;
  gap: 7px;
  min-width: 0;
}

.ledger-summary {
  margin: 0 !important;
  font-size: 14px;
  line-height: 1.65;
  color: var(--vp-c-text-1);
  max-width: 62ch;
}

.ledger-guarantee {
  margin: 0 !important;
  font-size: 13px;
  line-height: 1.6;
  color: var(--vp-c-text-2);
  max-width: 62ch;
}

/* 凹槽技能要求条 */
.ledger-skills {
  margin: 2px 0 0 !important;
  padding: 6px 10px;
  border-radius: var(--otoha-radius-sm);
  border: 1px solid var(--otoha-border-subtle);
  background-color: var(--otoha-surface-subtle);
  font-size: 12.2px;
  line-height: 1.55;
  color: var(--vp-c-text-2);
  max-width: 62ch;
}

.ledger-col-actions {
  display: flex;
  flex-direction: column;
  align-items: flex-end;
  gap: 8px;
  min-width: 156px;
}

@media (max-width: 860px) {
  .ledger-col-actions {
    flex-direction: row;
    align-items: center;
    flex-wrap: wrap;
    min-width: 0;
    margin-top: 2px;
  }
}

.ledger-action {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 5px;
  font-size: 13px;
  font-weight: 600;
  text-decoration: none !important;
  white-space: nowrap;
  border-radius: var(--otoha-radius-sm);
  transition:
    color 150ms var(--otoha-ease-fluent),
    background-color 150ms var(--otoha-ease-fluent),
    border-color 150ms var(--otoha-ease-fluent),
    box-shadow 180ms var(--otoha-ease-fluent),
    transform 120ms var(--otoha-ease-fluent);
}

.ledger-action.is-primary {
  padding: 7px 14px;
  background-color: var(--otoha-accent-btn);
  color: var(--otoha-on-accent) !important;
  box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.16), 0 1px 2px rgba(0, 0, 0, 0.14);
}

.ledger-action.is-primary:hover {
  background-color: var(--otoha-accent-btn-hover);
}

.ledger-action.is-primary:active {
  transform: scale(0.975);
}

.ledger-action.is-recruit {
  padding: 6px 12px;
  border: 1px solid var(--otoha-border);
  border-top-color: var(--otoha-border-elevation-top);
  border-bottom-color: var(--otoha-border-elevation-bottom);
  background-color: var(--otoha-surface-elevated);
  color: var(--vp-c-text-1) !important;
  box-shadow: var(--otoha-shadow-card);
}

.ledger-action.is-recruit.is-windows {
  background-color: var(--otoha-warning-soft);
  border-color: var(--otoha-warning-border);
  color: var(--otoha-warning) !important;
  box-shadow: none;
}

.ledger-action.is-recruit:hover {
  border-color: var(--otoha-border-strong);
  box-shadow: var(--otoha-shadow-card-hover);
}

.ledger-action.is-recruit.is-windows:hover {
  border-color: var(--otoha-warning);
  box-shadow: none;
}

.ledger-action.is-recruit:active {
  transform: scale(0.98);
}

.ledger-action.is-secondary {
  color: var(--vp-c-text-2) !important;
  padding: 5px 8px;
}

.ledger-action.is-secondary:hover {
  background-color: var(--otoha-nav-hover);
  color: var(--otoha-accent-text) !important;
}

@media (prefers-reduced-motion: reduce) {
  .ledger-row,
  .ledger-action {
    transition-duration: 0.01ms !important;
  }
}
</style>
