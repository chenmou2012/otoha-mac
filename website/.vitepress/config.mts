/**
 * Otoha 音羽输入法官方网站与文档站 VitePress 配置。
 * 许可证：GPL-3.0-or-later
 */

import { defineConfig } from "vitepress";
import sitePkg from "../package.json";

const SITE_URL = "https://otoha.madoromi.dev";
const GITHUB_URL = "https://github.com/sakura-madoromi/otoha-ime";
const APP_VERSION = sitePkg.version;

const developerSidebar = [
  {
    text: "架构与隐私",
    items: [
      { text: "系统架构与跨平台共享核心", link: "/spec/architecture" },
      { text: "隐私边界与诊断采集", link: "/security/privacy-architecture" },
      { text: "独立核验 SHA-256 与 GPG 签名", link: "/security/verification" },
      { text: "安全策略与漏洞披露", link: "/security/policy" },
    ],
  },
  {
    text: "规范与命令行",
    items: [
      { text: "otohactl 命令行参考", link: "/spec/cli-reference" },
      { text: "OMP v2.0 原生模型包规范", link: "/spec/omp-v2" },
      { text: "OLP v1.0 独立词库包规范", link: "/spec/olp-v1" },
      { text: "ORP v1.0 可编程规则包规范", link: "/spec/orp-v1" },
      { text: "更新、签名与遥测协议", link: "/spec/update-protocol" },
    ],
  },
  {
    text: "构建与维护",
    items: [
      { text: "从源码构建与测试", link: "/spec/building-from-source" },
      { text: "自托管更新与统计服务", link: "/spec/self-hosting-update-server" },
      { text: "发版标准流程（Release SOP）", link: "/spec/release-sop" },
      { text: "参与贡献与工程约定", link: "/spec/contributing" },
      { text: "更新日志（Changelog）", link: "/changelog" },
    ],
  },
];

export default defineConfig({
  title: "Otoha 音羽输入法",
  description:
    "为 Linux（Fcitx5）打造的本地上下文感知中文神经整句输入法：纯 Rust Native SIMD 推理、8-Crate 编译期零网络审计、OMP v2 + OLP + ORP 模块化生态与 AI Agent / SAE 模型定制。",
  lang: "zh-CN",
  cleanUrls: true,
  lastUpdated: true,
  ignoreDeadLinks: false,

  sitemap: {
    hostname: SITE_URL,
  },

  head: [
    ["link", { rel: "icon", type: "image/svg+xml", href: "/favicon.svg" }],
    ["meta", { name: "theme-color", content: "#f8f9fb", media: "(prefers-color-scheme: light)" }],
    ["meta", { name: "theme-color", content: "#1c1d21", media: "(prefers-color-scheme: dark)" }],
    ["meta", { property: "og:type", content: "website" }],
    ["meta", { property: "og:site_name", content: "Otoha 音羽输入法" }],
    ["meta", { property: "og:title", content: "Otoha 音羽输入法 · 本地上下文神经整句输入法" }],
    [
      "meta",
      {
        property: "og:description",
        content:
          "面向 Linux（Fcitx5）的纯 Rust 原生 SIMD 本地上下文整句输入法，8-Crate 编译期零网络审计，代码 GPL-3.0 与神经权重 Apache-2.0 分层开源。",
      },
    ],
    ["meta", { property: "og:url", content: SITE_URL }],
  ],

  locales: {
    root: {
      label: "简体中文",
      lang: "zh-CN",
    },
  },

  markdown: {
    math: true,
    lineNumbers: false,
    theme: {
      light: "github-light",
      dark: "github-dark-dimmed",
    },
    config(md) {
      const defaultFence = md.renderer.rules.fence;
      md.renderer.rules.fence = (tokens, idx, options, env, self) => {
        const token = tokens[idx];
        if (token.info.trim().toLowerCase() === "mermaid") {
          const encoded = encodeURIComponent(token.content);
          return `<ClientOnly><MermaidDiagram code="${encoded}" /></ClientOnly>`;
        }
        return defaultFence
          ? defaultFence(tokens, idx, options, env, self)
          : self.renderToken(tokens, idx, options);
      };
    },
  },

  themeConfig: {
    logo: {
      src: "/assets/otoha-mark.svg",
      alt: "Otoha 音羽输入法",
    },
    siteTitle: "Otoha 音羽",

    nav: [
      { text: "指南", link: "/guide/getting-started", activeMatch: "^/guide/" },
      { text: "下载", link: "/download", activeMatch: "^/download" },
      { text: "模型与评测", link: "/models/catalog", activeMatch: "^/models/" },
      { text: "开发者", link: "/spec/architecture", activeMatch: "^/(spec|security)/" },
      {
        text: `v${APP_VERSION}`,
        items: [
          {
            text: "更新日志（Changelog）",
            link: "/changelog",
          },
          {
            text: `GitHub Release v${APP_VERSION}`,
            link: `${GITHUB_URL}/releases/tag/v${APP_VERSION}`,
          },
          {
            text: "线上签名更新目录",
            link: "https://api.otoha.madoromi.dev/v1/catalog",
          },
          {
            text: "提交问题与反馈",
            link: `${GITHUB_URL}/issues`,
          },
        ],
      },
    ],

    sidebar: {
      "/guide/": [
        {
          text: "入门教程",
          items: [
            { text: "快速上手", link: "/guide/getting-started" },
            { text: "Linux（Fcitx5）安装", link: "/guide/install-linux" },
          ],
        },
        {
          text: "日常使用",
          items: [
            { text: "Studio 与日常输入体验", link: "/guide/studio-and-models" },
            { text: "用 AI Agent + SAE 定制模型", link: "/guide/sae-customization" },
            { text: "更新、公告与匿名统计", link: "/guide/updates-and-announcements" },
            { text: "常见问题与排障", link: "/guide/faq" },
          ],
        },
        {
          text: "了解 Otoha",
          items: [
            { text: "核心概念与工作原理", link: "/guide/how-it-works" },
            { text: "平台支持与社区共建", link: "/guide/platform-support" },
          ],
        },
      ],
      "/models/": [
        {
          text: "模型与评测",
          items: [
            { text: "模型选型与官方 .omp 卡", link: "/models/catalog" },
            { text: "OtohaBench v1.5.1 实测评测", link: "/models/benchmarks" },
            { text: "分层开源许可证指南", link: "/models/licensing" },
          ],
        },
      ],
      "/spec/": developerSidebar,
      "/security/": developerSidebar,
    },

    outline: {
      level: [2, 3],
      label: "本页目录",
    },

    docFooter: {
      prev: "上一篇",
      next: "下一篇",
    },

    lastUpdated: {
      text: "最后更新于",
      formatOptions: {
        dateStyle: "short",
        timeStyle: "short",
      },
    },

    editLink: {
      // VitePress 会通过函数源码序列化到客户端/SSR 运行，因此映射表与仓库地址必须内联在函数体内。
      pattern: ({ filePath }) => {
        const syncedSources: Record<string, string> = {
          "spec/architecture.md": "docs/ARCHITECTURE.md",
          "spec/omp-v2.md": "docs/MODEL_STANDARD_V2.md",
          "spec/olp-v1.md": "docs/LEXICON_STANDARD_V1.md",
          "spec/orp-v1.md": "docs/RULE_STANDARD_V1.md",
          "spec/update-protocol.md": "docs/UPDATE_PROTOCOL.md",
          "spec/contributing.md": "CONTRIBUTING.md",
          "security/policy.md": "SECURITY.md",
        };
        const repoPath = syncedSources[filePath] ?? `website/${filePath}`;
        return `https://github.com/sakura-madoromi/otoha-ime/edit/main/${repoPath}`;
      },
      text: "在 GitHub 上改进此页",
    },

    returnToTopLabel: "回到顶部",
    sidebarMenuLabel: "导航菜单",
    darkModeSwitchLabel: "外观主题",
    lightModeSwitchTitle: "切换到浅色主题",
    darkModeSwitchTitle: "切换到深色主题",

    search: {
      provider: "local",
      options: {
        miniSearch: {
          options: {
            // 将连续汉字与英文词元一并切分，提升中文检索召回
            tokenize: (text: string) => {
              const tokens = text
                .toLowerCase()
                .split(/[\s\-_/.,;:()[\]{}<>"'`~!?|+=\\]+/)
                .filter(Boolean);
              const out: string[] = [];
              for (const token of tokens) {
                out.push(token);
                const hanRuns = token.match(/[\u4e00-\u9fff]+/g);
                if (hanRuns) {
                  for (const run of hanRuns) {
                    for (let i = 0; i < run.length; i += 1) {
                      out.push(run[i]);
                      if (i + 1 < run.length) {
                        out.push(run.slice(i, i + 2));
                      }
                    }
                  }
                }
              }
              return out;
            },
          },
        },
        translations: {
          button: {
            buttonText: "搜索文档",
            buttonAriaLabel: "搜索文档",
          },
          modal: {
            displayDetails: "显示详情",
            resetButtonTitle: "清除查询",
            backButtonTitle: "关闭搜索",
            noResultsText: "未找到匹配文档",
            footer: {
              selectText: "选择",
              navigateText: "切换",
              closeText: "关闭",
            },
          },
        },
      },
    },

    socialLinks: [{ icon: "github", link: GITHUB_URL }],

    footer: {
      message:
        "代码遵循 GPL-3.0-or-later，神经网络权重与 SAE 特征包遵循 Apache-2.0 · 面向 Linux（Fcitx5）官方维护",
      copyright: "Otoha 音羽输入法开源项目",
    },
  },
});
