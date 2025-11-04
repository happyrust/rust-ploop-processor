use crate::{debug_println, error::*, vertex::*};
use glam::DVec2;
use std::f64::consts::PI;

/// 圆弧信息结构
#[derive(Debug, Clone)]
pub struct ArcInfo {
    pub center: DVec2,
    pub radius: f64,
    pub start_point: DVec2,
    pub end_point: DVec2,
    pub start_angle: f64,
    pub sweep_angle: f64,
    pub large_arc: bool,
    pub sweep_flag: bool,
    pub angle_diff: f64,
    pub bbox_min: DVec2,
    pub bbox_max: DVec2,
    pub is_fallback: bool,  // 标记是否为回退模式（只有切点，无圆弧）
}

#[derive(Debug, Clone)]
pub struct FradiusVertexResult {
    pub vertices: Vec<Vertex>,
    pub arc: Option<ArcInfo>,
    pub is_fallback: bool,  // 标记是否使用回退机制
}

/// FRADIUS处理器
pub struct FradiusProcessor {
    tolerance: f64,
}

impl FradiusProcessor {
    const ANGLE_EPS: f64 = 1.0e-4;
    const MAX_SWEEP: f64 = 6.283185307179586 + 1.0e-3; // 2π + ε

    pub fn new(tolerance: f64) -> Self {
        Self { tolerance }
    }

    /// 计算圆角弧线信息
    pub fn calculate_fillet_arc_info(
        &self,
        prev_vertex: &Vertex,
        vertex: &Vertex,
        next_vertex: &Vertex,
    ) -> Result<Option<ArcInfo>> {
        if !vertex.has_fradius() {
            return Ok(None);
        }

        let radius = vertex.get_fradius();
        if radius <= 0.0 {
            return Ok(None);
        }

        let prev = DVec2::new(prev_vertex.x(), prev_vertex.y());
        let current = DVec2::new(vertex.x(), vertex.y());
        let next = DVec2::new(next_vertex.x(), next_vertex.y());

        // 边向量
        let v_prev = current - prev;
        let v_next = next - current;

        let len_prev = v_prev.length();
        let len_next = v_next.length();
        if len_prev < self.tolerance || len_next < self.tolerance {
            return Ok(None);
        }

        let u_prev = v_prev / len_prev;
        let u_next = v_next / len_next;

        // 计算夹角
        let dot = u_prev.dot(u_next).clamp(-1.0, 1.0);
        let angle = dot.acos();
        if angle < 1.0e-6 {
            return Ok(None);
        }
        let half_angle = angle * 0.5;

        let mut tangent = radius * half_angle.tan();

        debug_println!(
            "    圆弧计算: 半径={:.2}mm, 原始切点距离={:.2}mm, 边长1={:.2}mm, 边长2={:.2}mm",
            radius,
            tangent,
            len_prev,
            len_next
        );

        let max_prev = (len_prev - self.tolerance).max(0.0);
        let max_next = (len_next - self.tolerance).max(0.0);
        let original_tangent = tangent;
        tangent = tangent.min(max_prev).min(max_next);

        // E3D MBXARC回退机制：检测是否需要回退
        // 当切点距离被严重限制（< 70%理论值）时，使用回退策略
        let use_fallback = tangent < original_tangent * 0.7;

        if use_fallback {
            debug_println!(
                "    ⚠️  切点距离限制过大: {:.2} → {:.2} (仅{:.1}%)",
                original_tangent,
                tangent,
                tangent / original_tangent * 100.0
            );
            debug_println!("       使用回退机制：生成等效直线段（E3D MBXARC策略）");
        } else if tangent < original_tangent {
            debug_println!(
                "    切点距离限制: {:.2} → {:.2} (边长限制: {:.2}, {:.2})",
                original_tangent,
                tangent,
                max_prev,
                max_next
            );
        }

        // 如果使用回退机制，跳过圆心计算，生成直线段的切点
        if use_fallback {
            // E3D MBXARC回退：使用保守的切点距离（边长的30%）
            let fallback_dist = tangent.min(len_prev * 0.3).min(len_next * 0.3);
            
            let tangent_start = current - u_prev * fallback_dist;
            let tangent_end = current + u_next * fallback_dist;
            
            debug_println!(
                "       回退切点距离: {:.2}mm",
                fallback_dist
            );
            debug_println!(
                "       切点1: ({:.2}, {:.2})",
                tangent_start.x,
                tangent_start.y
            );
            debug_println!(
                "       切点2: ({:.2}, {:.2})",
                tangent_end.x,
                tangent_end.y
            );
            
            // 返回切点但不生成圆弧（arc = None表示用直线连接）
            return Ok(Some(ArcInfo {
                center: DVec2::ZERO,
                radius: 0.0,
                start_point: tangent_start,
                end_point: tangent_end,
                start_angle: 0.0,
                sweep_angle: 0.0,
                large_arc: false,
                sweep_flag: false,
                angle_diff: 0.0,
                bbox_min: DVec2::ZERO,
                bbox_max: DVec2::ZERO,
                is_fallback: true,  // 标记为回退模式
            }));
        }

        // 计算切点
        let tangent_start = current - u_prev * tangent;
        let tangent_end = current + u_next * tangent;

        // 构造两条垂线来获得圆心
        let cross = u_prev.x * u_next.y - u_prev.y * u_next.x;
        if cross.abs() < 1.0e-6 {
            debug_println!("    边向量近乎平行，跳过圆角");
            return Ok(None);
        }

        let sign = if cross >= 0.0 { 1.0 } else { -1.0 };
        let normal_prev = DVec2::new(-u_prev.y, u_prev.x) * sign;
        let normal_next = DVec2::new(-u_next.y, u_next.x) * sign;

        // 解方程: tangent_start + t * normal_prev = tangent_end + s * normal_next
        // => t * normal_prev - s * normal_next = tangent_end - tangent_start
        let diff = tangent_end - tangent_start;
        let det = normal_prev.x * (-normal_next.y) - normal_prev.y * (-normal_next.x);
        if det.abs() < 1.0e-9 {
            debug_println!("    垂线求交失败，跳过圆角");
            return Ok(None);
        }
        let t = (diff.x * (-normal_next.y) - diff.y * (-normal_next.x)) / det;
        let center = tangent_start + normal_prev * t;

        let tangent1 = tangent_start;
        let tangent2 = tangent_end;

        let cross_product = cross;

        // 计算角度
        let mut start_angle = (tangent1.y - center.y).atan2(tangent1.x - center.x);
        let mut end_angle = (tangent2.y - center.y).atan2(tangent2.x - center.x);

        // 归一化角度到 [-PI, PI]
        start_angle = Self::normalize_angle(start_angle);
        end_angle = Self::normalize_angle(end_angle);

        let mut sweep = end_angle - start_angle;
        if cross_product >= 0.0 {
            if sweep <= 0.0 {
                sweep += 2.0 * PI;
            }
        } else if sweep >= 0.0 {
            sweep -= 2.0 * PI;
        }

        if sweep.abs() < Self::ANGLE_EPS {
            debug_println!("    角度过小，退化为直线 (sweep={:.6})", sweep);
            return Ok(None);
        }

        if sweep.abs() > Self::MAX_SWEEP {
            debug_println!("    角度过大 ({:.4} rad)，视为无效圆弧", sweep);
            return Ok(None);
        }

        let sweep_flag = sweep > 0.0;
        let large_arc = sweep.abs() > PI;

        let (bbox_min, bbox_max) = Self::compute_arc_bbox(center, radius, start_angle, sweep);

        debug_println!(
            "    角度计算: start_angle={:.4}, end_angle={:.4}, sweep={:.4}, sweep_flag={}",
            start_angle,
            end_angle,
            sweep,
            sweep_flag
        );
        debug_println!(
            "    包围盒: min=({:.2}, {:.2}), max=({:.2}, {:.2})",
            bbox_min.x,
            bbox_min.y,
            bbox_max.x,
            bbox_max.y
        );

        let angle_diff = sweep;

        Ok(Some(ArcInfo {
            center,
            radius,
            start_point: tangent1,
            end_point: tangent2,
            start_angle,
            sweep_angle: sweep,
            large_arc,
            sweep_flag,
            angle_diff,
            bbox_min,
            bbox_max,
            is_fallback: false,  // 正常圆弧
        }))
    }

    /// 处理FRADIUS顶点，返回切点顶点
    pub fn process_fradius_vertex(
        &self,
        prev_vertex: &Vertex,
        vertex: &Vertex,
        next_vertex: &Vertex,
    ) -> Result<FradiusVertexResult> {
        if !vertex.has_fradius() {
            return Ok(FradiusVertexResult {
                vertices: vec![vertex.clone()],
                arc: None,
                is_fallback: false,
            });
        }

        let arc_info = self.calculate_fillet_arc_info(prev_vertex, vertex, next_vertex)?;

        if let Some(arc_info) = arc_info {
            if arc_info.start_point.distance_squared(arc_info.end_point)
                < self.tolerance * self.tolerance
            {
                debug_println!("      圆弧退化 (切点重合)，保留原始顶点");
                return Ok(FradiusVertexResult {
                    vertices: vec![vertex.clone()],
                    arc: None,
                    is_fallback: false,
                });
            }

            // 返回切点，第一个切点保留FRADIUS信息用于SVG绘制
            let start_vertex = Vertex::with_fradius(
                arc_info.start_point.x,
                arc_info.start_point.y,
                vertex.z(),
                vertex.get_fradius(),
            );

            let end_vertex = Vertex::new(arc_info.end_point.x, arc_info.end_point.y, vertex.z());

            let is_fallback = arc_info.is_fallback;
            Ok(FradiusVertexResult {
                vertices: vec![start_vertex, end_vertex],
                arc: Some(arc_info),
                is_fallback,
            })
        } else {
            Ok(FradiusVertexResult {
                vertices: vec![vertex.clone()],
                arc: None,
                is_fallback: false,
            })
        }
    }

    fn normalize_angle(angle: f64) -> f64 {
        if angle > PI {
            angle - 2.0 * PI
        } else if angle < -PI {
            angle + 2.0 * PI
        } else {
            angle
        }
    }

    fn compute_arc_bbox(
        center: DVec2,
        radius: f64,
        start_angle: f64,
        sweep: f64,
    ) -> (DVec2, DVec2) {
        let mut points = Vec::with_capacity(6);

        let start_point =
            center + DVec2::new(radius * start_angle.cos(), radius * start_angle.sin());
        let end_angle = start_angle + sweep;
        let end_point = center + DVec2::new(radius * end_angle.cos(), radius * end_angle.sin());

        points.push(start_point);
        points.push(end_point);

        let mut check_angle = |angle: f64| {
            if Self::angle_in_arc(start_angle, sweep, angle) {
                points.push(center + DVec2::new(radius * angle.cos(), radius * angle.sin()));
            }
        };

        check_angle(0.0);
        check_angle(PI / 2.0);
        check_angle(PI);
        check_angle(3.0 * PI / 2.0);

        let mut min_x = f64::INFINITY;
        let mut min_y = f64::INFINITY;
        let mut max_x = f64::NEG_INFINITY;
        let mut max_y = f64::NEG_INFINITY;

        for p in points {
            min_x = min_x.min(p.x);
            min_y = min_y.min(p.y);
            max_x = max_x.max(p.x);
            max_y = max_y.max(p.y);
        }

        (DVec2::new(min_x, min_y), DVec2::new(max_x, max_y))
    }

    fn angle_in_arc(start: f64, sweep: f64, target: f64) -> bool {
        let mut t = Self::normalize_angle(target);
        let s = Self::normalize_angle(start);
        let mut e = Self::normalize_angle(start + sweep);

        if sweep >= 0.0 {
            if e < s {
                e += 2.0 * PI;
            }
            if t < s {
                t += 2.0 * PI;
            }
            t >= s && t <= e
        } else {
            if e > s {
                e -= 2.0 * PI;
            }
            if t > s {
                t -= 2.0 * PI;
            }
            t <= s && t >= e
        }
    }
}
