---
title: 下载中心
description: 获取 Otoha 音羽输入法 Linux（Fcitx5）便携安装命令、镜像直链与 SHA-256 / OpenPGP 校验信息。
---

# 下载中心

官方提供并维护 **Linux（Fcitx5）** 便携包与一键安装脚本；macOS 社区推进与 Windows 历史源码骨架见 [平台支持与社区共建](/guide/platform-support)。

<DownloadMatrix />

## 安装后的启用步骤

1. **在 Fcitx5 中添加输入法**：打开 `fcitx5-configtool`，搜索并添加 **Otoha（音羽）** 即可直接打字。详细发行版依赖见 [Linux 安装指南](/guide/install-linux)。
2. **切换模型与扩展包**：随时打开 **Otoha Studio → 推理引擎** 或运行 `otohactl model` 切换模型、挂载 [SAE 定制补丁](/guide/sae-customization) 或导入扩展词库与规则包，详见 [模型选型与官方 .omp 卡](/models/catalog)。
3. **独立核验下载完整性**：如需手工复核便携包 SHA-256 或线上更新目录的 OpenPGP 签名，见 [独立校验指南](/security/verification)。
