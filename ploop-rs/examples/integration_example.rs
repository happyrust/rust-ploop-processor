//! Integration example for rust-ploop-processor with debug mode
//!
//! This example demonstrates how to use rust-ploop-processor's debug mode.
//!
//! ## Usage:
//!
//! ### Method 1: Enable via environment variable
//! ```bash
//! DEBUG_PLOOP=1 cargo run --example integration_example
//! ```
//!
//! ### Method 2: Enable programmatically
//! ```bash
//! cargo run --example integration_example
//! ```

use ploop_rs::*;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 方法1: 从环境变量初始化调试开关
    // DEBUG_PLOOP=1 时会自动启用调试输出
    debug::init_from_env();

    // 方法2: 或者在代码中手动启用调试模式
    // debug::enable_debug();

    println!("=== PLOOP Processor Debug Example ===");
    println!(
        "调试模式: {}",
        if debug::is_debug_enabled() {
            "已启用"
        } else {
            "未启用"
        }
    );
    println!();

    // 示例 1: 简单的矩形（无 FRADIUS）
    println!("【示例 1】简单矩形顶点处理:");
    let rect_vertices = vec![
        Vertex::new(0.0, 0.0),
        Vertex::new(100.0, 0.0),
        Vertex::new(100.0, 50.0),
        Vertex::new(0.0, 50.0),
    ];

    let processor = PloopProcessor::new(0.01, false);
    let result = processor.process(rect_vertices);

    println!("输入顶点: {}", result.original_vertices.len());
    println!("输出顶点: {}", result.processed_vertices.len());
    println!("生成圆弧: {}", result.arcs.len());
    println!();

    // 示例 2: 带 FRADIUS 的顶点
    println!("【示例 2】带圆角顶点处理:");
    let fradius_vertices = vec![
        Vertex::new(0.0, 0.0),
        Vertex::with_fradius(100.0, 0.0, 0.0, Some(10.0)),
        Vertex::new(100.0, 50.0),
        Vertex::with_fradius(0.0, 50.0, 0.0, Some(10.0)),
    ];

    let result = processor.process(fradius_vertices);

    println!("输入顶点: {}", result.original_vertices.len());
    println!("输出顶点: {}", result.processed_vertices.len());
    println!("生成圆弧: {}", result.arcs.len());
    println!("FRADIUS 报告: {}", result.fradius_reports.len());

    // 显示圆弧详情
    for (i, arc) in result.arcs.iter().enumerate() {
        println!(
            "  圆弧 {}: 半径={:.2}mm, 扫掠角={:.2}°",
            i + 1,
            arc.radius,
            arc.sweep_degrees()
        );
    }

    println!();
    println!("=== 完成 ===");

    Ok(())
}
