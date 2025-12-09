//! PLOOP 主处理器 - 对应 ploop_processor.py

use anyhow::Result;
use ploop_rs::{ArcInfo, FallbackReason, PloopProcessor, SvgGenerator, Vertex};
use serde_json;
use std::{collections::HashMap, env, fs::File, io::Write, path::Path};

fn fallback_reason_str(reason: FallbackReason) -> &'static str {
    match reason {
        FallbackReason::TangentLimit => "tangent_limit",
        FallbackReason::RadiusValidation => "radius_validation",
    }
}

fn load_vertices_from_frad_triple(input_path: &Path) -> Result<Vec<Vertex>> {
    let file = File::open(input_path)?;
    let raw: Vec<serde_json::Value> = serde_json::from_reader(file)?;

    // 支持嵌套数组格式 [[{...}]]，仅在外层只包含单个元素且该元素为对象数组时展开
    let items: Vec<serde_json::Value> = if raw.len() == 1 {
        if let Some(first) = raw.get(0) {
            if let serde_json::Value::Array(inner) = first {
                // 若子数组的元素都是对象，则将其展开为顶点列表
                if inner.iter().all(|v| matches!(v, serde_json::Value::Object(_))) {
                    inner.clone()
                } else {
                    raw
                }
            } else {
                raw
            }
        } else {
            raw
        }
    } else {
        raw
    };
    
    let mut vertices = Vec::with_capacity(items.len());
    for item in items {
        // 解析对象格式的顶点
        if let serde_json::Value::Object(obj) = item {
            let x = obj.get("x").and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
            let y = obj.get("y").and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
            let z = obj.get("z").and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
            
            let frad_opt = if let Some(frad_val) = obj.get("fradius") {
                match frad_val {
                    serde_json::Value::Number(n) => {
                        let frad = n.as_f64().unwrap_or(0.0) as f32;
                        if frad > 0.0 { Some(frad) } else { None }
                    }
                    serde_json::Value::Null => None,
                    _ => None,
                }
            } else {
                None
            };
            
            vertices.push(Vertex::with_fradius(x, y, z, frad_opt));
        }
        // 保持向后兼容：支持三元组格式
        else if let serde_json::Value::Array(arr) = item {
            if arr.len() >= 3 {
                let x = arr[0].as_f64().unwrap_or(0.0) as f32;
                let y = arr[1].as_f64().unwrap_or(0.0) as f32;
                let frad = arr[2].as_f64().unwrap_or(0.0) as f32;
                let frad_opt = if frad > 0.0 { Some(frad) } else { None };
                vertices.push(Vertex::with_fradius(x, y, 0.0, frad_opt));
            }
        }
    }

    Ok(vertices)
}

fn run_bulge_json(input_path: &Path) -> Result<()> {
    let file = File::open(input_path)?;
    let raw: Vec<[f32; 3]> = serde_json::from_reader(file)?;

    if raw.len() < 2 {
        println!("Bulge JSON 顶点数不足: {}", raw.len());
        return Ok(());
    }

    let mut vertices = Vec::with_capacity(raw.len());
    let mut bulges = Vec::with_capacity(raw.len());

    for triple in raw {
        vertices.push(Vertex::new(triple[0], triple[1]));
        bulges.push(triple[2] as f64);
    }

    let n = vertices.len();
    let mut arcs: Vec<ArcInfo> = Vec::new();

    for i in 0..n {
        let b = bulges[i];
        if b.abs() < 1e-6 {
            continue;
        }

        let p1 = &vertices[i];
        let p2 = &vertices[(i + 1) % n];

        let dx = p2.x - p1.x;
        let dy = p2.y - p1.y;
        let d = (dx * dx + dy * dy).sqrt();
        if d <= 1e-6 {
            continue;
        }

        let b_f32 = b as f32;
        let theta = 4.0_f32 * b_f32.atan();
        let r = d * (1.0 + b_f32 * b_f32) / (4.0 * b_f32.abs());
        if r <= 0.0 {
            continue;
        }

        let angle12 = dy.atan2(dx);
        let phi = angle12 + (std::f32::consts::FRAC_PI_2 - 2.0 * b_f32.atan());
        let cx = p1.x + r * phi.cos();
        let cy = p1.y + r * phi.sin();

        let start_angle = (p1.y - cy).atan2(p1.x - cx);
        let end_angle = (p2.y - cy).atan2(p2.x - cx);

        let mut sweep = end_angle - start_angle;
        if b_f32 > 0.0 && sweep <= 0.0 {
            sweep += 2.0 * std::f32::consts::PI;
        } else if b_f32 < 0.0 && sweep >= 0.0 {
            sweep -= 2.0 * std::f32::consts::PI;
        }

        if (sweep - theta).abs() > 1e-3 {
            continue;
        }

        let arc = ArcInfo::new(
            glam::Vec2::new(cx, cy),
            r,
            glam::Vec2::new(p1.x, p1.y),
            glam::Vec2::new(p2.x, p2.y),
            start_angle,
            sweep,
        );
        arcs.push(arc);
    }

    println!("Bulge JSON 模式");
    println!("顶点数: {}", n);
    println!("非零 bulge 段数(圆弧数): {}", arcs.len());

    let output_dir = input_path
        .parent()
        .unwrap_or_else(|| Path::new("."))
        .join("rust_results");
    std::fs::create_dir_all(&output_dir)?;

    let stem = input_path.file_stem().unwrap().to_str().unwrap();
    let svg_file = output_dir.join(format!("{}_bulge.svg", stem));

    let svg_gen = SvgGenerator::default();
    svg_gen.generate(&vertices, &arcs, None, &svg_file)?;

    println!("\n✅ Bulge SVG 已生成: {}", svg_file.display());

    Ok(())
}

fn main() -> Result<()> {
    let args: Vec<String> = env::args().collect();

    let mut bulge_mode = false;
    let mut frad_mode = false;
    let mut input_file: Option<String> = None;

    for arg in args.iter().skip(1) {
        if arg == "--bulge-json" {
            bulge_mode = true;
        } else if arg == "--frad-json" {
            frad_mode = true;
        } else if arg.starts_with("--") {
            eprintln!("未知参数: {}", arg);
            std::process::exit(1);
        } else if input_file.is_none() {
            input_file = Some(arg.clone());
        } else {
            eprintln!("多余参数: {}", arg);
            std::process::exit(1);
        }
    }

    if input_file.is_none() {
        eprintln!("用法: {} [--bulge-json | --frad-json] <input.json>", args[0]);
        std::process::exit(1);
    }

    let input_file = input_file.unwrap();
    let input_path = Path::new(&input_file);

    if !input_path.exists() {
        eprintln!("❌ 文件不存在: {}", input_file);
        std::process::exit(1);
    }

    if bulge_mode && frad_mode {
        eprintln!("❌ 不能同时使用 --bulge-json 和 --frad-json");
        std::process::exit(1);
    }

    if bulge_mode {
        return run_bulge_json(input_path);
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
    let original_vertices = if frad_mode {
        load_vertices_from_frad_triple(input_path)?
    } else {
        let data = processor.load_json(input_path)?;
        data.vertices
    };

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
        for i in 1..result.processed_vertices.len() {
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
            .take(result.processed_vertices.len().saturating_sub(1))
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
