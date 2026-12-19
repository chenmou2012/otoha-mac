<script setup lang="ts">
import { onMounted, ref, watch } from "vue";
import { useData } from "vitepress";

const props = defineProps<{
  code: string;
}>();

const { isDark } = useData();
const svgHtml = ref("");
const errorText = ref("");
const decodedCode = ref("");

let renderSeq = 0;
const instanceUid = Math.random().toString(36).slice(2, 9);

function decodeSource(raw: string): string {
  try {
    return decodeURIComponent(raw);
  } catch {
    return raw;
  }
}

async function renderDiagram(): Promise<void> {
  if (typeof window === "undefined") {
    return;
  }
  const source = decodeSource(props.code).trim();
  decodedCode.value = source;
  if (!source) {
    svgHtml.value = "";
    return;
  }

  const currentSeq = ++renderSeq;
  try {
    const { default: mermaid } = await import("mermaid");
    const dark = isDark.value;
    mermaid.initialize({
      startOnLoad: false,
      securityLevel: "strict",
      theme: "base",
      flowchart: {
        useMaxWidth: true,
        curve: "basis",
        padding: 14,
      },
      themeVariables: dark
        ? {
            darkMode: true,
            background: "transparent",
            fontFamily:
              '"Geist Variable", "Noto Sans CJK SC", "PingFang SC", "Microsoft YaHei UI", sans-serif',
            fontSize: "13px",
            primaryColor: "#243033",
            primaryBorderColor: "#2dd4bf",
            primaryTextColor: "#eef2f6",
            secondaryColor: "#282a31",
            secondaryBorderColor: "#484d59",
            secondaryTextColor: "#dce2ea",
            tertiaryColor: "#1d1f24",
            tertiaryBorderColor: "#383c47",
            tertiaryTextColor: "#c5cdd8",
            lineColor: "#7c8899",
            textColor: "#e6ebf1",
            clusterBkg: "#1e2026",
            clusterBorder: "#3a3f4b",
            edgeLabelBackground: "#23262d",
          }
        : {
            darkMode: false,
            background: "transparent",
            fontFamily:
              '"Geist Variable", "Noto Sans CJK SC", "PingFang SC", "Microsoft YaHei UI", sans-serif',
            fontSize: "13px",
            primaryColor: "#edf8f7",
            primaryBorderColor: "#0f766e",
            primaryTextColor: "#172026",
            secondaryColor: "#f3f6f9",
            secondaryBorderColor: "#cbd4df",
            secondaryTextColor: "#24303a",
            tertiaryColor: "#f8fafc",
            tertiaryBorderColor: "#d6dde6",
            tertiaryTextColor: "#3b4754",
            lineColor: "#64748b",
            textColor: "#1f2933",
            clusterBkg: "#f5f7fa",
            clusterBorder: "#d2dae3",
            edgeLabelBackground: "#ffffff",
          },
    });

    const id = `otoha-mermaid-${instanceUid}-${currentSeq}`;
    const { svg } = await mermaid.render(id, source);
    if (currentSeq === renderSeq) {
      svgHtml.value = svg;
      errorText.value = "";
    }
  } catch (err) {
    if (currentSeq === renderSeq) {
      svgHtml.value = "";
      errorText.value = err instanceof Error ? err.message : String(err);
    }
  }
}

onMounted(() => {
  void renderDiagram();
});

watch([isDark, () => props.code], () => {
  void renderDiagram();
});
</script>

<template>
  <figure class="otoha-mermaid">
    <div v-if="svgHtml" class="otoha-mermaid__canvas" v-html="svgHtml" />
    <pre v-else class="otoha-mermaid__fallback"><code>{{ decodedCode }}</code></pre>
    <figcaption v-if="errorText" class="otoha-mermaid__err">
      Mermaid 渲染失败：{{ errorText }}
    </figcaption>
  </figure>
</template>

<style scoped>
.otoha-mermaid {
  margin: 1.25rem 0;
  padding: 1.25rem 1rem;
  border-radius: var(--otoha-radius-md);
  border: 1px solid var(--otoha-border);
  border-top-color: var(--otoha-border-elevation-top);
  border-bottom-color: var(--otoha-border-elevation-bottom);
  background-color: var(--otoha-surface);
  box-shadow: var(--otoha-shadow-card);
  overflow-x: auto;
}

.otoha-mermaid__canvas {
  display: flex;
  justify-content: center;
  min-width: 0;
}

.otoha-mermaid__canvas :deep(svg) {
  max-width: 100%;
  height: auto;
}

.otoha-mermaid__fallback {
  margin: 0;
  font-size: 13px;
  line-height: 1.6;
  overflow-x: auto;
  color: var(--vp-c-text-2);
}

.otoha-mermaid__err {
  margin-top: 0.75rem;
  font-size: 12px;
  color: var(--vp-c-danger-1);
}
</style>
