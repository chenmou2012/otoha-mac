---
title: Linux（Fcitx5）安装
description: 在主流 Linux 发行版与不可变系统上安装、启用、更新和卸载 Otoha 音羽输入法。
---

# Linux（Fcitx5）安装

Otoha 以原生 Fcitx5 5.1+ 插件方式运行，不依赖 Rime，可以和 `fcitx5-rime` 或 Fcitx5 自带拼音同时存在。

官方提供便携安装脚本，覆盖 Ubuntu 24.04+、Debian 13+、Fedora 40+、Arch Linux / Manjaro、openSUSE Tumbleweed 等 `x86_64` 发行版，也支持 Silverblue、Bazzite、SteamOS、NixOS 等不可变系统的无 root 安装。

## 1. 安装 Fcitx5 前置依赖

如果系统还没装 Fcitx5，先按发行版安装框架和配置工具：

::: code-group

```bash [Ubuntu / Debian]
sudo apt update && sudo apt install -y fcitx5 fcitx5-config-qt
```

```bash [Arch Linux / Manjaro]
sudo pacman -S --needed fcitx5 fcitx5-configtool
```

```bash [Fedora]
sudo dnf install -y fcitx5 fcitx5-configtool
```

```bash [openSUSE]
sudo zypper install -y fcitx5 fcitx5-configtool
```

:::

## 2. 运行安装脚本

安装包自带默认模型与基础词库，装完就能直接离线打字：

::: code-group

```bash [标准安装（推荐）]
curl -fsSL https://dl.otoha.madoromi.dev/install.sh | sh
```

```bash [无 root / 不可变发行版]
curl -fsSL https://dl.otoha.madoromi.dev/install.sh | sh -s -- --no-sudo
```

```bash [纯离线（不检查更新）]
curl -fsSL https://dl.otoha.madoromi.dev/install.sh | sh -s -- --offline
```

```bash [本地离线包目录安装]
sh install.sh --offline --offline-dir /path/to/offline-bundle
```

:::

脚本会自动完成以下几步：

1. 下载当前版本的便携包并核验 SHA-256 校验值。
2. 解压到 `~/.otoha/releases/<版本号>/`，并把 `otoha-runtime`、`otohactl`、`otoha-studio` 链接到 `~/.local/bin/`。
3. 安装 Fcitx5 输入法插件与深浅主题。标准模式会申请一次管理员权限，把插件装入系统 Fcitx5 插件目录方便立即重载；`--no-sudo` 模式留在 `~/.otoha/fcitx5/` 并写入用户环境变量（注销重登一次生效）。
4. 校验并展开默认模型与基础词库。
5. 注册并启动用户级 `systemd` 后台服务，之后应用内升级也复用同一套原子切换机制。

## 3. 在 Fcitx5 中启用并验证

1. 打开 **Fcitx5 配置**（`fcitx5-configtool`），搜索并添加 **Otoha（音羽）**。
2. 如果列表中还没看到：X11 下运行 `fcitx5 -r -d`；KDE Wayland 下在系统设置「虚拟键盘」重新选中 Fcitx5 或注销重登。
3. 运行体检命令确认后台服务和模型已就绪：

```bash
otohactl status
otohactl doctor
```

<figure class="otoha-doc-figure">
  <img class="otoha-img-light" src="/assets/screenshots/fcitx5-typing-light.png" alt="Linux Fcitx5 Fluent 2 候选窗（浅色 Mica 主题）" />
  <img class="otoha-img-dark" src="/assets/screenshots/fcitx5-typing-dark.png" alt="Linux Fcitx5 Fluent 2 候选窗（深色 Mica 主题）" />
  <figcaption>Linux Fcitx5 Fluent 2 候选框（自动跟随 Otoha Studio 深浅主题）</figcaption>
</figure>

::: info 关于流畅动效候选框的桌面支持范围
安装包附带自研的 Fluent 2 流畅动效候选框：
- **KDE Plasma Wayland** 与 **X11 / XWayland**：默认自动启用，提供完整的呼出、焦点胶囊滑动与 `Tab` 差异字微动效，并自动跟随 Otoha Studio 深浅主题（可在 **Otoha Studio → 手感与隐私** 随时切回经典界面或开启减弱动态效果）。
- **其他 Wayland 合成器（如 GNOME Wayland、Hyprland / Sway 等）**：自动回退到 Fcitx5 经典无动效界面，不影响正常打字。
:::

## 4. 升级与卸载

### 升级程序与模型

- **模型更新**：开启联网更新后后台每 6 小时自动检查一次，也可以随时在 **Otoha Studio → 推理引擎** 或终端运行 `otohactl model install` 手动更新。新模型均经过 OpenPGP 签名与 SHA-256 校验，内置基础模型始终保留作为离线回退。
- **程序升级**：在 **Otoha Studio → 更新与公告** 点击升级，或终端运行：

```bash
otohactl update download-app <版本号> && otohactl update apply
```

如果 Fcitx5 插件文件没有变化，或者使用了 `--no-sudo` 模式，升级全程免密码静默完成；仅在系统目录中的插件文件有改动时才弹一次管理员授权。重启后若自检失败，会自动回滚到上一版本。也可以随时重新执行 `install.sh` 覆盖升级（已有模型不会重复下载）。

::: info 从源码自编译部署时的保护机制
自动升级只作用于便携安装目录（默认 `~/.otoha`）。如果你是从源码自行编译并安装到其他目录，应用本体自动升级会自动禁用覆写，避免误改自己构建的程序；模型、词库和规则包的更新不受影响。
:::

### 卸载

```bash
curl -fsSL https://dl.otoha.madoromi.dev/install.sh | sh -s -- --uninstall
```

卸载会清理后台服务、`~/.otoha/`、`~/.local/bin/` 软链与 Fcitx5 插件文件。个人配置与已下载模型保留在 `~/.config/otoha` 和 `~/.local/share/otoha`，如需彻底清空手动删除即可。
