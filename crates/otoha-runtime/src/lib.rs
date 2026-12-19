//! OtohaRuntime 统一守护进程核心库入口（组装 `otoha-rt` + `otoha-storage` + `otoha-updater`）。
//!
//! 许可证：GPL-3.0-or-later

pub mod cli;
pub mod daemon;
pub mod ipc;

/// 编译期注入的完整构建版本号（SemVer 2.0.0，含 `+g<7位hash>[.dirty]` 构建元数据）。
pub const BUILD_VERSION: &str = env!("OTOHA_BUILD_VERSION");
/// 编译期注入的 7 位 Git 提交短哈希（无 `.git` 且未设置 `OTOHA_GIT_COMMIT` 时为空串）。
pub const GIT_COMMIT: &str = env!("OTOHA_GIT_COMMIT");

// 统一导出拆分后的领域 crate，保持对外模块路径稳定
pub use otoha_protocol::{client as transport, messages as protocol};
pub use otoha_rt::{
    composer, engine, inference, lexicon, model_spec, omp_archive, package, pinyin, rules, tools,
};
pub use otoha_storage::{
    config, learning, paths, sae_patches, stats, trace, user_phrases as user_dict,
};
pub use otoha_updater as updater;
