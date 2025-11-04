//! 基本用法示例

use anyhow::Result;
use ploop_rs::{PloopProcessor, SvgGenerator, Vertex};

fn main() -> Result<()> {
    // 示例 1: 从 JSON 文件加载
    println!("=== 示例 1: 从 JSON 文件加载 ===\n");
    
    let processor = PloopProcessor::new(0.01, true);
    let data = processor.load_json("../test-data/FLOOR/ploop_FLOOR_1762197834.json")?;
    
    println!("加载了 {} 个顶点", data.vertices.len());
    
    // 处理
    let result = processor.process(data.vertices);
    
    println!("生成了 {} 个圆弧", result.arcs.len());
    println!("检测到 {} 个自相交点", result.intersections.len());
    
    // 生成 SVG
    let svg_gen = SvgGenerator::default();
    svg_gen.generate(
        &result.processed_vertices,
        &result.arcs,
        Some(&result.original_vertices),
        "output_example1.svg",
    )?;
    
    println!("\n✅ SVG 已生成: output_example1.svg\n");
    
    // 示例 2: 手动创建顶点
    println!("=== 示例 2: 手动创建简单矩形（带圆角） ===\n");
    
    let vertices = vec![
        Vertex::new(0.0, 0.0),
        Vertex::with_fradius(100.0, 0.0, 0.0, Some(10.0)),   // 右下角，圆角半径 10
        Vertex::with_fradius(100.0, 100.0, 0.0, Some(10.0)), // 右上角，圆角半径 10
        Vertex::with_fradius(0.0, 100.0, 0.0, Some(10.0)),   // 左上角，圆角半径 10
    ];
    
    let processor2 = PloopProcessor::new(0.01, false);
    let result2 = processor2.process(vertices);
    
    println!("原始顶点: {}", result2.original_vertices.len());
    println!("处理后顶点: {}", result2.processed_vertices.len());
    println!("生成圆弧: {}", result2.arcs.len());
    
    // 显示圆弧信息
    for (i, arc) in result2.arcs.iter().enumerate() {
        println!(
            "  圆弧 {}: 半径={:.1}mm, 扫掠角={:.1}°, 方向={}",
            i,
            arc.radius,
            arc.sweep_degrees(),
            arc.direction_str()
        );
    }
    
    let svg_gen2 = SvgGenerator::new(800.0, 50.0);
    svg_gen2.generate(
        &result2.processed_vertices,
        &result2.arcs,
        Some(&result2.original_vertices),
        "output_example2.svg",
    )?;
    
    println!("\n✅ SVG 已生成: output_example2.svg\n");
    
    // 示例 3: 检测自相交
    println!("=== 示例 3: 检测自相交 ===\n");
    
    let self_intersecting = vec![
        Vertex::new(0.0, 0.0),
        Vertex::new(100.0, 0.0),
        Vertex::new(0.0, 50.0),
        Vertex::new(100.0, 50.0),
    ];
    
    let processor3 = PloopProcessor::new(0.01, false);
    let intersections = processor3.check_intersections(&self_intersecting);
    
    if intersections.is_empty() {
        println!("未检测到自相交");
    } else {
        println!("检测到 {} 个自相交点:", intersections.len());
        for inter in &intersections {
            println!(
                "  边 {} 与边 {} 相交于 ({:.2}, {:.2})",
                inter.edge1, inter.edge2, inter.point.x, inter.point.y
            );
        }
    }
    
    Ok(())
}


