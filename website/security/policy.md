---
title: "安全策略与漏洞披露"
description: "Otoha 音羽输入法的受支持版本周期、物理零网络边界说明以及私密漏洞报告渠道。"
---

<!-- 自动同步自仓库 SECURITY.md，请修改源文件后运行 pnpm sync -->
# 安全策略（Security Policy）

> 本文与仓库根目录 [`SECURITY.md`](https://github.com/sakura-madoromi/otoha-ime/blob/main/SECURITY.md) 单源同步。


输入法会接触用户日常敲下的大部分文字，请通过本页的私密通道反馈安全与隐私问题。

## 受支持的版本

| 版本分支 | 安全修复支持 |
| :--- | :---: |
| `0.5.x`（当前 OMP v2.0 + 纯 Rust SIMD 架构） | 支持 |
| `< 0.5.0` | 不再维护 |

## 安全与隐私边界

如果在审计代码时发现以下任一约束被打破，均视为有效安全漏洞，请私密上报：

1. 本机 IPC 隔离与鉴权
   - Linux：Unix Domain Socket 必须位于用户私有运行时目录（`$XDG_RUNTIME_DIR/otoha/worker.sock`，回退 `/tmp/otoha-<uid>/worker.sock`）、权限为 `0600`，并通过 `SO_PEERCRED` 校验对端 UID；进程启动时设置 `umask 077` 并禁用核心转储（`RLIMIT_CORE = 0`）。
   - macOS：Unix Domain Socket 位于当前用户私有目录（`~/Library/Caches/otoha/worker.sock`，回退 `/tmp/otoha-<uid>/worker.sock`）、权限为 `0600`，并通过 `getpeereid` 校验对端 UID；LaunchAgent 配置 `Umask=63` 与 `Core=0`。
   - Windows：命名管道按当前用户 SID 隔离，并由显式 SDDL DACL 限制仅 `SYSTEM` 与当前用户可连接。
2. 8-Crate 编译期零网络审计、最小化隔离存储与隐私模式（ZDR）
   - 任何磁盘日志、诊断输出、配置文件或本地统计库 `stats.sqlite3` 都不能写入用户输入的汉字、拼音串或原始按键字符。
   - 用户输入习惯学习与按应用初始中英文统计（`app_mode_stats` 仅保存应用名与纯数值权重，不含窗口标题或文本）独立写入本机私有库 `user_learning.db`（`0600` 权限，不经网络传输），仅在模型纠错时记录词库外新词与极冷门专名（不收录单字、前 10 常见词或隐私直通应用内容，观察态 14 天未再用自动过期，连续犯错自动遗忘）；用户可随时在候选栏按 `Ctrl+Delete` / `Shift+Delete` 原地遗忘，或通过 Studio / `otohactl learning clear` 物理删除该库（含 `-wal` / `-shm` / `-journal`）并清零内存缓存。
   - 开启**隐私模式（严格无痕 ZDR）**后，前端与运行时双重拦截：不读也不写 `user_learning.db`，暂停 `stats.sqlite3` 写入，清零并绕过跨会话缓存、应用状态临时记忆与上下文；在隐私模式下若仍向 `user_learning.db` 或 `stats.sqlite3` 发生读写，均视为安全漏洞。
   - 纯推理内核 `otoha-rt`、共享会话状态机 `otoha-session`（纯 `std`）、候选框渲染器 `otoha-ui-renderer`、本地存储 `otoha-storage`、IPC 协议 `otoha-protocol`、服务控制库 `otoha-svc`、命令行壳 `otoha-ctl`、图形控制面板 `otoha-studio` 以及所有 C++ 输入法前端不得包含 HTTP/TLS 或更新器网络依赖（CI 通过 `./tools/check-release-consistency.sh --check-zero-net` 对全部 8 个 crate 执行 `cargo tree` 强制审计，并额外禁止 `otoha-svc` / `otoha-studio` 直接链接 `pgp`）。
3. 独立隔离的 `otoha-updater` 按需联网与防越权升级安全阀
   - 全仓唯一包含 HTTPS/TLS 的模块是独立隔离库 `crates/otoha-updater/`，由 `otoha-runtime` 守护进程统一装配并在受控后台任务中运行，永不接触按键流、推理引擎实例、上下文缓存或本地习惯库。首次使用未获得用户明确同意前不会发出任何网络请求。
   - 更新目录与公告必须通过编译期内置在 `otoha-runtime`（`otoha-updater`）中公钥的离线 OpenPGP（GPG）或 Ed25519 验签，以及单调递增的 `catalog_seq` 防回放检查；下载的 `.omp` / `.olp` / `.orp` 与程序便携归档必须同时校验精确 `size_bytes` 和 `SHA-256`。
   - 匿名活跃统计默认关闭。开启后每 UTC 日至多上报 1 次固定 6 字段载荷（可随时重置的随机 UUIDv4、系统、架构、版本号、模型 ID、通道），服务端（`services/update-server/`）不读取也不落盘客户端 IP。
   - Linux 应用本体自动升级受运行期安全阀严格保护：仅当 `$OTOHA_HOME/install-manifest.json` 存在且当前 `otoha-runtime` 真实可执行路径（`canonicalize` 后）位于 `$OTOHA_HOME` 内时才允许自动下载并调用 `otohactl apply-bundle` 原子切换；从源码编译安装或非便携路径部署时自动关闭应用自更新，防止误覆盖外部文件。
4. `.omp` / `.olp` / `.orp` 安全解包与沙箱隔离
   - 纯 Rust 流式解包器必须拦截路径穿越（`..`、绝对路径、驱动器前缀）、符号链接/硬链接与超限解压（条目数、单文件体积与总解压体积上限），任意校验失败时清理临时目录。
   - `.orp` 规则包脚本运行于无网络、无文件系统的 Rhai 沙箱，并受操作数步长上限与异常熔断保护。
5. 前端权限隔离
   - `fcitx5-otoha`、`fcitx5-otoha-ui` 与其他端前端只传递本机 IPC 消息，不执行来自未校验外部来源的二进制载荷。

## 如何私密报告漏洞

不要在公开 GitHub Issue、Pull Request 或 Discussions 中披露尚未修复的漏洞细节。请通过 GitHub Private Vulnerability Reporting 提交：

- [提交私密安全报告（GitHub Security Advisories）](https://github.com/sakura-madoromi/otoha-ime/security/advisories/new)

报告里建议附带：

- 漏洞类型与涉及模块（如 `crates/otoha-rt`、`crates/otoha-runtime/src/ipc`、`crates/otoha-storage`、`crates/otoha-updater`、`crates/otoha-ctl`、`frontends/fcitx5`、`frontends/fcitx5-ui`、`apps/studio`）
- 受影响的版本号与操作系统环境
- 最小复现步骤、PoC 或触发样例
- 影响范围评估与修复建议（如有）

## 响应与披露约定

维护者（`@sakura-madoromi`）通常在 3 个工作日内确认收到报告并同步初步评估。确认后会在私密分支开发补丁、补充回归测试并发布修复版本；除非双方另行约定，补丁发布前不公开细节，并在安全公告中按报告者意愿致谢署名。
