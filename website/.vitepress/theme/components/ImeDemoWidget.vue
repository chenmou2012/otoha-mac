<script setup lang="ts">
/**
 * 1:1 复刻 Linux fcitx5-otoha-ui（crates/otoha-ui-renderer/src/{tokens,motion,paint}.rs）
 * 候选窗视觉体系与 WinUI 3 / Fluent 2 物理动效：
 * - 解析解临界阻尼弹簧（ζ = 1.0，零过冲、速度守恒）：
 *   * 面板宽高形变（PANEL_SPRING_OMEGA = 38.0）
 *   * 单元素焦点胶囊 x/y/w/h 滑动（切换 PILL_SWITCH_OMEGA = 30.0，改宽 PILL_TYPING_OMEGA = 46.0）
 *   * 预编辑区 2px 主色光标跟随（CARET_SPRING_OMEGA = 50.0）
 * - Tab / 上下文差异子串微动效（DiffSpanAnim）：
 *   * 145ms FluentDecel 3.5px 上浮 + opacity 0.45 → 1.0
 *   * 280ms diff_glow 柔光（前 18% FluentDecel 亮起，后 82% EaseOutQuad 衰减）
 * - 翻页箭头（90ms FluentDecel ±4px 位移 + 0.65 → 1.0 透明度，焦点胶囊直落新页首项）
 * - 呼出微动效（135ms FluentDecel alpha 0.35 → 1.0，translateY 4.5px → 0）
 *
 * 许可证：GPL-3.0-or-later
 */

import { ChevronLeft, ChevronRight, Moon, Pause, Play, Sun } from "lucide-vue-next";
import { useData } from "vitepress";
import { computed, nextTick, onBeforeUnmount, onMounted, reactive, ref, watch } from "vue";

const props = withDefaults(defineProps<{ compact?: boolean }>(), {
  compact: false,
});

interface CandidateItem {
  text: string;
  neuralUnderline?: boolean;
  comment?: string;
}

interface SentenceVariant {
  text: string;
  preedit: string;
  diffComment?: string;
}

interface ContextOption {
  id: string;
  tag: string;
  contextText: string;
  topText: string;
  diffComment: string;
  pages: [CandidateItem[], CandidateItem[]];
}

interface ContextPairGroup {
  id: string;
  label: string;
  pinyin: string;
  options: [ContextOption, ContextOption];
}

interface ToolboxCase {
  id: string;
  label: string;
  promptBefore: string;
  preedit: string;
  primaryText: string;
  primaryComment: string;
  pages: [CandidateItem[], CandidateItem[]];
  note: string;
}

interface TabCycleScene {
  id: "homophone" | "segmentation" | "flypy";
  label: string;
  compactLabel?: string;
  promptBefore: string;
  flypyKeys?: string[];
  variants: SentenceVariant[];
  extraPages: [CandidateItem[], CandidateItem[]];
  caption: string;
}

interface TextSegment {
  text: string;
  changed: boolean;
}

type SceneId = "context" | "toolbox" | "homophone" | "segmentation" | "flypy";
type CompactTabId = "context" | "homophone" | "flypy";

const SCENE_TABS: { id: SceneId; label: string }[] = [
  { id: "context", label: "上下文消歧" },
  { id: "toolbox", label: "离线工具箱" },
  { id: "homophone", label: "他 / 她轻切" },
  { id: "segmentation", label: "实验 / 试验" },
  { id: "flypy", label: "小鹤双拼" },
];

const COMPACT_SCENE_TABS: { id: CompactTabId; label: string }[] = [
  { id: "context", label: "长句与上下文" },
  { id: "homophone", label: "Tab 原地轻切" },
  { id: "flypy", label: "双拼与工具" },
];

/** V2 长难句上下文消歧两组自然反事实最小对（同串 13 音节长拼音随前文实时翻转） */
const CONTEXT_GROUPS: ContextPairGroup[] = [
  {
    id: "jiekou",
    label: "接口 ↔ 借口",
    pinyin: "zhe'ge'jie'kou'ting'qi'lai'you'dian'bu'tai'he'li",
    options: [
      {
        id: "backend",
        tag: "后端联调",
        contextText: "评审后端新加的鉴权路由，",
        topText: "这个接口听起来有点不太合理",
        diffComment: "接口",
        pages: [
          [
            { text: "这个", neuralUnderline: true },
            { text: "接口", neuralUnderline: true },
            { text: "借口" },
          ],
          [
            { text: "这" },
            { text: "着" },
            { text: "浙" },
            { text: "蔗" },
          ],
        ],
      },
      {
        id: "schedule",
        tag: "项目排期",
        contextText: "他又一次把上线日期推迟了，",
        topText: "这个借口听起来有点不太合理",
        diffComment: "借口",
        pages: [
          [
            { text: "这个", neuralUnderline: true },
            { text: "借口", neuralUnderline: true },
            { text: "接口" },
          ],
          [
            { text: "这" },
            { text: "着" },
            { text: "浙" },
            { text: "蔗" },
          ],
        ],
      },
    ],
  },
  {
    id: "yuanjian",
    label: "原件 ↔ 元件",
    pinyin: "qing'que'ren'yi'xia'zhe'pi'yuan'jian'shi'fou'qi'quan",
    options: [
      {
        id: "legal",
        tag: "法务合同",
        contextText: "寄出签字版保密协议之前，",
        topText: "请确认一下这批原件是否齐全",
        diffComment: "原件",
        pages: [
          [
            { text: "请确认", neuralUnderline: true },
            { text: "原件", neuralUnderline: true },
            { text: "元件" },
          ],
          [
            { text: "请" },
            { text: "清" },
            { text: "轻" },
            { text: "青" },
          ],
        ],
      },
      {
        id: "hardware",
        tag: "硬件打样",
        contextText: "电路板贴片前清点物料，",
        topText: "请确认一下这批元件是否齐全",
        diffComment: "元件",
        pages: [
          [
            { text: "请确认", neuralUnderline: true },
            { text: "元件", neuralUnderline: true },
            { text: "原件" },
          ],
          [
            { text: "请" },
            { text: "清" },
            { text: "轻" },
            { text: "青" },
          ],
        ],
      },
    ],
  },
];

/** ORP v1 零网络离线实用工具箱演示 */
const TOOLBOX_CASES: ToolboxCase[] = [
  {
    id: "calc",
    label: "=sqrt(2)*100",
    promptBefore: "估算斜边长度：",
    preedit: "=sqrt(2)*100",
    primaryText: "141.4214",
    primaryComment: "求值",
    pages: [
      [
        { text: "141.42", comment: "两位" },
        { text: "=sqrt(2)*100", comment: "原式" },
      ],
      [
        { text: "141.421356", comment: "高精度" },
        { text: "141" },
      ],
    ],
    note: "输入 = 即可离线执行四则、幂次与常用数学函数求值，零网络、零外部进程。",
  },
  {
    id: "rmb",
    label: "rmb12800",
    promptBefore: "报销单大写金额：",
    preedit: "rmb12800",
    primaryText: "壹万贰仟捌佰元整",
    primaryComment: "大写",
    pages: [
      [{ text: "¥12,800.00" }],
      [
        { text: "12800元" },
        { text: "rmb12800" },
      ],
    ],
    note: "输入 rmb + 数字即时转换财务规范人民币大写与千分位金额，全程本机计算。",
  },
  {
    id: "date",
    label: "date",
    promptBefore: "发布记录日期：",
    preedit: "date",
    primaryText: "2026-12-20",
    primaryComment: "ISO",
    pages: [
      [
        { text: "2026年12月20日" },
        { text: "星期日" },
      ],
      [
        { text: "2026/12/20" },
        { text: "date", comment: "原文" },
      ],
    ],
    note: "ORP 规则包内置日期、时间与星期展开，按 1–4 直接上屏。",
  },
];

const TAB_SCENES: TabCycleScene[] = [
  {
    id: "homophone",
    label: "他 / 她轻切",
    compactLabel: "他 ↔ 她",
    promptBefore: "会议纪要：",
    variants: [
      {
        text: "刚才开会的时候他提了一个新方案",
        preedit: "gang'cai'kai'hui'de'shi'hou'ta'ti'le'yi'ge'xin'fang'an",
      },
      {
        text: "刚才开会的时候她提了一个新方案",
        preedit: "gang'cai'kai'hui'de'shi'hou'ta'ti'le'yi'ge'xin'fang'an",
        diffComment: "2/2 · 他→她",
      },
    ],
    extraPages: [
      [
        { text: "刚才", neuralUnderline: true },
        { text: "他提了", neuralUnderline: true },
      ],
      [
        { text: "她提了" },
        { text: "刚刚" },
        { text: "刚" },
        { text: "钢" },
      ],
    ],
    caption:
      "高频人称与同音微歧义（他 / 她）：整句直出不必退格，停手亮起 ⇥ 后按 Tab 原地切换单字。",
  },
  {
    id: "segmentation",
    label: "实验 / 试验",
    compactLabel: "实验 ↔ 试验",
    promptBefore: "研发讨论：",
    variants: [
      {
        text: "我们打算先拿这个版本做一次实验",
        preedit: "wo'men'da'suan'xian'na'zhe'ge'ban'ben'zuo'yi'ci'shi'yan",
      },
      {
        text: "我们打算先拿这个版本做一次试验",
        preedit: "wo'men'da'suan'xian'na'zhe'ge'ban'ben'zuo'yi'ci'shi'yan",
        diffComment: "2/2 · 实验→试验",
      },
    ],
    extraPages: [
      [
        { text: "我们", neuralUnderline: true },
        { text: "实验", neuralUnderline: true },
      ],
      [
        { text: "试验" },
        { text: "我" },
        { text: "握" },
        { text: "卧" },
      ],
    ],
    caption:
      "近义同音长句（实验 / 试验）：首句直接给出完整表达，按 Tab 仅对差异词执行原地柔光切换。",
  },
  {
    id: "flypy",
    label: "小鹤双拼",
    compactLabel: "小鹤双拼",
    promptBefore: "日常聊天：",
    flypyKeys: ["gh", "cd", "uy", "lu", "bh", "ta", "md", "le", "yi", "bw", "ka", "fw"],
    variants: [
      {
        text: "刚才顺路帮他买了一杯咖啡",
        preedit: "gang'cai'shun'lu'bang'ta'mai'le'yi'bei'ka'fei",
      },
      {
        text: "刚才顺路帮她买了一杯咖啡",
        preedit: "gang'cai'shun'lu'bang'ta'mai'le'yi'bei'ka'fei",
        diffComment: "2/2 · 他→她",
      },
    ],
    extraPages: [
      [
        { text: "刚才", neuralUnderline: true },
        { text: "顺路", neuralUnderline: true },
      ],
      [
        { text: "帮他" },
        { text: "帮她" },
        { text: "咖啡" },
        { text: "刚" },
      ],
    ],
    caption:
      "小鹤双拼按键实时展开为全拼音节，同样支持整句一次直出与 Tab 原地轻切。",
  },
];

// =========================================================================
// 1:1 移植自 crates/otoha-ui-renderer/src/motion.rs 的曲线、缓动与临界阻尼弹簧
// =========================================================================

const ENTRANCE_MS = 135;
const ENTRANCE_INITIAL_ALPHA = 0.35;
const PANEL_SPRING_OMEGA = 38.0;
const PILL_SWITCH_OMEGA = 30.0;
const PILL_TYPING_OMEGA = 46.0;
const CARET_SPRING_OMEGA = 50.0;
const PAGE_GLIDE_MS = 90;
const DIFF_LIFT_MS = 145;
const DIFF_GLOW_MS = 280;

function solveCubicBezier(x1: number, y1: number, x2: number, y2: number, targetX: number): number {
  const sampleX = (u: number) => {
    const inv = 1 - u;
    return 3 * inv * inv * u * x1 + 3 * inv * u * u * x2 + u * u * u;
  };
  const sampleDx = (u: number) => {
    const inv = 1 - u;
    return 3 * inv * inv * x1 + 6 * inv * u * (x2 - x1) + 3 * u * u * (1 - x2);
  };
  const sampleY = (u: number) => {
    const inv = 1 - u;
    return 3 * inv * inv * u * y1 + 3 * inv * u * u * y2 + u * u * u;
  };

  let u = targetX;
  for (let i = 0; i < 6; i += 1) {
    const err = sampleX(u) - targetX;
    if (Math.abs(err) < 1e-5) break;
    const d = sampleDx(u);
    if (Math.abs(d) < 1e-5) break;
    u = Math.max(0, Math.min(1, u - err / d));
  }
  if (Math.abs(sampleX(u) - targetX) > 1e-4) {
    let lo = 0;
    let hi = 1;
    for (let i = 0; i < 10; i += 1) {
      const mid = 0.5 * (lo + hi);
      if (sampleX(mid) < targetX) lo = mid;
      else hi = mid;
    }
    u = 0.5 * (lo + hi);
  }
  return Math.max(0, Math.min(1, sampleY(u)));
}

function sampleFluentDecel(t: number): number {
  if (t <= 0) return 0;
  if (t >= 1) return 1;
  return solveCubicBezier(0.1, 0.9, 0.2, 1.0, t);
}

function sampleEaseOutQuad(t: number): number {
  if (t <= 0) return 0;
  if (t >= 1) return 1;
  return 1 - (1 - t) * (1 - t);
}

class Spring {
  pos: number;
  vel = 0;
  target: number;
  omega = 36.0;
  lastMs = 0;
  active = false;

  constructor(v = 0) {
    this.pos = v;
    this.target = v;
  }

  snap(v: number, nowMs: number) {
    this.pos = v;
    this.vel = 0;
    this.target = v;
    this.lastMs = nowMs;
    this.active = false;
  }

  evaluate(nowMs: number): [number, number, boolean] {
    if (!this.active) return [this.target, 0, false];
    const dtMs = Math.max(0, nowMs - this.lastMs);
    if (dtMs === 0) return [this.pos, this.vel, true];
    if (dtMs >= 2000) return [this.target, 0, false];
    const dt = dtMs * 0.001;
    const w = this.omega;
    const x0 = this.pos - this.target;
    const v0 = this.vel;
    const exp = Math.exp(-w * dt);
    const coeff = v0 + w * x0;
    const x = (x0 + coeff * dt) * exp;
    const v = (v0 - coeff * w * dt) * exp;
    if (Math.abs(x) < 0.25 && Math.abs(v) < 4.0) {
      return [this.target, 0, false];
    }
    return [this.target + x, v, true];
  }

  advance(nowMs: number) {
    if (!this.active || nowMs <= this.lastMs) return;
    const [p, v, stillActive] = this.evaluate(nowMs);
    this.pos = p;
    this.vel = v;
    this.active = stillActive;
    this.lastMs = nowMs;
  }

  value(nowMs: number): number {
    return this.evaluate(nowMs)[0];
  }

  isActive(nowMs: number): boolean {
    return this.evaluate(nowMs)[2];
  }

  retarget(newTarget: number, nowMs: number, omega: number, immediate: boolean) {
    if (immediate || omega <= 0) {
      this.snap(newTarget, nowMs);
      return;
    }
    this.advance(nowMs);
    if (!this.active && Math.abs(this.pos - newTarget) < 0.25) {
      this.snap(newTarget, nowMs);
      return;
    }
    this.target = newTarget;
    this.omega = omega;
    this.lastMs = nowMs;
    this.active = true;
  }
}

class Tween {
  from: number;
  to: number;
  startMs = 0;
  durationMs = 0;

  constructor(v = 0) {
    this.from = v;
    this.to = v;
  }

  snap(v: number) {
    this.from = v;
    this.to = v;
    this.durationMs = 0;
  }

  value(nowMs: number): number {
    if (this.durationMs === 0 || Math.abs(this.to - this.from) < 1e-3) {
      return this.to;
    }
    const elapsed = Math.max(0, nowMs - this.startMs);
    if (elapsed >= this.durationMs) return this.to;
    return this.from + (this.to - this.from) * sampleFluentDecel(elapsed / this.durationMs);
  }

  isActive(nowMs: number): boolean {
    if (this.durationMs === 0 || Math.abs(this.to - this.from) < 1e-3) return false;
    return Math.max(0, nowMs - this.startMs) < this.durationMs;
  }

  start(from: number, to: number, nowMs: number, durationMs: number) {
    if (durationMs === 0 || Math.abs(to - from) < 1e-3) {
      this.snap(to);
      return;
    }
    this.from = from;
    this.to = to;
    this.startMs = nowMs;
    this.durationMs = durationMs;
  }
}

function computeDiffSegments(prev: string, curr: string): TextSegment[] {
  if (!prev || prev === curr) {
    return [{ text: curr, changed: false }];
  }
  const a = Array.from(prev);
  const b = Array.from(curr);

  if (a.length === b.length) {
    const out: TextSegment[] = [];
    let i = 0;
    while (i < b.length) {
      const diff = a[i] !== b[i];
      let j = i + 1;
      while (j < b.length && (a[j] !== b[j]) === diff) j += 1;
      out.push({ text: b.slice(i, j).join(""), changed: diff });
      i = j;
    }
    return out;
  }

  const minLen = Math.min(a.length, b.length);
  let pref = 0;
  while (pref < minLen && a[pref] === b[pref]) pref += 1;
  let suf = 0;
  while (pref + suf < minLen && a[a.length - 1 - suf] === b[b.length - 1 - suf]) suf += 1;
  const out: TextSegment[] = [];
  if (pref > 0) out.push({ text: b.slice(0, pref).join(""), changed: false });
  if (b.length - suf > pref) {
    out.push({ text: b.slice(pref, b.length - suf).join(""), changed: true });
  }
  if (suf > 0) out.push({ text: b.slice(b.length - suf).join(""), changed: false });
  return out;
}

// =========================================================================
// 状态与计算属性
// =========================================================================

const { isDark } = useData();
const activeSceneId = ref<SceneId>("context");

const displayedSceneTabs = computed<{ id: SceneId; label: string }[]>(() =>
  props.compact ? COMPACT_SCENE_TABS : SCENE_TABS,
);

const activeTabKey = computed<SceneId>(() => {
  if (!props.compact) return activeSceneId.value;
  if (activeSceneId.value === "context") return "context";
  if (activeSceneId.value === "homophone" || activeSceneId.value === "segmentation") {
    return "homophone";
  }
  return "flypy";
});

const ctxGroupIdx = ref<number>(0);
const ctxOptIdx = ref<0 | 1>(0);
const toolboxIdx = ref<number>(0);
const cycleIndex = ref<number>(0);
const candPage = ref<0 | 1>(0);
const selectedCandIdx = ref<number>(0);
const hoveredCandIdx = ref<number>(-1);
/** 实时逐音节打字进度（Infinity 表示展示完整长句） */
const typedCount = ref<number>(Infinity);

const prevText = ref<string>("");
const transitionEpoch = ref<number>(0);
const dwellDurationMs = ref<number>(2800);
const dwellEpoch = ref<number>(0);
const hintRevealed = ref<boolean>(true);
const tabPressed = ref<boolean>(false);
const isPlaying = ref<boolean>(true);
const candidateTheme = ref<"dark" | "light">("dark");
const prefersReducedMotion = ref<boolean>(false);

const effectiveCandidateTheme = computed<"dark" | "light">(() =>
  props.compact ? (isDark.value ? "dark" : "light") : candidateTheme.value,
);

let stepTimer: ReturnType<typeof setTimeout> | null = null;
let keyReleaseTimer: ReturnType<typeof setTimeout> | null = null;
let switchLeadTimer: ReturnType<typeof setTimeout> | null = null;
let typingTimer: ReturnType<typeof setTimeout> | null = null;

const currentCtxGroup = computed<ContextPairGroup>(
  () => CONTEXT_GROUPS[ctxGroupIdx.value] ?? CONTEXT_GROUPS[0],
);
const currentCtxOpt = computed<ContextOption>(
  () => currentCtxGroup.value.options[ctxOptIdx.value],
);
const currentToolbox = computed<ToolboxCase>(
  () => TOOLBOX_CASES[toolboxIdx.value] ?? TOOLBOX_CASES[0],
);
const currentTabScene = computed<TabCycleScene>(
  () => TAB_SCENES.find((s) => s.id === activeSceneId.value) ?? TAB_SCENES[0],
);
const activeTabVariant = computed<SentenceVariant>(
  () => currentTabScene.value.variants[cycleIndex.value] ?? currentTabScene.value.variants[0],
);

const fullPreedit = computed<string>(() => {
  if (activeSceneId.value === "context") return currentCtxGroup.value.pinyin;
  if (activeSceneId.value === "toolbox") return currentToolbox.value.preedit;
  return activeTabVariant.value.preedit;
});

const fullPrimaryText = computed<string>(() => {
  if (activeSceneId.value === "context") return currentCtxOpt.value.topText;
  if (activeSceneId.value === "toolbox") return currentToolbox.value.primaryText;
  return activeTabVariant.value.text;
});

const fullSyllables = computed<string[]>(() =>
  activeSceneId.value === "toolbox" ? Array.from(fullPreedit.value) : fullPreedit.value.split("'"),
);

const isTypingNow = computed<boolean>(
  () => Number.isFinite(typedCount.value) && typedCount.value < fullSyllables.value.length,
);

const displayPrompt = computed<string>(() => {
  if (activeSceneId.value === "context") return currentCtxOpt.value.contextText;
  if (activeSceneId.value === "toolbox") return currentToolbox.value.promptBefore;
  return currentTabScene.value.promptBefore;
});

const displayPreedit = computed<string>(() => {
  if (!isTypingNow.value) return fullPreedit.value;
  const n = Math.max(1, typedCount.value);
  if (activeSceneId.value === "toolbox") {
    return fullSyllables.value.slice(0, n).join("");
  }
  return fullSyllables.value.slice(0, n).join("'");
});

const displayFlypyKeys = computed<string>(() => {
  if (activeSceneId.value !== "flypy" || !currentTabScene.value.flypyKeys) return "";
  const keys = currentTabScene.value.flypyKeys;
  const n = isTypingNow.value ? Math.max(1, typedCount.value) : keys.length;
  return keys.slice(0, n).join(" ");
});

const displayPrimaryText = computed<string>(() => {
  if (!isTypingNow.value) return fullPrimaryText.value;
  if (activeSceneId.value === "toolbox") return displayPreedit.value;
  const chars = Array.from(fullPrimaryText.value);
  return chars.slice(0, Math.max(1, typedCount.value)).join("");
});

const displayPrimaryComment = computed<string>(() => {
  if (isTypingNow.value) return "";
  if (activeSceneId.value === "context") return currentCtxOpt.value.diffComment;
  if (activeSceneId.value === "toolbox") return currentToolbox.value.primaryComment;
  if (cycleIndex.value > 0) return activeTabVariant.value.diffComment ?? "";
  return hintRevealed.value ? "⇥" : "";
});

const pageCandidates = computed<CandidateItem[]>(() => {
  if (activeSceneId.value === "context") {
    const pages = currentCtxOpt.value.pages;
    if (candPage.value === 0) {
      const rest = isTypingNow.value ? pages[0].slice(0, 1) : pages[0];
      return [
        {
          text: displayPrimaryText.value,
          neuralUnderline: true,
          comment: displayPrimaryComment.value,
        },
        ...rest,
      ];
    }
    return pages[1];
  }
  if (activeSceneId.value === "toolbox") {
    const pages = currentToolbox.value.pages;
    if (candPage.value === 0) {
      const rest = isTypingNow.value ? [] : pages[0];
      return [
        {
          text: displayPrimaryText.value,
          neuralUnderline: false,
          comment: displayPrimaryComment.value,
        },
        ...rest,
      ];
    }
    return pages[1];
  }
  const pages = currentTabScene.value.extraPages;
  if (candPage.value === 0) {
    const rest = isTypingNow.value ? pages[0].slice(0, 1) : pages[0];
    return [
      {
        text: displayPrimaryText.value,
        neuralUnderline: true,
        comment: displayPrimaryComment.value,
      },
      ...rest,
    ];
  }
  return pages[1];
});

const hasPrevPage = computed(() => candPage.value > 0);
const hasNextPage = computed(() => candPage.value < 1);

const displayCaption = computed<string>(() => {
  if (activeSceneId.value === "context") {
    return "点击上方不同前文或候选词：同一串拼音随光标前文实时翻转首选结果。";
  }
  if (activeSceneId.value === "toolbox") return currentToolbox.value.note;
  return currentTabScene.value.caption;
});

const sentenceSegments = computed<TextSegment[]>(() =>
  computeDiffSegments(prevText.value, displayPrimaryText.value),
);

// =========================================================================
// Fluent 2 候选窗 rAF 物理引擎状态
// =========================================================================

const popupAnchorRef = ref<HTMLElement | null>(null);
const popupSizerRef = ref<HTMLElement | null>(null);
const preeditRowRef = ref<HTMLElement | null>(null);
const preeditTextRef = ref<HTMLElement | null>(null);
const candListRef = ref<HTMLElement | null>(null);
const candBtnRefs = new Map<number, HTMLButtonElement>();

function setCandBtnRef(idx: number, el: unknown) {
  if (el instanceof HTMLButtonElement) candBtnRefs.set(idx, el);
  else candBtnRefs.delete(idx);
}

const panelW = new Spring(0);
const panelH = new Spring(0);
const pillX = new Spring(0);
const pillY = new Spring(0);
const pillW = new Spring(0);
const pillH = new Spring(0);
const caretX = new Spring(0);
const entranceAlpha = new Tween(1);
const pageSlideX = new Tween(0);
const pageAlpha = new Tween(1);

let diffActive = false;
let diffStartMs = 0;
let rafId: number | null = null;
let prevMeasuredPreedit = "";
let prevCursorForSpring: number | null = null;
let panelHasSnapped = false;
let pillHasSnapped = false;
let caretHasSnapped = false;
let anchorMaxW = 0;

const anim = reactive({
  ready: false,
  panelMorphing: false,
  panelW: 0,
  panelH: 0,
  panelMaxW: 0,
  entranceAlpha: 1,
  entranceY: 0,
  pillVisible: false,
  pillX: 0,
  pillY: 0,
  pillW: 0,
  pillH: 0,
  caretVisible: false,
  caretX: 0,
  caretY: 0,
  pageSlideX: 0,
  pageAlpha: 1,
  diffActive: false,
  diffLiftY: 0,
  diffAlpha: 1,
  diffGlow: 0,
});

function hasAnyMotion(nowMs: number): boolean {
  const diffRunning =
    diffActive && Math.max(0, nowMs - diffStartMs) < Math.max(DIFF_LIFT_MS, DIFF_GLOW_MS);
  return (
    entranceAlpha.isActive(nowMs) ||
    panelW.isActive(nowMs) ||
    panelH.isActive(nowMs) ||
    pillX.isActive(nowMs) ||
    pillY.isActive(nowMs) ||
    pillW.isActive(nowMs) ||
    pillH.isActive(nowMs) ||
    caretX.isActive(nowMs) ||
    pageSlideX.isActive(nowMs) ||
    pageAlpha.isActive(nowMs) ||
    diffRunning
  );
}

function writeAnimFrame(nowMs: number) {
  const ea = Math.max(0, Math.min(1, entranceAlpha.value(nowMs)));
  const norm = Math.max(
    0,
    Math.min(1, (ea - ENTRANCE_INITIAL_ALPHA) / (1 - ENTRANCE_INITIAL_ALPHA)),
  );
  anim.entranceAlpha = ea;
  anim.entranceY = 4.5 * (1 - norm);

  const wActive = panelW.isActive(nowMs);
  const hActive = panelH.isActive(nowMs);
  anim.panelMorphing = wActive || hActive;
  anim.panelW = panelW.value(nowMs);
  anim.panelH = panelH.value(nowMs);

  anim.pillX = pillX.value(nowMs);
  anim.pillY = pillY.value(nowMs);
  anim.pillW = pillW.value(nowMs);
  anim.pillH = pillH.value(nowMs);

  anim.caretX = caretX.value(nowMs);
  anim.pageSlideX = pageSlideX.value(nowMs);
  anim.pageAlpha = Math.max(0, Math.min(1, pageAlpha.value(nowMs)));

  if (diffActive) {
    const elapsed = Math.max(0, nowMs - diffStartMs);
    if (elapsed >= Math.max(DIFF_LIFT_MS, DIFF_GLOW_MS)) {
      diffActive = false;
      anim.diffActive = false;
      anim.diffLiftY = 0;
      anim.diffAlpha = 1;
      anim.diffGlow = 0;
    } else {
      const lp = sampleFluentDecel(Math.min(1, elapsed / DIFF_LIFT_MS));
      const gt = Math.min(1, elapsed / DIFF_GLOW_MS);
      const glow =
        gt < 0.18
          ? sampleFluentDecel(gt / 0.18)
          : 1 - sampleEaseOutQuad((gt - 0.18) / 0.82);
      anim.diffActive = true;
      anim.diffLiftY = 3.5 * (1 - lp);
      anim.diffAlpha = 0.45 + 0.55 * lp;
      anim.diffGlow = Math.max(0, Math.min(1, glow));
    }
  } else {
    anim.diffActive = false;
    anim.diffLiftY = 0;
    anim.diffAlpha = 1;
    anim.diffGlow = 0;
  }
}

function tickMotion() {
  rafId = null;
  const nowMs = performance.now();
  writeAnimFrame(nowMs);
  if (hasAnyMotion(nowMs)) {
    rafId = requestAnimationFrame(tickMotion);
  }
}

function ensureMotionLoop() {
  if (typeof window === "undefined") return;
  if (rafId !== null) return;
  rafId = requestAnimationFrame(tickMotion);
}

interface MeasureOpts {
  immediate?: boolean;
  triggerEntrance?: boolean;
  triggerDiff?: boolean;
  pageDir?: -1 | 0 | 1;
}

function syncPopupGeometry(opts: MeasureOpts = {}) {
  if (typeof window === "undefined") return;
  const sizer = popupSizerRef.value;
  const anchor = popupAnchorRef.value;
  if (!sizer || !anchor) return;

  const nowMs = performance.now();
  const immediate = Boolean(opts.immediate || prefersReducedMotion.value);
  const availW = Math.floor(anchor.clientWidth);
  if (availW > 0) {
    anchorMaxW = availW;
    anim.panelMaxW = availW;
  }

  // 1. 面板真实目标尺寸（含 1px 边框）
  const sizerRect = sizer.getBoundingClientRect();
  const targetW = Math.min(Math.ceil(sizerRect.width) + 2, anchorMaxW > 0 ? anchorMaxW : 9999);
  const targetH = Math.ceil(sizerRect.height) + 2;

  if (!panelHasSnapped || immediate) {
    panelW.snap(targetW, nowMs);
    panelH.snap(targetH, nowMs);
    panelHasSnapped = true;
  } else {
    panelW.retarget(targetW, nowMs, PANEL_SPRING_OMEGA, false);
    panelH.retarget(targetH, nowMs, PANEL_SPRING_OMEGA, false);
  }

  // 2. 呼出微动效（135ms FluentDecel 0.35 -> 1.0，4.5px -> 0）
  if (opts.triggerEntrance && !immediate) {
    entranceAlpha.start(ENTRANCE_INITIAL_ALPHA, 1.0, nowMs, ENTRANCE_MS);
  } else if (immediate) {
    entranceAlpha.snap(1.0);
  }

  // 3. 翻页 ±4px 轻滑（90ms FluentDecel）
  const pageDir = opts.pageDir ?? 0;
  if (pageDir !== 0 && !immediate) {
    pageSlideX.start(4.0 * pageDir, 0, nowMs, PAGE_GLIDE_MS);
    pageAlpha.start(0.65, 1.0, nowMs, PAGE_GLIDE_MS);
  } else if (pageDir !== 0 || displayPreedit.value !== prevMeasuredPreedit || immediate) {
    pageSlideX.snap(0);
    pageAlpha.snap(1);
  }

  // 4. 焦点胶囊弹簧滑动（翻页时直接落位新页首项，杜绝跨栏回飞）
  const activeBtn = candBtnRefs.get(selectedCandIdx.value);
  if (activeBtn && candListRef.value) {
    const px = activeBtn.offsetLeft;
    const py = activeBtn.offsetTop;
    const pw = activeBtn.offsetWidth;
    const ph = activeBtn.offsetHeight;
    if (!pillHasSnapped || immediate || pageDir !== 0) {
      pillX.snap(px, nowMs);
      pillY.snap(py, nowMs);
      pillW.snap(pw, nowMs);
      pillH.snap(ph, nowMs);
      pillHasSnapped = true;
    } else {
      const omega =
        prevCursorForSpring !== selectedCandIdx.value ? PILL_SWITCH_OMEGA : PILL_TYPING_OMEGA;
      pillX.retarget(px, nowMs, omega, false);
      pillY.retarget(py, nowMs, omega, false);
      pillW.retarget(pw, nowMs, omega, false);
      pillH.retarget(ph, nowMs, omega, false);
    }
    anim.pillVisible = true;
  } else {
    anim.pillVisible = false;
  }

  // 5. 预编辑区 2px 光标弹簧跟随（支持折行末字精确坐标）
  const textEl = preeditTextRef.value;
  const rowEl = preeditRowRef.value;
  if (textEl && rowEl) {
    const rects = textEl.getClientRects();
    const rowRect = rowEl.getBoundingClientRect();
    const lastRect = rects[rects.length - 1];
    if (lastRect) {
      const targetCx = Math.max(0, lastRect.right - rowRect.left + 1.5);
      const targetCy = Math.max(0, lastRect.top - rowRect.top + (lastRect.height - 14) * 0.5);
      anim.caretY = targetCy;
      if (!caretHasSnapped || immediate) {
        caretX.snap(targetCx, nowMs);
        caretHasSnapped = true;
      } else {
        caretX.retarget(targetCx, nowMs, CARET_SPRING_OMEGA, false);
      }
      anim.caretVisible = true;
    }
  }

  // 6. Tab / 上下文差异子串微动效（145ms 上浮 + 280ms 柔光）
  if (opts.triggerDiff && !immediate && pageDir === 0) {
    diffActive = true;
    diffStartMs = nowMs;
  } else if (immediate || pageDir !== 0) {
    diffActive = false;
  }

  prevMeasuredPreedit = displayPreedit.value;
  prevCursorForSpring = selectedCandIdx.value;
  anim.ready = true;
  writeAnimFrame(nowMs);
  if (hasAnyMotion(nowMs)) ensureMotionLoop();
}

const popupStyle = computed(() => {
  const style: Record<string, string> = {};
  if (anim.ready && anim.panelMorphing) {
    style.width = `${anim.panelW.toFixed(2)}px`;
    style.height = `${anim.panelH.toFixed(2)}px`;
  }
  if (anim.entranceAlpha < 0.999 || anim.entranceY > 0.05) {
    style.opacity = anim.entranceAlpha.toFixed(3);
    style.transform = `translate3d(0, ${anim.entranceY.toFixed(2)}px, 0)`;
  }
  return style;
});

const sizerStyle = computed(() => {
  if (anim.panelMaxW <= 0) return undefined;
  return { maxWidth: `${anim.panelMaxW}px` };
});

const diffGlyphStyle = computed(() => {
  if (!anim.diffActive) return undefined;
  return {
    transform: `translate3d(0, ${anim.diffLiftY.toFixed(2)}px, 0)`,
    opacity: anim.diffAlpha.toFixed(3),
  };
});

// =========================================================================
// 交互与自动播放控制
// =========================================================================

function clearTimers() {
  if (stepTimer) {
    clearTimeout(stepTimer);
    stepTimer = null;
  }
  if (keyReleaseTimer) {
    clearTimeout(keyReleaseTimer);
    keyReleaseTimer = null;
  }
  if (switchLeadTimer) {
    clearTimeout(switchLeadTimer);
    switchLeadTimer = null;
  }
  if (typingTimer) {
    clearTimeout(typingTimer);
    typingTimer = null;
  }
}

function snapTypingComplete() {
  if (typingTimer) {
    clearTimeout(typingTimer);
    typingTimer = null;
  }
  typedCount.value = Infinity;
}

/** 逐音节实时敲入当前长句，用临界阻尼弹簧驱动面板宽度、胶囊与光标生长 */
function playTypingSequence(onDone: () => void) {
  if (typingTimer) {
    clearTimeout(typingTimer);
    typingTimer = null;
  }
  if (prefersReducedMotion.value || !isPlaying.value) {
    typedCount.value = Infinity;
    void nextTick(() => syncPopupGeometry({ triggerEntrance: true }));
    onDone();
    return;
  }

  const total = fullSyllables.value.length;
  if (total <= 1) {
    typedCount.value = Infinity;
    void nextTick(() => syncPopupGeometry({ triggerEntrance: true }));
    onDone();
    return;
  }

  prevText.value = "";
  candPage.value = 0;
  selectedCandIdx.value = 0;
  typedCount.value = 1;
  void nextTick(() => syncPopupGeometry({ triggerEntrance: true }));

  const perStepMs = activeSceneId.value === "toolbox" ? 72 : 88;
  const advance = () => {
    if (!isPlaying.value) {
      typedCount.value = Infinity;
      void nextTick(() => syncPopupGeometry());
      return;
    }
    if (typedCount.value >= total) {
      typedCount.value = Infinity;
      void nextTick(() => syncPopupGeometry());
      onDone();
      return;
    }
    typedCount.value += 1;
    const reachedEnd = typedCount.value >= total;
    if (reachedEnd) {
      typedCount.value = Infinity;
    }
    void nextTick(() => syncPopupGeometry());
    if (reachedEnd) {
      onDone();
    } else {
      typingTimer = setTimeout(advance, perStepMs);
    }
  };

  typingTimer = setTimeout(advance, perStepMs + 40);
}

function selectContextOption(optIndex: 0 | 1, fromManual: boolean) {
  if (fromManual) {
    isPlaying.value = false;
    clearTimers();
    snapTypingComplete();
  }
  if (optIndex === ctxOptIdx.value && candPage.value === 0 && selectedCandIdx.value === 0) return;
  prevText.value = displayPrimaryText.value;
  ctxOptIdx.value = optIndex;
  candPage.value = 0;
  selectedCandIdx.value = 0;
  transitionEpoch.value += 1;
  void nextTick(() => syncPopupGeometry({ triggerDiff: true }));
}

function selectContextGroup(groupIndex: number, fromManual: boolean) {
  if (fromManual) {
    isPlaying.value = false;
    clearTimers();
    snapTypingComplete();
  }
  prevText.value = "";
  ctxGroupIdx.value = groupIndex;
  ctxOptIdx.value = 0;
  candPage.value = 0;
  selectedCandIdx.value = 0;
  transitionEpoch.value += 1;
  if (fromManual) {
    void nextTick(() => syncPopupGeometry({ triggerEntrance: true }));
  }
}

function selectToolboxCase(index: number, fromManual: boolean) {
  if (fromManual) {
    isPlaying.value = false;
    clearTimers();
    snapTypingComplete();
  }
  if (index === toolboxIdx.value && candPage.value === 0 && selectedCandIdx.value === 0) return;
  prevText.value = "";
  toolboxIdx.value = index;
  candPage.value = 0;
  selectedCandIdx.value = 0;
  transitionEpoch.value += 1;
  if (fromManual) {
    void nextTick(() => syncPopupGeometry({ triggerEntrance: true }));
  }
}

function selectCandidate(index: number) {
  isPlaying.value = false;
  clearTimers();
  snapTypingComplete();
  if (index === selectedCandIdx.value) return;
  selectedCandIdx.value = index;
  void nextTick(() => syncPopupGeometry());
}

function setCandidatePage(nextPage: 0 | 1) {
  if (nextPage === candPage.value) return;
  isPlaying.value = false;
  clearTimers();
  snapTypingComplete();
  const dir: -1 | 1 = nextPage > candPage.value ? 1 : -1;
  candPage.value = nextPage;
  selectedCandIdx.value = 0;
  hoveredCandIdx.value = -1;
  void nextTick(() => syncPopupGeometry({ pageDir: dir }));
}

function applyVariantSwitch(nextIndex: number, resetHintOnWrap: boolean) {
  snapTypingComplete();
  prevText.value = activeTabVariant.value.text;
  cycleIndex.value = nextIndex;
  candPage.value = 0;
  selectedCandIdx.value = 0;
  hintRevealed.value = nextIndex === 0 ? !resetHintOnWrap : false;
  transitionEpoch.value += 1;
  void nextTick(() => syncPopupGeometry({ triggerDiff: true }));
}

function triggerTabTo(nextIndex: number, leadMs: number, resetHintOnWrap: boolean) {
  tabPressed.value = true;
  if (keyReleaseTimer) clearTimeout(keyReleaseTimer);
  keyReleaseTimer = setTimeout(
    () => {
      tabPressed.value = false;
    },
    leadMs > 0 ? 360 : 240,
  );

  if (switchLeadTimer) {
    clearTimeout(switchLeadTimer);
    switchLeadTimer = null;
  }

  if (leadMs > 0) {
    switchLeadTimer = setTimeout(() => {
      applyVariantSwitch(nextIndex, resetHintOnWrap);
    }, leadMs);
  } else {
    applyVariantSwitch(nextIndex, resetHintOnWrap);
  }
}

function scheduleNextFrame() {
  if (stepTimer) {
    clearTimeout(stepTimer);
    stepTimer = null;
  }
  if (!isPlaying.value) return;

  if (activeSceneId.value === "context") {
    dwellDurationMs.value = ctxOptIdx.value === 0 ? 2000 : 2300;
    dwellEpoch.value += 1;
    stepTimer = setTimeout(() => {
      if (ctxOptIdx.value === 0) {
        selectContextOption(1, false);
        scheduleNextFrame();
      } else {
        const nextGroup = (ctxGroupIdx.value + 1) % CONTEXT_GROUPS.length;
        selectContextGroup(nextGroup, false);
        playTypingSequence(() => scheduleNextFrame());
      }
    }, dwellDurationMs.value);
    return;
  }

  if (activeSceneId.value === "toolbox") {
    dwellDurationMs.value = 2400;
    dwellEpoch.value += 1;
    stepTimer = setTimeout(() => {
      selectToolboxCase((toolboxIdx.value + 1) % TOOLBOX_CASES.length, false);
      playTypingSequence(() => scheduleNextFrame());
    }, 2400);
    return;
  }

  if (cycleIndex.value === 0 && !hintRevealed.value) {
    dwellDurationMs.value = 1800;
    dwellEpoch.value += 1;
    stepTimer = setTimeout(() => {
      hintRevealed.value = true;
      void nextTick(() => syncPopupGeometry());
      stepTimer = setTimeout(() => {
        const total = currentTabScene.value.variants.length;
        triggerTabTo(1 % total, 120, false);
        stepTimer = setTimeout(() => scheduleNextFrame(), 180);
      }, 1050);
    }, 520);
    return;
  }

  const total = currentTabScene.value.variants.length;
  const dwellMs = cycleIndex.value === 0 ? 1500 : 2200;
  dwellDurationMs.value = dwellMs;
  dwellEpoch.value += 1;

  stepTimer = setTimeout(() => {
    const next = (cycleIndex.value + 1) % total;
    if (next === 0 && props.compact && (activeSceneId.value === "homophone" || activeSceneId.value === "segmentation")) {
      // 在精简 Tab 轮换标签下自动在「他 ↔ 她」与「实验 ↔ 试验」之间交替演示逐音节打字 + Tab 轻切
      activeSceneId.value = activeSceneId.value === "homophone" ? "segmentation" : "homophone";
      cycleIndex.value = 0;
      hintRevealed.value = false;
      playTypingSequence(() => scheduleNextFrame());
      return;
    }
    triggerTabTo(next, 120, next === 0);
    stepTimer = setTimeout(() => scheduleNextFrame(), 180);
  }, dwellMs);
}

function selectScene(id: SceneId) {
  clearTimers();
  activeSceneId.value = id;
  cycleIndex.value = 0;
  candPage.value = 0;
  selectedCandIdx.value = 0;
  hoveredCandIdx.value = -1;
  prevText.value = "";
  tabPressed.value = false;
  hintRevealed.value = !isPlaying.value;
  transitionEpoch.value += 1;
  if (isPlaying.value && !prefersReducedMotion.value) {
    playTypingSequence(() => scheduleNextFrame());
  } else {
    snapTypingComplete();
    void nextTick(() => syncPopupGeometry({ triggerEntrance: true }));
  }
}

function selectCompactTabPair(id: "homophone" | "segmentation") {
  isPlaying.value = false;
  clearTimers();
  snapTypingComplete();
  if (activeSceneId.value === id && cycleIndex.value === 0) return;
  activeSceneId.value = id;
  cycleIndex.value = 0;
  candPage.value = 0;
  selectedCandIdx.value = 0;
  hoveredCandIdx.value = -1;
  prevText.value = "";
  tabPressed.value = false;
  hintRevealed.value = true;
  transitionEpoch.value += 1;
  void nextTick(() => syncPopupGeometry({ triggerEntrance: true }));
}

function selectCompactFlypy() {
  isPlaying.value = false;
  clearTimers();
  snapTypingComplete();
  if (activeSceneId.value === "flypy") return;
  activeSceneId.value = "flypy";
  cycleIndex.value = 0;
  candPage.value = 0;
  selectedCandIdx.value = 0;
  hoveredCandIdx.value = -1;
  prevText.value = "";
  tabPressed.value = false;
  hintRevealed.value = true;
  transitionEpoch.value += 1;
  void nextTick(() => syncPopupGeometry({ triggerEntrance: true }));
}

function selectCompactToolbox(index: number) {
  isPlaying.value = false;
  clearTimers();
  snapTypingComplete();
  if (activeSceneId.value !== "toolbox") {
    activeSceneId.value = "toolbox";
    candPage.value = 0;
    selectedCandIdx.value = 0;
    hoveredCandIdx.value = -1;
    prevText.value = "";
    toolboxIdx.value = index;
    transitionEpoch.value += 1;
    void nextTick(() => syncPopupGeometry({ triggerEntrance: true }));
    return;
  }
  selectToolboxCase(index, true);
}

function handleManualTab() {
  isPlaying.value = false;
  clearTimers();
  snapTypingComplete();
  const total = currentTabScene.value.variants.length;
  triggerTabTo((cycleIndex.value + 1) % total, 0, false);
}

function jumpToVariant(index: number) {
  if (index === cycleIndex.value) return;
  isPlaying.value = false;
  clearTimers();
  snapTypingComplete();
  triggerTabTo(index, 0, false);
}

function togglePlayback() {
  isPlaying.value = !isPlaying.value;
  if (isPlaying.value) {
    if (activeSceneId.value === "context") {
      ctxOptIdx.value = 0;
      playTypingSequence(() => scheduleNextFrame());
    } else if (activeSceneId.value === "toolbox") {
      playTypingSequence(() => scheduleNextFrame());
    } else {
      cycleIndex.value = 0;
      hintRevealed.value = false;
      playTypingSequence(() => scheduleNextFrame());
    }
  } else {
    clearTimers();
    snapTypingComplete();
    tabPressed.value = false;
    if (cycleIndex.value === 0) {
      hintRevealed.value = true;
    }
    void nextTick(() => syncPopupGeometry());
  }
}

function toggleTheme() {
  candidateTheme.value = candidateTheme.value === "dark" ? "light" : "dark";
}

// =========================================================================
// 顶部场景 Tab 滑动滑块测量
// =========================================================================

const sceneTrackRef = ref<HTMLElement | null>(null);
const sceneBtnRefs = new Map<SceneId, HTMLButtonElement>();
const sceneThumb = ref({ left: 0, top: 0, width: 0, height: 0 });
const sceneThumbVisible = ref(false);
const sceneThumbAnimate = ref(false);
let sceneResizeObserver: ResizeObserver | null = null;
let anchorResizeObserver: ResizeObserver | null = null;

function setSceneBtnRef(id: SceneId, el: unknown) {
  if (el instanceof HTMLButtonElement) sceneBtnRefs.set(id, el);
  else sceneBtnRefs.delete(id);
}

function syncSceneThumb(animate = true) {
  const track = sceneTrackRef.value;
  const active = sceneBtnRefs.get(activeTabKey.value);
  if (!track || !active) {
    sceneThumbVisible.value = false;
    return;
  }
  if (!animate) sceneThumbAnimate.value = false;
  sceneThumb.value = {
    left: active.offsetLeft,
    top: active.offsetTop,
    width: active.offsetWidth,
    height: active.offsetHeight,
  };
  sceneThumbVisible.value = true;
  if (!animate) {
    requestAnimationFrame(() => {
      sceneThumbAnimate.value = true;
    });
  } else {
    sceneThumbAnimate.value = true;
  }
}

onMounted(() => {
  candidateTheme.value = isDark.value ? "dark" : "light";
  prefersReducedMotion.value = Boolean(
    window.matchMedia?.("(prefers-reduced-motion: reduce)").matches,
  );
  if (prefersReducedMotion.value) {
    isPlaying.value = false;
    hintRevealed.value = true;
  } else {
    hintRevealed.value = false;
    scheduleNextFrame();
  }

  void nextTick(() => {
    syncSceneThumb(false);
    syncPopupGeometry({ immediate: true });
  });

  if (typeof ResizeObserver !== "undefined") {
    if (sceneTrackRef.value) {
      sceneResizeObserver = new ResizeObserver(() => syncSceneThumb(false));
      sceneResizeObserver.observe(sceneTrackRef.value);
    }
    if (popupAnchorRef.value) {
      anchorResizeObserver = new ResizeObserver(() => {
        syncPopupGeometry({ immediate: true });
      });
      anchorResizeObserver.observe(popupAnchorRef.value);
    }
  }

  if (typeof document !== "undefined" && "fonts" in document) {
    void document.fonts.ready.then(() => {
      syncSceneThumb(false);
      syncPopupGeometry({ immediate: true });
    });
  }
});

watch(activeTabKey, () => {
  void nextTick(() => syncSceneThumb(true));
});

watch(
  () => props.compact,
  () => {
    void nextTick(() => {
      syncSceneThumb(false);
      syncPopupGeometry({ immediate: true });
    });
  },
);

watch(isDark, (val) => {
  candidateTheme.value = val ? "dark" : "light";
});

onBeforeUnmount(() => {
  clearTimers();
  if (rafId !== null) {
    cancelAnimationFrame(rafId);
    rafId = null;
  }
  sceneResizeObserver?.disconnect();
  anchorResizeObserver?.disconnect();
});
</script>

<template>
  <div class="ime-demo" :class="{ 'is-compact': props.compact }">
    <div class="ime-demo-bar">
      <div
        ref="sceneTrackRef"
        class="ime-scene-tabs"
        role="tablist"
        aria-label="Otoha V2 核心能力演示场景"
      >
        <span
          v-show="sceneThumbVisible"
          aria-hidden="true"
          class="ime-scene-thumb"
          :class="{ 'is-animated': sceneThumbAnimate }"
          :style="{
            width: `${sceneThumb.width}px`,
            height: `${sceneThumb.height}px`,
            transform: `translate3d(${sceneThumb.left}px, ${sceneThumb.top}px, 0)`,
          }"
        />
        <button
          v-for="tab in displayedSceneTabs"
          :key="tab.id"
          :ref="(el) => setSceneBtnRef(tab.id, el)"
          type="button"
          role="tab"
          :aria-selected="activeTabKey === tab.id"
          class="ime-scene-tab"
          :class="{ 'is-active': activeTabKey === tab.id }"
          @click="selectScene(tab.id)"
        >
          {{ tab.label }}
        </button>
      </div>

      <div class="ime-bar-tools">
        <button
          type="button"
          class="ime-tool-btn"
          :title="isPlaying ? '暂停自动演示' : '播放自动演示'"
          :aria-label="isPlaying ? '暂停自动演示' : '播放自动演示'"
          @click="togglePlayback"
        >
          <Pause v-if="isPlaying" :size="13" :stroke-width="1.7" />
          <Play v-else :size="13" :stroke-width="1.7" />
        </button>

        <button
          v-if="!props.compact"
          type="button"
          class="ime-tool-btn"
          :title="candidateTheme === 'dark' ? '切换候选窗为浅色主题' : '切换候选窗为深色主题'"
          @click="toggleTheme"
        >
          <Sun v-if="candidateTheme === 'dark'" :size="13" :stroke-width="1.7" />
          <Moon v-else :size="13" :stroke-width="1.7" />
          <span>{{ candidateTheme === "dark" ? "极光深" : "极光浅" }}</span>
        </button>
      </div>
    </div>

    <div class="ime-editor-canvas">
      <!-- 场景 1：上下文消歧（精简模式采用轻量分段切换条，非精简模式保留完整卡片） -->
      <div v-if="activeSceneId === 'context' && props.compact" class="ime-ctx-compact-bar">
        <div class="ime-compact-seg" role="radiogroup" aria-label="选择不同前文">
          <button
            v-for="(opt, oi) in currentCtxGroup.options"
            :key="opt.id"
            type="button"
            role="radio"
            :aria-checked="ctxOptIdx === oi"
            class="ime-compact-seg-btn"
            :class="{ 'is-active': ctxOptIdx === oi }"
            @click="selectContextOption(oi as 0 | 1, true)"
          >
            {{ opt.tag }}
          </button>
        </div>

        <div class="ime-ctx-groups">
          <button
            v-for="(grp, gi) in CONTEXT_GROUPS"
            :key="grp.id"
            type="button"
            class="ime-mini-pill"
            :class="{ 'is-active': ctxGroupIdx === gi }"
            @click="selectContextGroup(gi, true)"
          >
            {{ grp.label }}
          </button>
        </div>
      </div>

      <div v-else-if="activeSceneId === 'context'" class="ime-ctx-controls">
        <div class="ime-ctx-pair-row">
          <span class="ime-ctx-label">点击切换前文语境</span>
          <div class="ime-ctx-groups">
            <button
              v-for="(grp, gi) in CONTEXT_GROUPS"
              :key="grp.id"
              type="button"
              class="ime-mini-pill"
              :class="{ 'is-active': ctxGroupIdx === gi }"
              @click="selectContextGroup(gi, true)"
            >
              {{ grp.label }}
            </button>
          </div>
        </div>

        <div class="ime-ctx-options" role="radiogroup" aria-label="选择不同前文">
          <button
            v-for="(opt, oi) in currentCtxGroup.options"
            :key="opt.id"
            type="button"
            role="radio"
            :aria-checked="ctxOptIdx === oi"
            class="ime-ctx-opt-btn"
            :class="{ 'is-active': ctxOptIdx === oi }"
            @click="selectContextOption(oi as 0 | 1, true)"
          >
            <span class="ime-ctx-opt-tag">{{ opt.tag }}</span>
            <span class="ime-ctx-opt-text">{{ opt.contextText }}</span>
          </button>
        </div>
      </div>

      <!-- 精简模式：Tab 原地轻切子切换条（他 ↔ 她 / 实验 ↔ 试验） -->
      <div
        v-else-if="props.compact && activeTabKey === 'homophone'"
        class="ime-toolbox-pills"
        role="tablist"
        aria-label="Tab 轻切微歧义示例"
      >
        <button
          type="button"
          role="tab"
          :aria-selected="activeSceneId === 'homophone'"
          class="ime-mini-pill"
          :class="{ 'is-active': activeSceneId === 'homophone' }"
          @click="selectCompactTabPair('homophone')"
        >
          他 ↔ 她
        </button>
        <button
          type="button"
          role="tab"
          :aria-selected="activeSceneId === 'segmentation'"
          class="ime-mini-pill"
          :class="{ 'is-active': activeSceneId === 'segmentation' }"
          @click="selectCompactTabPair('segmentation')"
        >
          实验 ↔ 试验
        </button>
      </div>

      <!-- 精简模式：双拼与离线工具合并子切换条 -->
      <div
        v-else-if="props.compact && activeTabKey === 'flypy'"
        class="ime-toolbox-pills"
        role="tablist"
        aria-label="双拼与离线工具示例"
      >
        <button
          type="button"
          role="tab"
          :aria-selected="activeSceneId === 'flypy'"
          class="ime-mini-pill"
          :class="{ 'is-active': activeSceneId === 'flypy' }"
          @click="selectCompactFlypy"
        >
          小鹤双拼
        </button>
        <button
          v-for="(tc, ti) in TOOLBOX_CASES"
          :key="tc.id"
          type="button"
          role="tab"
          :aria-selected="activeSceneId === 'toolbox' && toolboxIdx === ti"
          class="ime-mini-pill otoha-num"
          :class="{ 'is-active': activeSceneId === 'toolbox' && toolboxIdx === ti }"
          @click="selectCompactToolbox(ti)"
        >
          {{ tc.label }}
        </button>
      </div>

      <!-- 非精简模式：离线工具箱快捷触发词 -->
      <div
        v-else-if="activeSceneId === 'toolbox'"
        class="ime-toolbox-pills"
        role="tablist"
        aria-label="离线工具箱示例"
      >
        <button
          v-for="(tc, ti) in TOOLBOX_CASES"
          :key="tc.id"
          type="button"
          role="tab"
          :aria-selected="toolboxIdx === ti"
          class="ime-mini-pill otoha-num"
          :class="{ 'is-active': toolboxIdx === ti }"
          @click="selectToolboxCase(ti, true)"
        >
          {{ tc.label }}
        </button>
      </div>

      <!-- 宿主编辑器输入行 -->
      <div class="ime-editor-line">
        <span class="ime-committed">{{ displayPrompt }}</span>
        <span class="ime-caret" aria-hidden="true"></span>
        <span v-if="displayFlypyKeys" class="ime-flypy-keys otoha-num">
          键码 {{ displayFlypyKeys }}
        </span>
      </div>

      <!-- 1:1 复刻 fcitx5-otoha-ui 的 Fluent 2 Mica 水平候选窗 -->
      <div ref="popupAnchorRef" class="ime-popup-anchor">
        <div
          class="ime-floating-popup"
          :class="effectiveCandidateTheme === 'dark' ? 'is-popup-dark' : 'is-popup-light'"
          :style="popupStyle"
        >
          <div ref="popupSizerRef" class="ime-popup-sizer" :style="sizerStyle">
            <!-- 预编辑行 + 弹簧跟随 2px 主色光标 -->
            <div ref="preeditRowRef" class="ime-popup-preedit otoha-num">
              <span ref="preeditTextRef" class="ime-preedit-text">{{ displayPreedit }}</span>
              <span
                v-show="anim.caretVisible"
                class="ime-popup-caret"
                aria-hidden="true"
                :style="{
                  transform: `translate3d(${anim.caretX.toFixed(2)}px, ${anim.caretY.toFixed(2)}px, 0)`,
                }"
              />
            </div>

            <!-- 内部分隔线（对应 paint.rs divider_y，两侧内缩 8px） -->
            <div class="ime-popup-divider" aria-hidden="true" />

            <!-- 单行水平候选条 + 物理滑动焦点胶囊 + 翻页箭头 -->
            <div
              class="ime-cand-bar"
              :style="{
                opacity: anim.pageAlpha.toFixed(3),
                transform: `translate3d(${anim.pageSlideX.toFixed(2)}px, 0, 0)`,
              }"
            >
              <div ref="candListRef" class="ime-cand-list" role="group" aria-label="候选词列表">
                <!-- 单元素绝对定位焦点胶囊 + 左侧 3px 圆角主色竖条 -->
                <span
                  v-show="anim.pillVisible"
                  class="ime-focus-pill"
                  aria-hidden="true"
                  :style="{
                    width: `${anim.pillW.toFixed(2)}px`,
                    height: `${anim.pillH.toFixed(2)}px`,
                    transform: `translate3d(${anim.pillX.toFixed(2)}px, ${anim.pillY.toFixed(2)}px, 0)`,
                  }"
                />

                <button
                  v-for="(item, idx) in pageCandidates"
                  :key="`${candPage}-${idx}`"
                  :ref="(el) => setCandBtnRef(idx, el)"
                  type="button"
                  class="ime-cand-btn"
                  :class="{
                    'is-active': selectedCandIdx === idx,
                    'is-hovered': hoveredCandIdx === idx && selectedCandIdx !== idx,
                  }"
                  :aria-pressed="selectedCandIdx === idx"
                  @click="selectCandidate(idx)"
                  @pointerenter="hoveredCandIdx = idx"
                  @pointerleave="hoveredCandIdx = -1"
                >
                  <span class="ime-cand-index otoha-num">{{ idx + 1 }}</span>

                  <!-- 仅第 1 页第 1 项执行 DiffSpanAnim（3.5px 上浮 + 柔光衰减） -->
                  <span
                    v-if="candPage === 0 && idx === 0"
                    class="ime-cand-text"
                    :class="{ 'is-neural-ul': item.neuralUnderline }"
                  >
                    <template
                      v-for="(seg, si) in sentenceSegments"
                      :key="`${transitionEpoch}-s-${si}`"
                    >
                      <span
                        class="ime-cand-seg"
                        :class="{ 'is-diff-seg': seg.changed && anim.diffActive }"
                      >
                        <span
                          v-if="seg.changed && anim.diffActive && anim.diffGlow > 0.01"
                          class="ime-diff-glow-bg"
                          aria-hidden="true"
                          :style="{ opacity: anim.diffGlow.toFixed(3) }"
                        />
                        <span
                          class="ime-cand-seg-text"
                          :style="seg.changed && anim.diffActive ? diffGlyphStyle : undefined"
                        >{{ seg.text }}</span>
                      </span>
                    </template>
                  </span>
                  <span
                    v-else
                    class="ime-cand-text"
                    :class="{ 'is-neural-ul': item.neuralUnderline }"
                  >
                    {{ item.text }}
                  </span>

                  <span
                    v-if="item.comment"
                    class="ime-cand-comment"
                    :class="{ 'is-hint-glyph': item.comment === '⇥' }"
                  >
                    {{ item.comment }}
                  </span>
                </button>
              </div>

              <!-- 翻页箭头（22×24px，1.5px 纤细折角） -->
              <div class="ime-pager">
                <button
                  type="button"
                  class="ime-pager-btn"
                  :disabled="!hasPrevPage"
                  aria-label="上一页候选"
                  @click="setCandidatePage(0)"
                >
                  <ChevronLeft :size="13" :stroke-width="1.5" />
                </button>
                <button
                  type="button"
                  class="ime-pager-btn"
                  :disabled="!hasNextPage"
                  aria-label="下一页候选"
                  @click="setCandidatePage(1)"
                >
                  <ChevronRight :size="13" :stroke-width="1.5" />
                </button>
              </div>
            </div>
          </div>
        </div>
      </div>

      <!-- 底部实体 Tab 键帽（仅 Tab 轮换场景显示） -->
      <div
        v-if="activeSceneId === 'homophone' || activeSceneId === 'segmentation' || activeSceneId === 'flypy'"
        class="ime-key-footer"
      >
        <button
          type="button"
          class="ime-tab-keycap"
          :class="{ 'is-pressed': tabPressed }"
          @click="handleManualTab"
        >
          <span class="ime-keycap-face otoha-num">
            <span>Tab</span>
            <span class="ime-keycap-glyph" aria-hidden="true">⇥</span>
          </span>
          <span class="ime-keycap-label">点击试按，原地轮换整句</span>
        </button>

        <div class="ime-step-cluster">
          <span class="ime-step-counter otoha-num">
            {{ cycleIndex + 1 }} / {{ currentTabScene.variants.length }}
          </span>
          <div class="ime-step-dots" role="group" aria-label="切换整句候选位置">
            <button
              v-for="(_, i) in currentTabScene.variants"
              :key="i"
              type="button"
              class="ime-step-dot"
              :class="{ 'is-active': i === cycleIndex }"
              :aria-label="`切换到第 ${i + 1} 路整句候选`"
              :aria-current="i === cycleIndex ? 'step' : undefined"
              @click="jumpToVariant(i)"
            >
              <span
                v-if="i === cycleIndex && isPlaying"
                :key="dwellEpoch"
                class="ime-step-dot-fill"
                :style="{ animationDuration: `${dwellDurationMs}ms` }"
              />
            </button>
          </div>
        </div>
      </div>

      <p v-if="!props.compact" class="ime-demo-note">{{ displayCaption }}</p>
    </div>
  </div>
</template>

<style scoped>
.ime-demo {
  border: 1px solid var(--otoha-border);
  border-top-color: var(--otoha-border-elevation-top);
  border-bottom-color: var(--otoha-border-elevation-bottom);
  border-radius: var(--otoha-radius-lg);
  background-color: var(--otoha-surface);
  box-shadow: var(--otoha-shadow-card);
  overflow: hidden;
}

.ime-demo-bar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
  padding: 8px 10px;
  border-bottom: 1px solid var(--otoha-border-subtle);
  background-color: var(--otoha-surface-subtle);
  flex-wrap: wrap;
}

/* Fluent 2 凹槽分段选择器 + 单元素物理滑动胶囊 */
.ime-scene-tabs {
  position: relative;
  display: inline-flex;
  align-items: center;
  gap: 2px;
  padding: 2px;
  border-radius: var(--otoha-radius-md);
  border: 1px solid var(--otoha-border-subtle);
  background-color: var(--otoha-bg-shell);
  flex-wrap: wrap;
  max-width: 100%;
}

.ime-scene-thumb {
  position: absolute;
  top: 0;
  left: 0;
  border-radius: calc(var(--otoha-radius-sm) - 0.5px);
  background-color: var(--otoha-surface-elevated);
  box-shadow: var(--otoha-shadow-segment);
  pointer-events: none;
  z-index: 0;
}

.ime-scene-thumb.is-animated {
  transition:
    transform 220ms var(--otoha-ease),
    width 220ms var(--otoha-ease),
    height 220ms var(--otoha-ease);
}

.ime-scene-tab {
  position: relative;
  z-index: 1;
  padding: 4px 9px;
  border-radius: calc(var(--otoha-radius-sm) - 0.5px);
  border: none;
  background: transparent;
  color: var(--vp-c-text-2);
  font-size: 12px;
  font-weight: 500;
  line-height: 1.35;
  white-space: nowrap;
  cursor: pointer;
  transition: color 150ms var(--otoha-ease-fluent);
}

.ime-scene-tab:hover {
  color: var(--vp-c-text-1);
}

.ime-scene-tab.is-active {
  color: var(--vp-c-text-1);
  font-weight: 600;
}

.ime-bar-tools {
  display: inline-flex;
  align-items: center;
  gap: 6px;
}

.ime-tool-btn {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 5px;
  padding: 4px 8px;
  border-radius: var(--otoha-radius-sm);
  border: 1px solid var(--otoha-border);
  border-top-color: var(--otoha-border-elevation-top);
  border-bottom-color: var(--otoha-border-elevation-bottom);
  background-color: var(--otoha-surface);
  color: var(--vp-c-text-2);
  font-size: 12px;
  font-weight: 500;
  line-height: 1.35;
  cursor: pointer;
  box-shadow: var(--otoha-shadow-card);
  transition:
    background-color 150ms var(--otoha-ease-fluent),
    border-color 150ms var(--otoha-ease-fluent),
    color 150ms var(--otoha-ease-fluent),
    transform 120ms var(--otoha-ease-fluent);
}

.ime-tool-btn:hover {
  background-color: var(--otoha-surface-elevated);
  border-color: var(--otoha-border-strong);
  color: var(--vp-c-text-1);
}

.ime-tool-btn:active {
  transform: scale(0.975);
}

.ime-editor-canvas {
  padding: 16px 18px 15px;
  display: flex;
  flex-direction: column;
  gap: 12px;
  background-color: var(--otoha-bg-page);
  background-image: var(--otoha-mica-sheen);
}

.ime-demo.is-compact .ime-editor-canvas {
  padding: 16px 18px 18px;
  gap: 14px;
}

.ime-ctx-compact-bar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
  flex-wrap: wrap;
}

.ime-compact-seg {
  display: inline-flex;
  align-items: center;
  gap: 2px;
  padding: 2px;
  border-radius: var(--otoha-radius-sm);
  border: 1px solid var(--otoha-border);
  background-color: var(--otoha-surface-subtle);
}

.ime-compact-seg-btn {
  padding: 4px 10px;
  border: none;
  border-radius: calc(var(--otoha-radius-xs) - 0.5px);
  background: transparent;
  color: var(--vp-c-text-2);
  font-size: 12px;
  font-weight: 500;
  line-height: 1.3;
  white-space: nowrap;
  cursor: pointer;
  transition:
    background-color 140ms var(--otoha-ease-fluent),
    color 140ms var(--otoha-ease-fluent),
    box-shadow 140ms var(--otoha-ease-fluent);
}

.ime-compact-seg-btn:hover {
  color: var(--vp-c-text-1);
}

.ime-compact-seg-btn.is-active {
  background-color: var(--otoha-surface-elevated);
  color: var(--vp-c-text-1);
  font-weight: 600;
  box-shadow: var(--otoha-shadow-segment);
}

/* 上下文消歧前文选择区（非精简模式） */
.ime-ctx-controls {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.ime-ctx-pair-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
  flex-wrap: wrap;
}

.ime-ctx-label {
  font-size: 11.5px;
  font-weight: 600;
  color: var(--vp-c-text-3);
}

.ime-ctx-groups,
.ime-toolbox-pills {
  display: inline-flex;
  align-items: center;
  gap: 4px;
  flex-wrap: wrap;
}

.ime-mini-pill {
  padding: 3px 9px;
  border-radius: var(--otoha-radius-xs);
  border: 1px solid var(--otoha-border);
  background-color: var(--otoha-surface-subtle);
  color: var(--vp-c-text-2);
  font-size: 11.5px;
  font-weight: 500;
  cursor: pointer;
  transition:
    border-color 150ms var(--otoha-ease-fluent),
    background-color 150ms var(--otoha-ease-fluent),
    color 150ms var(--otoha-ease-fluent),
    transform 120ms var(--otoha-ease-fluent);
}

.ime-mini-pill:hover {
  border-color: var(--otoha-border-strong);
  background-color: var(--otoha-nav-hover);
  color: var(--vp-c-text-1);
}

.ime-mini-pill:active {
  transform: scale(0.975);
}

.ime-mini-pill.is-active {
  border-color: var(--otoha-accent-border);
  background-color: var(--otoha-accent-soft);
  color: var(--otoha-accent-text);
  font-weight: 600;
}

.ime-ctx-options {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 8px;
}

@media (max-width: 560px) {
  .ime-ctx-options {
    grid-template-columns: 1fr;
  }
}

.ime-ctx-opt-btn {
  position: relative;
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  gap: 3px;
  padding: 8px 10px 8px 13px;
  border-radius: var(--otoha-radius-sm);
  border: 1px solid var(--otoha-border);
  border-top-color: var(--otoha-border-elevation-top);
  border-bottom-color: var(--otoha-border-elevation-bottom);
  background-color: var(--otoha-surface);
  box-shadow: var(--otoha-shadow-card);
  text-align: left;
  cursor: pointer;
  overflow: hidden;
  transition:
    border-color 150ms var(--otoha-ease-fluent),
    background-color 150ms var(--otoha-ease-fluent),
    box-shadow 160ms var(--otoha-ease-fluent),
    transform 120ms var(--otoha-ease-fluent);
}

.ime-ctx-opt-btn::before {
  content: "";
  position: absolute;
  left: 0;
  top: 50%;
  width: 3px;
  height: 16px;
  border-radius: 0 3px 3px 0;
  background-color: var(--otoha-accent);
  opacity: 0;
  transform: translateY(-50%) scaleY(0.45);
  transition:
    opacity 160ms var(--otoha-ease-fluent),
    transform 200ms var(--otoha-ease);
}

.ime-ctx-opt-btn:hover {
  border-color: var(--otoha-border-strong);
  background-color: var(--otoha-surface-elevated);
}

.ime-ctx-opt-btn:active {
  transform: scale(0.99);
}

.ime-ctx-opt-btn.is-active {
  border-color: var(--otoha-accent-border);
  background-color: var(--otoha-accent-soft);
}

.ime-ctx-opt-btn.is-active::before {
  opacity: 1;
  transform: translateY(-50%) scaleY(1);
}

.ime-ctx-opt-tag {
  font-size: 11px;
  font-weight: 600;
  color: var(--vp-c-text-3);
}

.ime-ctx-opt-btn.is-active .ime-ctx-opt-tag {
  color: var(--otoha-accent-text);
}

.ime-ctx-opt-text {
  font-size: 12.5px;
  line-height: 1.45;
  color: var(--vp-c-text-1);
}

.ime-editor-line {
  font-size: 15.5px;
  line-height: 1.5;
  color: var(--vp-c-text-1);
  display: flex;
  align-items: center;
  flex-wrap: wrap;
}

.ime-committed {
  color: var(--vp-c-text-1);
}

.ime-caret {
  display: inline-block;
  width: 2px;
  height: 1.12em;
  margin-left: 2px;
  background-color: var(--otoha-accent);
  animation: otoha-caret-blink 1.15s steps(1) infinite;
}

.ime-flypy-keys {
  margin-left: auto;
  padding: 2px 7px;
  border-radius: var(--otoha-radius-xs);
  border: 1px solid var(--otoha-border-subtle);
  background-color: var(--otoha-surface-subtle);
  font-size: 11px;
  line-height: 1.45;
  color: var(--vp-c-text-3);
  max-width: 100%;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

@keyframes otoha-caret-blink {
  0%,
  55% {
    opacity: 1;
  }
  56%,
  100% {
    opacity: 0;
  }
}

/* ========================================================================
   1:1 fcitx5-otoha-ui Fluent 2 Mica 悬浮候选窗（tokens.rs + paint.rs）
   ======================================================================== */

.ime-popup-anchor {
  width: 100%;
  min-width: 0;
  display: flex;
  justify-content: flex-start;
  padding-bottom: 6px;
}

.ime-floating-popup {
  position: relative;
  box-sizing: border-box;
  width: fit-content;
  max-width: 100%;
  border-radius: 10px;
  border: 1px solid var(--popup-border);
  border-bottom-color: var(--popup-border-bottom);
  background-color: var(--popup-panel-bg);
  background-image: radial-gradient(
    85% 95% at 12% 8%,
    var(--popup-mica-sheen) 0%,
    transparent 100%
  );
  box-shadow:
    inset 0 1px 0 var(--popup-border-top),
    var(--popup-shadow);
  backdrop-filter: blur(18px) saturate(1.15);
  -webkit-backdrop-filter: blur(18px) saturate(1.15);
  overflow: hidden;
  will-change: width, height, transform, opacity;
  transition:
    background-color 180ms var(--otoha-ease-fluent),
    border-color 180ms var(--otoha-ease-fluent);
}

/* 暗色：逐值对齐 Palette::for_theme(ThemeMode::Dark)，弱化文字微提至 WCAG AA */
.ime-floating-popup.is-popup-dark {
  --popup-panel-bg: rgba(37, 40, 47, 0.96);
  --popup-mica-sheen: rgba(36, 196, 182, 0.055);
  --popup-border: rgba(255, 255, 255, 0.085);
  --popup-border-top: rgba(255, 255, 255, 0.14);
  --popup-border-bottom: rgba(0, 0, 0, 0.36);
  --popup-divider: rgba(255, 255, 255, 0.065);
  --popup-pill-bg: rgba(50, 55, 66, 0.94);
  --popup-hover-bg: rgba(255, 255, 255, 0.065);
  --popup-pill-border: rgba(255, 255, 255, 0.09);
  --popup-pill-highlight: rgba(255, 255, 255, 0.12);
  --popup-primary: #24c4b6;
  --popup-neural-underline: rgba(36, 196, 182, 0.72);
  --popup-diff-glow: rgba(36, 196, 182, 0.28);
  --popup-text: #e6eaf2;
  --popup-text-active: #f7f9fc;
  --popup-text-secondary: #b7bfcb;
  --popup-text-muted: #98a2b2;
  --popup-label: #99a3b4;
  --popup-label-active: #24c4b6;
  --popup-pager: rgba(154, 164, 180, 0.92);
  --popup-pager-disabled: rgba(100, 110, 125, 0.42);
  --popup-shadow:
    0 1px 2px rgba(0, 0, 0, 0.22),
    0 6px 16px -2px rgba(0, 0, 0, 0.30),
    0 14px 28px -6px rgba(0, 0, 0, 0.34);
}

/* 浅色：逐值对齐 Palette::for_theme(ThemeMode::Light)，文字微压至 WCAG AA */
.ime-floating-popup.is-popup-light {
  --popup-panel-bg: rgba(250, 251, 253, 0.96);
  --popup-mica-sheen: rgba(13, 138, 128, 0.045);
  --popup-border: rgba(15, 23, 42, 0.085);
  --popup-border-top: rgba(255, 255, 255, 0.90);
  --popup-border-bottom: rgba(15, 23, 42, 0.16);
  --popup-divider: rgba(15, 23, 42, 0.065);
  --popup-pill-bg: rgba(236, 241, 246, 0.96);
  --popup-hover-bg: rgba(15, 23, 42, 0.055);
  --popup-pill-border: rgba(15, 23, 42, 0.075);
  --popup-pill-highlight: rgba(255, 255, 255, 0.95);
  --popup-primary: #0d8a80;
  --popup-neural-underline: rgba(13, 138, 128, 0.65);
  --popup-diff-glow: rgba(13, 138, 128, 0.18);
  --popup-text: #1f2937;
  --popup-text-active: #0f172a;
  --popup-text-secondary: #4b5563;
  --popup-text-muted: #556173;
  --popup-label: #5b6472;
  --popup-label-active: #0a6d65;
  --popup-pager: rgba(75, 85, 99, 0.88);
  --popup-pager-disabled: rgba(156, 163, 175, 0.48);
  --popup-shadow:
    0 1px 2px rgba(15, 23, 42, 0.06),
    0 6px 14px -2px rgba(15, 23, 42, 0.10),
    0 14px 26px -6px rgba(15, 23, 42, 0.14);
}

.ime-popup-sizer {
  box-sizing: border-box;
  width: max-content;
  max-width: 100%;
  padding: 6px 7px;
  display: flex;
  flex-direction: column;
}

/* 预编辑行（PREEDIT_PAD_X = 8, PREEDIT_PAD_Y = 4） */
.ime-popup-preedit {
  position: relative;
  padding: 4px 10px 4px 8px;
  font-size: 12.5px;
  font-weight: 500;
  line-height: 1.45;
  letter-spacing: 0.005em;
  color: var(--popup-text-secondary);
  overflow-wrap: break-word;
  word-break: break-word;
}

.ime-preedit-text {
  display: inline;
}

/* 2px 主色圆头光标（Spring CARET_SPRING_OMEGA = 50.0） */
.ime-popup-caret {
  position: absolute;
  top: 0;
  left: 0;
  width: 2px;
  height: 14px;
  border-radius: 1px;
  background-color: var(--popup-primary);
  pointer-events: none;
  will-change: transform;
}

/* 内部分隔线（paint.rs：左右内缩 8px） */
.ime-popup-divider {
  height: 1px;
  margin: 3px 1px 4px;
  background-color: var(--popup-divider);
}

/* 水平单行候选条（PAGE_GLIDE_MS = 90ms 位移容器） */
.ime-cand-bar {
  display: flex;
  align-items: center;
  gap: 4px;
  will-change: transform, opacity;
}

.ime-cand-list {
  position: relative;
  display: flex;
  align-items: center;
  flex-wrap: nowrap;
  gap: 3px;
  min-width: 0;
}

@media (max-width: 600px) {
  .ime-cand-list {
    flex-wrap: wrap;
  }
}

/* 单元素物理滑动焦点胶囊（PILL_RADIUS = 6.5px + ControlElevationBorder + 左侧 3px 竖条） */
.ime-focus-pill {
  position: absolute;
  top: 0;
  left: 0;
  border-radius: 6.5px;
  border: 1px solid var(--popup-pill-border);
  background-color: var(--popup-pill-bg);
  box-shadow: inset 0 1px 0 var(--popup-pill-highlight);
  pointer-events: none;
  z-index: 0;
  will-change: transform, width, height;
}

.ime-focus-pill::before {
  content: "";
  position: absolute;
  left: 3px;
  top: 50%;
  width: 3px;
  height: clamp(11px, 50%, 16px);
  border-radius: 1.5px;
  background-color: var(--popup-primary);
  transform: translateY(-50%);
}

/* 候选词按钮（ITEM_PAD_Y = 5, ITEM_PAD_LEFT = 11, ITEM_PAD_RIGHT = 10） */
.ime-cand-btn {
  position: relative;
  z-index: 1;
  display: inline-flex;
  align-items: baseline;
  gap: 5px;
  padding: 5px 10px 5px 11px;
  border: none;
  border-radius: 6.5px;
  background: transparent;
  color: var(--popup-text);
  font-size: 14px;
  font-weight: 500;
  line-height: 1.38;
  white-space: nowrap;
  cursor: pointer;
  transition:
    background-color 110ms var(--otoha-ease-fluent),
    color 110ms ease;
}

.ime-cand-btn.is-hovered {
  background-color: var(--popup-hover-bg);
}

.ime-cand-btn.is-active {
  color: var(--popup-text-active);
  font-weight: 600;
}

.ime-cand-index {
  font-size: 11.5px;
  font-weight: 500;
  color: var(--popup-label);
  flex-shrink: 0;
}

.ime-cand-btn.is-active .ime-cand-index {
  color: var(--popup-label-active);
  font-weight: 600;
}

.ime-cand-text {
  position: relative;
  display: inline-block;
  padding-bottom: 1.5px;
}

/* 精致圆头神经预测下划线（1.5px 线宽，对齐 paint.rs line 613） */
.ime-cand-text.is-neural-ul::after {
  content: "";
  position: absolute;
  left: 0.5px;
  right: 0.5px;
  bottom: 0;
  height: 1.5px;
  border-radius: 999px;
  background-color: var(--popup-neural-underline);
  pointer-events: none;
}

/* Tab / 上下文差异子串：柔光层锚定底线，字形层独立上浮 3.5px */
.ime-cand-seg {
  position: relative;
  display: inline-block;
}

.ime-diff-glow-bg {
  position: absolute;
  left: -2.5px;
  right: -2.5px;
  top: 1px;
  bottom: 0.5px;
  border-radius: 4.5px;
  background-color: var(--popup-diff-glow);
  pointer-events: none;
  z-index: 0;
}

.ime-cand-seg-text {
  position: relative;
  display: inline-block;
  z-index: 1;
}

.ime-cand-comment {
  font-size: 11.5px;
  font-weight: 500;
  margin-left: 1px;
  color: var(--popup-text-muted);
  white-space: nowrap;
}

.ime-cand-comment.is-hint-glyph {
  color: var(--popup-label-active);
}

/* 右对齐翻页箭头（PAGER_BTN_W = 22, PAGER_BTN_H = 24） */
.ime-pager {
  display: inline-flex;
  align-items: center;
  gap: 1px;
  margin-left: 2px;
  padding-left: 3px;
  flex-shrink: 0;
  align-self: center;
}

.ime-pager-btn {
  width: 22px;
  height: 24px;
  padding: 0;
  border: none;
  border-radius: 5px;
  background: transparent;
  color: var(--popup-pager);
  display: inline-flex;
  align-items: center;
  justify-content: center;
  cursor: pointer;
  transition:
    background-color 110ms var(--otoha-ease-fluent),
    color 110ms ease;
}

.ime-pager-btn:hover:not(:disabled) {
  background-color: var(--popup-hover-bg);
  color: var(--popup-text-active);
}

.ime-pager-btn:disabled {
  color: var(--popup-pager-disabled);
  cursor: default;
}

/* 底部实体 Tab 键帽 */
.ime-key-footer {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  padding-top: 2px;
  flex-wrap: wrap;
}

.ime-tab-keycap {
  display: inline-flex;
  align-items: center;
  gap: 10px;
  padding: 0;
  border: none;
  background: transparent;
  cursor: pointer;
  color: var(--vp-c-text-2);
}

.ime-keycap-face {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  padding: 4px 11px;
  border-radius: var(--otoha-radius-sm);
  border: 1px solid var(--otoha-border-strong);
  background-color: var(--otoha-surface);
  color: var(--vp-c-text-1);
  font-size: 12.5px;
  font-weight: 600;
  box-shadow:
    inset 0 1px 0 var(--otoha-card-highlight),
    inset 0 -2px 0 var(--otoha-border-strong),
    0 1px 2px rgba(0, 0, 0, 0.12);
  transform: translateY(0);
  transition:
    transform 160ms var(--otoha-ease),
    box-shadow 160ms var(--otoha-ease),
    border-color 150ms var(--otoha-ease-fluent),
    background-color 150ms var(--otoha-ease-fluent),
    color 150ms var(--otoha-ease-fluent);
}

.ime-tab-keycap:hover .ime-keycap-face {
  border-color: var(--otoha-accent-border);
  background-color: var(--otoha-surface-elevated);
  color: var(--otoha-accent-text);
}

.ime-tab-keycap.is-pressed .ime-keycap-face,
.ime-tab-keycap:active .ime-keycap-face {
  transform: translateY(1.5px);
  box-shadow: inset 0 1px 0 rgba(0, 0, 0, 0.08);
  border-color: var(--otoha-accent-border);
  background-color: var(--otoha-accent-soft);
  color: var(--otoha-accent-text);
}

.ime-keycap-glyph {
  font-size: 13px;
  opacity: 0.85;
}

.ime-keycap-label {
  font-size: 12.5px;
  color: var(--vp-c-text-2);
}

.ime-tab-keycap:hover .ime-keycap-label {
  color: var(--vp-c-text-1);
}

.ime-step-cluster {
  display: inline-flex;
  align-items: center;
  gap: 9px;
}

.ime-step-counter {
  font-size: 11.5px;
  font-variant-numeric: tabular-nums;
  color: var(--vp-c-text-3);
}

.ime-step-dots {
  display: inline-flex;
  align-items: center;
  gap: 5px;
}

.ime-step-dot {
  position: relative;
  overflow: hidden;
  width: 6px;
  height: 6px;
  padding: 0;
  border: none;
  border-radius: 999px;
  background-color: var(--otoha-border-strong);
  cursor: pointer;
  transition:
    width 220ms var(--otoha-ease),
    background-color 200ms var(--otoha-ease-fluent);
}

.ime-step-dot.is-active {
  width: 24px;
  background-color: var(--otoha-accent-soft);
}

.ime-step-dot.is-active:not(:has(.ime-step-dot-fill)) {
  background-color: var(--otoha-accent);
}

.ime-step-dot-fill {
  position: absolute;
  inset: 0;
  border-radius: 999px;
  background-color: var(--otoha-accent);
  transform-origin: left center;
  animation: otoha-dwell-progress linear forwards;
}

@keyframes otoha-dwell-progress {
  0% {
    transform: scaleX(0);
  }
  100% {
    transform: scaleX(1);
  }
}

.ime-demo-note {
  margin: 0;
  font-size: 12.5px;
  line-height: 1.6;
  color: var(--vp-c-text-3);
}

@media (prefers-reduced-motion: reduce) {
  .ime-caret,
  .ime-step-dot-fill {
    animation: none !important;
  }

  .ime-scene-thumb.is-animated,
  .ime-scene-tab,
  .ime-tool-btn,
  .ime-compact-seg-btn,
  .ime-mini-pill,
  .ime-ctx-opt-btn,
  .ime-ctx-opt-btn::before,
  .ime-floating-popup,
  .ime-cand-btn,
  .ime-pager-btn,
  .ime-keycap-face,
  .ime-step-dot {
    transition: none !important;
  }
}
</style>
