---
title: 平台支持与社区共建
description: Otoha 音羽输入法平台维护边界说明：Linux（Fcitx5）为官方维护与发版平台，macOS 由社区推进，Windows 保留历史源码骨架。
---

# 平台支持与社区共建

Otoha 官方开发、CI、预编译发版与实机回归聚焦于 **Linux（Fcitx5）**。为了避免给非 Linux 用户制造「全平台同等可用」的误导预期，下表如实标注各平台当前状态：

<PlatformSupportGrid />

## Linux 流畅候选框的桌面边界

安装包随附纯 Rust 光栅化 UI 插件 `fcitx5-otoha-ui`（`libotohaui.so`），同时保留 `otoha-dark` / `otoha-light` 静态主题供 `classicui` 使用：

- **KDE Plasma Wayland 与 X11 / XWayland**：默认自动启用完整动效（呼出上浮、焦点胶囊平滑滑动、窗口形变与 Tab 差异字微动效），可在 **Otoha Studio → 手感与隐私** 随时切回经典 UI。
- **GNOME Wayland、Hyprland / Sway / Niri 等合成器**：因输入法弹窗协议差异，自动回退至 Fcitx5 经典无动效 UI（`classicui` / `kimpanel`），不影响正常打字与上下文整句推理。

## 社区共建指引

核心推理库 `otoha-rt`、会话状态机 `otoha-session`（纯 `std` C99 ABI）与候选框渲染器 `otoha-ui-renderer`（C ABI）均保持跨平台解耦，社区贡献者无需重写拼音切分或神经网络（完整模块拓扑见 [系统架构](/spec/architecture)）。

### macOS（社区推进中） {#macos}

源码位于 [`frontends/macos/`](https://github.com/sakura-madoromi/otoha-ime/tree/main/frontends/macos) 与 [`crates/otoha-svc/src/service/macos.rs`](https://github.com/sakura-madoromi/otoha-ime/blob/main/crates/otoha-svc/src/service/macos.rs)。社区已通过 PR #7 落地 `otoha-ui-renderer` Fluent 2 候选框移植、`launchd` 服务托管、离线模型探测与双 App 打包脚本。当前暂未纳入官方 CI 与预编译发版，需参考 `frontends/macos/README.md` 本地编译；欢迎继续推进 Homebrew / 签名公证与真机测试。

### Windows（历史归档骨架） {#windows}

源码位于 [`frontends/windows-weasel/`](https://github.com/sakura-madoromi/otoha-ime/tree/main/frontends/windows-weasel) 与 [`packaging/windows/`](https://github.com/sakura-madoromi/otoha-ime/tree/main/packaging/windows)，保留 5 组独立 COM GUID、注册表隔离与 Inno Setup 打包脚本参考（修改 `.ps1` / `.iss` 需保留 UTF-8 BOM）。如愿认领维护，主要工作为对接 `v0.5.0` 单守护进程协议与纯 Rust OMP v2.0 运行时并建立独立实机回归链路。
