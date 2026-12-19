// Otoha 前端冷启拉起薄委托层：热路径直连本地 IPC，离线时统一委托必装的 `otohactl service ensure`。
//
// 许可证：GPL-3.0-or-later
#pragma once

#include <string>
#include <vector>

namespace otoha {

/// 检查环境变量开关是否显式置为 `"1"`。
bool env_flag_enabled(const char* name);

#ifndef _WIN32
/// 按统一优先级定位 Unix Otoha 同组可执行文件：
/// `env_override` → `$OTOHA_HOME/current/bin` → `~/.otoha/current/bin` → `~/.local/bin` → `/usr/bin` → `/usr/local/bin` → `PATH`（返回裸名供 `execvp`）。
std::string locate_otoha_bin(const std::string& name, const char* env_override = nullptr);

/// 线程安全的二次 `fork` + `setsid` + `close_range` 后台脱离拉起原语（所有非 async-signal-safe 操作均在 `fork` 前完成）。
bool spawn_detached_unix(const std::string& bin, const std::vector<std::string>& args);
#endif

/// 单次轻量探测本地推理守护进程端点是否已就绪（不保留长连接）。
bool probe_runtime_endpoint(const std::string& endpoint);

/// 非阻塞委托必装的 `otohactl --endpoint <endpoint> service ensure` 拉起 `otoha-runtime`。
/// 所有服务管理器调度、重试退避、并发锁与失败桌面通知统一收口在 `otohactl` 内实现。
bool launch_otoha_runtime_once(const std::string& endpoint);

/// 前端启动时检测本地推理守护进程；若离线则单次委托 `otohactl service ensure` 异步拉起。
/// 受 `OTOHA_NO_AUTOSTART=1` 开关控制，同一进程内自动防重入，不阻塞输入法事件循环。
void start_runtime_bootstrap_async();

}  // namespace otoha
