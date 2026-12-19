---
title: 更新、公告与匿名统计
description: 说明 Otoha 的首次联网授权、离线签名更新目录校验、官方公告以及可选的 6 字段零 IP 匿名活跃统计。
---

# 更新、公告与匿名统计

Otoha 默认完全离线，只有你明确勾选同意后才会联网检查更新。负责打字推理、候选框渲染、习惯学习和控制面板的全部 8 个核心模块在编译期严禁引入网络库；所有联网动作都隔离在独立的更新模块里（具体审计方法见 [隐私边界与诊断采集](/security/privacy-architecture)）。

## 1. 首次显式授权

首次打开 Otoha Studio 时会弹出授权说明，提供两项彼此独立的开关：

1. **联网检查更新与官方公告**：允许后台按需拉取经官方签名的更新目录，用来发现新版程序、模型、扩展词库、规则包和重要公告。
2. **匿名活跃统计（默认关闭）**：手动打开后，每天最多上报 1 次固定 6 个字段的匿名版本心跳。

两项开关随时可以在 **Otoha Studio → 更新与公告** 或通过 `otohactl update` 调整或彻底关掉。

## 2. 签名目录与文件校验

更新模块从 `https://api.otoha.madoromi.dev/v1/catalog` 拉取带 OpenPGP 签名的更新目录，并依次做三道检查：

1. 用内置在程序里的官方主公钥离线验证签名，确认目录未被篡改；
2. 核对目录序号单调递增，防止被中间节点替换成旧版本目录；
3. 下载程序包、模型或扩展包后逐字节校验 SHA-256，任意一项不匹配立刻丢弃。

如果你想用本机 `gpg` 手动复核签名，参考 [独立核验 SHA-256 与 GPG 签名](/security/verification)。

## 3. 定时检测与官方公告

- 开启更新后，后台服务每 6 小时自动检查一次目录是否有变化，你也可以随时在 Studio 里点刷新或运行 `otohactl update run`。
- 官方公告会按你的系统和版本过滤，手动关闭后的普通公告不会反复弹出。

## 4. 匿名活跃统计只包含什么

手动开启匿名活跃统计后，服务端只接收下面这 6 个固定字段，多传任何字段都会直接拒收：

<details>
<summary>展开查看固定 6 项上报字段</summary>

| 字段 | 示例值 | 说明 |
| :--- | :--- | :--- |
| `client_id` | 随机 UUIDv4 | 开启时在本地随机生成，与硬件无关，可随时重置 |
| `os` | `linux` / `windows` / `macos` | 操作系统 |
| `arch` | `x86_64` | CPU 架构 |
| `app_version` | `0.5.0` | 当前 Otoha 版本 |
| `model_id` | `otoha-v2-flash-1217-w4dec-i8` | 当前启用的模型标识 |
| `channel` | `stable` | 更新通道 |

</details>

更新服务端完全开源于 [`services/update-server/`](https://github.com/sakura-madoromi/otoha-ime/tree/main/services/update-server)，不记录客户端 IP、浏览器标识或任何输入内容。完整协议定义见 [更新、签名与遥测协议](/spec/update-protocol)。
