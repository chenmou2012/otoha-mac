---
title: "参与贡献与工程约定"
description: "Otoha 音羽输入法的工程边界、8-Crate 零网络依赖红线、本地提交前自检命令与贡献许可说明。"
---

<!-- 自动同步自仓库 CONTRIBUTING.md，请修改源文件后运行 pnpm sync -->
# 参与贡献

> 本文与仓库根目录 [`CONTRIBUTING.md`](https://github.com/sakura-madoromi/otoha-ime/blob/main/CONTRIBUTING.md) 单源同步。


欢迎反馈问题、补充文档、贡献代码或认领次级平台维护。所有协作均遵守 [行为准则（CODE_OF_CONDUCT.md）](https://github.com/sakura-madoromi/otoha-ime/blob/main/CODE_OF_CONDUCT.md)。

## 可以参与的方向

- 提交问题或建议前请先搜索已有 Issue，避免重复；建议使用 `.github/ISSUE_TEMPLATE/` 里的表单附上复现步骤和环境信息。
- 代码改动可覆盖 10-Crate Rust 工作区（`otoha-protocol`、`otoha-session`、`otoha-ui-renderer`、`otoha-rt`、`otoha-storage`、`otoha-svc`、`otoha-updater`、`otoha-runtime`、`otoha-ctl`、`apps/studio/src-tauri`）、C++ 前端（`frontends/common`、`frontends/fcitx5`、`frontends/fcitx5-ui`）、Studio 前端（`apps/studio/`）、官网（`website/`）与更新服务（`services/update-server/`）。
- 模型、词库与规则包工具链位于 `tools/`，需符合 [docs/MODEL_STANDARD_V2.md](/spec/omp-v2)、[docs/LEXICON_STANDARD_V1.md](/spec/olp-v1) 与 [docs/RULE_STANDARD_V1.md](/spec/orp-v1)。

如果涉及较大的结构改动或新增 IPC 协议字段，建议先开 Issue 讨论方案再动手写代码。

## 开发环境

- Rust 工作区：Rust 稳定版工具链（Cargo 2024 edition）和 `clippy`。
- Otoha Studio 前端（`apps/studio/`）与官网（`website/`）：Node.js 22+、`pnpm` 12+；Linux 下编译 Tauri 还需要 `webkit2gtk-4.1`、`gtk3`、`libayatana-appindicator`、`librsvg` 开发包。
- Linux 原生 Fcitx5 插件（`frontends/fcitx5/`、`frontends/fcitx5-ui/`）：C++20 编译器、`cmake`、`ninja`、`fcitx5` 开发头文件、`nlohmann-json`、`wayland` 与 `xcb` / `xcb-util-wm` 开发包。
- 更新服务（`services/update-server/`）：Node.js 22+（测试使用内置 `node:sqlite`）与 `pnpm`。

## 代码约定与边界

本仓库与模型训练仓库分离，两仓只通过 OMP v2.0 / OLP v1.0 / ORP v1.0 规范衔接。提交代码前请确认符合以下约定（与 [AGENTS.md](https://github.com/sakura-madoromi/otoha-ime/blob/main/AGENTS.md) 一致）：

1. **10-Crate 分层与 8-Crate 编译期零网络审计**
   - `otoha-session` 保持纯 Rust `std` 零外部 crate 依赖；
   - `otoha-rt`（纯 Rust Native SIMD 推理与包校验）禁止引入网络、异步、SQLite、ORT 或 `otoha-updater` 依赖；
   - `otoha-ui-renderer`、`otoha-storage`、`otoha-protocol`、`otoha-svc`、`otoha-ctl`、`otoha-studio` 均严禁引入任何 HTTP/TLS 或更新器网络依赖（其中 `otoha-svc` 与 `otoha-studio` 亦禁止直接依赖 `pgp`）；
   - 全仓唯一允许包含 HTTPS/TLS 的库是 `crates/otoha-updater/`，仅装配在 `otoha-runtime` 守护进程内部，且永不接触用户输入流与习惯库。
2. **协议与公共代码单一来源**
   - Rust 侧 IPC 消息、配置/双拼/短语/更新目录类型、原子文件工具与校验原语统一维护在 `crates/otoha-protocol/`，并通过 `ts-rs` 单向生成 `apps/studio/src/types/generated.ts`；
   - 服务托管与本机 IPC 客户端统一收口于零网络库 `crates/otoha-svc/`，由 `otoha-ctl` 与 `otoha-studio` 共享；
   - C++ 前端公共 IPC 客户端、冷启拉起与配置解析统一维护在 `frontends/common/`（`otoha_common`），CMake 公共解析逻辑统一维护在 `frontends/cmake/OtohaCommon.cmake`。
3. **不硬编码本机私有路径**
   - 脚本、测试和打包逻辑不能写死私有目录（如 `outputs/`、`.venv/`）；模型包一律通过命令行参数或环境变量（如 `OTOHA_TEST_OMP_MODEL`）传入。
4. **最小化隐私存储与隐私模式（ZDR）边界**
   - 日志、诊断输出、配置文件、前端持久化状态与本地打字统计库 `stats.sqlite3` 严禁写入用户输入的汉字、拼音串或原始按键字符。
   - 本地用户输入习惯学习与按应用初始中英文纯数值统计必须严格隔离在私有库 `user_learning.db`（`0600`）中；当开启隐私模式（`privacy_mode = true`）时，前端与运行时均不得读取或写入 `user_learning.db`、`stats.sqlite3` 与跨会话缓存。
5. **简体中文注释，不写性能口号**
   - 新增与修改的源码注释统一使用简体中文，说明设计意图、数据结构和边界条件，不在注释里写易过时的性能数字。
6. **Windows 历史脚本保留 UTF-8 BOM**
   - 若修改 `packaging/windows/` 中的 `.ps1` / `.iss` 脚本，须保留文件头 UTF-8 BOM（`\xef\xbb\xbf`）。

## 提交前本地检查

按改动范围运行对应检查，与 [`.github/workflows/ci.yml`](https://github.com/sakura-madoromi/otoha-ime/blob/main/.github/workflows/ci.yml) 中的 CI 任务保持一致：

```bash
# 1. 发版一致性与 8-Crate 编译期零网络依赖审计
./tools/check-release-consistency.sh --check-zero-net

# 2. Rust 全工作区测试、Clippy 与 ts-rs 零漂移校验
cargo test --locked --workspace
cargo clippy --locked --all-targets --workspace -- -D warnings
cargo test --locked -p otoha-protocol --features ts-export export_studio_ts_types

# 3. Otoha Studio 前端类型检查与构建
(cd apps/studio && pnpm install --frozen-lockfile && pnpm typecheck && pnpm build)

# 4. Linux 原生 fcitx5-otoha 与 fcitx5-otoha-ui 插件编译与测试
cargo build --release --locked -p otoha-session -p otoha-ui-renderer
cmake -S frontends/fcitx5 -B frontends/fcitx5/build -G Ninja \
  -DCMAKE_BUILD_TYPE=Release -DCMAKE_INSTALL_PREFIX=/usr -DBUILD_TESTING=ON
cmake --build frontends/fcitx5/build && ctest --test-dir frontends/fcitx5/build --output-on-failure
cmake -S frontends/fcitx5-ui -B frontends/fcitx5-ui/build -G Ninja \
  -DCMAKE_BUILD_TYPE=Release -DCMAKE_INSTALL_PREFIX=/usr -DBUILD_TESTING=ON
cmake --build frontends/fcitx5-ui/build && ctest --test-dir frontends/fcitx5-ui/build --output-on-failure

# 5. 更新服务与文档站验证
(cd services/update-server && pnpm install --frozen-lockfile && pnpm typecheck && pnpm test)
(cd website && pnpm install --frozen-lockfile && pnpm sync && pnpm typecheck && pnpm build)
```

## Commit 与 Pull Request

提交信息推荐使用 [Conventional Commits](https://www.conventionalcommits.org/zh-hans/)，例如 `feat(rt): 支持 OLP 分层词库叠加`、`fix(fcitx5): 修复候选翻页越界时的状态重置` 或 `docs: 补充本地构建验证说明`。

每个 PR 尽量聚焦一个问题或一项改动；修改用户可见行为或配置字段时，请一并更新文档与测试，并按 [`.github/PULL_REQUEST_TEMPLATE.md`](https://github.com/sakura-madoromi/otoha-ime/blob/main/.github/PULL_REQUEST_TEMPLATE.md) 填写说明和本地验证命令。

## 贡献许可（Inbound = Outbound）

本项目不需要签署 CLA。提交 Pull Request 或补丁即表示你有权提交该改动，并同意按所在模块现有许可证发布：

- 输入法产品与工具链代码（`crates/`、`frontends/`、`apps/studio/`、`services/`、`tools/`、`packaging/`、`docs/`、`schema/`、`website/`）：`GPL-3.0-or-later`（见 [`LICENSE`](https://github.com/sakura-madoromi/otoha-ime/blob/main/LICENSE)）。
- 神经网络模型权重贡献：`Apache-2.0`（见 [`packaging/licenses/LICENSE-APACHE-2.0.txt`](https://github.com/sakura-madoromi/otoha-ime/blob/main/packaging/licenses/LICENSE-APACHE-2.0.txt)）；衍生自 `rime-ice` 的基础词库遵循 `GPL-3.0-or-later`。

完整许可矩阵与第三方归属见 [NOTICE](https://github.com/sakura-madoromi/otoha-ime/blob/main/NOTICE)。
