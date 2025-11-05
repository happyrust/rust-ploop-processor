//! 生成带详细标注的SVG - 对应 generate_annotated_svg.py

use anyhow::Result;
use ploop_rs::{AnnotatedSvgGenerator, IntersectionCategory, PloopProcessor};
use std::env;
use std::path::Path;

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
        "rust-ploop-processor/test_data/rust_results/floor_annotated.svg".to_string()
    };

    println!("=== 生成详细标注SVG (Rust) ===\n");

    let processor = PloopProcessor::new(0.01, false);

    // 加载数据
    let data = processor.load_json(&input_file)?;
    let original_vertices = data.vertices;
    let title = format!("FLOOR案例 - {}", data.name);

    // 处理
    let result = processor.process(original_vertices);

    println!("原始顶点: {}", result.original_vertices.len());
    println!("处理后顶点: {}", result.processed_vertices.len());
    println!("圆弧数: {}", result.arcs.len());
    if result.stage1_report.len() > 0 {
        let colinear = result.stage1_report.colinear_overlaps().count();
        let endpoint = result
            .stage1_report
            .classifications
            .iter()
            .filter(|c| matches!(c.category, IntersectionCategory::EndpointTouch(_)))
            .count();
        let proper = result.stage1_report.len() - colinear - endpoint;
        println!(
            "Set2dStage1: 总记录 {}，交叉 {}，端点 {}，共线 {}",
            result.stage1_report.len(),
            proper,
            endpoint,
            colinear
        );
    }
    println!();

    // 生成详细标注SVG
    let generator = AnnotatedSvgGenerator::new();
    generator.generate(
        &result.original_vertices,
        &result.processed_vertices,
        &result.arcs,
        &output_file,
        &title,
    )?;

    println!("✅ 详细标注SVG已生成: {}", output_file);

    // 打开SVG（macOS）
    #[cfg(target_os = "macos")]
    {
        use std::process::Command;
        let _ = Command::new("open").arg(&output_file).spawn();
    }

    Ok(())
}
