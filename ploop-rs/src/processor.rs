//! PLOOP 主处理器

use crate::fradius::{FilletResult, FilletTelemetry};
use crate::{ArcInfo, FradiusProcessor, Profile2D, Vertex};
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
    /// 每条 span 的凸度（与 processed_vertices 对齐，bulges[i] 对应 span i-1 -> i）
    pub bulges: Vec<f64>,
    /// 生成的圆弧
    pub arcs: Vec<ArcInfo>,
    /// FRADIUS 计算过程记录
    pub fradius_reports: Vec<FradiusReport>,
}

/// Profile 提取结果
pub struct ExtractProfileResult {
    /// 构建好的 Profile
    pub profile: Profile2D,
    /// 去中心化后再平移回原始坐标的顶点
    pub vertices: Vec<Vertex>,
    /// 与 `vertices` 对齐的凸度序列（bulge[i] 对应 span[i-1]→span[i]）
    pub bulges: Vec<f64>,
    /// 质心
    pub centroid: Vec2,
    /// 是否为顺时针方向
    pub is_clockwise: bool,
}
/// PLOOP 主处理器
pub struct PloopProcessor {
    /// 容差
    pub tolerance: f32,
    /// 是否输出调试信息
    pub debug: bool,
    /// FRADIUS 处理器
    fradius_processor: FradiusProcessor,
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
        }
    }

    /// 计算顶点数组的质心（几何中心）
    /// 对齐 DLL 算法：centroid = sum(all_points) / point_count
    fn calculate_centroid(&self, vertices: &[Vertex]) -> Vec2 {
        if vertices.is_empty() {
            return Vec2::ZERO;
        }

        let sum_x: f32 = vertices.iter().map(|v| v.x).sum();
        let sum_y: f32 = vertices.iter().map(|v| v.y).sum();
        let count = vertices.len() as f32;

        Vec2::new(sum_x / count, sum_y / count)
    }

    /// 计算最大坐标绝对值（用于容差计算）
    /// 对齐 DLL 算法：max(|x|, |y| for all points)
    fn calculate_max_coordinate(&self, vertices: &[Vertex]) -> f32 {
        let mut max_val = 0.0_f32;
        for v in vertices {
            max_val = max_val.max(v.x.abs()).max(v.y.abs());
        }
        // 如果所有坐标都接近 0，返回默认值避免除零
        if max_val < 1e-6 {
            1000000000.0 // 对齐 DLL 的默认值
        } else {
            max_val
        }
    }

    /// 判断环绕方向（顺时针/逆时针）
    /// 对齐 DLL 算法：使用叉积累加法
    fn determine_winding_direction(&self, vertices: &[Vertex]) -> bool {
        if vertices.len() < 3 {
            return true; // 默认顺时针
        }

        let n = vertices.len();
        let mut cross_product_sum = 0.0_f64;

        // 对每三个连续的点计算叉积并累加
        for i in 0..n {
            let p1 = &vertices[i];
            let p2 = &vertices[(i + 1) % n];
            let p3 = &vertices[(i + 2) % n];

            // 计算两个向量
            let v1_x = p2.x - p1.x;
            let v1_y = p2.y - p1.y;
            let v2_x = p3.x - p2.x;
            let v2_y = p3.y - p2.y;

            // 计算叉积：v1 × v2
            let cross = (v1_x as f64) * (v2_y as f64) - (v1_y as f64) * (v2_x as f64);
            cross_product_sum += cross;
        }

        // 叉积累加值 > 0 表示顺时针
        cross_product_sum > 0.0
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

    /// 提取 Profile（对齐 DLL 的 extractProfileFromElement 算法）
    ///
    /// 实现步骤：
    /// 1. 计算质心
    /// 2. 判断环绕方向
    /// 3. 去中心化处理
    /// 4. 遍历顶点，处理 FRADIUS，构建 Profile
    /// 5. 返回去中心化后的顶点和凸度值
    pub fn extract_profile_from_vertices(&self, vertices: &[Vertex]) -> ExtractProfileResult {
        if vertices.len() < 3 {
            let centroid = self.calculate_centroid(vertices);
            let profile = Profile2D::new(centroid, true);
            return ExtractProfileResult {
                profile,
                vertices: vertices.to_vec(),
                bulges: vec![0.0; vertices.len()],
                centroid,
                is_clockwise: true,
            };
        }

        // 阶段 1: 计算质心和最大坐标值
        let centroid = self.calculate_centroid(vertices);
        let max_coord = self.calculate_max_coordinate(vertices);
        let distance_tolerance = max_coord * 0.00001;

        if self.debug {
            println!("\n[Profile 提取]");
            println!("  质心: ({:.2}, {:.2})", centroid.x, centroid.y);
            println!("  最大坐标: {:.2}", max_coord);
            println!("  距离容差: {:.6}", distance_tolerance);
        }

        // 阶段 2: 判断环绕方向
        let is_clockwise = self.determine_winding_direction(vertices);
        if self.debug {
            println!(
                "  环绕方向: {}",
                if is_clockwise {
                    "顺时针"
                } else {
                    "逆时针"
                }
            );
        }

        // 阶段 3: 去中心化处理
        let decentered_vertices: Vec<Vertex> = vertices
            .iter()
            .map(|v| Vertex::with_fradius(v.x - centroid.x, v.y - centroid.y, v.z, v.fradius))
            .collect();

        // 阶段 4: 处理 FRADIUS 并构建 Profile
        let n = decentered_vertices.len();
        let mut processed_vertices: Vec<Vertex> = Vec::new();
        let mut bulges: Vec<f64> = Vec::new();
        let mut adjusted_vertices = decentered_vertices.clone();

        // 根据环绕方向决定遍历顺序
        let indices: Vec<usize> = if is_clockwise {
            (0..n).collect()
        } else {
            (0..n).rev().collect()
        };

        for &i in &indices {
            let prev_idx = if is_clockwise {
                (i + n - 1) % n
            } else {
                (i + 1) % n
            };
            let next_idx = if is_clockwise {
                (i + 1) % n
            } else {
                (i + n - 1) % n
            };

            let prev_v = adjusted_vertices[prev_idx].clone();
            let next_v = adjusted_vertices[next_idx].clone();
            let mut curr_v = adjusted_vertices[i].clone();
            curr_v.fradius = decentered_vertices[i].fradius;

            if curr_v.has_fradius() {
                // 计算 FRADIUS 圆角的切点
                if let Some(result) = self
                    .fradius_processor
                    .calculate_fillet_arc(&prev_v, &curr_v, &next_v)
                {
                    // 添加入弧切点
                    if processed_vertices.is_empty()
                        || processed_vertices
                            .last()
                            .unwrap()
                            .distance_to(&result.tangent1)
                            > distance_tolerance
                    {
                        processed_vertices.push(result.tangent1.clone());
                        bulges.push(0.0); // 入弧切点前是直线段
                    }

                    // 添加出弧切点
                    if processed_vertices.last().map_or(true, |last| {
                        last.distance_to(&result.tangent2) > distance_tolerance
                    }) {
                        processed_vertices.push(result.tangent2.clone());
                        bulges.push(result.calculated_bulge); // 使用计算后的凸度值
                    }

                    adjusted_vertices[i] = Vertex::with_fradius(
                        result.tangent2.x,
                        result.tangent2.y,
                        result.tangent2.z,
                        curr_v.fradius,
                    );
                } else {
                    // FRADIUS 处理失败，使用原顶点
                    processed_vertices.push(curr_v.clone());
                    bulges.push(0.0);
                }
            } else {
                // 无 FRADIUS 的顶点直接添加
                if processed_vertices.is_empty()
                    || processed_vertices.last().unwrap().distance_to(&curr_v) > distance_tolerance
                {
                    processed_vertices.push(curr_v.clone());
                    bulges.push(0.0);
                }
            }
        }

        let mut global_vertices = Vec::with_capacity(processed_vertices.len());
        for v in processed_vertices {
            let mut shifted = v.clone();
            shifted.x += centroid.x;
            shifted.y += centroid.y;
            global_vertices.push(shifted);
        }

        let profile = self.build_profile_from_processed(
            &global_vertices,
            &bulges,
            centroid,
            is_clockwise,
            distance_tolerance,
        );

        ExtractProfileResult {
            profile,
            vertices: global_vertices,
            bulges,
            centroid,
            is_clockwise,
        }
    }

    fn build_profile_from_processed(
        &self,
        vertices: &[Vertex],
        bulges: &[f64],
        centroid: Vec2,
        is_clockwise: bool,
        tolerance: f32,
    ) -> Profile2D {
        let mut profile = Profile2D::new(centroid, is_clockwise);

        if vertices.len() < 2 {
            profile.is_closed = vertices.len() <= 1;
            return profile;
        }

        let mut prev = vertices[0].to_vec2();
        for idx in 1..vertices.len() {
            let current = vertices[idx].to_vec2();
            let bulge = bulges.get(idx).copied().unwrap_or(0.0);

            if prev.distance(current) > tolerance {
                profile.add_span(prev, current, bulge);
                prev = current;
            } else {
                prev = current;
            }
        }

        let closing_bulge = bulges.first().copied().unwrap_or(0.0);
        profile.close(closing_bulge);
        profile
    }

    fn reorder_profile(
        &self,
        vertices: &mut Vec<Vertex>,
        bulges: &mut Vec<f64>,
        start_point: &Vertex,
        tolerance: f32,
    ) {
        if vertices.is_empty() {
            return;
        }

        if let Some(idx) = vertices
            .iter()
            .position(|v| v.distance_to(start_point) <= tolerance)
        {
            vertices.rotate_left(idx);
            bulges.rotate_left(idx);
        }
    }

    fn deduplicate_profile(
        &self,
        vertices: &mut Vec<Vertex>,
        bulges: &mut Vec<f64>,
        tolerance: f32,
    ) {
        if vertices.is_empty() {
            return;
        }

        let bulge_eps = 1e-9;
        let mut i = 1;
        while i < vertices.len() {
            if vertices[i].distance_to(&vertices[i - 1]) <= tolerance {
                let span_bulge = bulges.get(i).copied().unwrap_or(0.0);
                if span_bulge.abs() <= bulge_eps {
                    vertices.remove(i);
                    bulges.remove(i);
                } else {
                    i += 1;
                }
            } else {
                i += 1;
            }
        }

        if vertices.len() > 1 && vertices.last().unwrap().distance_to(&vertices[0]) <= tolerance {
            if bulges.last().copied().unwrap_or(0.0).abs() <= bulge_eps {
                vertices.pop();
                bulges.pop();
            }
        }
    }

    fn reverse_profile(&self, vertices: &mut Vec<Vertex>, bulges: &mut Vec<f64>) {
        if vertices.len() <= 1 {
            return;
        }

        vertices.reverse();
        if bulges.is_empty() {
            return;
        }

        let n = bulges.len();
        let mut new_bulges = vec![0.0; n];
        new_bulges[0] = -bulges[0];
        for i in 1..n {
            let src_idx = n - i;
            new_bulges[i] = -bulges[src_idx];
        }
        *bulges = new_bulges;
    }

    /// 处理 PLOOP，生成处理后的顶点和圆弧
    pub fn process_ploop(
        &self,
        vertices: &[Vertex],
    ) -> (Vec<Vertex>, Vec<f64>, Vec<ArcInfo>, Vec<FradiusReport>) {
        if vertices.len() < 3 {
            return (
                vertices.to_vec(),
                vec![0.0; vertices.len()],
                Vec::new(),
                Vec::new(),
            );
        }

        let mut working_vertices = vertices.to_vec();
        let mut closing_vertex = None;
        if working_vertices.len() > 1
            && working_vertices
                .first()
                .unwrap()
                .distance_to(working_vertices.last().unwrap())
                <= self.tolerance
        {
            closing_vertex = working_vertices.pop();
        }
        let first_vertex = working_vertices.first().cloned().unwrap_or_else(|| {
            vertices
                .first()
                .cloned()
                .unwrap_or_else(|| Vertex::new(0.0, 0.0))
        });

        let is_clockwise = self.determine_winding_direction(&working_vertices);
        let n = working_vertices.len();
        if n == 0 {
            return (Vec::new(), Vec::new(), Vec::new(), Vec::new());
        }
        let step: isize = if is_clockwise { 1 } else { -1 };
        let start_index = if is_clockwise { 0 } else { n - 1 };
        let start_point = working_vertices[start_index].clone();

        let mut processed_vertices: Vec<Vertex> = Vec::new();
        let mut bulges: Vec<f64> = Vec::new();
        let mut arcs = Vec::new();
        let mut fradius_reports = Vec::new();
        let mut adjusted_vertices = working_vertices.clone();
        let max_coord = working_vertices
            .iter()
            .fold(0.0_f32, |acc, v| acc.max(v.x.abs().max(v.y.abs())));
        let distance_tolerance = (max_coord * 0.00001).max(self.tolerance);

        let mut idx = start_index;
        for _ in 0..n {
            let prev_idx = ((idx as isize - step).rem_euclid(n as isize)) as usize;
            let next_idx = ((idx as isize + step).rem_euclid(n as isize)) as usize;

            let prev_v = adjusted_vertices[prev_idx].clone();
            let next_v = adjusted_vertices[next_idx].clone();
            let mut curr_v = adjusted_vertices[idx].clone();
            curr_v.fradius = working_vertices[idx].fradius;

            if self.debug {
                println!(
                    "\n处理顶点 {}: ({:.2}, {:.2}), FRADIUS={:?}",
                    idx, curr_v.x, curr_v.y, curr_v.fradius
                );
            }

            if curr_v.has_fradius() {
                if let Some(result) = self
                    .fradius_processor
                    .calculate_fillet_arc(&prev_v, &curr_v, &next_v)
                {
                    let FilletResult {
                        tangent1,
                        tangent2,
                        calculated_bulge: _,
                        arc,
                        telemetry,
                    } = result;

                    fradius_reports.push(FradiusReport {
                        vertex_index: idx,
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

                    if processed_vertices.is_empty()
                        || processed_vertices.last().unwrap().distance_to(&tangent1)
                            > distance_tolerance
                    {
                        processed_vertices.push(tangent1.clone());
                        bulges.push(0.0);
                    }
                    if processed_vertices.last().map_or(true, |last: &Vertex| {
                        last.distance_to(&tangent2) > distance_tolerance
                    }) {
                        processed_vertices.push(tangent2.clone());
                        bulges.push(result.calculated_bulge);
                    }

                    adjusted_vertices[idx] = Vertex::with_fradius(
                        tangent2.x,
                        tangent2.y,
                        tangent2.z,
                        working_vertices[idx].fradius,
                    );
                } else {
                    if processed_vertices.is_empty()
                        || processed_vertices.last().unwrap().distance_to(&curr_v)
                            > distance_tolerance
                    {
                        processed_vertices.push(curr_v.clone());
                        bulges.push(0.0);
                    }
                    if self.debug {
                        println!("  → FRADIUS处理失败，保留原顶点");
                    }
                }
            } else {
                if processed_vertices.is_empty()
                    || processed_vertices.last().unwrap().distance_to(&curr_v) > distance_tolerance
                {
                    processed_vertices.push(curr_v.clone());
                    bulges.push(0.0);
                }
            }

            idx = ((idx as isize + step).rem_euclid(n as isize)) as usize;
        }

        self.reorder_profile(
            &mut processed_vertices,
            &mut bulges,
            &start_point,
            distance_tolerance,
        );
        self.deduplicate_profile(&mut processed_vertices, &mut bulges, distance_tolerance);

        let bulge_eps = 1e-9;
        let non_zero_bulges: Vec<usize> = bulges
            .iter()
            .enumerate()
            .filter(|(_, b)| b.abs() > bulge_eps)
            .map(|(idx, _)| idx)
            .collect();

        let reverse_for_first = false;
        let reverse_for_closing = closing_vertex.as_ref().map_or(false, |closing| {
            !reverse_for_first
                && processed_vertices
                    .first()
                    .map_or(true, |v| v.distance_to(closing) > distance_tolerance)
                && non_zero_bulges.len() == 1
        });

        if self.debug {
            let actual_start = processed_vertices.first().cloned();
            if let Some(actual) = actual_start.as_ref() {
                println!(
                    "[Debug] 起点匹配检查: target=({:.4}, {:.4}), actual=({:.4}, {:.4}), reverse_for_first={}, reverse_for_closing={}, non_zero_bulges={:?}",
                    first_vertex.x,
                    first_vertex.y,
                    actual.x,
                    actual.y,
                    reverse_for_first,
                    reverse_for_closing,
                    non_zero_bulges
                );
            }
            if let Some(close) = closing_vertex.as_ref() {
                println!("[Debug] 原始闭合点: ({:.4}, {:.4})", close.x, close.y);
            }
        }

        if reverse_for_first || reverse_for_closing {
            self.reverse_profile(&mut processed_vertices, &mut bulges);
            let target = if reverse_for_closing {
                closing_vertex.as_ref().unwrap_or(&first_vertex)
            } else {
                &first_vertex
            };
            self.reorder_profile(
                &mut processed_vertices,
                &mut bulges,
                target,
                distance_tolerance,
            );
            self.deduplicate_profile(&mut processed_vertices, &mut bulges, distance_tolerance);
        }

        if closing_vertex.is_some() && non_zero_bulges.len() == 1 && processed_vertices.len() > 1 {
            if let Some(first) = processed_vertices.first().cloned() {
                let need_append = processed_vertices
                    .last()
                    .map_or(true, |last| last.distance_to(&first) > distance_tolerance);
                if need_append {
                    processed_vertices.push(first);
                    bulges.push(0.0);
                }
            }
        }
        (processed_vertices, bulges, arcs, fradius_reports)
    }

    /// 完整处理流程
    pub fn process(&self, vertices: Vec<Vertex>) -> ProcessResult {
        use crate::{debug_log, debug_println};

        // debug_println!("🔧 开始处理PLOOP顶点: EXTRUSION");
        // debug_println!("   输入顶点数: {}", vertices.len());

        // if crate::debug::is_debug_enabled() {
        //     println!("原始顶点数: {}", vertices.len());
        //     println!(
        //         "FRADIUS顶点数: {}",
        //         vertices.iter().filter(|v| v.has_fradius()).count()
        //     );
        // }

        let (processed_vertices, bulges, arcs, fradius_reports) = self.process_ploop(&vertices);

        // debug_println!("   处理后顶点数: {}", processed_vertices.len());
        // debug_println!("   生成圆弧数: {}", arcs.len());

        // 统计 bulge > 0.001 的圆弧段数量
        let arc_segments = bulges.iter().filter(|&&b| b.abs() > 0.001).count();
        // debug_println!("   其中包含 {} 个圆弧段（bulge > 0.001）", arc_segments);
        // debug_println!(
        //     "✅ PLOOP顶点处理完成，返回 {} 个顶点",
        //     processed_vertices.len()
        // );
        // debug_log!(
        //     "🔧 [CSG]",
        //     "FRADIUS 处理完成: {} 个原始顶点 → {} 个处理后顶点",
        //     vertices.len(),
        //     processed_vertices.len()
        // );

        ProcessResult {
            original_vertices: vertices,
            processed_vertices,
            bulges,
            arcs,
            fradius_reports,
        }
    }
}
