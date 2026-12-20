<script setup lang="ts">
/**
 * 1:1 复刻 OtohaBench v1.5.1（AMD Ryzen 5 3500X）出版级「斩杀线（支配区）」Pareto 交互图表：
 * - 完整复现单核 1T 多点 Pareto 支配区渐变填充、前沿虚线边界、144Hz/60Hz 单帧参考线、
 *   3T/4T 多核实测虚线菱形、内存视图包体积平方根外环与三行分组图例；
 * - 原生自适应深色 / 浅色主题，无白底贴片；
 * - 悬停或点击任意数据点（或图例项）可高亮该家族轨迹并弹出完整指标详情卡。
 *
 * 数据源自 website/data/benchmarks.json。
 * 许可证：GPL-3.0-or-later
 */

import { useData } from "vitepress";
import { computed, nextTick, onBeforeUnmount, onMounted, ref } from "vue";
import {
  benchmarks,
  type BenchmarkSystemEntry,
} from "../../../data/benchmarks";

const { isDark } = useData();

type ChartViewId = "real_ctx" | "composite" | "memory" | "ctx_disambig";

interface ViewSpec {
  id: ChartViewId;
  tabLabel: string;
  titleSub: string;
  subtitle: string;
  xLabel: string;
  yLabel: string;
  xMin: number;
  xMax: number;
  xTicks: number[];
  majorXTicks: number[];
  yMin: number;
  yMax: number;
  yTicks: number[];
  getX: (s: BenchmarkSystemEntry) => number;
  getY: (s: BenchmarkSystemEntry) => number;
  formatTickX: (v: number) => string;
  footerLines: string[];
}

const VIEWS: ViewSpec[] = [
  {
    id: "real_ctx",
    tabLabel: "真实前文六域续打",
    titleSub: "真实前文六域续打（P@1）与尾键延迟",
    subtitle:
      "评测基准：OtohaBench v1.5.1（冻结 2,938 题 · 真实前文六域续打 1,192 题，覆盖对话/新闻/技术/生活/医疗/百科）",
    xLabel: "尾键延迟 P50（毫秒，标准对数刻度 log10 · AMD Ryzen 5 3500X）",
    yLabel: "真实前文六域续打整句准确率（P@1）",
    xMin: 0.13,
    xMax: 210,
    xTicks: [0.2, 0.5, 1, 2, 5, 10, 20, 50, 100, 200],
    majorXTicks: [1, 10, 100],
    yMin: 46,
    yMax: 100.5,
    yTicks: [50, 60, 70, 80, 90, 95],
    getX: (s) => s.latP50Ms,
    getY: (s) => s.realCtxP1,
    formatTickX: (v) => `${v}ms`,
    footerLines: [
      "硬件与口径：全部数据在 AMD Ryzen 5 3500X（6 核 Zen 2，纯 AVX2 无 VNNI）上经 3 轮独立空载复测（三轮精度漂移 0.0000 pp，延迟取三轮均值；Otoha 采用哑音节预热前文，水杉 MSIME 同步预热上文）。",
      "同等并行与避嫌对照：圆点为严格单核 1T（浅蓝支配区严格以 Otoha 1T 前沿为界），菱形为多核 3T/4T；同步纳入水杉 8x448 3T（9.17 ms）与 4T+万象Gram 满配（69.37% / 10.07 ms）及青简知意 L12 3T（47.63 ms）。",
    ],
  },
  {
    id: "composite",
    tabLabel: "综合 × 延迟",
    titleSub: "加权综合准确率（P@1）与尾键延迟",
    subtitle:
      "评测基准：OtohaBench v1.5.1（冻结 2,938 题 · 35% 单句核心 / 35% 六域续打 / 20% 消歧 / 10% 抗干扰）",
    xLabel: "尾键延迟 P50（毫秒，标准对数刻度 log10 · AMD Ryzen 5 3500X）",
    yLabel: "加权综合整句准确率（P@1）",
    xMin: 0.13,
    xMax: 210,
    xTicks: [0.2, 0.5, 1, 2, 5, 10, 20, 50, 100, 200],
    majorXTicks: [1, 10, 100],
    yMin: 36,
    yMax: 97.0,
    yTicks: [40, 50, 60, 70, 80, 90],
    getX: (s) => s.latP50Ms,
    getY: (s) => s.compositeP1,
    formatTickX: (v) => `${v}ms`,
    footerLines: [
      "硬件与口径：AMD Ryzen 5 3500X 三轮空载均值；圆点统一绑定单核 1T，菱形为多核 3T/4T 对等（含水杉 8x448 3T 9.17 ms、4T+万象Gram 满配 69.37%@10.07 ms、青简知意 L12 3T 47.63 ms）。",
      "纯 AVX2 量化特性：无 VNNI 上 W4A8 较 W8 快约 1.8×；Pro 1215 W4Dec+I8 4T 仅 7.04 ms 达 89.77%，W8 4T 以 12.68 ms 推至 90.85%；零分隔符连续全拼下 Flash/Pro 仍达 88.13% / 90.38%。",
    ],
  },
  {
    id: "memory",
    tabLabel: "内存 / 包体积",
    titleSub: "加权综合准确率（P@1）与端侧峰值内存",
    subtitle:
      "评测基准：OtohaBench v1.5.1（冻结 2,938 题 · Linux 进程 VmHWM 峰值常驻内存与磁盘包体积对照）",
    xLabel: "推理峰值常驻内存 VmHWM（MiB，对数刻度 · 柔色光环面积对应磁盘体积）",
    yLabel: "加权综合整句准确率（P@1）",
    xMin: 20,
    xMax: 920,
    xTicks: [25, 40, 60, 80, 100, 150, 200, 300, 500, 750],
    majorXTicks: [25, 100, 300, 750],
    yMin: 36,
    yMax: 96.5,
    yTicks: [40, 50, 60, 70, 80, 90],
    getX: (s) => s.peakRssMib,
    getY: (s) => s.compositeP1,
    formatTickX: (v) => `${v}M`,
    footerLines: [
      "内存口径：所有系统均于 AMD Ryzen 5 3500X 读取独立进程 /proc/<pid>/status VmHWM 峰值常驻内存（三轮最大值），包含词库与全部推理缓冲。",
      "Otoha V2 神经权重体积（OMP v2.0）：Flash 1217 W4+I4 31.0 MiB（83.0 MiB RSS）、W4Dec+I8 44.8 MiB（111.3 MiB RSS）；Pro 1215 W4Dec+I8 83.2 MiB（189.8 MiB RSS）、W8 110.4 MiB（250.5 MiB RSS）；水杉 8x448+万象Gram 满配峰值内存 727.3 MiB。",
    ],
  },
  {
    id: "ctx_disambig",
    tabLabel: "上下文消歧",
    titleSub: "反事实上下文消歧（P@1）与尾键延迟",
    subtitle:
      "同一拼音串配对两组语义相反前文的最小对翻转评测（含 146 对反事实最小对）；传统词库与无上下文模型无法随前文翻转",
    xLabel: "尾键延迟 P50（毫秒，标准对数刻度 log10 · AMD Ryzen 5 3500X）",
    yLabel: "反事实上下文消歧准确率（P@1）",
    xMin: 0.13,
    xMax: 210,
    xTicks: [0.2, 0.5, 1, 2, 5, 10, 20, 50, 100, 200],
    majorXTicks: [1, 10, 100],
    yMin: 46,
    yMax: 98.5,
    yTicks: [50, 60, 70, 80, 90, 95],
    getX: (s) => s.latP50Ms,
    getY: (s) => s.ctxDisambigP1,
    formatTickX: (v) => `${v}ms`,
    footerLines: [
      "反事实消歧口径：同一拼音在相反语境下检验首候选能否准确翻转；Flash 1217 W4Dec+I8 仅用 2.79 ms（3T）达 90.52%（双翻 75.34%）；Pro 1215 W4Dec+I8 达 90.31%（双翻 77.40%）、W8 达 91.55%（双翻 78.77%）。",
      "公平注记：青简+知意 L12 在 3T 耗时 47.63 ms（1T 99.96 ms）、双翻 43.15%；水杉 MSIME 双翻 0% 源自其上游 ordering.rs 对词典直出命中豁免神经重排的产品设计；Rime librime C API 不支持注入外部上文。",
    ],
  },
];

const SVG_W = 1032;
const SVG_H = 584;
const PLOT = { left: 62, right: 1008, top: 44, bottom: 528 };
const PLOT_W = PLOT.right - PLOT.left;
const PLOT_H = PLOT.bottom - PLOT.top;

const activeViewId = ref<ChartViewId>("real_ctx");
const hoveredId = ref<string | null>(null);
const pinnedId = ref<string | null>(null);
const hoveredFamily = ref<string | null>(null);

const tabsTrackRef = ref<HTMLElement | null>(null);
const tabRefs = ref<Partial<Record<ChartViewId, HTMLButtonElement>>>({});
const indicatorReady = ref(false);
const indicatorStyle = ref<Record<string, string>>({});
let tabsObserver: ResizeObserver | null = null;

function setTabRef(id: ChartViewId, el: unknown) {
  if (el instanceof HTMLButtonElement) {
    tabRefs.value[id] = el;
  }
}

function updateTabIndicator() {
  const activeEl = tabRefs.value[activeViewId.value];
  const trackEl = tabsTrackRef.value;
  if (!activeEl || !trackEl) return;
  indicatorStyle.value = {
    width: `${activeEl.offsetWidth}px`,
    height: `${activeEl.offsetHeight}px`,
    transform: `translate3d(${activeEl.offsetLeft}px, ${activeEl.offsetTop}px, 0)`,
  };
  indicatorReady.value = true;
}

onMounted(() => {
  nextTick(() => {
    updateTabIndicator();
    if (typeof ResizeObserver !== "undefined" && tabsTrackRef.value) {
      tabsObserver = new ResizeObserver(() => updateTabIndicator());
      tabsObserver.observe(tabsTrackRef.value);
    }
    if (typeof document !== "undefined" && "fonts" in document) {
      document.fonts.ready.then(() => updateTabIndicator()).catch(() => {});
    }
  });
});

onBeforeUnmount(() => {
  tabsObserver?.disconnect();
  tabsObserver = null;
});

const activeView = computed<ViewSpec>(
  () => VIEWS.find((v) => v.id === activeViewId.value) ?? VIEWS[0],
);

const systemMap = computed<Map<string, BenchmarkSystemEntry>>(() => {
  const m = new Map<string, BenchmarkSystemEntry>();
  for (const s of benchmarks.systems) m.set(s.id, s);
  return m;
});

/** 深浅双主题出版级配色：全部绑定至 CSS 变量，切换主题无延迟且无遗留旧色 */
const palette = {
  pro_1t: "var(--series-pro-1t)",
  v2_1t: "var(--series-v2-1t)",
  v2_4t: "var(--series-v2-4t)",
  msime: "var(--series-msime)",
  zhiyi: "var(--series-zhiyi)",
  rime: "var(--series-rime)",
  tb_rerank: "var(--series-tb-rerank)",
  tb_b5: "var(--series-tb-b5)",
  domTop: "var(--dom-top)",
  domBot: "var(--dom-bot)",
  domStroke: "var(--dom-stroke)",
  gridMajor: "var(--otoha-border)",
  gridMinor: "var(--otoha-border-subtle)",
  axis: "var(--otoha-border-strong)",
  tick: "var(--vp-c-text-3)",
  axisTitle: "var(--vp-c-text-2)",
  halo: "var(--otoha-surface-subtle)",
  markerStroke: "var(--otoha-surface-subtle)",
  frame144: "var(--otoha-accent-text)",
  frame60: "var(--otoha-warning)",
};

function colorForSystem(id: string): string {
  const p = palette;
  if (id.startsWith("otoha-v2-pro") && id.includes("-1t-")) return p.pro_1t;
  if (id.startsWith("otoha-v2-") && id.includes("-1t-")) return p.v2_1t;
  if (id.startsWith("otoha-v2-")) return p.v2_4t;
  if (id.startsWith("msime")) return p.msime;
  if (id.startsWith("qingjian-zhiyi") || id === "qingjian-dict-pure") return p.zhiyi;
  if (id === "qingjian-tongbian-rerank") return p.tb_rerank;
  if (id === "qingjian-tongbian") return p.tb_b5;
  return p.rime;
}

function legendGroupForSystem(id: string): string {
  if (id.startsWith("otoha-v2-") && id.includes("-1t-")) return "otoha_1t";
  if (id.startsWith("otoha-v2-")) return "otoha_mt";
  if (id.startsWith("msime")) return "msime";
  if (id.startsWith("qingjian-zhiyi") || id === "qingjian-dict-pure") return "zhiyi";
  if (id.startsWith("qingjian-tongbian")) return "tongbian";
  return "rime";
}

function mapX(val: number): number {
  const v = activeView.value;
  const clamped = Math.max(v.xMin, Math.min(v.xMax, val));
  const ratio =
    (Math.log10(clamped) - Math.log10(v.xMin)) /
    (Math.log10(v.xMax) - Math.log10(v.xMin));
  return PLOT.left + ratio * PLOT_W;
}

function mapY(val: number): number {
  const v = activeView.value;
  const clamped = Math.max(v.yMin, Math.min(v.yMax, val));
  const ratio = (clamped - v.yMin) / (v.yMax - v.yMin);
  return PLOT.bottom - ratio * PLOT_H;
}

function starPoints(cx: number, cy: number, outerR = 7.6, innerR = 3.3): string {
  const pts: string[] = [];
  for (let i = 0; i < 10; i += 1) {
    const r = i % 2 === 0 ? outerR : innerR;
    const angle = (-90 + i * 36) * (Math.PI / 180);
    pts.push(`${(cx + r * Math.cos(angle)).toFixed(2)},${(cy + r * Math.sin(angle)).toFixed(2)}`);
  }
  return pts.join(" ");
}

function diamondPoints(cx: number, cy: number, r = 6.0): string {
  return `${cx.toFixed(2)},${(cy - r).toFixed(2)} ${(cx + r).toFixed(2)},${cy.toFixed(2)} ${cx.toFixed(2)},${(cy + r).toFixed(2)} ${(cx - r).toFixed(2)},${cy.toFixed(2)}`;
}

function packageHaloRadius(mib: number): number {
  return Math.min(26, Math.max(7.0, 3.8 + 0.95 * Math.sqrt(mib)));
}

interface CoordPoint {
  sys: BenchmarkSystemEntry;
  cx: number;
  cy: number;
  color: string;
  group: string;
  shape: "circle_hero" | "diamond_hero" | "diamond_comp" | "star" | "circle";
  haloR: number;
}

/** 按当前视图返回 Otoha V2 1T / MT 展示节点列表 */
function otohaFrontierIds(vid: ChartViewId): { oneT: string[]; multiT: string[] } {
  if (vid === "memory") {
    return {
      oneT: [
        "otoha-v2-flash-1217-w4i4-1t-b3",
        "otoha-v2-flash-1217-w4dec-i8-1t-b3",
        "otoha-v2-flash-1217-w8-1t-b3",
        "otoha-v2-pro-w4i4-1t-b3",
        "otoha-v2-pro-w4i8-1t-b3",
        "otoha-v2-pro-w8-1t-b3",
      ],
      multiT: [],
    };
  }
  if (vid === "real_ctx") {
    return {
      oneT: [
        "otoha-v2-flash-1217-w4dec-i8-1t-b3",
        "otoha-v2-flash-1217-w8-1t-b3",
        "otoha-v2-pro-w4i8-1t-b3",
        "otoha-v2-pro-w8-1t-b3",
      ],
      multiT: [
        "otoha-v2-flash-1217-w4dec-i8-3t-b3",
        "otoha-v2-flash-1217-w8-4t-b3",
        "otoha-v2-pro-w4i8-4t-b3",
        "otoha-v2-pro-w8-4t-b3",
      ],
    };
  }
  return {
    oneT: [
      "otoha-v2-flash-1217-w4dec-i8-1t-b3",
      "otoha-v2-flash-1217-w8-1t-b3",
      "otoha-v2-pro-w4i8-1t-b3",
      "otoha-v2-pro-w8-1t-b3",
    ],
    multiT: [
      "otoha-v2-flash-1217-w4dec-i8-3t-b3",
      "otoha-v2-flash-1217-w8-4t-b3",
      "otoha-v2-pro-w4i8-4t-b3",
      "otoha-v2-pro-w8-4t-b3",
    ],
  };
}

const points = computed<CoordPoint[]>(() => {
  const v = activeView.value;
  const { oneT, multiT } = otohaFrontierIds(v.id);
  const compOrder: string[] = [
    "rime-luna-pinyin-simp",
    "rime-frost-no-gram",
    "rime-frost-wanxiang-gram",
    "rime-wanxiang-gram",
    "msime-engine-pure",
    "msime-onnx-6x256",
    "msime-onnx-8x448",
    ...(v.id !== "memory" ? ["msime-onnx-8x448-3t"] : []),
    "msime-onnx-8x448-4t-gram",
    "qingjian-dict-pure",
    "qingjian-zhiyi-feather",
    "qingjian-zhiyi-l12",
    ...(v.id !== "memory" ? ["qingjian-zhiyi-feather-3t", "qingjian-zhiyi-l12-3t"] : []),
    "qingjian-tongbian-rerank",
    "qingjian-tongbian",
  ];
  const order = [...compOrder, ...multiT, ...oneT];
  const oneTSet = new Set(oneT);
  const multiTSet = new Set(multiT);
  const compMtSet = new Set([
    "msime-onnx-8x448-3t",
    "msime-onnx-8x448-4t-gram",
    "qingjian-zhiyi-feather-3t",
    "qingjian-zhiyi-l12-3t",
  ]);

  const out: CoordPoint[] = [];
  for (const id of order) {
    const sys = systemMap.value.get(id);
    if (!sys) continue;
    let shape: CoordPoint["shape"] = "circle";
    if (oneTSet.has(id)) {
      shape = "circle_hero";
    } else if (multiTSet.has(id)) {
      shape = "diamond_hero";
    } else if (compMtSet.has(id)) {
      shape = "diamond_comp";
    } else if (id === "qingjian-tongbian-rerank" || id === "qingjian-tongbian") {
      shape = "star";
    }
    out.push({
      sys,
      cx: mapX(v.getX(sys)),
      cy: mapY(v.getY(sys)),
      color: colorForSystem(id),
      group: legendGroupForSystem(id),
      shape,
      haloR: packageHaloRadius(sys.packageMib),
    });
  }
  return out;
});

const pointMap = computed<Map<string, CoordPoint>>(() => {
  const m = new Map<string, CoordPoint>();
  for (const pt of points.value) m.set(pt.sys.id, pt);
  return m;
});

/** 严格以 Otoha V2 单核 1T 非支配前沿为界的「斩杀线支配区」 */
const dominationZone = computed(() => {
  const v = activeView.value;
  const { oneT } = otohaFrontierIds(v.id);
  const raw = oneT
    .map((id) => pointMap.value.get(id))
    .filter((p): p is CoordPoint => Boolean(p))
    .sort((a, b) => a.cx - b.cx || a.cy - b.cy);

  if (!raw.length) return null;

  const nd: CoordPoint[] = [];
  let bestCy = Infinity;
  for (const pt of raw) {
    if (pt.cy < bestCy) {
      nd.push(pt);
      bestCy = pt.cy;
    }
  }
  if (!nd.length) return null;

  const first = nd[0];
  const last = nd[nd.length - 1];
  const poly = [
    `${first.cx.toFixed(1)},${PLOT.bottom.toFixed(1)}`,
    ...nd.map((p) => `${p.cx.toFixed(1)},${p.cy.toFixed(1)}`),
    `${PLOT.right.toFixed(1)},${last.cy.toFixed(1)}`,
    `${PLOT.right.toFixed(1)},${PLOT.bottom.toFixed(1)}`,
  ].join(" ");

  return {
    polygon: poly,
    vLine: { x: first.cx, y1: PLOT.bottom, y2: first.cy },
    hLine: { x1: last.cx, x2: PLOT.right, y: last.cy },
  };
});

interface TrajectoryLine {
  id: string;
  group: string;
  d: string;
  color: string;
  width: number;
  dashed?: string;
  glow?: "1t" | "4t";
}

function buildPath(ids: string[]): string {
  const coords = ids
    .map((id) => pointMap.value.get(id))
    .filter((p): p is CoordPoint => Boolean(p));
  if (coords.length < 2) return "";
  return coords
    .map((p, i) => `${i === 0 ? "M" : "L"} ${p.cx.toFixed(1)} ${p.cy.toFixed(1)}`)
    .join(" ");
}

const trajectories = computed<TrajectoryLine[]>(() => {
  const p = palette;
  const v = activeView.value.id;
  const { oneT, multiT } = otohaFrontierIds(v);

  const lines: TrajectoryLine[] = [
    {
      id: "rime",
      group: "rime",
      d: buildPath([
        "rime-luna-pinyin-simp",
        "rime-frost-no-gram",
        "rime-frost-wanxiang-gram",
        "rime-wanxiang-gram",
      ]),
      color: p.rime,
      width: 1.65,
    },
    {
      id: "msime",
      group: "msime",
      d: buildPath(["msime-engine-pure", "msime-onnx-6x256", "msime-onnx-8x448"]),
      color: p.msime,
      width: 1.65,
    },
    ...(v !== "memory"
      ? [
          {
            id: "msime_mt",
            group: "msime",
            d: buildPath(["msime-onnx-8x448-3t", "msime-onnx-8x448-4t-gram"]),
            color: p.msime,
            width: 1.45,
            dashed: "4 3",
          },
        ]
      : [
          {
            id: "msime_gram",
            group: "msime",
            d: buildPath(["msime-onnx-8x448", "msime-onnx-8x448-4t-gram"]),
            color: p.msime,
            width: 1.45,
            dashed: "4 3",
          },
        ]),
    {
      id: "zhiyi",
      group: "zhiyi",
      d: buildPath(["qingjian-dict-pure", "qingjian-zhiyi-feather", "qingjian-zhiyi-l12"]),
      color: p.zhiyi,
      width: 1.65,
    },
    ...(v !== "memory"
      ? [
          {
            id: "zhiyi_mt",
            group: "zhiyi",
            d: buildPath(["qingjian-zhiyi-feather-3t", "qingjian-zhiyi-l12-3t"]),
            color: p.zhiyi,
            width: 1.45,
            dashed: "4 3",
          },
        ]
      : []),
  ];

  if (multiT.length >= 2) {
    lines.push({
      id: "otoha_mt",
      group: "otoha_mt",
      d: buildPath(multiT),
      color: p.v2_4t,
      width: 2.4,
      dashed: "5 3.5",
      glow: "4t",
    });
  }

  if (oneT.length >= 2) {
    lines.push({
      id: "otoha_1t",
      group: "otoha_1t",
      d: buildPath(oneT),
      color: p.v2_1t,
      width: 3.0,
      glow: "1t",
    });
  }

  return lines.filter((l) => Boolean(l.d));
});

interface TextAnnotation {
  key: string;
  group: string;
  x: number;
  y: number;
  anchor: "start" | "end" | "middle";
  text: string;
  color: string;
  size: number;
  weight: number;
}

/** 严格按四个视图逐点排布静态标签，确保零重叠与视觉主次分明 */
const annotations = computed<TextAnnotation[]>(() => {
  const pm = pointMap.value;
  const vid = activeView.value.id;
  const getY = activeView.value.getY;
  const out: TextAnnotation[] = [];

  const add = (
    id: string,
    dx: number,
    dy: number,
    anchor: "start" | "end" | "middle",
    text: string,
    size = 10.8,
    weight = 400,
    suffix = "",
  ) => {
    const pt = pm.get(id);
    if (!pt) return;
    out.push({
      key: `${id}-${suffix}`,
      group: pt.group,
      x: pt.cx + dx,
      y: pt.cy + dy,
      anchor,
      text,
      color: pt.color,
      size,
      weight,
    });
  };

  if (vid === "memory") {
    add("rime-luna-pinyin-simp", 10, 4, "start", "明月 (18M)", 10.7);
    add("rime-frost-no-gram", 12, 14, "start", "白霜 (72M)", 10.7);
    add("rime-frost-wanxiang-gram", -18, 22, "end", "白霜+LTS (413M)", 10.7);
    add("rime-wanxiang-gram", 0, 36, "middle", "万象 (437M)", 10.7);
    add("rime-wanxiang-gram", 0, 51, "middle", "Rime 统计词库", 12.0, 600, "fam");

    add("msime-engine-pure", 13, 12, "start", "水杉词图 (93M)", 10.7);
    add("msime-onnx-6x256", -15, -10, "end", "6x256 (101M)", 10.7);
    add("msime-onnx-8x448", 0, -21, "middle", "8x448 (123M)", 10.7);
    add("msime-onnx-8x448", 0, -36, "middle", "水杉 MSIME", 12.0, 600, "fam");
    add("msime-onnx-8x448-4t-gram", -12, -24, "end", "8x448+Gram (480M)", 10.6, 500);

    add("qingjian-dict-pure", -14, 5, "end", "青简词图 (122M)", 10.7);
    add("qingjian-zhiyi-feather", -16, -4, "end", "Feather (195M)", 10.7);
    add("qingjian-zhiyi-l12", 22, 13, "start", "L12 (235M)", 10.7);
    add("qingjian-zhiyi-l12", 22, -2, "start", "青简 + 知意", 12.0, 600, "fam");

    add("qingjian-tongbian-rerank", -16, 24, "middle", "含章·通变重排 (166M)", 11.0, 500);
    add("qingjian-tongbian", -12, -10, "end", "含章·通变 B5 (44M)", 11.0, 500);

    add("otoha-v2-flash-1217-w4i4-1t-b3", -12, -16, "end", "Flash 1217 W4+I4", 11.4, 700, "l1");
    add("otoha-v2-flash-1217-w4i4-1t-b3", -12, -1, "end", "83.0 MiB · 权重 31.0M · 88.3%", 11.0, 600, "l2");
    add("otoha-v2-flash-1217-w4dec-i8-1t-b3", -10, 22, "end", "Flash 1217 W4Dec+I8 · 111.3M · 88.7%", 11.1, 600);
    add("otoha-v2-pro-w4i4-1t-b3", -14, -14, "end", "Pro 1215 W4+I4 · 170.3M", 11.1, 600);
    add("otoha-v2-pro-w4i8-1t-b3", 14, 18, "start", "Pro 1215 W4Dec+I8 · 189.8M · 89.8%", 11.1, 600);
    add("otoha-v2-pro-w8-1t-b3", 14, -22, "start", "Otoha V2 Pro 1215 W8", 11.6, 700, "l1");
    add("otoha-v2-pro-w8-1t-b3", 14, -7, "start", "250.5 MiB · 权重 110.4M · 90.9%", 11.1, 600, "l2");
    return out;
  }

  // 竞品标签（按三个延迟视图精调防重叠，含 3T/4T 多核与满配菱形点）
  if (vid === "real_ctx") {
    add("rime-luna-pinyin-simp", 8, 5, "start", "明月");
    add("rime-frost-no-gram", -8, 4, "end", "白霜");
    add("rime-frost-wanxiang-gram", -8, -7, "end", "白霜+LTS");
    add("rime-frost-wanxiang-gram", -8, -22, "end", "Rime 统计词库", 12.2, 600, "fam");
    add("rime-wanxiang-gram", 8, 5, "start", "万象");

    add("msime-engine-pure", 8, 5, "start", "水杉词图");
    add("msime-onnx-6x256", -8, -7, "end", "6x256 1T");
    add("msime-onnx-8x448", 9, 5, "start", "8x448 1T");
    add("msime-onnx-8x448-3t", -10, 20, "end", "8x448 3T", 10.4);
    add("msime-onnx-8x448-4t-gram", 9, -8, "start", "8x448+Gram 4T", 10.6, 500);
    add("msime-onnx-8x448-4t-gram", 9, -23, "start", "水杉 MSIME", 12.2, 600, "fam");

    add("qingjian-dict-pure", 9, 4, "start", "青简词图");
    add("qingjian-zhiyi-feather", 9, 13, "start", "Feather 1T");
    add("qingjian-zhiyi-feather-3t", -8, 14, "end", "Feather 3T", 10.4);
    add("qingjian-zhiyi-l12", 9, -3, "start", "L12 1T");
    add("qingjian-zhiyi-l12-3t", -8, -8, "end", "L12 3T", 10.6, 500);
    add("qingjian-zhiyi-l12", 9, -18, "start", "青简 + 知意", 12.2, 600, "fam");

    add("qingjian-tongbian-rerank", 10, 14, "start", "含章·通变重排", 11.2, 500);
    add("qingjian-tongbian", -10, -8, "end", "含章·通变 B5", 11.2, 500);
  } else if (vid === "composite") {
    add("rime-luna-pinyin-simp", 8, 5, "start", "明月");
    add("rime-frost-no-gram", -8, 4, "end", "白霜");
    add("rime-frost-wanxiang-gram", -8, -7, "end", "白霜+LTS");
    add("rime-frost-wanxiang-gram", -8, -22, "end", "Rime 统计词库", 12.2, 600, "fam");
    add("rime-wanxiang-gram", 8, 5, "start", "万象");

    add("msime-engine-pure", 8, 5, "start", "水杉词图");
    add("msime-onnx-6x256", -8, -7, "end", "6x256 1T");
    add("msime-onnx-8x448", 9, 4, "start", "8x448 1T");
    add("msime-onnx-8x448-3t", -10, 20, "end", "8x448 3T", 10.4);
    add("msime-onnx-8x448-4t-gram", 9, -6, "start", "8x448+Gram 4T", 10.6, 500);
    add("msime-onnx-8x448-4t-gram", 9, -22, "start", "水杉 MSIME", 12.2, 600, "fam");

    add("qingjian-dict-pure", 9, 5, "start", "青简词图");
    add("qingjian-zhiyi-feather", 9, 13, "start", "Feather 1T");
    add("qingjian-zhiyi-feather-3t", -8, 14, "end", "Feather 3T", 10.4);
    add("qingjian-zhiyi-l12", 9, -2, "start", "L12 1T");
    add("qingjian-zhiyi-l12-3t", -8, -8, "end", "L12 3T", 10.6, 500);
    add("qingjian-zhiyi-l12", 9, -18, "start", "青简 + 知意", 12.2, 600, "fam");

    add("qingjian-tongbian-rerank", 10, -6, "start", "含章·通变重排", 11.2, 500);
    add("qingjian-tongbian", 10, 14, "start", "含章·通变 B5", 11.2, 500);
  } else {
    // ctx_disambig
    add("rime-luna-pinyin-simp", 0, 16, "middle", "明月");
    add("rime-frost-no-gram", -9, 13, "end", "白霜");
    add("rime-frost-wanxiang-gram", -6, -10, "end", "白霜+LTS");
    add("rime-frost-wanxiang-gram", -6, -25, "end", "Rime 统计词库", 12.2, 600, "fam");
    add("rime-wanxiang-gram", 9, 4, "start", "万象");

    add("msime-engine-pure", 9, 14, "start", "水杉词图");
    add("msime-onnx-6x256", -8, -8, "end", "6x256 1T");
    add("msime-onnx-8x448", 10, 5, "start", "8x448 1T");
    add("msime-onnx-8x448-3t", -10, 20, "end", "8x448 3T", 10.4);
    add("msime-onnx-8x448-4t-gram", 9, -8, "start", "8x448+Gram 4T", 10.6, 500);
    add("msime-onnx-8x448-4t-gram", 9, -23, "start", "水杉 MSIME", 12.2, 600, "fam");

    add("qingjian-dict-pure", 9, 12, "start", "青简词图");
    add("qingjian-zhiyi-feather", 10, 13, "start", "Feather 1T");
    add("qingjian-zhiyi-feather-3t", -8, 14, "end", "Feather 3T", 10.4);
    add("qingjian-zhiyi-l12", 10, -2, "start", "L12 1T");
    add("qingjian-zhiyi-l12-3t", -8, -8, "end", "L12 3T", 10.6, 500);
    add("qingjian-zhiyi-l12", 10, -18, "start", "青简 + 知意", 12.2, 600, "fam");

    add("qingjian-tongbian-rerank", 11, 5, "start", "含章·通变重排", 11.2, 500);
    add("qingjian-tongbian", -11, 5, "end", "含章·通变 B5", 11.2, 500);
  }

  // Otoha V2 主角标注（三大延迟视图通用防重叠排布）
  const isDisambig = vid === "ctx_disambig";
  const rFlashMt = pm.get("otoha-v2-flash-1217-w4dec-i8-3t-b3")?.sys;
  if (rFlashMt) {
    add("otoha-v2-flash-1217-w4dec-i8-3t-b3", -12, -16, "end", "Flash 1217 W4Dec+I8", 12.0, 700, "l1");
    add(
      "otoha-v2-flash-1217-w4dec-i8-3t-b3",
      -12,
      -1,
      "end",
      `3T 默认 · ${rFlashMt.latP50Ms.toFixed(2)}ms · ${getY(rFlashMt).toFixed(1)}%`,
      11.4,
      600,
      "l2",
    );
  }
  const rFlash1t = pm.get("otoha-v2-flash-1217-w4dec-i8-1t-b3")?.sys;
  if (rFlash1t) {
    add(
      "otoha-v2-flash-1217-w4dec-i8-1t-b3",
      -8,
      24,
      "end",
      `Flash W4Dec+I8 1T · ${rFlash1t.latP50Ms.toFixed(2)}ms`,
      11.1,
      600,
    );
  }
  const rFlashW8_1t = pm.get("otoha-v2-flash-1217-w8-1t-b3")?.sys;
  if (rFlashW8_1t) {
    add(
      "otoha-v2-flash-1217-w8-1t-b3",
      0,
      36,
      "middle",
      `Flash W8 1T · ${rFlashW8_1t.latP50Ms.toFixed(2)}ms`,
      11.1,
      600,
    );
  }

  const proW4MtId = "otoha-v2-pro-w4i8-4t-b3";
  const proW41tId = "otoha-v2-pro-w4i8-1t-b3";
  const proW4Tag = "W4+I8";

  const rPmt = pm.get(proW4MtId)?.sys;
  if (rPmt) {
    const pDx = isDisambig ? 6 : -16;
    const pDy1 = -24;
    const pDy2 = -9;
    const pAnchor = isDisambig ? "middle" : "end";
    add(proW4MtId, pDx, pDy1, pAnchor, `Otoha V2 Pro 1215 ${proW4Tag}`, 12.0, 700, "l1");
    add(
      proW4MtId,
      pDx,
      pDy2,
      pAnchor,
      `4T · ${rPmt.latP50Ms.toFixed(2)}ms · ${getY(rPmt).toFixed(1)}%`,
      11.4,
      600,
      "l2",
    );
  }
  const rPw8Mt = pm.get("otoha-v2-pro-w8-4t-b3")?.sys;
  if (rPw8Mt) {
    add(
      "otoha-v2-pro-w8-4t-b3",
      isDisambig ? 16 : 10,
      isDisambig ? -40 : -15,
      "middle",
      `Pro 1215 W8 4T · ${rPw8Mt.latP50Ms.toFixed(2)}ms · ${getY(rPw8Mt).toFixed(1)}%`,
      11.1,
      600,
    );
  }
  const rP1t = pm.get(proW41tId)?.sys;
  if (rP1t) {
    add(
      proW41tId,
      12,
      18,
      "start",
      `Pro ${proW4Tag} 1T · ${rP1t.latP50Ms.toFixed(2)}ms`,
      11.1,
      600,
    );
  }
  const rPw8_1t = pm.get("otoha-v2-pro-w8-1t-b3")?.sys;
  if (rPw8_1t) {
    add("otoha-v2-pro-w8-1t-b3", 12, -22, "start", "Otoha V2 Pro 1215 W8 (1T)", 12.0, 700, "l1");
    add(
      "otoha-v2-pro-w8-1t-b3",
      12,
      -7,
      "start",
      `${rPw8_1t.latP50Ms.toFixed(1)}ms · ${getY(rPw8_1t).toFixed(2)}%`,
      11.4,
      600,
      "l2",
    );
  }

  return out;
});

const inspectedId = computed<string | null>(() => hoveredId.value ?? pinnedId.value);

const inspectedPoint = computed<CoordPoint | null>(() => {
  if (!inspectedId.value) return null;
  return pointMap.value.get(inspectedId.value) ?? null;
});

const activeGroup = computed<string | null>(() => {
  if (hoveredFamily.value) return hoveredFamily.value;
  if (inspectedPoint.value) return inspectedPoint.value.group;
  return null;
});

function isDimmed(group: string): boolean {
  if (!activeGroup.value) return false;
  return activeGroup.value !== group;
}

function togglePin(id: string) {
  pinnedId.value = pinnedId.value === id ? null : id;
}

const tooltipStyle = computed((): Record<string, string> => {
  const pt = inspectedPoint.value;
  if (!pt) return {};
  const leftPct = (pt.cx / SVG_W) * 100;
  const topPct = (pt.cy / SVG_H) * 100;
  const placeLeft = leftPct > 56;
  const placeAbove = topPct > 55;
  return {
    left: `${leftPct}%`,
    top: `${topPct}%`,
    transform: `translate(${placeLeft ? "calc(-100% - 16px)" : "16px"}, ${placeAbove ? "calc(-100% - 12px)" : "12px"})`,
  };
});

function switchView(id: ChartViewId) {
  activeViewId.value = id;
  hoveredId.value = null;
  pinnedId.value = null;
  nextTick(() => updateTabIndicator());
}

function isMajorX(t: number): boolean {
  return activeView.value.majorXTicks.includes(t);
}

const frameRefLines = computed(() => {
  if (activeView.value.id === "memory") return [];
  const p = palette;
  return [
    {
      id: "144hz",
      x: mapX(1000 / 144),
      labelX: mapX(1000 / 144) - 5,
      anchor: "end" as const,
      tag: "144Hz 单帧 (6.94ms)",
      color: p.frame144,
    },
    {
      id: "60hz",
      x: mapX(1000 / 60),
      labelX: mapX(1000 / 60) + 5,
      anchor: "start" as const,
      tag: "60Hz 单帧 (16.67ms)",
      color: p.frame60,
    },
  ];
});
</script>

<template>
  <div class="pub-pareto" :class="{ 'is-dark': isDark }">
    <!-- 顶部出版级标题行 + 硬件标签 + 赛道切换 -->
    <div class="pub-header">
      <div class="pub-header-text">
        <div class="pub-title-row">
          <span class="pub-title-brand">{{ benchmarks.suite }}</span>
          <span class="pub-title-sub">{{ activeView.titleSub }}</span>
          <span class="pub-hw-pill otoha-num">AMD Ryzen 5 3500X · AVX2</span>
        </div>
        <p class="pub-subtitle">{{ activeView.subtitle }}</p>
      </div>

      <div
        ref="tabsTrackRef"
        class="pub-tabs"
        :class="{ 'has-indicator': indicatorReady }"
        role="tablist"
        aria-label="切换评测维度"
      >
        <span
          v-show="indicatorReady"
          class="pub-tab-indicator"
          :style="indicatorStyle"
          aria-hidden="true"
        />
        <button
          v-for="vw in VIEWS"
          :key="vw.id"
          :ref="(el) => setTabRef(vw.id, el)"
          type="button"
          role="tab"
          :aria-selected="activeViewId === vw.id"
          class="pub-tab"
          :class="{ 'is-active': activeViewId === vw.id }"
          @click="switchView(vw.id)"
        >
          {{ vw.tabLabel }}
        </button>
      </div>
    </div>

    <!-- 主 SVG 斩杀线画布 -->
    <div class="pub-stage" @mouseleave="hoveredId = null">
      <svg
        :viewBox="`0 0 ${SVG_W} ${SVG_H}`"
        class="pub-svg"
        role="img"
        :aria-label="`${benchmarks.suite} ${activeView.titleSub}`"
        @click.self="pinnedId = null"
      >
        <defs>
          <linearGradient id="otohaDomGrad" x1="0" y1="0" x2="0" y2="1">
            <stop offset="0%" :style="{ stopColor: palette.domTop }" />
            <stop offset="100%" :style="{ stopColor: palette.domBot }" />
          </linearGradient>
        </defs>

        <!-- Y 轴网格与刻度 -->
        <g>
          <template v-for="yt in activeView.yTicks" :key="`y-${yt}`">
            <line
              :x1="PLOT.left"
              :x2="PLOT.right"
              :y1="mapY(yt)"
              :y2="mapY(yt)"
              :stroke="palette.gridMajor"
              stroke-width="1"
            />
            <text
              :x="PLOT.left - 10"
              :y="mapY(yt) + 4"
              text-anchor="end"
              font-size="11.5"
              :fill="palette.tick"
              class="otoha-num"
            >
              {{ yt }}%
            </text>
          </template>
        </g>

        <!-- X 轴对数网格与刻度 -->
        <g>
          <template v-for="xt in activeView.xTicks" :key="`x-${xt}`">
            <line
              :x1="mapX(xt)"
              :x2="mapX(xt)"
              :y1="PLOT.top"
              :y2="PLOT.bottom"
              :stroke="isMajorX(xt) ? palette.gridMajor : palette.gridMinor"
              stroke-width="1"
            />
            <text
              :x="mapX(xt)"
              :y="PLOT.bottom + 20"
              text-anchor="middle"
              font-size="11.2"
              :font-weight="isMajorX(xt) ? 500 : 400"
              :fill="palette.tick"
              class="otoha-num"
            >
              {{ activeView.formatTickX(xt) }}
            </text>
          </template>
        </g>

        <!-- 坐标主轴 -->
        <line
          :x1="PLOT.left"
          :y1="PLOT.top"
          :x2="PLOT.left"
          :y2="PLOT.bottom"
          :stroke="palette.axis"
          stroke-width="1.1"
        />
        <line
          :x1="PLOT.left"
          :y1="PLOT.bottom"
          :x2="PLOT.right"
          :y2="PLOT.bottom"
          :stroke="palette.axis"
          stroke-width="1.1"
        />

        <!-- 斩杀线渐变支配区（严格以 Otoha V2 1T 单核前沿为界） -->
        <g v-if="dominationZone">
          <polygon :points="dominationZone.polygon" fill="url(#otohaDomGrad)" />
          <line
            :x1="dominationZone.vLine.x"
            :y1="dominationZone.vLine.y1"
            :x2="dominationZone.vLine.x"
            :y2="dominationZone.vLine.y2"
            :stroke="palette.domStroke"
            stroke-width="1.35"
            stroke-dasharray="5 4.5"
          />
          <line
            :x1="dominationZone.hLine.x1"
            :y1="dominationZone.hLine.y"
            :x2="dominationZone.hLine.x2"
            :y2="dominationZone.hLine.y"
            :stroke="palette.domStroke"
            stroke-width="1.35"
            stroke-dasharray="5 4.5"
          />
        </g>

        <!-- 144Hz / 60Hz 单帧延迟参考线（延迟视角显示） -->
        <g v-if="frameRefLines.length" class="pub-frame-refs">
          <template v-for="fl in frameRefLines" :key="fl.id">
            <line
              :x1="fl.x"
              :x2="fl.x"
              :y1="PLOT.top"
              :y2="PLOT.bottom"
              :stroke="fl.color"
              stroke-width="1.25"
              stroke-dasharray="5 4"
              stroke-opacity="0.62"
            />
            <text
              :x="fl.labelX"
              :y="PLOT.top - 12"
              :text-anchor="fl.anchor"
              font-size="10.6"
              font-weight="600"
              :fill="fl.color"
              class="pub-halo-text otoha-num"
              :style="{ stroke: palette.halo }"
            >
              {{ fl.tag }}
            </text>
          </template>
        </g>

        <!-- 家族演进轨迹折线 -->
        <g>
          <path
            v-for="tr in trajectories"
            :key="tr.id"
            :d="tr.d"
            fill="none"
            :stroke="tr.color"
            :stroke-width="tr.width"
            :stroke-dasharray="tr.dashed"
            stroke-linecap="round"
            class="pub-traj"
            :class="{ 'is-dimmed': isDimmed(tr.group) }"
          />
        </g>

        <!-- 静态出版级文字标注（带自适应主题光晕描边） -->
        <g pointer-events="none">
          <text
            v-for="ann in annotations"
            :key="ann.key"
            :x="ann.x"
            :y="ann.y"
            :text-anchor="ann.anchor"
            :font-size="ann.size"
            :font-weight="ann.weight"
            :fill="ann.color"
            class="pub-halo-text"
            :class="{ 'is-dimmed': isDimmed(ann.group) }"
            :style="{ stroke: palette.halo }"
          >
            {{ ann.text }}
          </text>
        </g>

        <!-- 交互数据节点 -->
        <g>
          <g
            v-for="pt in points"
            :key="pt.sys.id"
            class="pub-node"
            :class="{
              'is-dimmed': isDimmed(pt.group),
              'is-selected': inspectedId === pt.sys.id,
            }"
            tabindex="0"
            role="button"
            :aria-label="`${pt.sys.label}：${activeView.getY(pt.sys).toFixed(2)}%，${activeView.id === 'memory' ? pt.sys.peakRssMib.toFixed(1) + ' MiB' : pt.sys.latP50Ms.toFixed(2) + ' ms'}`"
            @mouseenter="hoveredId = pt.sys.id"
            @focus="hoveredId = pt.sys.id"
            @blur="hoveredId = null"
            @click.stop="togglePin(pt.sys.id)"
            @keydown.enter.prevent="togglePin(pt.sys.id)"
            @keydown.space.prevent="togglePin(pt.sys.id)"
          >
            <!-- 内存视图专属：浅色包体积平方根外环 -->
            <circle
              v-if="activeView.id === 'memory'"
              :cx="pt.cx"
              :cy="pt.cy"
              :r="pt.haloR"
              :fill="pt.color"
              fill-opacity="0.14"
              :stroke="pt.color"
              stroke-opacity="0.38"
              stroke-width="1"
            />

            <!-- 悬停/钉选焦点外环 -->
            <circle
              v-if="inspectedId === pt.sys.id"
              :cx="pt.cx"
              :cy="pt.cy"
              :r="pt.shape === 'circle_hero' || pt.shape === 'diamond_hero' ? 12.5 : 10"
              fill="none"
              :stroke="pt.color"
              stroke-width="1.8"
              stroke-opacity="0.7"
            />

            <!-- 各类系统标志几何体 -->
            <circle
              v-if="pt.shape === 'circle_hero'"
              :cx="pt.cx"
              :cy="pt.cy"
              r="5.6"
              :fill="pt.color"
              :stroke="palette.markerStroke"
              stroke-width="1.7"
            />
            <polygon
              v-else-if="pt.shape === 'diamond_hero'"
              :points="diamondPoints(pt.cx, pt.cy, 6.0)"
              :fill="pt.color"
              :stroke="palette.markerStroke"
              stroke-width="1.5"
            />
            <polygon
              v-else-if="pt.shape === 'diamond_comp'"
              :points="diamondPoints(pt.cx, pt.cy, 4.9)"
              :fill="pt.color"
              :stroke="palette.markerStroke"
              stroke-width="1.15"
            />
            <polygon
              v-else-if="pt.shape === 'star'"
              :points="starPoints(pt.cx, pt.cy, 7.8, 3.4)"
              :fill="pt.color"
              :stroke="palette.markerStroke"
              stroke-width="0.95"
            />
            <circle
              v-else
              :cx="pt.cx"
              :cy="pt.cy"
              r="3.9"
              :fill="pt.color"
              :stroke="palette.markerStroke"
              stroke-width="1.15"
            />

            <!-- 透明扩大命中热区 -->
            <circle :cx="pt.cx" :cy="pt.cy" r="14" fill="transparent" />
          </g>
        </g>

        <!-- 轴标题 -->
        <text
          :x="PLOT.left + PLOT_W / 2"
          :y="SVG_H - 10"
          text-anchor="middle"
          font-size="12.5"
          font-weight="500"
          :fill="palette.axisTitle"
        >
          {{ activeView.xLabel }}
        </text>
        <text
          x="18"
          :y="PLOT.top + PLOT_H / 2"
          text-anchor="middle"
          font-size="12.6"
          font-weight="500"
          :fill="palette.axisTitle"
          :transform="`rotate(-90 18 ${PLOT.top + PLOT_H / 2})`"
        >
          {{ activeView.yLabel }}
        </text>
      </svg>

      <!-- 交互详情浮层（悬停预览 / 点击固定） -->
      <div
        v-if="inspectedPoint"
        class="pub-tooltip"
        :style="tooltipStyle"
        role="status"
      >
        <div class="tt-head">
          <div>
            <strong>{{ inspectedPoint.sys.label }}</strong>
            <div class="tt-sub">{{ inspectedPoint.sys.familyLabel }}</div>
          </div>
          <span
            class="tt-ctx-tag"
            :class="inspectedPoint.sys.contextCapable ? 'is-yes' : 'is-no'"
          >
            {{ inspectedPoint.sys.contextCapable ? "支持上下文" : "零上下文" }}
          </span>
        </div>

        <dl class="tt-metrics otoha-num">
          <div>
            <dt>综合 P@1</dt>
            <dd :style="{ color: inspectedPoint.color }">
              {{ inspectedPoint.sys.compositeP1.toFixed(2) }}%
            </dd>
          </div>
          <div>
            <dt>真实前文</dt>
            <dd>{{ inspectedPoint.sys.realCtxP1.toFixed(2) }}%</dd>
          </div>
          <div>
            <dt>上下文消歧</dt>
            <dd>{{ inspectedPoint.sys.ctxDisambigP1.toFixed(2) }}%</dd>
          </div>
          <div>
            <dt>单句核心</dt>
            <dd>{{ inspectedPoint.sys.singleCoreP1.toFixed(2) }}%</dd>
          </div>
          <div>
            <dt>抗干扰</dt>
            <dd>{{ inspectedPoint.sys.ctxRobustnessP1.toFixed(2) }}%</dd>
          </div>
          <div>
            <dt>双翻 Pair-Flip</dt>
            <dd>{{ inspectedPoint.sys.pairFlipAcc.toFixed(1) }}%</dd>
          </div>
        </dl>

        <dl class="tt-hw otoha-num">
          <div>
            <dt>尾键 P50 / P95</dt>
            <dd>
              {{ inspectedPoint.sys.latP50Ms.toFixed(2) }} /
              {{ inspectedPoint.sys.latP95Ms.toFixed(1) }} ms
            </dd>
          </div>
          <div>
            <dt>峰值内存 VmHWM</dt>
            <dd>{{ inspectedPoint.sys.peakRssMib.toFixed(1) }} MiB</dd>
          </div>
          <div>
            <dt>模型 / 词库包</dt>
            <dd>{{ inspectedPoint.sys.packageMib.toFixed(1) }} MiB</dd>
          </div>
          <div v-if="inspectedPoint.sys.latColdP50Ms">
            <dt>冷前文 P50</dt>
            <dd>{{ inspectedPoint.sys.latColdP50Ms.toFixed(2) }} ms</dd>
          </div>
        </dl>

        <p class="tt-note">{{ inspectedPoint.sys.note }}</p>
      </div>
    </div>

    <!-- 出版级三行分组图例（悬停图例可高亮对应家族轨迹） -->
    <div class="pub-legend" @mouseleave="hoveredFamily = null">
      <div class="leg-row">
        <div class="leg-group">Otoha V2</div>
        <div class="leg-items">
          <span
            class="leg-item"
            @mouseenter="hoveredFamily = 'otoha_1t'"
          >
            <svg width="26" height="14" viewBox="0 0 26 14" aria-hidden="true">
              <line x1="2" y1="7" x2="24" y2="7" :stroke="palette.v2_1t" stroke-width="2.5" stroke-linecap="round" />
              <circle cx="13" cy="7" r="4.0" :fill="palette.v2_1t" :stroke="palette.markerStroke" stroke-width="1.1" />
            </svg>
            <span>纯 Rust SIMD · 严格单核 1T（Flash 1217 → Pro 1215）</span>
          </span>

          <span
            v-if="activeView.id !== 'memory'"
            class="leg-item"
            @mouseenter="hoveredFamily = 'otoha_mt'"
          >
            <svg width="26" height="14" viewBox="0 0 26 14" aria-hidden="true">
              <line x1="2" y1="7" x2="24" y2="7" :stroke="palette.v2_4t" stroke-width="2.2" stroke-dasharray="4 2.5" stroke-linecap="round" />
              <polygon points="13,2.2 17.8,7 13,11.8 8.2,7" :fill="palette.v2_4t" :stroke="palette.markerStroke" stroke-width="1.0" />
            </svg>
            <span>纯 Rust SIMD · 默认多核 3T/4T（同四档位）</span>
          </span>
        </div>
      </div>

      <div class="leg-row">
        <div class="leg-group">神经竞品 (1T / 3T–4T)</div>
        <div class="leg-items">
          <span class="leg-item" @mouseenter="hoveredFamily = 'msime'">
            <svg width="26" height="14" viewBox="0 0 26 14" aria-hidden="true">
              <line x1="2" y1="7" x2="24" y2="7" :stroke="palette.msime" stroke-width="1.65" stroke-linecap="round" />
              <circle cx="13" cy="7" r="3.4" :fill="palette.msime" :stroke="palette.markerStroke" stroke-width="1.0" />
            </svg>
            <span>水杉 MSIME（圆点 1T · 菱形 3T / 4T+万象Gram 满配）</span>
          </span>

          <span class="leg-item" @mouseenter="hoveredFamily = 'zhiyi'">
            <svg width="26" height="14" viewBox="0 0 26 14" aria-hidden="true">
              <line x1="2" y1="7" x2="24" y2="7" :stroke="palette.zhiyi" stroke-width="1.65" stroke-linecap="round" />
              <circle cx="13" cy="7" r="3.4" :fill="palette.zhiyi" :stroke="palette.markerStroke" stroke-width="1.0" />
            </svg>
            <span>青简 + 知意（圆点 1T · 菱形 3T 对等）</span>
          </span>

          <span class="leg-item" @mouseenter="hoveredFamily = 'tongbian'">
            <svg width="16" height="14" viewBox="0 0 16 14" aria-hidden="true">
              <polygon :points="starPoints(8, 7, 5.8, 2.5)" :fill="palette.tb_rerank" :stroke="palette.markerStroke" stroke-width="0.6" />
            </svg>
            <span>含章·通变重排 / B5</span>
          </span>
        </div>
      </div>

      <div class="leg-row">
        <div class="leg-group">{{ activeView.id === "memory" ? "统计词库 (1T)" : "统计 / 帧线" }}</div>
        <div class="leg-items">
          <span class="leg-item" @mouseenter="hoveredFamily = 'rime'">
            <svg width="26" height="14" viewBox="0 0 26 14" aria-hidden="true">
              <line x1="2" y1="7" x2="24" y2="7" :stroke="palette.rime" stroke-width="1.65" stroke-linecap="round" />
              <circle cx="13" cy="7" r="3.4" :fill="palette.rime" :stroke="palette.markerStroke" stroke-width="1.0" />
            </svg>
            <span>Rime 统计词库（明月 → 白霜 → 白霜+LTS → 万象，1T）</span>
          </span>

          <template v-if="activeView.id !== 'memory'">
            <span class="leg-item is-static">
              <svg width="20" height="12" viewBox="0 0 20 12" aria-hidden="true">
                <line x1="1" y1="6" x2="19" y2="6" :stroke="palette.frame144" stroke-width="1.6" stroke-dasharray="4 3" />
              </svg>
              <span>144Hz 单帧 6.94ms</span>
            </span>
            <span class="leg-item is-static">
              <svg width="20" height="12" viewBox="0 0 20 12" aria-hidden="true">
                <line x1="1" y1="6" x2="19" y2="6" :stroke="palette.frame60" stroke-width="1.6" stroke-dasharray="4 3" />
              </svg>
              <span>60Hz 单帧 16.67ms</span>
            </span>
          </template>
        </div>
      </div>
    </div>

    <!-- 口径脚注 -->
    <div class="pub-footer">
      <p v-for="line in activeView.footerLines" :key="line">{{ line }}</p>
    </div>
  </div>
</template>

<style scoped>
.pub-pareto {
  /* 出版级分类色板（Light / Dark 均在凹槽画布上满足可读对比） */
  --series-pro-1t: #1d4ed8;
  --series-v2-1t: var(--otoha-info);
  --series-v2-4t: #0369a1;
  --series-msime: #7e5a9b;
  --series-zhiyi: #a94d72;
  --series-rime: #4e657c;
  --series-tb-rerank: #566b38;
  --series-tb-b5: #2e6e58;
  --dom-top: rgba(37, 99, 235, 0.14);
  --dom-bot: rgba(37, 99, 235, 0.02);
  --dom-stroke: rgba(37, 99, 235, 0.45);

  border: 1px solid var(--otoha-border);
  border-top-color: var(--otoha-border-elevation-top);
  border-bottom-color: var(--otoha-border-elevation-bottom);
  border-radius: var(--otoha-radius-lg);
  background-color: var(--otoha-surface);
  box-shadow: var(--otoha-shadow-card);
  padding: 22px 24px 18px;
  display: flex;
  flex-direction: column;
  gap: 14px;
  min-width: 0;
  max-width: 100%;
  box-sizing: border-box;
}

.pub-pareto.is-dark {
  --series-pro-1t: #60a5fa;
  --series-v2-1t: #38bdf8;
  --series-v2-4t: var(--otoha-accent);
  --series-msime: #c4a5de;
  --series-zhiyi: #e8a0bc;
  --series-rime: #94adc0;
  --series-tb-rerank: #b5ca8f;
  --series-tb-b5: #84c9ad;
  --dom-top: rgba(96, 165, 250, 0.18);
  --dom-bot: rgba(56, 189, 248, 0.03);
  --dom-stroke: rgba(96, 165, 250, 0.48);
}

.pub-header {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 16px;
  flex-wrap: wrap;
}

.pub-header-text {
  display: flex;
  flex-direction: column;
  gap: 5px;
  min-width: 0;
}

.pub-title-row {
  display: flex;
  align-items: center;
  gap: 10px;
  flex-wrap: wrap;
}

.pub-title-brand {
  font-size: 19px;
  font-weight: 700;
  letter-spacing: -0.02em;
  color: var(--vp-c-text-1);
}

.pub-title-sub {
  font-size: 16.5px;
  font-weight: 500;
  color: var(--vp-c-text-2);
  letter-spacing: -0.01em;
}

.pub-hw-pill {
  font-size: 11px;
  font-weight: 600;
  line-height: 1.45;
  color: var(--otoha-accent-text);
  background-color: var(--otoha-accent-soft);
  border: 1px solid var(--otoha-accent-border);
  padding: 2px 9px;
  border-radius: 999px;
  white-space: nowrap;
}

.pub-subtitle {
  margin: 0 !important;
  font-size: 12.5px;
  line-height: 1.55;
  color: var(--vp-c-text-3);
  max-width: none !important;
}

/* Fluent 2 凹槽分段选择器 + 单元素物理滑动胶囊 */
.pub-tabs {
  position: relative;
  display: inline-flex;
  padding: 3px;
  gap: 2px;
  border-radius: var(--otoha-radius-md);
  border: 1px solid var(--otoha-border-subtle);
  background-color: var(--otoha-surface-subtle);
  flex-wrap: wrap;
  max-width: 100%;
}

.pub-tab-indicator {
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

.pub-tab {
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
  transition:
    color 160ms var(--otoha-ease-fluent),
    background-color 160ms var(--otoha-ease-fluent);
}

.pub-tab:hover {
  color: var(--vp-c-text-1);
}

.pub-tab.is-active {
  color: var(--vp-c-text-1);
  font-weight: 600;
}

.pub-tabs:not(.has-indicator) .pub-tab.is-active {
  background-color: var(--otoha-surface-elevated);
  border-color: var(--otoha-border);
  border-top-color: var(--otoha-border-elevation-top);
  border-bottom-color: var(--otoha-border-elevation-bottom);
  box-shadow: var(--otoha-shadow-segment);
}

/* 凹槽图表画布 */
.pub-stage {
  position: relative;
  width: 100%;
  min-width: 0;
  padding: 12px 10px 8px;
  border-radius: var(--otoha-radius-md);
  border: 1px solid var(--otoha-border-subtle);
  background-color: var(--otoha-surface-subtle);
  box-sizing: border-box;
}

.pub-svg {
  display: block;
  width: 100%;
  height: auto;
  user-select: none;
}

.pub-halo-text {
  paint-order: stroke;
  stroke-width: 3.6px;
  stroke-linejoin: round;
  transition: opacity 160ms var(--otoha-ease-fluent);
}

.pub-traj,
.pub-node {
  transition: opacity 160ms var(--otoha-ease-fluent);
}

.pub-node {
  cursor: pointer;
  outline: none;
}

.pub-node:focus-visible {
  outline: none;
}

.pub-node:focus-visible circle:last-child {
  stroke: var(--otoha-accent);
  stroke-width: 2;
}

.is-dimmed {
  opacity: 0.22;
}

/* Fluent 2 Acrylic 浮层详情卡 */
@keyframes tt-enter {
  from {
    opacity: 0;
    scale: 0.98;
  }
  to {
    opacity: 1;
    scale: 1;
  }
}

.pub-tooltip {
  position: absolute;
  z-index: 25;
  width: min(336px, calc(100vw - 44px));
  padding: 13px 15px;
  border-radius: var(--otoha-radius-md);
  border: 1px solid var(--otoha-border-strong);
  border-top-color: var(--otoha-border-elevation-top);
  border-bottom-color: var(--otoha-border-elevation-bottom);
  background-color: rgba(255, 255, 255, 0.94);
  backdrop-filter: blur(18px) saturate(1.25);
  -webkit-backdrop-filter: blur(18px) saturate(1.25);
  box-shadow: var(--otoha-shadow-panel);
  pointer-events: none;
  animation: tt-enter 160ms var(--otoha-ease-fluent);
}

.pub-pareto.is-dark .pub-tooltip {
  background-color: rgba(43, 46, 52, 0.94);
  border-color: rgba(255, 255, 255, 0.13);
  border-top-color: rgba(255, 255, 255, 0.16);
  border-bottom-color: rgba(0, 0, 0, 0.36);
}

.tt-head {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 10px;
  margin-bottom: 10px;
}

.tt-head strong {
  display: block;
  font-size: 13.5px;
  line-height: 1.35;
  color: var(--vp-c-text-1);
}

.tt-sub {
  font-size: 11.5px;
  color: var(--vp-c-text-3);
  margin-top: 2px;
}

.tt-ctx-tag {
  font-size: 11px;
  font-weight: 600;
  padding: 2px 8px;
  border-radius: 999px;
  white-space: nowrap;
  flex-shrink: 0;
  border: 1px solid transparent;
}

.tt-ctx-tag.is-yes {
  background-color: var(--otoha-accent-soft);
  border-color: var(--otoha-accent-border);
  color: var(--otoha-accent-text);
}

.tt-ctx-tag.is-no {
  background-color: var(--otoha-surface-subtle);
  border-color: var(--otoha-border);
  color: var(--vp-c-text-3);
}

.tt-metrics {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: 8px 10px;
  margin: 0;
  padding: 9px 0;
  border-top: 1px solid var(--otoha-border-subtle);
  border-bottom: 1px solid var(--otoha-border-subtle);
}

.tt-hw {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 7px 10px;
  margin: 0;
  padding: 8px 0;
  border-bottom: 1px solid var(--otoha-border-subtle);
}

.tt-metrics dt,
.tt-hw dt {
  font-size: 10.5px;
  color: var(--vp-c-text-3);
}

.tt-metrics dd,
.tt-hw dd {
  margin: 1px 0 0;
  font-size: 12.5px;
  font-weight: 700;
  color: var(--vp-c-text-1);
}

.tt-note {
  margin: 8px 0 0 !important;
  font-size: 11.5px;
  line-height: 1.55;
  color: var(--vp-c-text-2);
  max-width: none !important;
}

/* 三行出版级分组图例（凹槽轻底区） */
.pub-legend {
  display: flex;
  flex-direction: column;
  gap: 7px;
  padding: 11px 14px;
  border-radius: var(--otoha-radius-md);
  border: 1px solid var(--otoha-border-subtle);
  background-color: var(--otoha-surface-subtle);
}

.leg-row {
  display: flex;
  align-items: baseline;
  gap: 14px;
  font-size: 12.2px;
  color: var(--vp-c-text-2);
}

.leg-group {
  width: 88px;
  flex-shrink: 0;
  font-weight: 600;
  font-size: 11.8px;
  color: var(--vp-c-text-3);
}

.leg-items {
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 6px 18px;
  min-width: 0;
}

.leg-item {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  cursor: pointer;
  transition: color 140ms var(--otoha-ease-fluent);
}

.leg-item.is-static {
  cursor: default;
}

.leg-item:hover {
  color: var(--vp-c-text-1);
}

.leg-item svg {
  flex-shrink: 0;
}

.pub-footer {
  border-top: 1px solid var(--otoha-border-subtle);
  padding-top: 11px;
  display: flex;
  flex-direction: column;
  gap: 4px;
}

.pub-footer p {
  margin: 0 !important;
  font-size: 11.5px;
  line-height: 1.65;
  color: var(--vp-c-text-3);
  max-width: none !important;
}

@media (max-width: 720px) {
  .pub-pareto {
    padding: 16px 14px 14px;
  }

  .pub-stage {
    padding: 8px 4px 6px;
  }

  .pub-title-brand {
    font-size: 17px;
  }

  .pub-title-sub {
    font-size: 15px;
  }

  .pub-tooltip {
    position: static;
    transform: none !important;
    width: 100%;
    margin-top: 10px;
    box-sizing: border-box;
  }

  .leg-row {
    flex-direction: column;
    gap: 4px;
  }

  .leg-group {
    width: auto;
  }
}

@media (prefers-reduced-motion: reduce) {
  .pub-tab-indicator,
  .pub-tab,
  .pub-halo-text,
  .pub-traj,
  .pub-node,
  .leg-item {
    transition-duration: 0.01ms !important;
  }

  .pub-tooltip {
    animation: none !important;
  }
}
</style>
