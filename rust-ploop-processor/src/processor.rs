use crate::{
    debug_println, error::*, fradius::*, fradius_consecutive::*, parser::*, ploop::*, vertex::*,
    COLLINEAR_TOLERANCE,
};
use glam::DVec2;
use std::collections::HashSet;

#[derive(Debug, Clone)]
pub(crate) struct ArcSegmentMetadata {
    pub(crate) source_index: usize,
    pub(crate) arc: ArcInfo,
}

#[derive(Debug, Clone)]
pub(crate) struct FradiusProcessingResult {
    pub(crate) vertices: Vec<Vertex>,
    pub(crate) arcs: Vec<ArcSegmentMetadata>,
    pub(crate) arc_bbox: Option<(DVec2, DVec2)>,
}

/// PLOOP处理器 - 实现完整的处理流程
pub struct PLoopProcessor {
    tolerance: f64,
    collinear_tolerance: f64,
    parser: PLoopParser,
    fradius_processor: FradiusProcessor,
    consecutive_fradius_processor: ConsecutiveFradiusProcessor,
}

impl PLoopProcessor {
    /// 创建新的处理器
    pub fn new() -> Self {
        let tolerance = crate::DEFAULT_TOLERANCE;
        Self {
            tolerance,
            collinear_tolerance: COLLINEAR_TOLERANCE,
            parser: PLoopParser::new(tolerance),
            fradius_processor: FradiusProcessor::new(tolerance),
            consecutive_fradius_processor: ConsecutiveFradiusProcessor::new(tolerance),
        }
    }

    /// 使用自定义容差创建处理器
    pub fn with_tolerance(tolerance: f64, _dedup_tolerance: f64, collinear_tolerance: f64) -> Self {
        Self {
            tolerance,
            collinear_tolerance,
            parser: PLoopParser::new(tolerance),
            fradius_processor: FradiusProcessor::new(tolerance),
            consecutive_fradius_processor: ConsecutiveFradiusProcessor::new(tolerance),
        }
    }

    /// 解析PLOOP文件
    pub fn parse_file(&self, content: &str) -> Result<Vec<PLoop>> {
        self.parser.parse_file(content)
    }

    /// 检测并修复连续FRADIUS冲突
    /// 这是预处理阶段，在生成圆弧之前调用
    fn detect_and_fix_consecutive_fradius_conflicts(&self, vertices: &[Vertex]) -> Vec<Vertex> {
        if vertices.len() < 3 {
            return vertices.to_vec();
        }

        let n = vertices.len();
        let mut fixed_vertices = vertices.to_vec();
        let mut conflicts_found = 0;

        for i in 0..n {
            let curr = &fixed_vertices[i];
            let next_idx = (i + 1) % n;
            let next_v = &fixed_vertices[next_idx];

            if curr.has_fradius() && next_v.has_fradius() {
                // 计算边长
                let dx = next_v.x() - curr.x();
                let dy = next_v.y() - curr.y();
                let edge_length = (dx * dx + dy * dy).sqrt();

                let required = curr.get_fradius() + next_v.get_fradius();

                if edge_length < required {
                    // 冲突！计算夹角判断策略
                    let deficit = required - edge_length;

                    let prev_idx = if i == 0 { n - 1 } else { i - 1 };
                    let prev_v = &fixed_vertices[prev_idx];

                    // 计算夹角
                    let dx1 = curr.x() - prev_v.x();
                    let dy1 = curr.y() - prev_v.y();
                    let len1 = (dx1 * dx1 + dy1 * dy1).sqrt();

                    let dx2 = next_v.x() - curr.x();
                    let dy2 = next_v.y() - curr.y();
                    let len2 = (dx2 * dx2 + dy2 * dy2).sqrt();

                    let angle_deg = if len1 > 0.01 && len2 > 0.01 {
                        let v1_norm_x = dx1 / len1;
                        let v1_norm_y = dy1 / len1;
                        let v2_norm_x = dx2 / len2;
                        let v2_norm_y = dy2 / len2;
                        let dot = (v1_norm_x * v2_norm_x + v1_norm_y * v2_norm_y).abs().clamp(-1.0, 1.0);
                        dot.acos().to_degrees()
                    } else {
                        90.0
                    };

                    // 策略：如果角度<60°或冲突严重，移除下一个顶点的FRADIUS
                    if angle_deg < 60.0 || deficit > edge_length * 0.5 {
                        debug_println!(
                            "\n🔧 检测到连续FRADIUS冲突: V{}→V{}",
                            i,
                            next_idx
                        );
                        debug_println!(
                            "   边长: {:.2}mm, 所需: {:.2}mm, 不足: {:.2}mm",
                            edge_length,
                            required,
                            deficit
                        );
                        debug_println!("   夹角: {:.1}° (极端角度)", angle_deg);
                        debug_println!("   策略: 移除V{}的FRADIUS，保留V{}的FRADIUS", next_idx, i);

                        // 移除下一个顶点的FRADIUS
                        fixed_vertices[next_idx] = Vertex::new(
                            next_v.x(),
                            next_v.y(),
                            next_v.z(),
                        );
                        conflicts_found += 1;
                    }
                }
            }
        }

        if conflicts_found > 0 {
            debug_println!("✅ 已修复 {} 个连续FRADIUS冲突", conflicts_found);
        }

        fixed_vertices
    }

    /// 处理PLOOP，生成最终的profile顶点
    pub fn process_ploop(&self, ploop: &PLoop) -> Result<Vec<Vertex>> {
        if ploop.vertices.len() < 3 {
            return Ok(ploop.vertices.clone());
        }

        debug_println!("开始处理PLOOP: {}", ploop.name);

        // 第-1步：检测并修复连续FRADIUS冲突（E3D策略）
        debug_println!("🔍 检测连续FRADIUS冲突...");
        let conflict_fixed_vertices = self.detect_and_fix_consecutive_fradius_conflicts(&ploop.vertices);

        // 第0步：检测和特殊处理连续FRADIUS
        debug_println!("🔍 检测连续FRADIUS情况...");
        let consecutive_output = self
            .consecutive_fradius_processor
            .process_consecutive_groups(&conflict_fixed_vertices);
        debug_println!(
            "  连续FRADIUS检测: {} 组，原始顶点 {} → {}",
            consecutive_output.groups.len(),
            ploop.vertices.len(),
            consecutive_output.vertices.len()
        );
        #[cfg(feature = "debug")]
        {
            for group in &consecutive_output.groups {
                debug_println!(
                    "    组[{}-{}] 半径 {:.2}mm / 顶点数 {} / 需简化: {} / BBox min({:.2},{:.2}) max({:.2},{:.2})",
                    group.start_idx,
                    group.end_idx,
                    group.radius,
                    group.count,
                    group.requires_simplification,
                    group.bbox_min.x,
                    group.bbox_min.y,
                    group.bbox_max.x,
                    group.bbox_max.y
                );
            }
        }

        // 创建临时PLOOP用于后续处理
        let mut temp_ploop = ploop.clone();
        temp_ploop.vertices = consecutive_output.vertices.clone();

        // 第一步：处理FRADIUS顶点
        let fradius_result =
            self.process_fradius_vertices(&temp_ploop, &consecutive_output.groups)?;
        debug_println!(
            "  FRADIUS处理完成: {} → {} 个顶点，生成 {} 条圆弧",
            temp_ploop.vertices.len(),
            fradius_result.vertices.len(),
            fradius_result.arcs.len()
        );
        if let Some((bbox_min, bbox_max)) = fradius_result.arc_bbox {
            let _ = (&bbox_min, &bbox_max);
            debug_println!(
                "  圆弧整体包围盒: min({:.2}, {:.2}) max({:.2}, {:.2})",
                bbox_min.x,
                bbox_min.y,
                bbox_max.x,
                bbox_max.y
            );
            if let Some(example) = fradius_result.arcs.first() {
                let _ = example.source_index;
                let _ = &example.arc;
                debug_println!(
                    "    样例圆弧: 源顶点 {} / sweep {:.4} rad",
                    example.source_index,
                    example.arc.sweep_angle
                );
            }
        }

        let crate::set2d::Set2dPostProcessResult {
            vertices: mut pre_aveva_vertices,
            stats: set2d_stats,
            protected_arc_points,
        } = crate::set2d::post_process_with_fradius(
            &fradius_result,
            self.tolerance,
            self.collinear_tolerance,
        );
        let _ = &set2d_stats;
        let _ = set2d_stats.initial_vertex_count;
        let _ = set2d_stats.after_loop_tidy;
        let _ = set2d_stats.after_straight_concat;
        let _ = protected_arc_points;

        debug_println!(
            "  Set2d后处理: {} → Loop tidy {} → Straight concat {} (保护切点 {} 个)",
            set2d_stats.initial_vertex_count,
            set2d_stats.after_loop_tidy,
            set2d_stats.after_straight_concat,
            protected_arc_points
        );

        // 1.5：自相交检测与修复（Set2D风格）
        let intersections = crate::set2d::detect_self_intersections(&pre_aveva_vertices, 1e-6);
        if !intersections.is_empty() {
            debug_println!(
                "  自相交检测：发现 {} 处交点，尝试全局半径缩放回退...",
                intersections.len()
            );
            if let Some((alpha_value, fixed)) =
                self.resolve_self_intersections_with_global_scale(ploop, 0.05, 1.0, 12)?
            {
                let crate::set2d::Set2dPostProcessResult {
                    vertices: fixed_vertices,
                    stats: fixed_stats,
                    protected_arc_points: fixed_protected,
                } = crate::set2d::post_process_with_fradius(
                    &fixed,
                    self.tolerance,
                    self.collinear_tolerance,
                );
                let _ = &fixed_stats;
                let _ = fixed_stats.initial_vertex_count;
                let _ = fixed_stats.after_loop_tidy;
                let _ = fixed_stats.after_straight_concat;
                let _ = fixed_protected;
                let _ = alpha_value; // 避免在非调试模式下触发未使用警告
                #[cfg(feature = "debug")]
                {
                    debug_println!(
                        "  自相交修复：采用全局缩放 α={:.4} 后无自相交 (Loop tidy {} → Straight concat {} → 顶点 {})",
                        alpha_value,
                        fixed_stats.after_loop_tidy,
                        fixed_stats.after_straight_concat,
                        fixed_vertices.len()
                    );
                    debug_println!("  修复后圆弧数量: {}", fixed.arcs.len());
                    debug_println!("  修复后保护切点: {}", fixed_protected);
                    if let Some((bbox_min, bbox_max)) = fixed.arc_bbox {
                        debug_println!(
                            "  修复后圆弧包围盒: min({:.2}, {:.2}) max({:.2}, {:.2})",
                            bbox_min.x,
                            bbox_min.y,
                            bbox_max.x,
                            bbox_max.y
                        );
                    }
                }
                pre_aveva_vertices = fixed_vertices;
            } else {
                debug_println!("  自相交修复：全局缩放未找到无交叉解，保留原始结果并进入后续处理");
            }
        } else {
            debug_println!("  自相交检测：未发现交叉");
        }

        let mut final_vertices = pre_aveva_vertices;
        #[cfg(feature = "debug")]
        {
            debug_println!("  Set2d输出顶点 (前6个):");
            for (idx, v) in final_vertices.iter().take(6).enumerate() {
                debug_println!(
                    "    [{}] ({:.2}, {:.2}){}",
                    idx,
                    v.x(),
                    v.y(),
                    if v.has_fradius() {
                        " FR"
                    } else {
                        ""
                    }
                );
            }
        }
        self.ensure_loop_closed(&mut final_vertices);

        Ok(final_vertices)
    }

    /// 处理FRADIUS顶点 - 正确处理圆弧切点
    fn process_fradius_vertices(
        &self,
        ploop: &PLoop,
        groups: &[ConsecutiveFradiusGroupInfo],
    ) -> Result<FradiusProcessingResult> {
        let mut processed_vertices = Vec::new();
        let mut arc_segments: Vec<ArcSegmentMetadata> = Vec::new();
        let mut vertices = ploop.vertices.clone();

        // 确保闭合
        if !vertices.is_empty() {
            let first = vertices[0].clone();
            let last = vertices[vertices.len() - 1].clone();
            if !first.is_near_2d(&last, self.tolerance) {
                vertices.push(first);
            }
        }

        let n = vertices.len();
        if n < 3 {
            return Ok(FradiusProcessingResult {
                vertices,
                arcs: Vec::new(),
                arc_bbox: None,
            });
        }

        // 根据传入的连续组信息输出调试
        if !groups.is_empty() {
            debug_println!("🎯 按连续FRADIUS组进行切点处理: {} 组", groups.len());
        } else {
            debug_println!("🔧 标准FRADIUS处理，生成切点");
        }

        let mut logged_groups = HashSet::new();

        for i in 0..n - 1 {
            // 跳过最后一个重复点
            let current = &vertices[i];
            let prev_vertex = if i > 0 {
                &vertices[i - 1]
            } else {
                &vertices[n - 2]
            };
            let next_vertex = &vertices[i + 1];

            if current.has_fradius() {
                debug_println!(
                    "    处理FRADIUS顶点[{}]: ({:.2}, {:.2}) FRADIUS: {:.1}mm",
                    i,
                    current.x(),
                    current.y(),
                    current.get_fradius()
                );

                // 处理FRADIUS，生成切点
                let result = self.fradius_processor.process_fradius_vertex(
                    prev_vertex,
                    current,
                    next_vertex,
                )?;

                if let Some(group_info) = groups.iter().find(|g| i >= g.start_idx && i <= g.end_idx)
                {
                    if logged_groups.insert(group_info.start_idx) {
                        debug_println!(
                            "      连续组统计: 半径 {:.2}mm / 顶点 {} / BBox min({:.2},{:.2}) max({:.2},{:.2})",
                            group_info.radius,
                            group_info.count,
                            group_info.bbox_min.x,
                            group_info.bbox_min.y,
                            group_info.bbox_max.x,
                            group_info.bbox_max.y
                        );
                    }
                }

                if result.vertices.len() == 2 {
                    debug_println!(
                        "      生成切点: 起点({:.2}, {:.2}) → 终点({:.2}, {:.2})",
                        result.vertices[0].x(),
                        result.vertices[0].y(),
                        result.vertices[1].x(),
                        result.vertices[1].y()
                    );

                    // 添加起始切点（FRADIUS信息已经在process_fradius_vertex中正确设置）
                    processed_vertices.extend(result.vertices.iter().cloned());
                    if let Some(arc) = result.arc {
                        arc_segments.push(ArcSegmentMetadata {
                            source_index: i,
                            arc,
                        });
                    }
                } else {
                    // FRADIUS处理失败，使用原始顶点
                    processed_vertices.push(current.clone());
                }
            } else {
                // 非FRADIUS顶点，直接添加
                processed_vertices.push(current.clone());
            }
        }

        debug_println!(
            "    标准FRADIUS处理完成: {} → {} 个顶点 (圆弧 {} 条)",
            n - 1,
            processed_vertices.len(),
            arc_segments.len()
        );
        let arc_bbox = if arc_segments.is_empty() {
            None
        } else {
            let mut min_vec = arc_segments[0].arc.bbox_min;
            let mut max_vec = arc_segments[0].arc.bbox_max;
            for seg in &arc_segments {
                min_vec.x = min_vec.x.min(seg.arc.bbox_min.x);
                min_vec.y = min_vec.y.min(seg.arc.bbox_min.y);
                max_vec.x = max_vec.x.max(seg.arc.bbox_max.x);
                max_vec.y = max_vec.y.max(seg.arc.bbox_max.y);
            }
            Some((min_vec, max_vec))
        };
        Ok(FradiusProcessingResult {
            vertices: processed_vertices,
            arcs: arc_segments,
            arc_bbox,
        })
    }

    fn ensure_loop_closed(&self, vertices: &mut Vec<Vertex>) {
        if vertices.len() < 2 {
            return;
        }

        if let Some(last) = vertices.last() {
            let first = &vertices[0];
            if !first.is_near_2d(last, self.tolerance) {
                debug_println!(
                    "  自动闭合轮廓: 添加首顶点副本 ({:.2}, {:.2})",
                    first.x(),
                    first.y()
                );
                vertices.push(first.clone());
            }
        }
    }

    /// 在给定 α 缩放下重算 FRADIUS 结果
    fn process_with_fradius_scale(
        &self,
        ploop: &PLoop,
        alpha: f64,
    ) -> Result<FradiusProcessingResult> {
        let mut scaled = ploop.clone();
        for v in &mut scaled.vertices {
            if let Some(r) = v.fradius {
                v.fradius = Some(r * alpha);
            }
        }
        let consecutive_output = self
            .consecutive_fradius_processor
            .process_consecutive_groups(&scaled.vertices);
        scaled.vertices = consecutive_output.vertices;
        self.process_fradius_vertices(&scaled, &consecutive_output.groups)
    }

    /// 通过全局半径缩放（二分搜索）消除自相交；返回 (α, 顶点)。
    fn resolve_self_intersections_with_global_scale(
        &self,
        ploop: &PLoop,
        low: f64,
        high: f64,
        iters: u32,
    ) -> Result<Option<(f64, FradiusProcessingResult)>> {
        // 先快速检查 α=1 是否已经无交叉
        let fradius_initial = self.process_with_fradius_scale(ploop, 1.0)?;
        let initial_post = crate::set2d::post_process_with_fradius(
            &fradius_initial,
            self.tolerance,
            self.collinear_tolerance,
        );
        if crate::set2d::detect_self_intersections(&initial_post.vertices, 1e-6).is_empty() {
            return Ok(Some((1.0, fradius_initial)));
        }

        let mut lo = low.max(0.0);
        let mut hi = high.min(1.0);
        let mut best_pair: Option<(f64, FradiusProcessingResult)> = None;

        for _ in 0..iters {
            let mid = (lo + hi) * 0.5;
            let candidate = self.process_with_fradius_scale(ploop, mid)?;
            let candidate_post = crate::set2d::post_process_with_fradius(
                &candidate,
                self.tolerance,
                self.collinear_tolerance,
            );
            let inters =
                crate::set2d::detect_self_intersections(&candidate_post.vertices, 1e-6);
            if inters.is_empty() {
                best_pair = Some((mid, candidate));
                lo = mid;
            } else {
                hi = mid;
            }
            if (hi - lo) < 1e-4 {
                break;
            }
        }

        Ok(best_pair)
    }

    /// 生成处理报告
    pub fn generate_profile_report(&self, ploop: &PLoop, processed_vertices: &[Vertex]) -> String {
        let mut report = String::new();

        report.push_str(&format!("PLOOP PROFILE REPORT: {}\n", ploop.name));
        report.push_str("================================================================\n");
        report.push_str(&format!("Height: {:.1}mm\n", ploop.height));
        report.push_str(&format!("Original vertices: {}\n", ploop.vertices.len()));
        report.push_str(&format!(
            "Processed vertices: {}\n",
            processed_vertices.len()
        ));
        report.push_str("\n");

        // FRADIUS信息
        let fradius_vertices: Vec<_> = ploop
            .vertices
            .iter()
            .enumerate()
            .filter(|(_, v)| v.has_fradius())
            .collect();

        if !fradius_vertices.is_empty() {
            report.push_str(&format!(
                "FRADIUS处理: {} 个圆角顶点\n",
                fradius_vertices.len()
            ));
            for (_i, (idx, vertex)) in fradius_vertices.iter().enumerate() {
                report.push_str(&format!(
                    "  顶点[{}]: 圆角半径 {:.1}mm\n",
                    idx,
                    vertex.get_fradius()
                ));
            }
            report.push_str("\n");
        }

        // 边界信息
        if let Some((min_x, max_x, min_y, max_y)) = ploop.bounding_box() {
            report.push_str("几何边界信息:\n");
            report.push_str(&format!(
                "  X范围: {:.2} ~ {:.2} mm (宽度: {:.2}mm)\n",
                min_x,
                max_x,
                max_x - min_x
            ));
            report.push_str(&format!(
                "  Y范围: {:.2} ~ {:.2} mm (高度: {:.2}mm)\n",
                min_y,
                max_y,
                max_y - min_y
            ));
        }

        report
    }
}

impl Default for PLoopProcessor {
    fn default() -> Self {
        Self::new()
    }
}
