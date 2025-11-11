//! 调试配置模块
//!
//! 通过全局开关控制调试输出

use std::sync::atomic::{AtomicBool, Ordering};

/// 全局调试开关
static DEBUG_PLOOP: AtomicBool = AtomicBool::new(false);

/// 启用 PLOOP 调试模式
pub fn enable_debug() {
    DEBUG_PLOOP.store(true, Ordering::Relaxed);
}

/// 禁用 PLOOP 调试模式
pub fn disable_debug() {
    DEBUG_PLOOP.store(false, Ordering::Relaxed);
}

/// 检查是否启用了调试模式
pub fn is_debug_enabled() -> bool {
    DEBUG_PLOOP.load(Ordering::Relaxed)
}

/// 从环境变量初始化调试开关
/// 如果设置了 DEBUG_PLOOP=1 或 DEBUG_PLOOP=true，则启用调试
pub fn init_from_env() {
    if let Ok(val) = std::env::var("DEBUG_PLOOP") {
        if val == "1" || val.to_lowercase() == "true" {
            enable_debug();
        }
    }
}

/// 调试输出宏 - 仅在启用调试模式时输出
#[macro_export]
macro_rules! debug_println {
    ($($arg:tt)*) => {
        if $crate::debug::is_debug_enabled() {
            println!($($arg)*);
        }
    };
}

/// 带格式的调试输出宏
#[macro_export]
macro_rules! debug_log {
    ($prefix:expr, $($arg:tt)*) => {
        if $crate::debug::is_debug_enabled() {
            println!("{} {}", $prefix, format!($($arg)*));
        }
    };
}
