//! PLOOP 主处理器

use crate::{
    fradius::{FilletResult, FilletTelemetry},
    intersection::Intersection,
};
use crate::{
    ArcInfo, FradiusProcessor, IntersectionDetector, Set2dStage1, Set2dStage1Report, Vertex,
};
use anyhow::{Context, Result};
use glam::Vec2;
use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::BufReader;
use std::path::Path;

/// PLOOP 数据结构
#[derive(Debug, Deserialize, Serialize)]
pub struct PloopData {
    #[serde(default)]
    pub name: String,
    pub vertices: Vec<Vertex>,
}

/// 处理结果
#[derive(Debug)]
pub struct ProcessResult {
    /// 原始顶点
    pub original_vertices: Vec<Vertex>,
    /// 处理后的顶点
    pub processed_vertices: Vec<Vertex>,
    /// 生成的圆弧
    pub arcs: Vec<ArcInfo>,
    /// 自相交点
    pub intersections: Vec<Intersection>,
    /// Set2d 第一阶段的交点分类报告（基于原始顶点）
    pub stage1_report: Set2dStage1Report,
    /// FRADIUS 计算过程记录
    pub fradius_reports: Vec<FradiusReport>,
}

/// PLOOP 主处理器
pub struct PloopProcessor {
    /// 容差
    pub tolerance: f32,
    /// 是否输出调试信息
    pub debug: bool,
    /// FRADIUS 处理器
    fradius_processor: FradiusProcessor,
    /// 自相交检测器
    intersection_detector: IntersectionDetector,
    /// Set2d 第一阶段分析器
    set2d_stage1: Set2dStage1,
}

#[derive(Debug, Clone)]
pub struct FradiusReport {
    pub vertex_index: usize,
    pub telemetry: FilletTelemetry,
}

impl PloopProcessor {
    /// 创建新的处理器
    pub fn new(tolerance: f32, debug: bool) -> Self {
        Self {
            tolerance,
            debug,
            fradius_processor: FradiusProcessor::new(tolerance),
            intersection_detector: IntersectionDetector::new(tolerance),
            set2d_stage1: Set2dStage1::new(tolerance),
        }
    }

    /// 加载 JSON 文件
    pub fn load_json<P: AsRef<Path>>(&self, path: P) -> Result<PloopData> {
        let file = File::open(path.as_ref())
            .with_context(|| format!("无法打开文件: {:?}", path.as_ref()))?;
        let reader = BufReader::new(file);
        let data: PloopData = serde_json::from_reader(reader)
            .with_context(|| format!("无法解析 JSON: {:?}", path.as_ref()))?;
        Ok(data)
    }

    /// 检测并修复连续 FRADIUS 冲突
    fn detect_and_fix_consecutive_fradius_conflicts(&self, vertices: &[Vertex]) -> Vec<Vertex> {
        if vertices.len() < 3 {
            return vertices.to_vec();
        }

        let n = vertices.len();
        let mut fixed_vertices = vertices.to_vec();
        let mut conflicts_count = 0;

        let mut i = 0;
        while i < n {
            let next_i = (i + 1) % n;
            if fixed_vertices[i].has_fradius() && fixed_vertices[next_i].has_fradius() {
                let edge_length = fixed_vertices[i].distance_to(&fixed_vertices[next_i]);
                let required =
                    fixed_vertices[i].fradius.unwrap() + fixed_vertices[next_i].fradius.unwrap();

                if edge_length < required {
                    let deficit = required - edge_length;

                    if self.try_shrink_fradius_run(&mut fixed_vertices, i) {
                        // 收缩成功后重新检查当前索引
                        continue;
                    }

                    // 计算夹角
                    let prev_i = (i + n - 1) % n;
                    let prev_v = fixed_vertices[prev_i].clone();
                    let curr_v = fixed_vertices[i].clone();
                    let next_v = fixed_vertices[next_i].clone();

                    let dx1 = curr_v.x - prev_v.x;
                    let dy1 = curr_v.y - prev_v.y;
                    let len1 = (dx1 * dx1 + dy1 * dy1).sqrt();

                    let dx2 = next_v.x - curr_v.x;
                    let dy2 = next_v.y - curr_v.y;
                    let len2 = (dx2 * dx2 + dy2 * dy2).sqrt();

                    let angle_deg = if len1 > 0.01 && len2 > 0.01 {
                        let v1_norm_x = dx1 / len1;
                        let v1_norm_y = dy1 / len1;
                        let v2_norm_x = dx2 / len2;
                        let v2_norm_y = dy2 / len2;
                        let dot = (v1_norm_x * v2_norm_x + v1_norm_y * v2_norm_y)
                            .abs()
                            .clamp(-1.0, 1.0);
                        dot.acos().to_degrees()
                    } else {
                        90.0
                    };

                    // 策略选择
                    if angle_deg < 60.0 || deficit > edge_length * 0.5 {
                        // 极端情况：移除第二个圆角
                        if self.debug {
                            println!("\n🔧 检测到连续FRADIUS冲突: V{} → V{}", i, next_i);
                            println!(
                                "   边长: {:.2}mm, 所需: {:.2}mm, 不足: {:.2}mm",
                                edge_length, required, deficit
                            );
                            println!("   夹角: {:.1}° (极端角度)", angle_deg);
                            println!("   策略: 移除V{}的FRADIUS，保留V{}的FRADIUS", next_i, i);
                        }
                        fixed_vertices[next_i].fradius = None;
                    } else {
                        // 一般情况：自动调整半径
                        let scale = edge_length / required * 0.9;
                        let new_r1 = curr_v.fradius.unwrap() * scale;
                        let new_r2 = next_v.fradius.unwrap() * scale;

                        if self.debug {
                            println!("\n🔧 检测到连续FRADIUS冲突: V{} → V{}", i, next_i);
                            println!(
                                "   边长: {:.2}mm, 所需: {:.2}mm, 不足: {:.2}mm",
                                edge_length, required, deficit
                            );
                            println!("   夹角: {:.1}°", angle_deg);
                            println!("   策略: 自动调整半径 (缩放{:.1}%)", scale * 100.0);
                            println!(
                                "     V{}: {:.0}mm → {:.2}mm",
                                i,
                                curr_v.fradius.unwrap(),
                                new_r1
                            );
                            println!(
                                "     V{}: {:.0}mm → {:.2}mm",
                                next_i,
                                next_v.fradius.unwrap(),
                                new_r2
                            );
                        }
                        fixed_vertices[i].fradius = Some(new_r1);
                        fixed_vertices[next_i].fradius = Some(new_r2);
                    }

                    conflicts_count += 1;
                }
            }

            i += 1;
        }

        if conflicts_count > 0 && self.debug {
            println!("\n✅ 已修复 {} 个连续FRADIUS冲突", conflicts_count);
        }

        fixed_vertices
    }

    fn try_shrink_fradius_run(&self, vertices: &mut [Vertex], conflict_start: usize) -> bool {
        let run = self.collect_fradius_run(vertices, conflict_start);
        if run.len() < 2 {
            return false;
        }

        let mut min_ratio = f32::INFINITY;
        for pair in run.windows(2) {
            let a = pair[0];
            let b = pair[1];
            let dist = vertices[a].distance_to(&vertices[b]);
            let req = vertices[a].fradius.unwrap() + vertices[b].fradius.unwrap();
            if req <= f32::EPSILON {
                continue;
            }
            min_ratio = min_ratio.min(dist / req);
        }

        if !min_ratio.is_finite() || min_ratio >= 0.999 {
            return false;
        }

        let safety = 0.9;
        let scale = (min_ratio * safety).min(1.0);
        if scale >= 0.999 {
            return false;
        }

        if self.debug {
            println!(
                "\n🔧 检测到多段FRADIUS紧邻（索引 {:?}），将按照 {:.1}% 比例统一缩放",
                run,
                scale * 100.0
            );
        }

        for &idx in &run {
            if let Some(r) = vertices[idx].fradius {
                vertices[idx].fradius = Some(r * scale);
                if self.debug {
                    println!("   V{}: {:.2}mm → {:.2}mm", idx, r, r * scale);
                }
            }
        }

        true
    }

    fn collect_fradius_run(&self, vertices: &[Vertex], start: usize) -> Vec<usize> {
        let n = vertices.len();
        if n == 0 || !vertices[start].has_fradius() {
            return Vec::new();
        }

        let mut run = vec![start];

        // 向前扩展（包含闭合情况）
        let mut prev = (start + n - 1) % n;
        while prev != start && vertices[prev].has_fradius() {
            run.insert(0, prev);
            prev = (prev + n - 1) % n;
        }

        // 向后扩展
        let mut next = (start + 1) % n;
        while next != start && vertices[next].has_fradius() {
            run.push(next);
            next = (next + 1) % n;
        }

        run
    }

    /// 处理 PLOOP，生成处理后的顶点和圆弧
    pub fn process_ploop(
        &self,
        vertices: &[Vertex],
    ) -> (Vec<Vertex>, Vec<ArcInfo>, Vec<FradiusReport>) {
        if vertices.len() < 3 {
            return (vertices.to_vec(), Vec::new(), Vec::new());
        }

        // 预处理：修复连续 FRADIUS 冲突
        let vertices = self.detect_and_fix_consecutive_fradius_conflicts(vertices);

        let mut processed_vertices = Vec::new();
        let mut arcs = Vec::new();
        let mut fradius_reports = Vec::new();

        let n = vertices.len();

        for i in 0..n {
            let prev_idx = (i + n - 1) % n;
            let next_idx = (i + 1) % n;

            let prev_v = &vertices[prev_idx];
            let curr_v = &vertices[i];
            let next_v = &vertices[next_idx];

            if self.debug {
                println!(
                    "\n处理顶点 {}: ({:.2}, {:.2}), FRADIUS={:?}",
                    i, curr_v.x, curr_v.y, curr_v.fradius
                );
            }

            if curr_v.has_fradius() {
                if let Some(result) = self
                    .fradius_processor
                    .calculate_fillet_arc(prev_v, curr_v, next_v)
                {
                    let FilletResult {
                        tangent1,
                        tangent2,
                        arc,
                        telemetry,
                    } = result;

                    fradius_reports.push(FradiusReport {
                        vertex_index: i,
                        telemetry: telemetry.clone(),
                    });

                    if let Some(ref arc_info) = arc {
                        arcs.push(arc_info.clone());
                        if self.debug {
                            println!(
                                "  → 生成圆弧: 半径={:.2}mm, 扫掠角={:.2}°",
                                arc_info.radius,
                                arc_info.sweep_degrees()
                            );
                            println!(
                                "    切点1 (from V{}): ({:.2}, {:.2})",
                                prev_idx, tangent1.x, tangent1.y
                            );
                            println!(
                                "    切点2 (to V{}): ({:.2}, {:.2})",
                                next_idx, tangent2.x, tangent2.y
                            );
                            println!(
                                "    圆心: ({:.2}, {:.2})",
                                arc_info.center.x, arc_info.center.y
                            );
                        }
                    } else if self.debug {
                        println!("  → 使用回退切点（直线连接）");
                        println!(
                            "    切点1 (from V{}): ({:.2}, {:.2})",
                            prev_idx, tangent1.x, tangent1.y
                        );
                        println!(
                            "    切点2 (to V{}): ({:.2}, {:.2})",
                            next_idx, tangent2.x, tangent2.y
                        );
                        if let Some(reason) = telemetry.fallback_reason {
                            println!("    回退原因: {:?}", reason);
                        }
                    }

                    processed_vertices.push(tangent1);
                    processed_vertices.push(tangent2);
                } else {
                    processed_vertices.push(curr_v.clone());
                    if self.debug {
                        println!("  → FRADIUS处理失败，保留原顶点");
                    }
                }
            } else {
                processed_vertices.push(curr_v.clone());
            }
        }

        (processed_vertices, arcs, fradius_reports)
    }

    /// 检查自相交
    pub fn check_intersections(&self, vertices: &[Vertex]) -> Vec<Intersection> {
        let edges: Vec<(Vec2, Vec2)> = vertices
            .iter()
            .enumerate()
            .map(|(i, v1)| {
                let v2 = &vertices[(i + 1) % vertices.len()];
                (v1.to_vec2(), v2.to_vec2())
            })
            .collect();

        let intersections = self.intersection_detector.detect_intersections(&edges);

        if self.debug && !intersections.is_empty() {
            println!("\n⚠️  检测到 {} 个自相交点:", intersections.len());
            for inter in &intersections {
                println!(
                    "  边 {} 与 边 {} 相交于 ({:.2}, {:.2})",
                    inter.edge1, inter.edge2, inter.point.x, inter.point.y
                );
            }
        }

        intersections
    }

    /// 合并距离过近的重复顶点
    pub fn merge_duplicate_vertices(&self, vertices: &[Vertex], threshold: f32) -> Vec<Vertex> {
        if vertices.is_empty() {
            return Vec::new();
        }

        let mut merged = vec![vertices[0].clone()];

        for v_curr in vertices.iter().skip(1) {
            let v_last = merged.last().unwrap();
            let dist = v_curr.distance_to(v_last);

            if dist >= threshold {
                merged.push(v_curr.clone());
            } else if self.debug {
                println!("  合并重复顶点: [{}]和距离={:.4}mm", merged.len() - 1, dist);
            }
        }

        merged
    }

    /// 完整处理流程
    pub fn process(&self, vertices: Vec<Vertex>) -> ProcessResult {
        if self.debug {
            println!("原始顶点数: {}", vertices.len());
            println!(
                "FRADIUS顶点数: {}",
                vertices.iter().filter(|v| v.has_fradius()).count()
            );
        }

        let stage1_report = self.set2d_stage1.analyze_vertices(&vertices);

        if self.debug && !stage1_report.is_empty() {
            let total = stage1_report.len();
            let colinear = stage1_report
                .classifications
                .iter()
                .filter(|c| matches!(c.category, crate::IntersectionCategory::ColinearOverlap(_)))
                .count();
            let endpoint = stage1_report
                .classifications
                .iter()
                .filter(|c| matches!(c.category, crate::IntersectionCategory::EndpointTouch(_)))
                .count();
            let proper = total - colinear - endpoint;

            println!(
                "\n[Set2dStage1] 发现 {} 条交互记录：内部交叉 {}，端点接触 {}，共线重叠 {}",
                total, proper, endpoint, colinear
            );
        }

        let (mut processed_vertices, arcs, fradius_reports) = self.process_ploop(&vertices);

        if self.debug {
            println!("\n处理后顶点数: {}", processed_vertices.len());
            println!("生成圆弧数: {}", arcs.len());
        }

        // 合并重复顶点
        processed_vertices = self.merge_duplicate_vertices(&processed_vertices, 1.0);

        // 检查自相交
        let intersections = self.check_intersections(&processed_vertices);

        ProcessResult {
            original_vertices: vertices,
            processed_vertices,
            arcs,
            intersections,
            stage1_report,
            fradius_reports,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use approx::assert_relative_eq;

    fn v(x: f32, y: f32) -> Vertex {
        Vertex::with_fradius(x, y, 0.0, None)
    }

    #[test]
    fn stage1_report_exposes_proper_crossing() {
        let processor = PloopProcessor::new(1e-3, false);
        let vertices = vec![v(0.0, 0.0), v(2.0, 2.0), v(0.0, 2.0), v(2.0, 0.0)];

        let result = processor.process(vertices);
        assert_eq!(result.stage1_report.len(), 1);

        match &result.stage1_report.classifications[0].category {
            crate::IntersectionCategory::ProperCrossing { point } => {
                assert_relative_eq!(point.x, 1.0, epsilon = 1e-3);
                assert_relative_eq!(point.y, 1.0, epsilon = 1e-3);
            }
            other => panic!("unexpected category: {:?}", other),
        }
    }

    #[test]
    fn stage1_report_tracks_colinear_overlap() {
        let processor = PloopProcessor::new(1e-3, false);
        let vertices = vec![v(0.0, 0.0), v(4.0, 0.0), v(2.0, 0.0), v(2.0, 3.0)];

        let result = processor.process(vertices);
        let overlaps: Vec<_> = result.stage1_report.colinear_overlaps().collect();
        assert_eq!(overlaps.len(), 1);
        if let crate::IntersectionCategory::ColinearOverlap(segment) = &overlaps[0].category {
            assert_relative_eq!(segment.start.x, 2.0, epsilon = 1e-3);
            assert_relative_eq!(segment.end.x, 4.0, epsilon = 1e-3);
        } else {
            panic!("expected colinear overlap category");
        }
    }

    #[test]
    fn detect_and_fix_scales_consecutive_fradius_run() {
        let processor = PloopProcessor::new(1e-3, false);
        let vertices = vec![
            Vertex::new(0.0, 0.0),
            Vertex::new(0.0, 6000.0),
            Vertex::with_fradius(-15000.0, 6000.0, 0.0, Some(15000.0)),
            Vertex::new(-15000.0, 166020.0),
            Vertex::with_fradius(-177850.0, 166020.0, 0.0, Some(15000.0)),
            Vertex::new(-177850.0, 186320.0),
            Vertex::new(-183850.0, 186320.0),
            Vertex::with_fradius(-183850.0, 166020.0, 0.0, Some(15000.0)),
            Vertex::with_fradius(-213930.0, 166020.0, 0.0, Some(15000.0)),
            Vertex::with_fradius(-224700.0, 153520.0, 0.0, Some(15000.0)),
            Vertex::new(-240300.0, 153520.0),
            Vertex::new(-240300.0, 147520.0),
            Vertex::with_fradius(-225300.0, 147520.0, 0.0, Some(15000.0)),
            Vertex::with_fradius(-225300.0, 5390.0, 0.0, Some(15000.0)),
            Vertex::new(-247410.0, 5390.0),
            Vertex::new(-247410.0, -610.0),
        ];

        let adjusted = processor.detect_and_fix_consecutive_fradius_conflicts(&vertices);

        let expected = 7424.90;
        for &idx in &[7usize, 8, 9] {
            let r = adjusted[idx].fradius.expect("fradius expected");
            assert!(r < 15000.0);
            assert_relative_eq!(r, expected, epsilon = 5.0);
        }
    }

    #[test]
    fn process_generates_arc_for_cluster_entry() {
        let processor = PloopProcessor::new(1e-3, false);
        let vertices = vec![
            Vertex::new(0.0, 0.0),
            Vertex::new(0.0, 6000.0),
            Vertex::with_fradius(-15000.0, 6000.0, 0.0, Some(15000.0)),
            Vertex::new(-15000.0, 166020.0),
            Vertex::with_fradius(-177850.0, 166020.0, 0.0, Some(15000.0)),
            Vertex::new(-177850.0, 186320.0),
            Vertex::new(-183850.0, 186320.0),
            Vertex::with_fradius(-183850.0, 166020.0, 0.0, Some(15000.0)),
            Vertex::with_fradius(-213930.0, 166020.0, 0.0, Some(15000.0)),
            Vertex::with_fradius(-224700.0, 153520.0, 0.0, Some(15000.0)),
            Vertex::new(-240300.0, 153520.0),
            Vertex::new(-240300.0, 147520.0),
            Vertex::with_fradius(-225300.0, 147520.0, 0.0, Some(15000.0)),
            Vertex::with_fradius(-225300.0, 5390.0, 0.0, Some(15000.0)),
            Vertex::new(-247410.0, 5390.0),
            Vertex::new(-247410.0, -610.0),
        ];

        let (_processed, arcs, reports) = processor.process_ploop(&vertices);

        assert_eq!(arcs.len(), 5);
        let entry_arc = arcs
            .iter()
            .find(|arc| (arc.center.x + 191_274.9).abs() < 2000.0)
            .expect("expected scaled FRADIUS arc");
        assert_relative_eq!(entry_arc.radius, 7424.90, epsilon = 5.0);
        assert!(
            arcs.iter().filter(|arc| arc.radius > 12000.0).count() >= 4,
            "other FRADIUS arcs should remain large"
        );
        assert!(
            reports
                .iter()
                .filter(|r| r.telemetry.fallback_reason.is_some())
                .count()
                >= 2,
            "V9/V10 仍应记录回退原因"
        );
    }
}
