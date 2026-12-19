---
title: 从源码构建与测试
description: 在 Linux 上从 otoha-ime 源码编译 otoha-session、otoha-ui-renderer、otoha-runtime、otohactl、otoha-studio 与 Fcitx5 插件。
---

# 从源码构建与测试

以下命令均在公开产品仓库 [`otoha-ime`](https://github.com/sakura-madoromi/otoha-ime) 根目录执行。

## 1. Linux 构建与检查

### 前置依赖

- Rust（stable 工具链与 `clippy`）
- CMake、Ninja、C++20 编译器、`fcitx5` 开发头文件、`nlohmann-json`、`wayland` 与 `xcb` / `xcb-util-wm` 开发包
- Node.js 22+ 与 pnpm 12+
- Tauri 2 Linux 系统开发包：`webkit2gtk-4.1`、`gtk3`、`libayatana-appindicator`、`librsvg`

### 编译核心组件

::: code-group
```bash [Rust 核心、控制面与守护进程]
# 运行全工作区测试与 Clippy 静态检查
cargo test --locked --workspace
cargo clippy --locked --all-targets --workspace -- -D warnings

# 1. 构建零网络依赖的客户端、共享会话库与候选框渲染器（显式清除更新环境变量）
env -u OTOHA_UPDATE_BASE_URL -u OTOHA_UPDATE_PGP_KEYS_JSON \
  cargo build --locked --release -p otoha-ctl -p otoha-session -p otoha-ui-renderer

# 2. 仅向装配独立 otoha-updater 模块的统一守护进程 otoha-runtime 注入更新地址与受信任 OpenPGP 公钥
OTOHA_UPDATE_BASE_URL="https://api.otoha.madoromi.dev" \
OTOHA_UPDATE_PGP_KEYS_JSON="$(< packaging/otoha-release-keys.json)" \
  cargo build --locked --release -p otoha-runtime --bin otoha-runtime
```

```bash [Fcitx5 原生插件与 Fluent 2 候选框]
cmake -S frontends/fcitx5 -B frontends/fcitx5/build -G Ninja \
  -DCMAKE_BUILD_TYPE=Release \
  -DCMAKE_INSTALL_PREFIX=/usr \
  -DBUILD_TESTING=ON
cmake --build frontends/fcitx5/build
ctest --test-dir frontends/fcitx5/build --output-on-failure

cmake -S frontends/fcitx5-ui -B frontends/fcitx5-ui/build -G Ninja \
  -DCMAKE_BUILD_TYPE=Release \
  -DCMAKE_INSTALL_PREFIX=/usr \
  -DBUILD_TESTING=ON
cmake --build frontends/fcitx5-ui/build
ctest --test-dir frontends/fcitx5-ui/build --output-on-failure
```

```bash [Otoha Studio]
(cd apps/studio && pnpm install --frozen-lockfile && pnpm typecheck && pnpm build)

# Otoha Studio 编译期零网络依赖，无需也不应注入更新 URL 或 OpenPGP 公钥
cargo build --locked --release -p otoha-studio
```
:::

### 离线一致性与 8-Crate 零网络依赖自检

```bash
# 检查便携安装脚本语法
sh -n tools/install.sh

# 运行 8-Crate 编译期零网络依赖审计（覆盖 otoha-session/rt/ui-renderer/storage/protocol/svc/ctl/studio）
./tools/check-release-consistency.sh --check-zero-net
```

## 2. 其他平台源码参考

macOS 社区构建步骤见 [`frontends/macos/README.md`](https://github.com/sakura-madoromi/otoha-ime/blob/main/frontends/macos/README.md)；Windows 历史归档骨架构建说明见 [`packaging/windows/README.md`](https://github.com/sakura-madoromi/otoha-ime/blob/main/packaging/windows/README.md)。
