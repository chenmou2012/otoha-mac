---
title: 快速上手
description: 几分钟内完成 Otoha 音羽输入法的 Linux 安装、启用与基础模型检查。
---

# 快速上手

Otoha（音羽）是面向 **Linux（Fcitx5）** 的本地上下文中文神经整句输入法，由纯 Rust SIMD 推理引擎驱动，不需要独立显卡、ONNX Runtime 或云端联想（非 Linux 平台状态见 [平台支持与社区共建](/guide/platform-support)）。

## 1. 确认系统要求

- **系统**：64 位 `x86_64` Linux，已安装 Fcitx5 `5.1+`（支持 Wayland 与 X11；便携脚本覆盖 Ubuntu 24.04+、Debian 13+、Fedora 40+、Arch / Manjaro、openSUSE 及不可变发行版 `--no-sudo`）。
- **硬件**：任意 64 位桌面 CPU。默认主力 `Otoha V2 Flash 1217`（`W4Dec+I8`）模型包 `55.0 MiB`，常驻峰值内存约 `110.6 MiB`。

## 2. 安装并启用输入法

::: code-group

```bash [标准安装（推荐）]
curl -fsSL https://dl.otoha.madoromi.dev/install.sh | sh
```

```bash [无 root / 不可变系统]
curl -fsSL https://dl.otoha.madoromi.dev/install.sh | sh -s -- --no-sudo
```

```bash [纯离线安装]
curl -fsSL https://dl.otoha.madoromi.dev/install.sh | sh -s -- --offline
```

:::

安装完成后按两步启用：

1. 打开 `fcitx5-configtool`，搜索并添加 **Otoha（音羽）**。如未立即出现，X11 下执行 `fcitx5 -r -d`，KDE Wayland 下在系统设置「虚拟键盘」重新选中 Fcitx5 或注销重登（详见 [Linux 安装指南](/guide/install-linux)）。
2. 在终端运行体检命令确认守护进程与模型已就绪（可选）：

```bash
otohactl status
otohactl doctor
```

## 3. 打开 Studio 调整手感与模型

在应用菜单或终端运行 `otoha-studio` 打开控制面板，可随时调整：

- 切换全拼、7 套内置双拼（小鹤、自然码、微软等）或自定义双拼键位；
- 在「推理引擎」页下载或导入 `.omp` 模型、每模型 SAE 特征补丁、`.olp` 词库与 `.orp` 规则包并即时热切换；
- 调节候选数、Fluent 2 候选框字号与主题、标点顶屏、`Tab` 整句轮换与无痕隐私模式（ZDR）。

<figure class="otoha-doc-figure">
  <img src="/assets/screenshots/studio-models.png" alt="Otoha Studio 推理引擎界面：官方模型库与已安装模型列表" />
  <figcaption>Otoha Studio「推理引擎」页：支持在线拉取或本地导入 .omp 模型、SAE 补丁与扩展包</figcaption>
</figure>

::: tip 关闭 Studio 窗口不影响打字
输入法前端通过本机 Unix Socket 直连后台 `otoha-runtime` 守护进程。Otoha Studio 默认关闭窗口即退出释放 WebView 内存；各组件职责与零网络边界详见 [系统架构](/spec/architecture)。
:::

## 下一步

- 了解 `Tab` 整句轮换、离线工具箱与方案配置：[Studio 与日常输入体验](/guide/studio-and-models)
- 理解引擎如何离线完成上下文消歧：[核心概念与工作原理](/guide/how-it-works)
- 排查安装与使用中的常见问题：[常见问题与排障](/guide/faq)
