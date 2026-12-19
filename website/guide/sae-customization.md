---
title: 用 AI Agent + SAE 定制你的模型
description: 利用官方随权重公开的 SAE 特征包与稀疏 JumpReLU 特征补丁，让你的 Coding Agent 在纯 CPU 上几分钟内按个人打字习惯定制 Otoha V2 模型。
---

# 用 AI Agent + SAE 定制你的模型

输入法用久了，总会碰到几个怎么调词库都别扭的地方。比如一写代码打 `yi bu`，它老给你出「一步」而不是「异步」；或者平时聊天偏口语，它却总爱帮你改成书面语。

遇到这类问题，Otoha 允许你直接改模型的神经网络倾向，而且不需要显卡、不用重训模型。你也不用自己去翻几万条神经特征，把官方公开的 SAE 数据包和你的几句痛点扔给 Coding Agent（Antigravity、Claude Code、Codex、Cursor 都可以），几分钟就能编出一张几 KB 的补丁，在 Studio 里挂上即用。

## 它能做什么，不能做什么

先划清边界，省得走弯路。

适合用 SAE 定制的：

- 字都在词表里，但在特定话题下老选错同音词（比如技术语境里 `si suo` 想出「死锁」，日常聊天照常出「思索」）。
- 模型自带的某些高频固定搭配太强势，老压过你常用的说法。
- 想温和调整整体风格，比如更偏口语、更书面，或对医疗、金融、代码这类语境更敏感。

不该用 SAE、直接用词库更省事的：

- 生僻人名、公司内部代号、新造缩写，或者固定长短语。这些直接加进用户短语或 [`OLP v1`](/spec/olp-v1) 词库就好，十秒解决，没必要动神经网络。

## 这东西到底「高科技」在哪里？

过去想改一个神经网络输入法的习惯，基本只有两条路：要么拉显卡微调权重，动辄几小时，还很容易把原来正常的句子训坏；要么在外面硬加词频规则，结果修好了写代码时的「异步」，聊天打「下一步」反而跟着歪了。

根源在于神经网络里的单个神经元是「身兼数职」的，直接拧权重很容易牵一发而动全身。我们在训练完官方模型后，额外给它的内部位点配了一套 **SAE（稀疏自编码器）**，把缠在一起的隐藏状态拆成了一万多枚相对独立的「概念旋钮」，每枚旋钮只管一件具体的事，比如「并发编程语境」或「口语化表达」。

真正落地时，你不需要在本地跑整套 2,048 维的 SAE 分析器。Agent 在普通电脑 CPU 上找出和你痛点对应的那 1 到 3 枚旋钮，做完前向因果验证后，只把这几个旋钮连同它们的激活门槛抽出来，编成一张 **几 KB 到几十 KB 的稀疏补丁**（`sae_patch.safetensors`）。

这带来了三个很实在的好处：

1. **只在该亮的时候亮**：补丁保留了单侧触发门槛。以官方实测为例，改 `yi bu` 时只动了 `dec_ctx_1` 上的 1 条编程语境特征（体积 `3.19 KiB`），技术句命中率从 2/6 提到 5/6，6 条日常「一步 / 一部」对照句逐字没变。
2. **几乎零额外耗时**：推理时只多算极少几条向量点积，整句额外开销不到 `0.02 ms`，不用重新打包 `55 MiB` 的原模型。
3. **按模型绑定、随时可撤**：每份补丁严格绑定到对应 OMP 模型的 `model_id` 与 `checkpoint_sha256`，不会错挂到别的模型上；在 Studio 里点一下就能开关或删掉，怎么折腾都不会把输入法改坏。

## 让你的 Agent 帮你改

整套流程只需要你做三件小事，其余检索、验证和打包都交给 Agent。

### 1. 下载源权重与配套 SAE 数据包

从页面下方的 [官方 SAE 数据包与源权重](#官方-sae-数据包与源权重) 下载你打算定制的型号（建议从 `Otoha V2 Flash 1217` 开始，40.3M 参数在普通笔记本 CPU 上跑 50 句验证只要几秒），解压到同一个工作目录并核对 SHA-256。

### 2. 用大白话写下 5–20 条真实用例

按最直白的格式列一份清单即可，前文留空表示单句输入：

```text
1. 前文："这段内核代码出现了" | 拼音：si suo | 期望："死锁"（不要出"思索"）
2. 前文："明天去医院复查" | 拼音：xin dian tu | 期望："心电图"
3. 前文："" | 拼音：ni kan xia | 期望："你看下"（少出书面化改写）
```

### 3. 把指令贴给你的 Coding Agent

我们在仓库里维护了一份持续更新的 Agent 技能说明 [`SKILL.md`](https://raw.githubusercontent.com/sakura-madoromi/otoha-ime/main/skills/otoha-sae-customizer/SKILL.md)。把下面这段模板复制给你的 Agent（也可以直接把该 `SKILL.md` 放进 Agent 的 skills 目录，以后一句话就能唤起）：

```markdown
请先阅读 Otoha 官方 SAE 模型定制技能文档，并严格按其中的流程与回归红线执行：
https://raw.githubusercontent.com/sakura-madoromi/otoha-ime/main/skills/otoha-sae-customizer/SKILL.md

开始前请先运行 `otohactl model list` 核对本机当前激活的 OMP 模型，确认与下面准备的源权重和 SAE 数据包一致（如不一致请先提醒我）：
- 源权重：`./m261216flash-soup-best-ptbf16.pt`（如定制 Pro 请改为 `./m261212pro-soup-best-ptbf16.pt`）
- SAE 目录：`./otoha-v2-flash-1217-sae/`（如定制 Pro 请改为 `./otoha-v2-pro-1215-sae/`）

我想定制的打字偏好与目标用例如下：
1. <填入你的偏好描述，例如：偏日常口语 / 偏编程技术语境 / 修正特定同音词>
2. <粘贴你的 5–20 条真实前文+拼音+期望输出>

请按以下红线完成定制：
1. 先做分诊并完成特征检索与 CPU 逐位置因果验证（若 `features.jsonl` 查不到稀疏字，改用出错音节位置的精确梯度归因）；
2. 优先编译稀疏 JumpReLU 特征补丁（`sae_patch.safetensors`），并在目标集、3–5 条未见泛化句、反义负对照集与 `sanity_100.jsonl` 上跑 BF16 Beam-3 回归对比；
3. 若本机已安装 `otoha-runtime`，必须额外用 `otoha-runtime infer --sae-patch` 对我实际运行的量化 OMP 模型复验目标集与负对照；
4. 只有确认 `sanity_100.jsonl` 回退 <= 1.0 pp 且 BF16 与真实量化模型上的负对照均不崩坏时，才输出最终补丁、前后对比表与生效命令；如果分诊或实测发现不适合用 SAE 强改，请直接停下说明原因并给出更稳妥的替代方案（例如用户短语或 OLP 词库）。
```

### 4. 导入补丁生效

Agent 汇报完改前改后对照表、你确认满意之后，你实际导入到输入法的是编译好的 **`*.sae_patch.safetensors`**（`edits.json` 只是 Agent 调参用的中间配方文件，不需要导入）。打开 **Otoha Studio → 推理引擎**，在对应 OMP 模型卡片的 **SAE 特征补丁管理器** 中点击「导入 `.safetensors` 补丁」即可热挂载，不需要重启输入法或重导原模型。习惯命令行的话直接执行：

```bash
# 导入并热挂载稀疏 JumpReLU 特征补丁（自动按 checkpoint_sha256 绑定对应 OMP 模型）
otohactl model patch import ./my-otoha-flash-patch.sae_patch.safetensors

# 查看、切换、临时停用或删除已安装补丁
otohactl model patch list
otohactl model patch use <patch_id>
otohactl model patch disable
otohactl model patch remove <patch_id>

# 如果 Agent 导出的是独立封装的定制 .omp 模型包
otohactl model import ./my-otoha-flash-custom.omp --switch
```

## 技术细节

下面的内容主要供 Coding Agent 查阅，也方便对内部电路和数学机制感兴趣的开发者了解实现细节。

### `edits.json` 与 `sae_patch.safetensors` 的区别

定制过程中会出现两个名字相近的文件，它们分别是**配方（源码）**与**编译后的产物**：

- **`edits.json`（配方 / 中间配置）**：给人与 Agent 读写的几十行纯文本 JSON，只记录“要改哪几个位点的哪几号特征、放缩倍率 `scale`、偏置 `shift`、门槛偏移 `threshold_offset` 和修改理由”，**不包含任何神经网络权重向量**。Agent 调参和跑回归验证时只改它。
- **`*.sae_patch.safetensors`（最终导入输入法的二进制补丁）**：全量 SAE 权重 `sae_weights.safetensors` 有十多到四十多 MB，输入法运行时不会把它常驻内存。执行 `sae_customize_model.py build-patch` 后，工具会按 `edits.json` 里的特征编号，从全量 SAE 里**只抽取被改到的那几条特征对应的行向量**（`w_enc`、`w_dec`、`eff_bias`、`threshold`），连同绑定的 `checkpoint_sha256` 和原始 `edits.json` 元数据一起编译成几 KB 到几十 KB 的 `sae_patch.safetensors`。

```mermaid
flowchart LR
  E["edits.json\n（配方：特征编号与参数）"] --> B["sae_customize_model.py\nbuild-patch"]
  W["sae_weights.safetensors\n（12–46 MiB 全量 SAE 字典）"] --> B
  B --> P["my-patch.sae_patch.safetensors\n（3–64 KiB 稀疏补丁，导入 Studio / otohactl）"]
```

### 实测案例：给 Flash 1217 修正技术语境的「异步」

以下数据来自 `Otoha V2 Flash 1217`（`m261216flash-soup`）与官方 SAE 数据包的纯 CPU 实测，整套 Beam-3 前后对照评测耗时 `4.08 s`。

目标是让编程与并发上下文里的 `yi bu` 优先输出「异步」，同时保证日常语境下的「一步 / 一部」完全不受影响。Agent 在 `dec_ctx_1` 位点检索出 `feature_id = 1851`（标定基线阈值 `threshold = 0.9244`，`features.jsonl` 中的最高激活例句均为底层代码、锁与原型链等编程上下文）。CPU 探针测得该特征在 6 条技术正例上的激活范围为 `z = 11.72..23.53`，在 6 条日常反义对照上为 `z = 0.18..8.85`。

因此 `edits.json` 只改了这 1 条特征，并通过 `threshold_offset = 11.5` 把日常语境卡断在门槛之外：

```json
{
  "mode": "jumprelu_patch",
  "base_model_id": "otoha-v2-flash-1217-w4dec-i8",
  "patch_name": "flash-1217-yibu-tech",
  "edits": [
    {
      "site": "dec_ctx_1",
      "feature_id": 1851,
      "scale": 1.1,
      "shift": 0.0,
      "threshold_offset": 11.5,
      "reason": "仅在软件/并发上下文强激活（z >= 11.7）时放大技术语境信号；日常语境（z <= 8.9）严格零扰动"
    }
  ]
}
```

| 指标（Beam-3 CPU 实测） | 官方原版 `Flash 1217` | 挂载 `flash-1217-yibu-tech` 后 | 变化 |
| :--- | :---: | :---: | :---: |
| 技术语境正例（`yi bu` → `异步`，6 句） | `33.33%` (2/6) | **`83.33%` (5/6)** | **`+50.0 pp`**（字准 `58.33%` → `91.67%`） |
| 反义负对照（日常 `一步` / `一部`，6 句） | `100.00%` (6/6) | **`100.00%` (6/6)** | **`0.0 pp`**（逐字不变） |
| `sanity_100.jsonl` 通用保底集（1,042 字） | `98.27%` (1024/1042) | **`98.18%` (1023/1042)** | **`-0.09 pp`**（优于 `<= 1.0 pp` 红线） |
| 补丁体积 / 端侧额外耗时 | `—` / `0.00 ms` | **`3.19 KiB`** (`3,264 B`) | **`< 0.02 ms`** |

翻转例句包括：`消息队列的消费全是 yi bu`（一步 → 异步）、`日志写入磁盘建议改成 yi bu`（一部 → 异步）、`网络请求最好做成并发 yi bu`（一步 → 异步），全部 6 条日常对照句输出逐字未变。

### 6 个核心位点的电路分工

我们在 Otoha V2 的 6 个关键信息枢纽位点上训练了 BatchTopK SAE。`sae_patch.safetensors` 统一使用 6 个规范位点键名（`build-patch` 会自动把 Flash / Pro 数据包中的位点名映射过去）：

| 规范位点键名（`sae_patch`） | 数据包位点名（Flash / Pro） | 无前文时触发 | 模型位置与分工 | 适合调节的诉求 |
| :--- | :--- | :---: | :--- | :--- |
| `ctx_enc_last` | `ctx_enc_2` / `ctx_enc_3` | 否 | 因果前文编码器 `final_norm` 后隐状态（检测话题、领域标签与 `<TURN>` 边界） | 调节模型对某类领域上下文的敏感度 |
| `enc_ctx_inj` | `enc_ctx_3` / `enc_ctx_4` | 否 | 拼音编码器前文注入子层增量（结合上文预判词界与音节歧义） | 改善特定语境下的长词切分与音节归属 |
| `dec_ctx_1` | `dec_ctx_1` | 否 | 解码器第 1 层前文注入子层增量（写入初步上下文语义方向） | 温和调整前文对词义的引导强度 |
| `dec_ctx_3` | `dec_ctx_3` | 否 | 解码器第 3 层前文注入子层增量（承担最强的上下文语义定向写入） | 修正「某前文 → 某同音词」的消歧指向 |
| `dec_ffn_last` | `dec_ffn_4` | **是** | 解码器末层宽 SwiGLU FFN 子层增量（将上游语境信号放大约 3× 并定型字分布） | 同音消歧微调、整体口语/书面倾向调节 |
| `dec_engram` | `dec_engram` | **是** | 解码器双模态 Engram 门控残差增量（承载静态高频 2-gram 固定词块先验） | 压制顽固高频固定搭配盖过常用词的现象 |

::: tip 无前文单句（0-ctx）与量化复验说明
当输入没有前文上下文（`context == ""`）时，前 4 个前文注入位点不参与前向计算，只有 `dec_engram` 和 `dec_ffn_last` 生效；此外，`sae_customize_model.py` 仅依赖 Python `torch` 和 `numpy`（内置纯 Python SafeTensors 解析，无需额外安装 `safetensors` 包）。因为 BF16 源权重与 W4/W8 量化模型在临界分差上可能存在轻微偏移，编出 `.sae_patch.safetensors` 后务必通过 `otoha-runtime infer --sae-patch` 在真实量化模型上复验一次。
:::

### 稀疏 `JumpReLU` 补丁 vs 离线线性折叠

直接在线跑完整 2,048 维 SAE 会让端侧延迟增加 40%–60%，而纯线性折叠又缺少单侧门控，所以 Otoha 默认采用稀疏 `JumpReLU` 补丁，并保留线性折叠作为无钩子场景的回退选项：

| 机制 | 数学形式 | 端侧开销 | 特点与适用场景 |
| :--- | :--- | :---: | :--- |
| **1. 稀疏 `JumpReLU` 特征补丁（默认推荐）** | 仅提取被编辑的 $r \le 32$ 条特征，基于未修改原始向量 $y$ 顺序无关地计算 $z_i = w_{\text{enc},i}^\top y + \text{eff\_bias}_i$，仅当 $z_i > \tau_i$ 时累加 $(\beta_i z_i + \gamma_i) w_{\text{dec},i}$ | **`< 0.02 ms`** / **`10–64 KiB`**（无补丁 `0.00 ms`） | 保留单侧阈值门控，未命中目标语境的句子严格加 `0`，接近完整在线 SAE 干预；可按模型独立热插拔，也可内嵌进定制 `.omp` |
| **2. 离线线性权重折叠（Fallback：`proj_scale` / `bias_steer`）** | 将秩-1 投影 $(I + \beta d_f d_f^\top)$ 左乘进 $W_{\text{out}}$，或将 $\alpha d_f$ 加进 $b_{\text{out}}$ | **`0.00 ms`** / **`0 B`** | 适合不启用补丁钩子的第三方推理器，或极温和的全局文风调节。缺少 `JumpReLU` 阈值截断，单点同音修改容易波及邻近特征，步长需保守（$\|\alpha\| \le 0.35$、$\|\beta\| \le 0.50$） |

::: warning 关于小范围梯度微调的边界
如果需求涉及大规模新语料风格迁移（而非局部电路调节）且手头有 GPU，可以基于源 BF16 权重配合 SAE 特征梯度掩码做极小步数稀疏微调，或参考 `Pro 1215` 的分层融合策略仅替换高层与前文模块。但直接微调很容易在数百步内引发灾难性遗忘、破坏抗干扰鲁棒性（`Ctx Robustness`）或打坏短词先验，务必在全量 `OtohaBench` 上严格复测。个人日常定制建议始终优先使用稀疏 `JumpReLU` 特征补丁。
:::

### 官方 SAE 数据包与源权重

所有 SAE 数据包均按 **`Apache-2.0`** 协议开源，权重使用 `SafeTensors`（无 pickle 风险），特征索引采用单行 JSONL，方便 Agent 用 `rg`、`jq` 或 Python 直接检索：

```text
otoha-v2-flash-1217-sae/
├── manifest.json             # 绑定的源 checkpoint SHA-256、6 个位点规格与重构 R²
├── sae_weights.safetensors   # 全部位点 W_enc / b_enc / W_dec / b_dec 与标定阈值 thresholds (FP16/FP32)
├── features.jsonl            # 每条活特征一行：位点、激活密度、标定阈值、Top 推升/压制汉字与真实前文例句
├── sanity_100.jsonl          # 100 句四赛道通用回归锚点集（防改崩必测）
└── tools/
    └── sae_customize_model.py # 纯 CPU 探针、JumpReLU 补丁编译、线性折叠与回归验证工具
```

#### 下载与校验

| 资产下载 | 适用模型与规格 | 体积 | 许可证 |
| :--- | :--- | :---: | :---: |
| [`otoha-v2-flash-1217-sae.tar.zst`](https://dl.otoha.madoromi.dev/sae/otoha-v2-flash-1217-sae.tar.zst) | `Otoha V2 Flash 1217`（`40.3M` · 6 位点 `12,022` 活特征 · $R^2$ `0.817–0.935`） | `12.65 MiB` | `Apache-2.0` |
| [`m261216flash-soup-best-ptbf16.pt`](https://dl.otoha.madoromi.dev/sae/m261216flash-soup-best-ptbf16.pt) | `Otoha V2 Flash 1217` BF16 源权重 | `77.4 MiB` | `Apache-2.0` |
| [`otoha-v2-pro-1215-sae.tar.zst`](https://dl.otoha.madoromi.dev/sae/otoha-v2-pro-1215-sae.tar.zst) | `Otoha V2 Pro 1215`（`98.7M` · 6 位点 `21,519` 活特征 · $R^2$ `0.847–0.990`） | `43.54 MiB` | `Apache-2.0` |
| [`m261212pro-soup-best-ptbf16.pt`](https://dl.otoha.madoromi.dev/sae/m261212pro-soup-best-ptbf16.pt) | `Otoha V2 Pro 1215` BF16 源权重 | `189.9 MiB` | `Apache-2.0` |

下载完成后可直接核对 SHA-256：

```text
2b7bd81a7355225325994af2fabc8db439eaf7dc17fa92f0f645473b08f20aae  otoha-v2-flash-1217-sae.tar.zst
d6b10f3b11652728580f3775a5cd31c355e3f149b71004206bf7de31da28d02f  m261216flash-soup-best-ptbf16.pt
22335e81d09a76de05dd8e73a3b127af8f495e6f79309db29d6ee652aeb64a93  otoha-v2-pro-1215-sae.tar.zst
45a612aab04e741f3b4f788d98c3c004ac6f942e20c4207bf34832093c11286d  m261212pro-soup-best-ptbf16.pt
```

#### `features.jsonl` 单行 Schema

```json
{
  "site": "dec_ctx_3",
  "feature_id": 412,
  "firing_rate": 0.0184,
  "mean_act": 2.31,
  "threshold": 1.18,
  "top_promoted_hanzi": [["锁", 1.84], ["程", 1.42], ["核", 1.19]],
  "top_suppressed_hanzi": [["索", -1.27], ["思", -0.94]],
  "top_activating_examples": [
    {
      "context": "多线程编程里如果加锁顺序不一致很容易出现",
      "pinyin": "si suo",
      "target_char": "锁",
      "act": 4.92
    }
  ]
}
```
