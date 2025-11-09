//! DBList 格式使用示例
//!
//! 演示如何解析和处理包含多个 PANEL 和 PLOOP 的 DBList 文件

use anyhow::Result;
use ploop_rs::{Framework, PloopProcessor, SvgGenerator};

fn main() -> Result<()> {
    println!("=== DBList 格式解析示例 ===\n");

    // 1. 解析 DBList 文件
    let file_path = "../test-data/frmw.txt";
    println!("📂 读取文件: {}", file_path);

    let framework = Framework::from_file(file_path)?;

    // 2. 显示解析信息
    println!("\n✅ 解析成功!");
    println!("  PANEL 数量: {}", framework.panels.len());

    for (panel_idx, panel) in framework.panels.iter().enumerate() {
        println!("\n  Panel {} 信息:", panel_idx + 1);
        println!(
            "    位置: ({:.2}, {:.2}, {:.2})",
            panel.position.x, panel.position.y, panel.position.z
        );
        println!(
            "    Y轴映射: ({:.2}, {:.2}, {:.2})",
            panel.orientation.y_axis.x, panel.orientation.y_axis.y, panel.orientation.y_axis.z
        );
        println!(
            "    Z轴映射: ({:.2}, {:.2}, {:.2})",
            panel.orientation.z_axis.x, panel.orientation.z_axis.y, panel.orientation.z_axis.z
        );
        println!("    PLOOP 数量: {}", panel.ploops.len());

        for (ploop_idx, ploop) in panel.ploops.iter().enumerate() {
            println!(
                "      PLOOP {}: {} 个顶点",
                ploop_idx + 1,
                ploop.vertices.len()
            );
            if let Some(height) = ploop.height {
                println!("        高度: {:.2}mm", height);
            }
            if let Some(sjus) = &ploop.sjus {
                println!("        对齐: {}", sjus);
            }

            // 统计 FRADIUS 顶点
            let fradius_count = ploop
                .vertices
                .iter()
                .filter(|v| v.fradius.is_some())
                .count();
            if fradius_count > 0 {
                println!("        FRADIUS 顶点: {}", fradius_count);
            }
        }
    }

    // 3. 转换为顶点列表
    println!("\n🔄 转换为处理器格式...");
    let vertex_lists = framework.to_vertex_lists();
    println!("  有效 PLOOP 数: {}", vertex_lists.len());

    // 4. 处理每个 PLOOP
    let processor = PloopProcessor::new(0.01, true);

    for (idx, vertices) in vertex_lists.iter().enumerate() {
        println!("\n--- 处理 PLOOP {} ---", idx + 1);
        println!("原始顶点数: {}", vertices.len());

        // 显示顶点信息
        for (v_idx, v) in vertices.iter().enumerate() {
            print!("  V{}: ({:.2}, {:.2})", v_idx, v.x, v.y);
            if let Some(frad) = v.fradius {
                print!(" [FRAD: {:.2}]", frad);
            }
            println!();
        }

        // 处理 PLOOP
        let result = processor.process(vertices.clone());

        println!("\n处理结果:");
        println!("  处理后顶点数: {}", result.processed_vertices.len());
        println!("  生成圆弧数: {}", result.arcs.len());

        // 显示圆弧信息
        for (arc_idx, arc) in result.arcs.iter().enumerate() {
            println!(
                "  圆弧 {}: 半径={:.2}, 扫掠角={:.2}°",
                arc_idx + 1,
                arc.radius,
                arc.sweep_angle.to_degrees()
            );
        }

        // 可选：生成 SVG
        let svg_path = format!("/tmp/dblist_example_ploop_{}.svg", idx + 1);
        let svg_gen = SvgGenerator::default();
        svg_gen.generate(
            &result.processed_vertices,
            &result.arcs,
            Some(&result.original_vertices),
            &svg_path,
        )?;
        println!("  ✅ SVG 已生成: {}", svg_path);
    }

    println!("\n✅ 示例完成!");

    Ok(())
}
