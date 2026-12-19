---
title: 分层开源许可证指南
description: 说明 Otoha 程序代码（GPL-3.0-or-later）、神经网络权重与官方 SAE 特征包（Apache-2.0），以及 OMP v2.0 / OLP v1.0 / ORP v1.0 资产的分层授权与商用集成方式。
---

# 分层开源许可证指南

Otoha 的授权边界很直接：**输入法程序代码走 `GPL-3.0-or-later`**，修改后分发二进制需要开源对应源码；**神经网络权重和官方 SAE 特征包单独走 `Apache-2.0`**，开源项目、学术研究或闭源商业产品都可以直接集成、量化、微调和再分发，不受 GPL 条款传染。

## 资产授权矩阵

| 资产类型 | 包含文件示例 | 许可证 | 使用与再分发说明 |
| :--- | :--- | :---: | :--- |
| 神经网络权重（`weights.safetensors` / 源 BF16） | `weights.safetensors`、词表与架构元数据、`m261216flash-soup-best-ptbf16.pt` 等 | `Apache-2.0` | 允许开源或闭源项目直接提取、集成、量化、微调与再分发 |
| 官方 SAE 开放特征包 | `otoha-v2-flash-1217-sae.tar.zst`（`sae_weights.safetensors`、`features.jsonl`、`sanity_100.jsonl`） | `Apache-2.0` | 允许自由分析、编译稀疏 `JumpReLU` 补丁与商用二次定制 |
| 官方自包含 OMP v2.0 `.omp` 归档 | 如 `otoha-v2-flash-1217-w4dec-i8.omp`（内置衍生自 `rime-ice` 的基础词库 `lexicon.olex`） | `Apache-2.0 AND GPL-3.0-or-later` | 神经权重为 `Apache-2.0`，内嵌基础词库受 `GPL-3.0-or-later` 约束，包内同时附带 `LICENSE-NEURAL.txt` 与 `LICENSE-LEXICON.txt` |
| 独立扩展词库包（`.olp`） | `manifest.json` + OLEX 词库数据 | 依各包 `manifest.json` 声明 | 衍生自 `rime-ice` 的包为 `GPL-3.0-or-later`；自建或 CC 词库可独立声明 |
| 可编程规则包（`.orp`） | `manifest.json` + Rhai 规则脚本 | 依各包 `manifest.json` 声明 | 各自独立授权，不与神经权重耦合 |
| 输入法产品源代码 | `crates/`、`frontends/`、`apps/studio/`、`services/`、`tools/`、`packaging/` | `GPL-3.0-or-later` | 分发修改后的二进制需按 GPL-3.0 开源对应源码 |

## 闭源或商业项目如何只按 `Apache-2.0` 集成？

面向桌面用户的完整 [`OMP v2.0`](/spec/omp-v2) 模型包强制内置 `lexicon.olex` 以保证开箱即用。如果你的项目（例如移动端输入法、硬件固件或闭源应用）只需要神经拼音整句模型，不打算引入 `GPL-3.0` 词库，按三步处理即可：

1. 直接从官方源权重（BF16 `.pt`）导出，或从 `.omp` 归档里只提取 `weights.safetensors` 与架构/词表元数据，删除衍生自 `rime-ice` 的 `lexicon.olex` 与 `LICENSE-LEXICON.txt`。
2. 按 [`OMP v2.0` §4–§5](/spec/omp-v2) 实现单文件 SafeTensors 前向计算（以及可选的 `sae_patch.safetensors` 钩子），搭配你自己的非 GPL 词库或纯神经管线。
3. 在产品许可声明中保留 `Apache-2.0` 许可全文及 Otoha 归属说明，无需公开你的业务源码。

## 第三方开源致谢

完整的第三方版权与许可归属清单位于仓库根目录 [`NOTICE`](https://github.com/sakura-madoromi/otoha-ime/blob/main/NOTICE)，涵盖 Fcitx 5、Rime / Weasel、`rime-ice`、OpenCC、Tauri、`rPGP` 与 Cloudflare Workers 工具链。
