---
title: 模型选型与官方 .omp 卡
description: 对比 Otoha V2 两大帕累托官方定版模型（Flash 1217 W4Dec+I8 默认轻快主力与 Pro 1215 W4+I8 高速旗舰），了解 OMP v2.0 + OLP v1 + ORP v1 三包生态与 AI Agent / SAE 模型定制。
---

# 模型选型与官方 `.omp` 卡

日常桌面与笔记本默认使用随包内置的 Flash 1217，轻快省内存；内存充裕或重度长文写作场景可选精度更高的 Pro 1215。两款模型均内嵌基础回退词库（`lexicon.olex`）开箱即用，也支持按需挂载独立 [`OLP v1.0`](/spec/olp-v1) 词库、[`ORP v1.0`](/spec/orp-v1) 规则与 [SAE 个性化特征补丁](/guide/sae-customization)。

<ModelCatalogCards />

## 纯神经权重许可（`Apache-2.0`）

面向终端用户的完整 [`OMP v2.0`](/spec/omp-v2) `.omp` 包内嵌衍生自 `rime-ice`（`GPL-3.0-or-later`）的基础词库，整包按 `Apache-2.0 AND GPL-3.0-or-later` 双许可分发。
如需仅按 `Apache-2.0` 单独集成神经网络权重，可直接消费包内独立的 `weights.safetensors`（或源 BF16 权重）并移除 `lexicon.olex`。
完整许可边界见 [分层开源许可证指南](/models/licensing)，离线包摘要与签名核验步骤见 [独立校验指南](/security/verification)。
