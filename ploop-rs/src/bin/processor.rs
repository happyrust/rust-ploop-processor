//! PLOOP 主处理器 - 对应 ploop_processor.py

use anyhow::Result;
use ploop_rs::{EndpointPosition, IntersectionCategory, PloopProcessor, SvgGenerator};

fn endpoint_pos_str(pos: EndpointPosition) -> &'static str {
    match pos {
        EndpointPosition::Start => "start",
        EndpointPosition::End => "end",
    }
}
use serde_json;
use std::env;
use std::fs::File;
use std::io::Write;
use std::path::Path;

fn main() -> Result<()> {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        eprintln!("用法: {} <input.json>", args[0]);
        std::process::exit(1);
    }

    let input_file = &args[1];
    let input_path = Path::new(input_file);

    if !input_path.exists() {
        eprintln!("❌ 文件不存在: {}", input_file);
        std::process::exit(1);
    }

    // 生成输出文件名
    let output_dir = input_path
        .parent()
        .unwrap_or_else(|| Path::new("."))
        .join("rust_results");
    std::fs::create_dir_all(&output_dir)?;

    let stem = input_path.file_stem().unwrap().to_str().unwrap();
    let svg_file = output_dir.join(format!("{}.svg", stem));
    let report_file = output_dir.join(format!("{}_report.json", stem));

    // 处理
    let processor = PloopProcessor::new(0.01, true);

    println!("=== PLOOP Processor (Rust) ===");
    println!("输入文件: {}", input_file);
    println!("输出目录: {}", output_dir.display());

    // 加载数据
    let data = processor.load_json(input_path)?;
    let original_vertices = data.vertices;

    println!("\n原始顶点数: {}", original_vertices.len());
    println!(
        "FRADIUS顶点数: {}",
        original_vertices.iter().filter(|v| v.has_fradius()).count()
    );

    // 处理 PLOOP
    let result = processor.process(original_vertices);

    println!("\n处理后顶点数: {}", result.processed_vertices.len());
    println!("生成圆弧数: {}", result.arcs.len());

    let stage1_total = result.stage1_report.len();
    let stage1_colinear = result.stage1_report.colinear_overlaps().count();
    let stage1_endpoint = result
        .stage1_report
        .classifications
        .iter()
        .filter(|c| matches!(c.category, IntersectionCategory::EndpointTouch(_)))
        .count();
    let stage1_proper = stage1_total.saturating_sub(stage1_colinear + stage1_endpoint);

    if stage1_total > 0 {
        println!(
            "Set2dStage1: 总记录 {}，交叉 {}，端点 {}，共线 {}",
            stage1_total, stage1_proper, stage1_endpoint, stage1_colinear
        );
    }

    // 生成 SVG
    let svg_gen = SvgGenerator::default();
    svg_gen.generate(
        &result.processed_vertices,
        &result.arcs,
        Some(&result.original_vertices),
        &svg_file,
    )?;

    println!("\n✅ SVG已生成: {}", svg_file.display());

    // 生成报告
    let report = serde_json::json!({
        "summary": {
            "original_vertex_count": result.original_vertices.len(),
            "processed_vertex_count": result.processed_vertices.len(),
            "arc_count": result.arcs.len(),
            "fradius_count": result.original_vertices.iter().filter(|v| v.has_fradius()).count(),
            "intersection_count": result.intersections.len(),
            "set2d_stage1": {
                "total": stage1_total,
                "proper_crossing": stage1_proper,
                "endpoint_touch": stage1_endpoint,
                "colinear_overlap": stage1_colinear
            }
        },
        "original_vertices": result.original_vertices,
        "processed_vertices": result.processed_vertices,
        "arcs": result.arcs.iter().map(|arc| {
            serde_json::json!({
                "center": {"x": arc.center.x, "y": arc.center.y},
                "radius": arc.radius,
                "start_angle": arc.start_angle,
                "sweep_angle": arc.sweep_angle,
                "start_point": {"x": arc.start_point.x, "y": arc.start_point.y},
                "end_point": {"x": arc.end_point.x, "y": arc.end_point.y}
            })
        }).collect::<Vec<_>>(),
        "intersections": result.intersections.iter().map(|inter| {
            serde_json::json!({
                "edge1": inter.edge1,
                "edge2": inter.edge2,
                "point": {"x": inter.point.x, "y": inter.point.y}
            })
        }).collect::<Vec<_>>(),
        "set2d_stage1_entries": result.stage1_report.classifications.iter().map(|entry| {
            match &entry.category {
                IntersectionCategory::ProperCrossing { point } => serde_json::json!({
                    "edge1": entry.edge1,
                    "edge2": entry.edge2,
                    "category": "proper_crossing",
                    "point": {"x": point.x, "y": point.y}
                }),
                IntersectionCategory::EndpointTouch(contact) => serde_json::json!({
                    "edge1": entry.edge1,
                    "edge2": entry.edge2,
                    "category": "endpoint_touch",
                    "point": {"x": contact.point.x, "y": contact.point.y},
                    "edge1_pos": contact.edge1_pos.map(endpoint_pos_str),
                    "edge2_pos": contact.edge2_pos.map(endpoint_pos_str)
                }),
                IntersectionCategory::ColinearOverlap(segment) => serde_json::json!({
                    "edge1": entry.edge1,
                    "edge2": entry.edge2,
                    "category": "colinear_overlap",
                    "segment": {
                        "start": {"x": segment.start.x, "y": segment.start.y},
                        "end": {"x": segment.end.x, "y": segment.end.y},
                        "length": segment.length()
                    }
                }),
            }
        }).collect::<Vec<_>>()
    });

    let mut report_output = File::create(&report_file)?;
    report_output.write_all(serde_json::to_string_pretty(&report)?.as_bytes())?;

    println!("✅ 报告已生成: {}", report_file.display());
    println!("\n✅ 处理完成!");

    Ok(())
}
