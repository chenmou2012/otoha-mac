---
title: 8-Crate 编译期零网络审计、隐私模式（ZDR）与数据隔离
description: 说明 Otoha v0.5.0 单守护进程架构下的 8-Crate 编译期零网络边界、独立隔离的 otoha-updater 更新模块、本机 IPC 权限隔离、无痕隐私模式（ZDR）以及可选本地 OpenPGP 加密诊断采集。
---

# 8-Crate 编译期零网络审计、隐私模式（ZDR）与数据隔离

先说结论，再看技术依据：

- **默认完全离线**：不勾选联网授权，Otoha 不会发起任何网络请求；安装时追加 `--offline` 或运行 `otohactl update deny` 即可永久保持离线。
- **打字正文永不离开本机**：负责推理、渲染、习惯学习和本地统计的 8 个核心与客户端 crate 在编译期严禁引入任何网络库，由 CI 每次提交自动审计。
- **本地统计也不保存明文**：打字统计库只记击键数、字数、句长桶和耗时，不存拼音、汉字正文或窗口标题；临时不想留任何学习记录时可一键开启无痕隐私模式（ZDR）。

## 1. 模块边界与 CI 8-Crate 零网络依赖审计

自 `v0.5.0` 起，单一常驻守护进程 `otoha-runtime` 装配三个边界独立的内部库（`otoha-rt`、`otoha-storage`、`otoha-updater`）。为了让核心推理、候选框渲染、服务控制与用户输入存储彻底碰不到网络栈，CI 每次提交都会对全部 **8 个核心与客户端 crate** 执行编译期 `cargo tree` 零网络审计。

下图展示了编译期零网络域（8 个核心与客户端 crate）与唯一隔离联网模块 `otoha-updater` 之间的通信和依赖边界：

<ArchitectureDiagram />

| Crate / 组件 | 职责 | 编译期依赖审计红线（CI 强制执行） |
| :--- | :--- | :--- |
| **`otoha-rt`** | **纯推理核心库**（OMP v2.0 SafeTensors SIMD / SAE 补丁 / OLP / ORP） | **零网络、零异步、零 SQLite、零 ORT**：严禁 `reqwest`、`hyper`、`rustls`、`native-tls`、`tokio`、`rusqlite`、`ort`、`libloading`、`curl`、`ureq`、`surf`、`isahc` 与 `otoha-updater` |
| **`otoha-session`** | 共享会话状态机（C99 ABI → Fcitx5） | **零外部 crate 依赖**（纯 Rust `std`，`cargo tree` 输出严格仅 `1` 行） |
| **`otoha-ui-renderer`** | Fluent 2 候选框光栅渲染器（C ABI → `fcitx5-otoha-ui`） | **零网络与更新器依赖** |
| **`otoha-storage`** | 本地持久化（配置 / `user_learning.db` / 零明文 `stats.sqlite3` / 本地 OpenPGP Trace / SAE 补丁目录） | **零网络与更新器依赖**：严禁任何 HTTP/TLS 库与 `otoha-updater`（仅允许纯本地离线的 OpenPGP 加密库 `pgp`） |
| **`otoha-protocol`** | Unix Socket IPC 协议、共享校验/原子文件工具与 `ts-rs` 类型定义 | **零网络与更新器依赖** |
| **`otoha-svc`** | 共享服务托管、二进制定位与本机 IPC 客户端 | **零网络、零 OpenPGP、零更新器依赖** |
| **`otoha-ctl`** | 薄命令行壳与 `apply-bundle` 便携包原子安装/升级器 | **零网络与更新器依赖**（所有操作经本机 Unix Socket 委托守护进程） |
| **`otoha-studio`** | 桌面图形控制面板（Tauri + Vue 3） | **零直接网络、零 OpenPGP、零更新器依赖**（经 `otoha-svc` 直连本机 Unix Socket，无中间转发进程） |
| **`otoha-updater`** | **全仓唯一含网络依赖的隔离 crate**（装配入 `otoha-runtime` 守护进程） | **仅在用户显式勾选同意后发起 HTTPS 请求**：负责签名目录拉取、OpenPGP 验签、SHA-256 下载、Linux 便携原子热更与可选 6 字段匿名活跃心跳；在代码依赖上不接触 `otoha-rt` 推理热路径，永不读取用户输入流或 `user_learning.db` |

> [!NOTE] 为什么把 `otoha-updater` 装配在单守护进程内，而不是拆成第二个常驻进程？
> 早期双进程架构引入了跨进程锁、重复保活和转发链路。改为库级边界隔离加显式开关后，直接审查 `crates/otoha-rt/`、`crates/otoha-storage/` 与 `crates/otoha-updater/` 的公开接口，就能确认推理引擎和学习库无法向网络模块传递任何输入正文。需要彻底断网的环境，安装时使用 `install.sh --offline` 或随时执行 `otohactl update deny` 即可禁止外连。

克隆仓库后可以直接在本地复现 CI 的 8-Crate 零网络审计：

```bash
# 运行仓库内置的 8-Crate 零网络依赖审计（与 GitHub Actions 同源）
./tools/check-release-consistency.sh --check-zero-net
```

也可以手工展开命令逐项检查：

```bash
# 1. otoha-session 必须纯 std（输出应仅含自身 1 行）
cargo tree -p otoha-session --locked

# 2. 其余 7 个零网络 crate 严禁包含任何 HTTP/TLS/更新器依赖（命中即失败）
for pkg in otoha-rt otoha-ui-renderer otoha-storage otoha-protocol otoha-svc otoha-ctl otoha-studio; do
  ! cargo tree -p "$pkg" --locked | grep -iE '\b(reqwest|hyper|rustls|native-tls|curl|ureq|surf|isahc|otoha-updater)\b'
done
```

## 2. 本机进程通信（IPC）权限隔离

Fcitx5 前端、守护进程、`otohactl` 与 Otoha Studio 之间的本地通信仅限当前登录用户访问，防止同机其他账户监听或伪造请求。Linux 下 Unix Domain Socket 位于 `$XDG_RUNTIME_DIR/otoha/`（回退 `/tmp/otoha-<uid>/`），目录权限 `0700`、套接字权限 `0600`，建立通信前会通过 `SO_PEERCRED` 校验对端 UID。

## 3. 本地习惯学习与无痕隐私模式（ZDR）

磁盘和运行期将「本地习惯学习」与「零明文打字统计」分库存放，均由零网络的 `otoha-storage` 管理：

- **纠错驱动习惯学习（`user_learning.db`，权限 `0600`）**：只有在模型首选和你最终选的不一样时，才会记录 2–6 字词库外新词（确认 2 次生效）或极冷门专名（确认 3 次生效），不记录单字、常见词、完整句子日记或密码框内容。观察态 14 天未再用自动过期，已生效词条连续 2 次在首选位被改选则自动遗忘。在候选栏按 `Ctrl+Delete` / `Shift+Delete` 可原地遗忘，也可在 Studio 或 `otohactl learning` 中检索、单条遗忘（写入防复活墓碑）或清空。
- **按应用初始中英文记忆**：仅保存应用标识和中英文使用权重（手动切换状态保留 10 分钟），可用 `otohactl learning app-modes` 固定或重置。
- **无痕隐私模式（ZDR）**：在 Studio、系统托盘菜单或执行 `otohactl privacy on` 即可开启。开启后中文神经输入照常工作，但前端与守护进程双重拦截：不读也不写 `user_learning.db`，暂停写入 `stats.sqlite3`，并立即清零跨会话缓存、应用状态记忆和前文上下文。执行 `otohactl privacy off` 后恢复既有学习记录。
- **物理清除学习库**：在 Studio 点击「清除全部学习记录」或执行 `otohactl learning clear --yes`，会直接物理删除 `user_learning.db` 及其 `-wal` / `-shm` / `-journal` 文件（拒绝跟随符号链接）并清空内存索引，同时保留你手动编写的 `user_phrases.json`；追加 `--include-stats` 会一并清空统计库。

## 4. 零明文打字统计与安全解包

开启本地打字统计后，`stats.sqlite3`（SQLite WAL 模式）只写入按日聚合的击键数、上屏字数、句长分桶、候选位次分布与本地推理延迟分位数，不保存原始拼音串、汉字正文或窗口标题。

<figure class="otoha-doc-figure">
  <img class="otoha-img-light" src="/assets/screenshots/studio-dashboard-light.png" alt="Otoha Studio 统计概览页面（浅色主题），仅展示脱敏的字数、码长、命中率与趋势图" />
  <img class="otoha-img-dark" src="/assets/screenshots/studio-dashboard-dark.png" alt="Otoha Studio 统计概览页面（深色主题），仅展示脱敏的字数、码长、命中率与趋势图" />
  <figcaption>「统计概览」页：本地统计仅聚合速度、码长、首选命中率与每日趋势，不记录任何输入正文</figcaption>
</figure>

导入本地或在线下载的 `.omp` / `.olp` / `.orp`（`tar + zstd`）包时，纯 Rust 解包器会拦截绝对路径、`..` 路径穿越、符号链接与硬链接，以及超过上限的条目数、单文件体积和总解压体积，全部校验通过后才原子替换目标目录。

如果你手动开启了匿名活跃统计（默认关闭），开源更新服务端 [`services/update-server/`](https://github.com/sakura-madoromi/otoha-ime/tree/main/services/update-server) 只接受固定 6 个字段（多传任何字段直接返回 `400`），不记录客户端 IP 和 `User-Agent`。发包前可运行 `otohactl update telemetry preview` 查看实际负载。

## 5. 可选高危功能：本地 OpenPGP 加密诊断语料采集 {#local-encrypted-trace}

如果你愿意自愿收集模型打错的真实难例供误差分析，Otoha 提供一套**默认彻底关闭**的本地加密采集机制，由零网络的 `otoha-storage` 在本地用 OpenPGP 公钥加密：

- 只接受 OpenPGP 公钥文件（`otohactl trace validate-key` 会拒绝包含私钥块的文件）。加密直接在内存中完成，磁盘只落盘密文分片，未持有对应私钥的任何进程（包括 Otoha 自身）都解不开已落盘的数据。
- 无论通过 Studio 还是 `otohactl trace enable --pubkey-file <公钥>` 启用，都必须阅读完整采集字段清单并完成 10 秒倒计时确认。
- 开启无痕隐私模式（ZDR），或命中密码框与敏感词拦截清单（`blocked_keywords`）时自动跳过缓冲。
- 随时可以用 `otohactl trace status` 查看公钥指纹、拦截计数与磁盘占用，用 `otohactl trace disable --discard-buffer` 丢弃内存缓冲，或用 `otohactl trace clear --yes` 不可逆物理删除全部密文分片。
