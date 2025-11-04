//! 简化版SVG生成 - 对应 simple_svg_test.py

use anyhow::Result;
use ploop_rs::{PloopProcessor, SvgGenerator};
use std::env;

fn main() -> Result<()> {
    let args: Vec<String> = env::args().collect();

    let input_file = if args.len() >= 2 {
        args[1].clone()
    } else {
        "rust-ploop-processor/test_data/ploop_FLOOR_1762197834.json".to_string()
    };

    let output_file = if args.len() >= 3 {
        args[2].clone()
    } else {
        "rust-ploop-processor/test_data/rust_results/floor_simple.svg".to_string()
    };

    println!("=== 简化SVG测试 (Rust) ===\n");

    let processor = PloopProcessor::new(0.01, false);

    // 加载和处理
    let data = processor.load_json(&input_file)?;
    let original_vertices = data.vertices;

    println!("原始顶点: {}", original_vertices.len());

    let result = processor.process(original_vertices);

    println!("处理后顶点: {}", result.processed_vertices.len());
    println!("圆弧数: {}\n", result.arcs.len());

    // 生成简化SVG
    let svg_gen = SvgGenerator::default();
    svg_gen.generate(
        &result.processed_vertices,
        &result.arcs,
        None, // 不显示原始顶点
        &output_file,
    )?;

    println!("✅ 简化SVG已生成: {}", output_file);

    // 打开SVG（macOS）
    #[cfg(target_os = "macos")]
    {
        use std::process::Command;
        let _ = Command::new("open").arg(&output_file).spawn();
    }

    Ok(())
}

