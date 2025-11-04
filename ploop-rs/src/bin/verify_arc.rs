//! 验证圆弧方向 - 对应 verify_arc_direction.py

use anyhow::Result;
use glam::Vec2;
use ploop_rs::normalize_angle;
use serde_json::Value;
use std::env;
use std::f32::consts::PI;
use std::fs::File;
use std::io::BufReader;

fn verify_arc_direction(arc: &Value, arc_idx: usize) -> bool {
    let center = &arc["center"];
    let start = &arc["start_point"];
    let end = &arc["end_point"];
    let sweep_angle = arc["sweep_angle"].as_f64().unwrap() as f32;

    println!("\n圆弧 {}:", arc_idx);
    println!(
        "  圆心: ({:.1}, {:.1})",
        center["x"].as_f64().unwrap(),
        center["y"].as_f64().unwrap()
    );
    println!(
        "  起点: ({:.1}, {:.1})",
        start["x"].as_f64().unwrap(),
        start["y"].as_f64().unwrap()
    );
    println!(
        "  终点: ({:.1}, {:.1})",
        end["x"].as_f64().unwrap(),
        end["y"].as_f64().unwrap()
    );
    println!("  扫掠角: {:.2}°", sweep_angle.to_degrees());

    // 计算起点和终点相对于圆心的角度
    let center_vec = Vec2::new(
        center["x"].as_f64().unwrap() as f32,
        center["y"].as_f64().unwrap() as f32,
    );
    let start_vec = Vec2::new(
        start["x"].as_f64().unwrap() as f32,
        start["y"].as_f64().unwrap() as f32,
    );
    let end_vec = Vec2::new(
        end["x"].as_f64().unwrap() as f32,
        end["y"].as_f64().unwrap() as f32,
    );

    let start_angle = (start_vec.y - center_vec.y).atan2(start_vec.x - center_vec.x);
    let end_angle = (end_vec.y - center_vec.y).atan2(end_vec.x - center_vec.x);

    println!("  起点角度: {:.2}°", start_angle.to_degrees());
    println!("  终点角度: {:.2}°", end_angle.to_degrees());

    // 验证半径
    let r_start = start_vec.distance(center_vec);
    let r_end = end_vec.distance(center_vec);
    let radius = arc["radius"].as_f64().unwrap() as f32;

    println!(
        "  半径验证: 起点={:.2}, 终点={:.2}, 期望={:.2}",
        r_start, r_end, radius
    );

    let r_error_start = (r_start - radius).abs();
    let r_error_end = (r_end - radius).abs();

    if r_error_start > 1.0 || r_error_end > 1.0 {
        println!(
            "  ❌ 半径误差过大: 起点误差={:.2}, 终点误差={:.2}",
            r_error_start, r_error_end
        );
        return false;
    }

    // 验证角度
    let mut computed_sweep = end_angle - start_angle;

    // 标准化到[-π, π]
    computed_sweep = normalize_angle(computed_sweep);

    // 如果原始扫掠角绝对值大于π，需要调整
    if sweep_angle.abs() > PI {
        if sweep_angle > 0.0 && computed_sweep < 0.0 {
            computed_sweep += 2.0 * PI;
        } else if sweep_angle < 0.0 && computed_sweep > 0.0 {
            computed_sweep -= 2.0 * PI;
        }
    }

    let angle_error = (computed_sweep - sweep_angle).abs();

    println!(
        "  角度验证: 计算={:.2}°, 存储={:.2}°, 误差={:.2}°",
        computed_sweep.to_degrees(),
        sweep_angle.to_degrees(),
        angle_error.to_degrees()
    );

    if angle_error > 0.01 {
        println!("  ⚠️  角度误差: {:.2}°", angle_error.to_degrees());
    }

    // 判断方向
    let direction = if sweep_angle > 0.0 {
        "逆时针"
    } else {
        "顺时针"
    };
    println!("  方向: {} (数学坐标系)", direction);

    // 检查是否是直角圆角
    let sweep_deg = sweep_angle.abs().to_degrees();
    if (85.0..95.0).contains(&sweep_deg) {
        println!("  类型: 标准90°直角圆角 ✅");
    } else if sweep_deg > 180.0 {
        println!("  类型: 大角度圆弧 ⚠️  (可能有问题)");
        return false;
    } else {
        println!("  类型: {:.1}° 圆角", sweep_deg);
    }

    true
}

fn main() -> Result<()> {
    let args: Vec<String> = env::args().collect();

    let report_file = if args.len() >= 2 {
        args[1].clone()
    } else {
        "rust-ploop-processor/test_data/rust_results/ploop_FLOOR_1762197834_report.json"
            .to_string()
    };

    let file = File::open(&report_file)?;
    let reader = BufReader::new(file);
    let report: Value = serde_json::from_reader(reader)?;

    println!("{}", "=".repeat(60));
    println!("圆弧方向验证 (Rust)");
    println!("{}", "=".repeat(60));

    let arcs = report["arcs"].as_array().unwrap();

    let mut all_ok = true;
    for (i, arc) in arcs.iter().enumerate() {
        if !verify_arc_direction(arc, i) {
            all_ok = false;
        }
    }

    println!("\n{}", "=".repeat(60));
    if all_ok {
        println!("✅ 所有圆弧验证通过");
    } else {
        println!("❌ 部分圆弧存在问题");
    }
    println!("{}", "=".repeat(60));

    Ok(())
}

