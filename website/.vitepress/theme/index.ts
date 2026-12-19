/**
 * Otoha 官方文档站自定义主题入口：加载自托管字体、WinUI 3 / Fluent 2 样式体系与全局交互组件。
 * 许可证：GPL-3.0-or-later
 */

import "@fontsource-variable/geist";
import "@fontsource-variable/geist-mono";
import DefaultTheme from "vitepress/theme";
import type { Theme } from "vitepress";
import ArchitectureDiagram from "./components/ArchitectureDiagram.vue";
import BenchmarkComparison from "./components/BenchmarkComparison.vue";
import DownloadMatrix from "./components/DownloadMatrix.vue";
import HomeLanding from "./components/HomeLanding.vue";
import HomeMetricsStrip from "./components/HomeMetricsStrip.vue";
import ImeDemoWidget from "./components/ImeDemoWidget.vue";
import MermaidDiagram from "./components/MermaidDiagram.vue";
import ModelCatalogCards from "./components/ModelCatalogCards.vue";
import ParetoChart from "./components/ParetoChart.vue";
import PlatformSupportGrid from "./components/PlatformSupportGrid.vue";
import StudioShowcase from "./components/StudioShowcase.vue";
import "./style.css";

const theme: Theme = {
  extends: DefaultTheme,
  enhanceApp({ app, router }) {
    app.component("HomeLanding", HomeLanding);
    app.component("HomeMetricsStrip", HomeMetricsStrip);
    app.component("ImeDemoWidget", ImeDemoWidget);
    app.component("MermaidDiagram", MermaidDiagram);
    app.component("DownloadMatrix", DownloadMatrix);
    app.component("ModelCatalogCards", ModelCatalogCards);
    app.component("BenchmarkComparison", BenchmarkComparison);
    app.component("PlatformSupportGrid", PlatformSupportGrid);
    app.component("ParetoChart", ParetoChart);
    app.component("ArchitectureDiagram", ArchitectureDiagram);
    app.component("StudioShowcase", StudioShowcase);

    if (typeof window !== "undefined") {
      const prevAfterRouteChange = router.onAfterRouteChange;
      let lastPath = window.location.pathname;
      let useAltEnter = false;

      router.onAfterRouteChange = async (to) => {
        await prevAfterRouteChange?.(to);

        const nextUrl = new URL(to, window.location.origin);
        const pathChanged = nextUrl.pathname !== lastPath;
        lastPath = nextUrl.pathname;

        if (!pathChanged || nextUrl.hash) {
          return;
        }
        if (window.matchMedia("(prefers-reduced-motion: reduce)").matches) {
          return;
        }

        const docEl = document.querySelector<HTMLElement>(".VPDoc .vp-doc");
        if (!docEl) {
          return;
        }

        useAltEnter = !useAltEnter;
        docEl.classList.toggle("otoha-doc-enter-a", useAltEnter);
        docEl.classList.toggle("otoha-doc-enter-b", !useAltEnter);
      };
    }
  },
};

export default theme;
