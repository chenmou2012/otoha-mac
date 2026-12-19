<script setup lang="ts">
/**
 * Otoha Studio 桌面界面展示（3 个核心视图 + 随站点主题自动切换 Dark / Light 截图）：
 * 使用 Fluent 2 凹槽分段滑块与 ControlElevationBorder 展台呈现 v0.5.0 实拍界面。
 * 许可证：GPL-3.0-or-later
 */

import { ArrowRight } from "lucide-vue-next";
import { useData } from "vitepress";
import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch } from "vue";

interface StudioView {
  id: "models" | "schemes" | "preferences";
  label: string;
  alt: string;
  summary: string;
}

const VIEWS: StudioView[] = [
  {
    id: "models",
    label: "推理引擎",
    alt: "Otoha Studio 推理引擎页面：热切换 Flash / Pro 模型、管理 SAE 补丁与 OLP / ORP 扩展包",
    summary:
      "在 Flash 与 Pro 间热切换或回滚，管理按模型绑定的 SAE 特征补丁，以及按需挂载的 OLP 词库与 ORP 规则包，无需重启输入法。",
  },
  {
    id: "schemes",
    label: "全拼与双拼",
    alt: "Otoha Studio 输入方案页面：内置全拼与 7 套双拼键位图及模糊音开关",
    summary:
      "内置全拼、小鹤、自然码、微软、搜狗、紫光、智能 ABC 与拼音加加，带键位图预览与软模糊音配置。",
  },
  {
    id: "preferences",
    label: "手感与隐私",
    alt: "Otoha Studio 手感与隐私设置页面：候选框外观、字号与无痕模式",
    summary:
      "调节候选数、候选框主题与字号、标点顶屏、Tab 轮换键与无痕隐私模式；关闭窗口即退出释放内存。",
  },
];

const { isDark } = useData();
const activeId = ref<StudioView["id"]>(VIEWS[0].id);

const activeView = computed<StudioView>(
  () => VIEWS.find((v) => v.id === activeId.value) ?? VIEWS[0],
);

const themeSuffix = computed<"dark" | "light">(() => (isDark.value ? "dark" : "light"));

const activeImageSrc = computed<string>(
  () => `/assets/screenshots/studio-${activeView.value.id}-${themeSuffix.value}.png`,
);

const activeImageKey = computed<string>(
  () => `${activeView.value.id}-${themeSuffix.value}`,
);

const trackRef = ref<HTMLElement | null>(null);
const btnRefs = new Map<string, HTMLButtonElement>();
const thumbRect = ref({ left: 0, top: 0, width: 0, height: 0 });
const thumbVisible = ref(false);
const thumbAnimate = ref(false);
let resizeObserver: ResizeObserver | null = null;

function setTabRef(id: string, el: unknown) {
  if (el instanceof HTMLButtonElement) {
    btnRefs.set(id, el);
  } else {
    btnRefs.delete(id);
  }
}

function syncThumb(animate = true) {
  const track = trackRef.value;
  const active = btnRefs.get(activeId.value);
  if (!track || !active) {
    thumbVisible.value = false;
    return;
  }
  if (!animate) thumbAnimate.value = false;
  thumbRect.value = {
    left: active.offsetLeft,
    top: active.offsetTop,
    width: active.offsetWidth,
    height: active.offsetHeight,
  };
  thumbVisible.value = true;
  if (!animate) {
    requestAnimationFrame(() => {
      thumbAnimate.value = true;
    });
  } else {
    thumbAnimate.value = true;
  }
}

onMounted(() => {
  void nextTick(() => syncThumb(false));
  if (typeof ResizeObserver !== "undefined" && trackRef.value) {
    resizeObserver = new ResizeObserver(() => syncThumb(false));
    resizeObserver.observe(trackRef.value);
  }
  if (typeof document !== "undefined" && "fonts" in document) {
    void document.fonts.ready.then(() => syncThumb(false));
  }
});

onBeforeUnmount(() => {
  resizeObserver?.disconnect();
});

watch(activeId, () => {
  void nextTick(() => syncThumb(true));
});
</script>

<template>
  <div class="studio-root">
    <div class="studio-bar">
      <div
        ref="trackRef"
        class="studio-tabs"
        role="tablist"
        aria-label="Otoha Studio 界面切换"
      >
        <span
          v-show="thumbVisible"
          aria-hidden="true"
          class="studio-tab-thumb"
          :class="{ 'is-animated': thumbAnimate }"
          :style="{
            width: `${thumbRect.width}px`,
            height: `${thumbRect.height}px`,
            transform: `translate3d(${thumbRect.left}px, ${thumbRect.top}px, 0)`,
          }"
        />
        <button
          v-for="view in VIEWS"
          :key="view.id"
          :ref="(el) => setTabRef(view.id, el)"
          type="button"
          role="tab"
          :aria-selected="activeId === view.id"
          class="studio-tab"
          :class="{ 'is-active': activeId === view.id }"
          @click="activeId = view.id"
        >
          {{ view.label }}
        </button>
      </div>

      <a href="/guide/studio-and-models" class="studio-more">
        <span>Studio 使用指南</span>
        <ArrowRight :size="14" :stroke-width="1.7" />
      </a>
    </div>

    <div class="studio-stage">
      <Transition name="studio-stage-swap" mode="out-in">
        <img
          :key="activeImageKey"
          :src="activeImageSrc"
          :alt="activeView.alt"
          class="studio-img"
        />
      </Transition>
    </div>

    <Transition name="studio-caption-swap" mode="out-in">
      <p :key="activeView.id" class="studio-summary">{{ activeView.summary }}</p>
    </Transition>
  </div>
</template>

<style scoped>
.studio-root {
  display: flex;
  flex-direction: column;
  gap: 16px;
}

.studio-bar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 16px;
  flex-wrap: wrap;
}

/* Fluent 2 凹槽分段选择器 + 物理平滑跟随滑块 */
.studio-tabs {
  position: relative;
  display: inline-flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 2px;
  padding: 3px;
  border-radius: var(--otoha-radius-md);
  border: 1px solid var(--otoha-border);
  background-color: var(--otoha-surface-subtle);
  max-width: 100%;
}

.studio-tab-thumb {
  position: absolute;
  top: 0;
  left: 0;
  border-radius: calc(var(--otoha-radius-sm) - 0.5px);
  background-color: var(--otoha-surface-elevated);
  box-shadow: var(--otoha-shadow-segment);
  pointer-events: none;
  z-index: 0;
}

.studio-tab-thumb.is-animated {
  transition:
    transform 220ms var(--otoha-ease),
    width 220ms var(--otoha-ease),
    height 220ms var(--otoha-ease);
}

.studio-tab {
  position: relative;
  z-index: 1;
  padding: 5px 12px;
  border-radius: calc(var(--otoha-radius-sm) - 0.5px);
  border: none;
  background: transparent;
  color: var(--vp-c-text-2);
  font-size: 13px;
  font-weight: 500;
  line-height: 1.4;
  white-space: nowrap;
  cursor: pointer;
  transition: color 150ms var(--otoha-ease-fluent);
}

.studio-tab:hover {
  color: var(--vp-c-text-1);
}

.studio-tab.is-active {
  color: var(--vp-c-text-1);
  font-weight: 600;
}

.studio-more {
  display: inline-flex;
  align-items: center;
  gap: 5px;
  padding: 5px 8px;
  border-radius: var(--otoha-radius-sm);
  font-size: 13px;
  font-weight: 600;
  color: var(--otoha-accent-text);
  text-decoration: none;
  transition:
    background-color 140ms var(--otoha-ease-fluent),
    color 140ms var(--otoha-ease-fluent);
}

.studio-more:hover {
  background-color: var(--otoha-nav-hover);
  text-decoration: underline;
  text-underline-offset: 4px;
}

.studio-more :deep(svg) {
  transition: transform 150ms var(--otoha-ease-fluent);
}

.studio-more:hover :deep(svg) {
  transform: translateX(2px);
}

.studio-stage {
  border-radius: var(--otoha-radius-lg);
  border: 1px solid var(--otoha-border);
  border-top-color: var(--otoha-border-elevation-top);
  border-bottom-color: var(--otoha-border-elevation-bottom);
  background-color: var(--otoha-surface);
  box-shadow: var(--otoha-shadow-panel);
  overflow: hidden;
}

.studio-img {
  display: block;
  width: 100%;
  height: auto;
}

.studio-summary {
  margin: 0 !important;
  font-size: 14px;
  line-height: 1.65;
  color: var(--vp-c-text-2);
  max-width: none;
}

/* Fluent 2 轻盈切换过渡 */
.studio-stage-swap-enter-active {
  transition:
    opacity 190ms var(--otoha-ease-fluent),
    transform 210ms var(--otoha-ease-fluent);
}

.studio-stage-swap-leave-active {
  transition:
    opacity 85ms var(--otoha-ease-exit),
    transform 85ms var(--otoha-ease-exit);
}

.studio-stage-swap-enter-from {
  opacity: 0;
  transform: translateY(6px);
}

.studio-stage-swap-leave-to {
  opacity: 0;
  transform: translateY(-3px);
}

.studio-caption-swap-enter-active {
  transition:
    opacity 180ms var(--otoha-ease-fluent),
    transform 180ms var(--otoha-ease-fluent);
}

.studio-caption-swap-leave-active {
  transition: opacity 80ms var(--otoha-ease-exit);
}

.studio-caption-swap-enter-from {
  opacity: 0;
  transform: translateY(4px);
}

.studio-caption-swap-leave-to {
  opacity: 0;
}

@media (prefers-reduced-motion: reduce) {
  .studio-tab-thumb.is-animated,
  .studio-tab,
  .studio-more,
  .studio-more :deep(svg),
  .studio-stage-swap-enter-active,
  .studio-stage-swap-leave-active,
  .studio-caption-swap-enter-active,
  .studio-caption-swap-leave-active {
    transition: none !important;
  }
}
</style>
