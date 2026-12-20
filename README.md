<div align="center">

<img src="apps/studio/src-tauri/icons/icon.png" alt="Otoha 音羽输入法图标" width="76" height="76" />

# Otoha 音羽输入法

面向 **Linux（Fcitx5）** 的离线上下文中文整句输入法：纯 CPU 本地推理，结合光标前文打长句，联网能力从核心依赖中物理剥离。

[![CI](https://github.com/sakura-madoromi/otoha-ime/actions/workflows/ci.yml/badge.svg)](https://github.com/sakura-madoromi/otoha-ime/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/sakura-madoromi/otoha-ime?sort=semver)](https://github.com/sakura-madoromi/otoha-ime/releases)

[官方网站与文档](https://otoha.madoromi.dev) · [模型评测](https://otoha.madoromi.dev/models/benchmarks) · [下载中心](https://otoha.madoromi.dev/download) · [SAE 模型定制](https://otoha.madoromi.dev/guide/sae-customization)

</div>

当前版本 `v0.5.0`，处于活跃维护期。官方仅发布并维护 **Linux（Fcitx5 5.1+）**，macOS 前端由社区通过 PR 推进，Windows 仅保留历史源码骨架（详见 [平台支持说明](https://otoha.madoromi.dev/guide/platform-support)）。代码采用 `GPL-3.0-or-later`，神经网络权重与 SAE 特征包采用 `Apache-2.0`。

## 快速开始

需要已安装并启用 **Fcitx5 5.1+**：

```bash
curl -fsSL https://dl.otoha.madoromi.dev/install.sh | sh
```

安装完成后，在 Fcitx5 配置里添加 **Otoha（音羽）** 即可开始打字。无 root 权限或不可变系统可追加 `-s -- --no-sudo`，离线环境用 `-s -- --offline`，卸载用 `-s -- --uninstall`。各发行版前置依赖见 [Linux 安装指南](https://otoha.madoromi.dev/guide/install-linux)。

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/assets/screenshots/readme-long-sentences-dark.png" />
    <source media="(prefers-color-scheme: light)" srcset="docs/assets/screenshots/readme-long-sentences-light.png" />
    <img src="docs/assets/screenshots/readme-long-sentences-light.png" alt="Otoha V2 Flash 1217 实测 34 字排障长句直出、32 字成语长句直出、同串拼音随前文翻转原件与元件、以及 30 字长句按 Tab 原地切他与她" width="880" />
  </picture>
</p>

## 实测表现

以下结果均在 `AMD Ryzen 5 3500X`（纯 AVX2，无 GPU）上离线空载复测 3 轮取均值，数据集为 `OtohaBench v1.5.1`（2,938 句），所有对比系统均关闭云端联想、个人词频学习与模糊音。完整 28 组交互对照、单双核细目与零分隔符连续全拼结果见 [官网评测页](https://otoha.madoromi.dev/models/benchmarks)。

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/assets/benchmarks-pareto-composite-dark.png" />
    <source media="(prefers-color-scheme: light)" srcset="docs/assets/benchmarks-pareto-composite-light.png" />
    <img src="docs/assets/benchmarks-pareto-composite-light.png" alt="OtohaBench v1.5.1 加权综合准确率与尾键延迟 Pareto 支配前沿斩杀线图" width="880" />
  </picture>
</p>

<details>
<summary>展开查看真实前文六域续打与峰值内存 / 包体积斩杀线图</summary>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/assets/benchmarks-pareto-real-ctx-dark.png" />
    <source media="(prefers-color-scheme: light)" srcset="docs/assets/benchmarks-pareto-real-ctx-light.png" />
    <img src="docs/assets/benchmarks-pareto-real-ctx-light.png" alt="OtohaBench v1.5.1 真实前文六域续打准确率与尾键延迟 Pareto 斩杀线图" width="880" />
  </picture>
</p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/assets/benchmarks-pareto-memory-dark.png" />
    <source media="(prefers-color-scheme: light)" srcset="docs/assets/benchmarks-pareto-memory-light.png" />
    <img src="docs/assets/benchmarks-pareto-memory-light.png" alt="OtohaBench v1.5.1 加权综合准确率与端侧峰值内存及包体积 Pareto 图" width="880" />
  </picture>
</p>

</details>

<sub>去掉全部音节分隔符做连续全拼测试时，默认模型 Flash 1217 与 Pro 1215 综合 P@1 分别为 <code>88.13%</code> 与 <code>89.23%</code>（W8 达 <code>90.38%</code>）。离线基准仅反映固定测试集表现，各开源方案的对比口径与公平性说明详见官网评测页。</sub>

## 日常使用特性

- 结合光标前文做长句上下文消歧，遇到「他/她」或轻微同音歧义时，按 `Tab` 可在首位候选原地切换整句并标出差异词。支持全拼、7 套主流双拼、自定义双拼以及双拼单引号中英混输。
- 推理引擎、候选框、习惯学习与控制面板在编译期经 CI 审计不含网络依赖，只有独立的可选更新模块会联网且强制验证签名；日志与统计不存明文，并提供一键无痕模式（详情见 [SECURITY.md](SECURITY.md)）。
- 在 KDE Plasma Wayland 与 X11 / XWayland 下提供 Fluent 2 风格动效候选框，其余 Wayland 合成器自动回退至经典无动效界面，不影响打字。配套的 Otoha Studio 控制面板默认关窗即退出，不常驻内存。
- 默认模型内置基础词库开箱即用，也可按需挂载独立词库包与脚本规则。官方同时公开配套的 SAE 特征包与 [SKILL.md](skills/otoha-sae-customizer/SKILL.md)，配合任意 Coding Agent 无需显卡即可在几分钟内生成几十 KB 的稀疏补丁，微调专属口癖、专词或字形偏好（参见 [用 AI Agent 定制模型](https://otoha.madoromi.dev/guide/sae-customization)）。

## 适用边界

- 如果你主要依赖人工维护的超大型垂直词库（如生僻古籍、冷门人名或高度定制的 Rime Lua 生态），传统词图方案仍更顺手；在 Otoha 中这类词条需要通过独立词库包或本地习惯学习补齐。
- 连续全拼在日常长句中已可稳定使用，但少数复杂音节切分与按键编辑边界仍在持续打磨；遇到切分歧义时可按 `Tab` 换路或用 `'` 手动分隔。

## 开源许可证

| 资产范围 | 许可证 | 说明 |
| :--- | :---: | :--- |
| 神经网络权重（`weights.safetensors`、BF16 源检查点）与官方 SAE 特征包 | `Apache-2.0` | 允许开源或闭源项目提取、微调与再分发（[全文](packaging/licenses/LICENSE-APACHE-2.0.txt)） |
| 输入法产品源代码（前后端、运行时、控制面板与工具链） | `GPL-3.0-or-later` | 本仓库主体代码（[全文](LICENSE)） |
| 官方 `.omp` 归档包 | `Apache-2.0 AND GPL-3.0-or-later` | 同时包含 `Apache-2.0` 神经权重与衍生自 `rime-ice`（`GPL-3.0`）的内置基础词库 |

第三方归属见 [NOTICE](NOTICE)。

## 本地构建与参考文档

<details>
<summary>展开查看本地构建、测试与零网络依赖审计命令</summary>

```bash
# Rust 全工作区测试、Clippy 与零网络依赖审计
cargo test --workspace --locked
cargo clippy --workspace --locked --all-targets -- -D warnings
./tools/check-release-consistency.sh --check-zero-net

# Linux 原生 Fcitx5 插件与 Fluent 2 候选框构建及测试
cargo build --release --locked -p otoha-session -p otoha-ui-renderer
cmake -S frontends/fcitx5 -B frontends/fcitx5/build -G Ninja -DCMAKE_BUILD_TYPE=Release -DCMAKE_INSTALL_PREFIX=/usr -DBUILD_TESTING=ON
cmake --build frontends/fcitx5/build && ctest --test-dir frontends/fcitx5/build --output-on-failure
cmake -S frontends/fcitx5-ui -B frontends/fcitx5-ui/build -G Ninja -DCMAKE_BUILD_TYPE=Release -DCMAKE_INSTALL_PREFIX=/usr -DBUILD_TESTING=ON
cmake --build frontends/fcitx5-ui/build && ctest --test-dir frontends/fcitx5-ui/build --output-on-failure

# Otoha Studio 前端类型检查与构建
(cd apps/studio && pnpm install --frozen-lockfile && pnpm typecheck && pnpm build)
```

</details>

- 架构与规范：[系统架构](docs/ARCHITECTURE.md) · [更新与签名协议](docs/UPDATE_PROTOCOL.md) · [OMP v2.0](docs/MODEL_STANDARD_V2.md) · [OLP v1.0](docs/LEXICON_STANDARD_V1.md) · [ORP v1.0](docs/RULE_STANDARD_V1.md)
- 参与与安全：[CONTRIBUTING.md](CONTRIBUTING.md) · [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) · [SECURITY.md](SECURITY.md)

感谢 [Fcitx 5](https://github.com/fcitx/fcitx5)、[Rime](https://github.com/rime/librime) / [Weasel](https://github.com/rime/weasel)、[rime-ice](https://github.com/iDvel/rime-ice)、[OpenCC](https://github.com/BYVoid/OpenCC) 与 [Tauri](https://github.com/tauri-apps/tauri) 等开源项目。
