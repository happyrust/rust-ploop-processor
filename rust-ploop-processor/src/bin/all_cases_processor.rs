use rust_ploop_processor::*;
use std::fs;
use std::path::Path;

fn main() -> Result<()> {
    println!("🚀 Rust PLOOP Processor - 全案例测试");
    println!("{}", "=".repeat(80));
    
    // 读取文件
    let content = fs::read_to_string("../717.txt")
        .map_err(|e| PLoopError::IoError(e))?;
    
    println!("文件读取成功，内容长度: {} 字符", content.len());
    
    // 创建处理器
    let processor = PLoopProcessor::new();
    
    // 解析PLOOP数据
    println!("\n开始解析PLOOP数据...");
    let ploops = processor.parse_file(&content)?;
    println!("\n解析完成，发现 {} 个PLOOP", ploops.len());
    
    if ploops.is_empty() {
        println!("警告: 没有找到任何有效的PLOOP数据");
        return Ok(());
    }
    
    // 创建输出目录
    let svg_dir = Path::new("rust-svg");
    if !svg_dir.exists() {
        fs::create_dir_all(svg_dir)
            .map_err(|e| PLoopError::IoError(e))?;
    }
    
    // 处理器和SVG生成器
    let svg_generator = SimpleSvgGenerator::new();
    
    // 统计信息
    let mut total_vertices = 0;
    let mut total_fradius = 0;
    let mut processed_count = 0;
    let mut fradius_cases = Vec::new();
    
    // 处理所有PLOOP
    for (i, ploop) in ploops.iter().enumerate() {
        println!("{}", "=".repeat(80));
        println!("处理 PLOOP [{}/{}]: {}", i + 1, ploops.len(), ploop.name);
        println!("  原始顶点数: {}", ploop.vertices.len());
        
        // 检查原始FRADIUS数量
        let original_fradius_count = ploop.vertices.iter().filter(|v| v.has_fradius()).count();
        if original_fradius_count > 0 {
            println!("  原始FRADIUS数量: {}", original_fradius_count);
        }
        
        // 处理PLOOP
        match processor.process_ploop(ploop) {
            Ok(processed_vertices) => {
                let fradius_count = processed_vertices.iter().filter(|v| v.has_fradius()).count();
                
                println!("  处理后顶点数: {}", processed_vertices.len());
                println!("  处理后FRADIUS数量: {}", fradius_count);
                
                // 生成文件名
                let safe_name = ploop.name.replace("/", "_").replace("-", "_");
                let svg_filename = format!("rust-svg/{}_profile.svg", safe_name);
                
                // 生成SVG
                match svg_generator.generate_svg_with_arcs(ploop, &processed_vertices, &svg_filename) {
                    Ok(_) => {
                        println!("  ✅ SVG生成成功: {}", svg_filename);
                    }
                    Err(e) => {
                        println!("  ❌ SVG生成失败: {}", e);
                    }
                }
                
                // 更新统计
                total_vertices += processed_vertices.len();
                total_fradius += fradius_count;
                processed_count += 1;
                
                // 如果有FRADIUS，记录详情
                if original_fradius_count > 0 || fradius_count > 0 {
                    fradius_cases.push((ploop.name.clone(), original_fradius_count, fradius_count));
                    
                    println!("  FRADIUS详情:");
                    
                    // 显示原始FRADIUS
                    if original_fradius_count > 0 {
                        println!("    原始FRADIUS顶点:");
                        let original_fradius: Vec<_> = ploop.vertices.iter()
                            .filter(|v| v.has_fradius())
                            .collect();
                        for (j, vertex) in original_fradius.iter().enumerate() {
                            println!("      {}. 位置: ({:.2}, {:.2}) - 半径: {:.2}mm", 
                                j + 1, vertex.x(), vertex.y(), vertex.get_fradius());
                        }
                    }
                    
                    // 显示处理后FRADIUS
                    if fradius_count > 0 {
                        println!("    处理后FRADIUS顶点:");
                        let processed_fradius: Vec<_> = processed_vertices.iter()
                            .filter(|v| v.has_fradius())
                            .collect();
                        for (j, vertex) in processed_fradius.iter().enumerate() {
                            println!("      {}. 位置: ({:.2}, {:.2}) - 半径: {:.2}mm", 
                                j + 1, vertex.x(), vertex.y(), vertex.get_fradius());
                        }
                    }
                }
            }
            Err(e) => {
                println!("  ❌ 处理失败: {}", e);
            }
        }
    }
    
    // 最终统计
    println!("{}", "=".repeat(80));
    println!("🎉 全案例处理完成！");
    println!("- 总PLOOP数量: {}", ploops.len());
    println!("- 成功处理数量: {}", processed_count);
    println!("- 总顶点数: {}", total_vertices);
    println!("- 总FRADIUS数量: {}", total_fradius);
    println!("- 输出目录: rust-svg/");
    
    // 列出包含FRADIUS的案例
    if !fradius_cases.is_empty() {
        println!("\n包含FRADIUS的案例:");
        for (name, original_count, processed_count) in &fradius_cases {
            println!("  - {}: {} 个原始FRADIUS → {} 个处理后FRADIUS", 
                name, original_count, processed_count);
        }
    } else {
        println!("\n没有发现包含FRADIUS的案例");
    }
    
    // 重点案例分析
    println!("\n重点案例分析:");
    for case_name in &["K717", "K701", "K716", "K718"] {
        if let Some(ploop) = ploops.iter().find(|p| p.name.contains(case_name)) {
            let fradius_count = ploop.vertices.iter().filter(|v| v.has_fradius()).count();
            println!("  - {}: {} 个顶点, {} 个FRADIUS", 
                ploop.name, ploop.vertices.len(), fradius_count);
        }
    }
    
    Ok(())
}
