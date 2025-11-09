//! PLOOP 主处理器 - 对应 ploop_processor.py

use anyhow::Result;
use ploop_rs::{FallbackReason, PloopProcessor, SvgGenerator};
use serde_json;
use std::{collections::HashMap, env, fs::File, io::Write, path::Path};

fn fallback_reason_str(reason: FallbackReason) -> &'static str {
    match reason {
        FallbackReason::TangentLimit => "tangent_limit",
        FallbackReason::RadiusValidation => "radius_validation",
    }
}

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

    let mut fallback_counts: HashMap<&'static str, usize> = HashMap::new();
    for report in &result.fradius_reports {
        if let Some(reason) = report.telemetry.fallback_reason {
            *fallback_counts
                .entry(fallback_reason_str(reason))
                .or_default() += 1;
        }
    }
    if !fallback_counts.is_empty() {
        let total: usize = fallback_counts.values().sum();
        println!("FRADIUS 回退: 总数 {}", total);
        for (reason, count) in fallback_counts.iter() {
            println!("  - {}: {}", reason, count);
        }
    }

    if result.processed_vertices.len() > 1 {
        println!("\nGM Profile (Rust):");
        let start = &result.processed_vertices[0];
        println!(
            "prof_rs := [ gmcprp rvec({:.5} , {:.5}) ]",
            start.x, start.y
        );
        for i in 1..result.processed_vertices.len() - 1 {
            let pt = &result.processed_vertices[i];
            let bulge = result.bulges.get(i).copied().unwrap_or(0.0);
            println!(
                "gmaspn {:.6}, rvec({:.5} , {:.5}), prof_rs",
                bulge, pt.x, pt.y
            );
        }
        let closing_bulge = result.bulges.get(0).copied().unwrap_or(0.0);
        println!(
            "gmaesp {:.6}, rvec({:.5} , {:.5}), prof_rs",
            closing_bulge, start.x, start.y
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
            "fradius_fallbacks": {
                "total": fallback_counts.values().sum::<usize>(),
                "by_reason": fallback_counts
            }
        },
        "original_vertices": result.original_vertices,
        "processed_vertices": result.processed_vertices,
        "gm_spans": result
            .processed_vertices
            .iter()
            .enumerate()
            .skip(1)
            .take(result.processed_vertices.len().saturating_sub(2))
            .map(|(i, v)| {
                serde_json::json!({
                    "bulge": result.bulges.get(i).copied().unwrap_or(0.0),
                    "point": {"x": v.x, "y": v.y}
                })
            })
            .collect::<Vec<_>>(),
        "gm_close": serde_json::json!({
            "bulge": result.bulges.get(0).copied().unwrap_or(0.0),
            "point": {
                "x": result.processed_vertices.first().map(|v| v.x).unwrap_or(0.0),
                "y": result.processed_vertices.first().map(|v| v.y).unwrap_or(0.0),
            }
        }),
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
        "fradius_reports": result.fradius_reports.iter().map(|report| {
            serde_json::json!({
                "vertex_index": report.vertex_index,
                "requested_radius": report.telemetry.requested_radius,
                "effective_radius": report.telemetry.effective_radius,
                "tangent_distance_raw": report.telemetry.tangent_distance_raw,
                "tangent_distance": report.telemetry.tangent_distance,
                "ratio": report.telemetry.ratio,
                "fallback_reason": report.telemetry.fallback_reason.map(fallback_reason_str)
            })
        }).collect::<Vec<_>>()
    });

    let mut report_output = File::create(&report_file)?;
    report_output.write_all(serde_json::to_string_pretty(&report)?.as_bytes())?;

    println!("✅ 报告已生成: {}", report_file.display());
    println!("\n✅ 处理完成!");

    Ok(())
}
