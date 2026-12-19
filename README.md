<div align="center">

<img src="apps/studio/src-tauri/icons/icon.png" alt="Otoha 音羽输入法图标" width="76" height="76" />

# Otoha 音羽输入法

面向 **Linux（Fcitx5）** 的本地上下文中文神经整句输入法，纯 Rust Native SIMD 推理，无需 GPU 与 ONNX Runtime。

[![CI](https://github.com/sakura-madoromi/otoha-ime/actions/workflows/ci.yml/badge.svg)](https://github.com/sakura-madoromi/otoha-ime/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/sakura-madoromi/otoha-ime?sort=semver)](https://github.com/sakura-madoromi/otoha-ime/releases)

[官方网站与文档](https://otoha.madoromi.dev) · [模型评测](https://otoha.madoromi.dev/models/benchmarks) · [下载中心](https://otoha.madoromi.dev/download) · [SAE 模型定制](https://otoha.madoromi.dev/models/sae-customization)

</div>

相比 Rime 等传统词图输入法，Otoha 读取光标前文直接由端侧神经网络做长句上下文消歧；相比商业云端输入法，8 个核心与客户端 crate 经 CI 编译期审计零网络依赖，打字流与习惯库留在本地。官方仅维护与发版 **Linux（Fcitx5 5.1+）**，macOS 前端由社区通过 PR 推进，Windows 仅保留历史源码骨架（详见 [平台支持说明](https://otoha.madoromi.dev/guide/platform-support)）。

## 快速开始（Linux Fcitx5）

```bash
curl -fsSL https://dl.otoha.madoromi.dev/install.sh | sh
```

安装完成后在 Fcitx5 配置中添加 **Otoha（音羽）** 即可打字（无 root / 不可变系统加 `-s -- --no-sudo`，纯离线加 `-s -- --offline`，卸载加 `-s -- --uninstall`）。详细发行版依赖见 [Linux 安装指南](https://otoha.madoromi.dev/guide/install-linux)。

<p align="center">
  <img src="docs/assets/screenshots/fcitx5-tab-light.png" alt="Fcitx5 下使用 Otoha 输入并按 Tab 原地切换同音整句的实拍截图" width="800" />
  <br />
  <sub>Linux Fcitx5 实拍：输入小鹤双拼展开全拼音节，按 <code>Tab</code> 原地切换同音整句并标出差异词</sub>
</p>

## 实测表现（OtohaBench v1.5.1 · AMD Ryzen 5 3500X 纯 AVX2）

离线同口径测试（关闭云端联想、习惯学习与模糊音），完整四视图对比见 [官网评测页](https://otoha.madoromi.dev/models/benchmarks)：

| 官方模型（OMP v2.0） | 综合 P@1 | 真实前文六域 P@1 | 反事实双翻 | 尾键延迟 P50（多核 / 单核） | 体积 / 峰值内存 |
| :--- | :---: | :---: | :---: | :---: | :---: |
| **`Otoha V2 Flash 1217 W4Dec+I8`**（默认） | `88.64%` | `93.46%` | `75.34%` | `2.75 ms` (3T) / `4.59 ms` (1T) | `55.0 MiB` / `110.6 MiB` |
| **`Otoha V2 Pro 1215 W4+I8`**（高精度） | `90.05%` | `95.39%` | `76.71%` | `8.90 ms` (3T) / `7.43 ms` (4T) / `16.28 ms` (1T) | `94 MiB` / `191.1 MiB` |

## 核心特性

- **本地上下文推理与 `Tab` 整句轮换**：纯 Rust SIMD（AVX-512 VNNI / AVX2 / NEON `dotprod`）结合 Fcitx5 环绕文本直连实现语境消歧；同音歧义时按 `Tab` 在第 1 候选原地切换整句并标注差异。支持全拼、7 套主流双拼、自定义双拼与双拼单引号中英混输。
- **Fluent 2 原生候选框与 Otoha Studio**：在 KDE Plasma Wayland 与 X11 / XWayland 下提供纯 Rust 动效候选框 `fcitx5-otoha-ui`（其余 Wayland 合成器自动回退经典 UI）；Studio 控制面板默认关窗即退出，不常驻占用内存。
- **模块化三包与 AI Agent / SAE 定制**：[`OMP v2.0`](docs/MODEL_STANDARD_V2.md) 模型内置基础词库，支持按需叠加 [`OLP v1.0`](docs/LEXICON_STANDARD_V1.md) 领域词库与 [`ORP v1.0`](docs/RULE_STANDARD_V1.md) Rhai 规则包；配套公开 BatchTopK SAE 特征包与 [`SKILL.md`](skills/otoha-sae-customizer/SKILL.md)，可由 Coding Agent 编译几十 KB 的稀疏 `JumpReLU` 特征补丁热挂载（单句开销 `< 0.02 ms`）。
- **8-Crate 编译期零网络边界与无痕模式（ZDR）**：`otoha-rt`、`otoha-session`、`otoha-ui-renderer`、`otoha-storage`、`otoha-protocol`、`otoha-svc`、`otoha-ctl` 与 `otoha-studio` 均经 CI `cargo tree` 审计零网络依赖；可选更新隔离在 `otoha-updater` 内并经 OpenPGP 验签，日志与统计零明文（详见 [SECURITY.md](SECURITY.md)）。

## 开源许可证

| 资产范围 | 许可证 | 说明 |
| :--- | :---: | :--- |
| 神经网络权重（`weights.safetensors`、BF16 源检查点）与官方 SAE 特征包 | `Apache-2.0` | 允许开源或闭源项目提取、微调与再分发（[全文](packaging/licenses/LICENSE-APACHE-2.0.txt)） |
| 输入法产品源代码（前后端、运行时、控制面板与工具链） | `GPL-3.0-or-later` | 本仓库主体代码（[全文](LICENSE)） |
| 官方 `.omp` 归档包 | `Apache-2.0 AND GPL-3.0-or-later` | 同时包含 `Apache-2.0` 神经权重与衍生自 `rime-ice`（`GPL-3.0`）的内置基础词库 |

第三方归属见 [NOTICE](NOTICE)。

## 本地构建与参考文档

<details>
<summary>展开查看本地构建、测试与 8-Crate 零网络审计命令</summary>

```bash
# Rust 全工作区测试、Clippy 与 8-Crate 零网络审计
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

- 架构与协议：[系统架构](docs/ARCHITECTURE.md) · [更新与签名协议](docs/UPDATE_PROTOCOL.md) · [OMP v2.0](docs/MODEL_STANDARD_V2.md) · [OLP v1.0](docs/LEXICON_STANDARD_V1.md) · [ORP v1.0](docs/RULE_STANDARD_V1.md)
- 参与与安全：[CONTRIBUTING.md](CONTRIBUTING.md) · [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) · [SECURITY.md](SECURITY.md)

感谢 [Fcitx 5](https://github.com/fcitx/fcitx5)、[Rime](https://github.com/rime/librime) / [Weasel](https://github.com/rime/weasel)、[rime-ice](https://github.com/iDvel/rime-ice)、[OpenCC](https://github.com/BYVoid/OpenCC) 与 [Tauri](https://github.com/tauri-apps/tauri) 等开源项目。
