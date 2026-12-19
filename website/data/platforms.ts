/**
 * 跨平台维护状态与社区认领单一数据源。
 * 供 /guide/platform-support 页的 PlatformSupportGrid 使用。
 * 许可证：GPL-3.0-or-later
 */

export type PlatformTierId = "linux" | "macos" | "windows";

export interface PlatformTierSpec {
  id: PlatformTierId;
  name: string;
  statusTag: string;
  /** 面向普通用户的诚实一句话边界说明 */
  summary: string;
  /** 发版保障与测试范围 */
  guarantee: string;
  /** 平台前端技术栈与入口路径 */
  frontendStack: string;
  frontendPath: string;
  /** 是否招募或欢迎社区共同维护 */
  recruiting: boolean;
  recruitingCta?: string;
  recruitingSkills?: string[];
  primaryActionLabel: string;
  primaryActionHref: string;
}

export const GITHUB_REPO_URL = "https://github.com/sakura-madoromi/otoha-ime";

/** 生成结构化预填参数的 GitHub New Issue 维护者认领链接 */
export function buildMaintainerIssueUrl(platform: "windows" | "macos"): string {
  const isWin = platform === "windows";
  const title = isWin
    ? "[Maintainer] 申请认领 Windows 平台维护"
    : "[Maintainer] 参与 macOS 平台社区维护";
  const labels = isWin
    ? "help wanted,platform:windows,maintainer"
    : "help wanted,platform:macos,maintainer";
  const body = isWin
    ? [
        "### 申请维护平台",
        "- 平台：Windows 10 / 11（历史源码骨架）",
        "- 对应目录：`frontends/windows-weasel/`、`packaging/windows/`",
        "",
        "### 熟悉的技术栈",
        "- [ ] Windows TSF / C++ / Weasel",
        "- [ ] Inno Setup / PowerShell / Windows 打包签名",
        "- [ ] Rust FFI (`otoha-session` C99 ABI)",
        "",
        "### 可投入的维护方式与近期想解决的问题",
        "（请简单介绍你的开发经验、常用 Windows 环境以及希望协助的方向）",
      ].join("\n")
    : [
        "### 参与维护平台",
        "- 平台：macOS（社区推进中）",
        "- 对应目录：`frontends/macos/`、`crates/otoha-svc/src/service/macos.rs`",
        "",
        "### 熟悉的技术栈",
        "- [ ] Swift / Objective-C / InputMethodKit (IMK)",
        "- [ ] Rust FFI (`otoha-session` / `otoha-ui-renderer` C ABI)",
        "- [ ] macOS `.app` / `.dmg` / Homebrew 打包与签名公证",
        "",
        "### 可投入的维护方式与近期想推进的目标",
        "（请简单介绍你的开发经验、常用 macOS 硬件/系统版本以及希望推进的里程碑）",
      ].join("\n");

  const params = new URLSearchParams({ title, labels, body });
  return `${GITHUB_REPO_URL}/issues/new?${params.toString()}`;
}

export const SHARED_CORE_ADVANTAGE =
  "纯 Rust SIMD 推理核心库（otoha-rt）、会话状态机（otoha-session，C99 ABI）与候选框光栅渲染器（otoha-ui-renderer）均保持跨平台解耦；社区维护者无需重写拼音切分或神经推理，只需专注系统前端与打包。";

export const PLATFORM_TIERS: PlatformTierSpec[] = [
  {
    id: "linux",
    name: "Linux",
    statusTag: "官方维护",
    summary:
      "唯一官方维护与预编译发版平台，覆盖主流 x86_64 发行版与不可变系统（--no-sudo）。",
    guarantee: "发版前实机回归；CI 全套测试、8-Crate 零网络审计与便携包构建均以 Linux 为目标。",
    frontendStack: "Fcitx5 5.1+ 原生插件（fcitx5-otoha / fcitx5-otoha-ui）· systemd\u00A0\u2011\u2011user",
    frontendPath: "frontends/fcitx5/",
    recruiting: false,
    primaryActionLabel: "获取 Linux 安装命令",
    primaryActionHref: "/download",
  },
  {
    id: "macos",
    name: "macOS",
    statusTag: "社区推进",
    summary:
      "由社区通过 PR 持续推进，已合入纯 Rust Fluent 2 候选框移植、launchd 托管、离线模型探测与双 App 本地打包脚本；官方暂不提供预编译与 CI 验证。",
    guarantee: "需从源码按 frontends/macos/README.md 在本机构建，欢迎熟悉 Apple 生态的开发者共同维护。",
    frontendStack: "Swift / InputMethodKit + otoha-ui-renderer · launchd",
    frontendPath: "frontends/macos/",
    recruiting: true,
    recruitingCta: "参与 macOS 维护",
    recruitingSkills: ["Swift / InputMethodKit", "C ABI 桥接", "macOS 签名公证 / Homebrew"],
    primaryActionLabel: "查看 macOS 源码与构建说明",
    primaryActionHref: `${GITHUB_REPO_URL}/tree/main/frontends/macos`,
  },
  {
    id: "windows",
    name: "Windows 10 / 11",
    statusTag: "历史归档",
    summary:
      "已停止官方维护与发版构建，仓库保留独立命名空间 Weasel TSF 前端与 Inno Setup 打包骨架供社区认领。",
    guarantee: "已移出官方 CI 与 release.yml，不保证当前主分支可直接编译运行；历史 v0.4.2-rc.1 归档留存于 GitHub Releases。",
    frontendStack: "独立命名空间 Weasel TSF（历史骨架）",
    frontendPath: "frontends/windows-weasel/",
    recruiting: true,
    recruitingCta: "认领 Windows 维护",
    recruitingSkills: ["Windows TSF / C++", "Inno Setup / PowerShell", "C99 ABI 桥接"],
    primaryActionLabel: "查看 Windows 归档源码",
    primaryActionHref: `${GITHUB_REPO_URL}/tree/main/frontends/windows-weasel`,
  },
];
