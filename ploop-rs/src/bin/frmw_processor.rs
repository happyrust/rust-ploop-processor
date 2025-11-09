//! FRMWORK DBList 文件处理器
//!
//! 解析并处理包含多个 PANEL 和 PLOOP 的 DBList 文件

use anyhow::Result;
use ploop_rs::{processor::ProcessResult, Framework, PloopProcessor, SvgGenerator};
use std::{env, fs::File, io::Write, path::Path};

fn main() -> Result<()> {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        eprintln!("用法: {} <input.txt>", args[0]);
        eprintln!("例如: {} test-data/frmw.txt", args[0]);
        std::process::exit(1);
    }

    let input_file = &args[1];
    let input_path = Path::new(input_file);

    if !input_path.exists() {
        eprintln!("❌ 文件不存在: {}", input_file);
        std::process::exit(1);
    }

    println!("=== FRMWORK Processor (Rust) ===");
    println!("输入文件: {}", input_file);

    // 解析 DBList 文件
    println!("\n🔍 解析 DBList 文件...");
    let framework = Framework::from_file(input_path)?;

    println!("✅ 解析完成:");
    println!("  - PANEL 数量: {}", framework.panels.len());

    let total_ploops: usize = framework.panels.iter().map(|p| p.ploops.len()).sum();
    println!("  - PLOOP 总数: {}", total_ploops);

    // 转换为顶点列表
    let vertex_lists = framework.to_vertex_lists();
    println!("  - 有效 PLOOP 数: {}", vertex_lists.len());

    // 处理每个 PLOOP
    let processor = PloopProcessor::new(0.01, true);
    let output_dir = input_path
        .parent()
        .unwrap_or_else(|| Path::new("."))
        .join("rust_results");
    std::fs::create_dir_all(&output_dir)?;

    let stem = input_path.file_stem().unwrap().to_str().unwrap();

    println!("\n🔄 处理 PLOOP...");

    for (idx, vertices) in vertex_lists.iter().enumerate() {
        println!("\n--- PLOOP {} ---", idx + 1);
        println!("原始顶点数: {}", vertices.len());
        println!(
            "FRADIUS顶点数: {}",
            vertices.iter().filter(|v| v.has_fradius()).count()
        );

        // 处理
        let result = processor.process(vertices.clone());

        println!("处理后顶点数: {}", result.processed_vertices.len());
        println!("生成圆弧数: {}", result.arcs.len());

        if result.processed_vertices.len() > 1 {
            let prof_label = format!("prof{}", idx + 1);
            let start = &result.processed_vertices[0];
            println!(
                "{} := [ gmcprp rvec({:.5} , {:.5}) ]",
                prof_label, start.x, start.y
            );
            for i in 1..result.processed_vertices.len() {
                let point = &result.processed_vertices[i];
                let bulge = result.bulges.get(i).copied().unwrap_or(0.0);
                println!(
                    "gmaspn {:.6}, rvec({:.5} , {:.5}), {}",
                    bulge, point.x, point.y, prof_label
                );
            }
            let closing_bulge = result.bulges.get(0).copied().unwrap_or(0.0);
            println!(
                "gmaesp {:.6}, rvec({:.5} , {:.5}), {}",
                closing_bulge, start.x, start.y, prof_label
            );
        }

        // 生成 SVG
        let svg_file = output_dir.join(format!("{}_ploop_{}.svg", stem, idx + 1));
        let svg_gen = SvgGenerator::default();
        svg_gen.generate(
            &result.processed_vertices,
            &result.arcs,
            Some(&result.original_vertices),
            &svg_file,
        )?;

        println!("✅ SVG已生成: {}", svg_file.display());

        // 生成报告
        let report_file = output_dir.join(format!("{}_ploop_{}_report.json", stem, idx + 1));
        let report = serde_json::json!({
            "ploop_index": idx + 1,
            "summary": {
                "original_vertex_count": result.original_vertices.len(),
                "processed_vertex_count": result.processed_vertices.len(),
                "arc_count": result.arcs.len(),
                "fradius_count": result.original_vertices.iter().filter(|v| v.has_fradius()).count(),
            },
            "original_vertices": result.original_vertices,
            "processed_vertices": result.processed_vertices,
            "gm_profile": gm_profile_json(&result),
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
        });

        let mut report_output = File::create(&report_file)?;
        report_output.write_all(serde_json::to_string_pretty(&report)?.as_bytes())?;

        println!("✅ 报告已生成: {}", report_file.display());
    }

    // 生成组合 SVG（所有 PLOOP 在一起）
    if vertex_lists.len() > 1 {
        println!("\n🔄 生成组合视图...");
        let combined_svg_file = output_dir.join(format!("{}_combined.svg", stem));

        let mut all_processed = Vec::new();
        let mut all_arcs = Vec::new();
        let mut all_original = Vec::new();

        for vertices in &vertex_lists {
            let result = processor.process(vertices.clone());
            all_processed.extend(result.processed_vertices);
            all_arcs.extend(result.arcs);
            all_original.extend(result.original_vertices);
        }

        let svg_gen = SvgGenerator::default();
        svg_gen.generate(
            &all_processed,
            &all_arcs,
            Some(&all_original),
            &combined_svg_file,
        )?;

        println!("✅ 组合SVG已生成: {}", combined_svg_file.display());
    }

    println!("\n✅ 所有处理完成!");
    println!("输出目录: {}", output_dir.display());

    Ok(())
}

fn gm_profile_json(result: &ProcessResult) -> serde_json::Value {
    if result.processed_vertices.len() <= 1 {
        return serde_json::json!({
            "start_point": null,
            "spans": [],
            "close": null
        });
    }

    let start = &result.processed_vertices[0];
    let spans = result
        .processed_vertices
        .iter()
        .enumerate()
        .skip(1)
        .take(result.processed_vertices.len().saturating_sub(1))
        .map(|(i, v)| {
            serde_json::json!({
                "bulge": result.bulges.get(i).copied().unwrap_or(0.0),
                "point": {"x": v.x, "y": v.y}
            })
        })
        .collect::<Vec<_>>();
    let close = serde_json::json!({
        "bulge": result.bulges.get(0).copied().unwrap_or(0.0),
        "point": {"x": start.x, "y": start.y}
    });

    serde_json::json!({
        "start_point": {"x": start.x, "y": start.y},
        "spans": spans,
        "close": close
    })
}
