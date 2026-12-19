---
title: 快速上手
description: 几分钟内完成 Otoha 音羽输入法的 Linux 安装、启用与基础设置。
---

# 快速上手

Otoha（音羽）是面向 **Linux（Fcitx5）** 的本地上下文中文输入法，直接在普通 CPU 上运行，不联网、不需要独立显卡（其他平台进展见 [平台支持与社区共建](/guide/platform-support)）。

## 1. 系统要求

- **系统**：64 位 `x86_64` Linux，已安装 Fcitx5 `5.1+`（支持 Wayland 与 X11；覆盖 Ubuntu 24.04+、Debian 13+、Fedora 40+、Arch / Manjaro、openSUSE，以及使用 `--no-sudo` 的不可变发行版）。
- **硬件**：任意 64 位桌面 CPU。默认随包内置轻快主力模型 **Flash 1217**（约 `55 MB`，常驻内存约 `111 MB`）。

## 2. 安装并启用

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

1. 打开 `fcitx5-configtool`，搜索并添加 **Otoha（音羽）**。如果列表里还没出现，X11 下运行 `fcitx5 -r -d`，KDE Wayland 下在系统设置「虚拟键盘」重新选中 Fcitx5 或注销重登（详见 [Linux 安装指南](/guide/install-linux)）。
2. 如需确认后台服务和模型已就绪，可在终端运行：

```bash
otohactl status
otohactl doctor
```

## 3. 打开 Studio 调整手感与模型

在应用菜单或终端运行 `otoha-studio` 即可打开图形设置面板：

- 切换全拼、7 套内置双拼（小鹤、自然码、微软等）或自定义双拼键位；
- 在「推理引擎」页切换或导入模型、挂载 SAE 个性化补丁以及扩展词库和规则包，改完立即生效；
- 调整候选数、候选框主题与字号、标点顶屏、`Tab` 整句切换和无痕隐私模式。

<figure class="otoha-doc-figure">
  <img class="otoha-img-light" src="/assets/screenshots/studio-models-light.png" alt="Otoha Studio 推理引擎界面（浅色主题）：官方模型库与已安装模型列表" />
  <img class="otoha-img-dark" src="/assets/screenshots/studio-models-dark.png" alt="Otoha Studio 推理引擎界面（深色主题）：官方模型库与已安装模型列表" />
  <figcaption>Otoha Studio「推理引擎」页：在线拉取或本地导入模型、SAE 补丁与扩展包</figcaption>
</figure>

::: tip 关掉 Studio 窗口不影响打字
打字由后台服务独立支撑。Otoha Studio 默认关闭窗口就退出释放界面内存，需要调整设置时再打开即可；底层隔离机制见 [系统架构](/spec/architecture)。
:::

## 下一步

- 了解 `Tab` 整句切换、离线小工具与双拼设置：[Studio 与日常输入体验](/guide/studio-and-models)
- 用 AI Agent 按个人习惯调整模型：[用 AI Agent + SAE 定制模型](/guide/sae-customization)
- 排查安装与使用中的常见问题：[常见问题与排障](/guide/faq)
