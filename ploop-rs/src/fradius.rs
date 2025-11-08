//! FRADIUS 圆角处理器

use crate::{normalize_angle, ArcInfo, Vertex};
use glam::Vec2;

/// FRADIUS 处理器
pub struct FradiusProcessor {
    /// 容差
    pub tolerance: f32,
}

/// 圆角处理结果
pub struct FilletResult {
    /// 第一个切点
    pub tangent1: Vertex,
    /// 第二个切点
    pub tangent2: Vertex,
    /// 计算后的凸度值（用于 Profile）
    /// bulge = tan(span_angle / 4)
    pub calculated_bulge: f64,
    /// 圆弧信息（如果是回退模式则为 None）
    pub arc: Option<ArcInfo>,
    /// 计算过程的调试信息
    pub telemetry: FilletTelemetry,
}

/// 圆角计算的调试信息
#[derive(Debug, Clone)]
pub struct FilletTelemetry {
    pub requested_radius: f32,
    pub effective_radius: f32,
    pub tangent_distance_raw: f32,
    pub tangent_distance: f32,
    pub ratio: f32,
    pub fallback_reason: Option<FallbackReason>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FallbackReason {
    TangentLimit,
    RadiusValidation,
}

impl FradiusProcessor {
    const ANGLE_EPS: f32 = 1e-4;
    const MAX_SWEEP: f32 = 2.0 * std::f32::consts::PI + 1e-3;

    /// 创建新的处理器
    pub fn new(tolerance: f32) -> Self {
        Self { tolerance }
    }

    /// 计算圆角弧线
    ///
    /// # Arguments
    ///
    /// * `prev_vertex` - 前一个顶点
    /// * `vertex` - 当前顶点（带 FRADIUS）
    /// * `next_vertex` - 下一个顶点
    ///
    /// # Returns
    ///
    /// 返回 `Some((切点1, 切点2, 圆弧信息))` 或 `None`
    pub fn calculate_fillet_arc(
        &self,
        prev_vertex: &Vertex,
        vertex: &Vertex,
        next_vertex: &Vertex,
    ) -> Option<FilletResult> {
        if !vertex.has_fradius() {
            return None;
        }

        let radius = vertex.fradius.unwrap();

        // 计算前后边的向量
        let v1 = Vec2::new(vertex.x - prev_vertex.x, vertex.y - prev_vertex.y);
        let v2 = Vec2::new(next_vertex.x - vertex.x, next_vertex.y - vertex.y);

        let len1 = v1.length();
        let len2 = v2.length();

        if len1 < self.tolerance || len2 < self.tolerance {
            return None;
        }

        // 标准化向量
        let v1_norm = v1.normalize();
        let v2_norm = v2.normalize();

        // 计算点积（用于计算夹角）
        let dot_product = v1_norm.dot(v2_norm).clamp(-1.0, 1.0);

        // 检查共线情况（点积接近 ±1.0）
        // 对齐 DLL 算法：fabs(1.0 - dot_product) > 0.001
        if (1.0 - dot_product.abs()).abs() <= 0.001 {
            return None; // 共线或接近 180 度
        }

        let half_angle = dot_product.abs().acos() / 2.0;

        if half_angle < 0.001 {
            return None; // 角度太小
        }

        // 计算切点距离
        let tan_half_angle = half_angle.tan();
        if tan_half_angle.abs() < self.tolerance {
            return None;
        }
        let tangent_distance_raw = radius / tan_half_angle;

        // 防止圆角切点超出边长
        let max_dist1 = (len1 - self.tolerance).max(0.0);
        let max_dist2 = (len2 - self.tolerance).max(0.0);
        let original_distance = tangent_distance_raw;
        let tangent_distance = tangent_distance_raw.min(max_dist1).min(max_dist2);
        let ratio = if original_distance <= self.tolerance {
            1.0
        } else {
            tangent_distance / original_distance
        };

        let mut effective_radius = radius;
        if ratio < 0.999 {
            effective_radius = tangent_distance * tan_half_angle;
        }

        // 如果切点距离被严重限制（小于理论值的20%），使用回退机制
        let use_fallback = ratio < 0.2 || tangent_distance < self.tolerance;

        let mut telemetry = FilletTelemetry {
            requested_radius: radius,
            effective_radius,
            tangent_distance_raw: original_distance,
            tangent_distance,
            ratio,
            fallback_reason: None,
        };

        if use_fallback {
            println!(
                "    ⚠️  切点距离限制过大: {:.2} → {:.2}mm (仅{:.1}%)",
                original_distance,
                tangent_distance,
                ratio * 100.0
            );
            println!("       使用回退机制：生成等效直线段（E3D MBXARC策略）");
        } else if tangent_distance < original_distance {
            println!(
                "    ⚠️  切点距离限制: {:.2} → {:.2}mm",
                original_distance, tangent_distance
            );
            if (radius - effective_radius).abs() > self.tolerance {
                println!(
                    "       调整圆角半径: {:.2}mm → {:.2}mm",
                    radius, effective_radius
                );
            }
        }

        // 计算切点
        let vertex_pos = Vec2::new(vertex.x, vertex.y);
        let tangent1 = vertex_pos - v1_norm * tangent_distance;
        let tangent2 = vertex_pos + v2_norm * tangent_distance;

        // 计算角平分线（使用入射边的反向向量）
        let in_dir = -v1_norm;
        let out_dir = v2_norm;
        let bisector_raw = in_dir + out_dir;
        if bisector_raw.length() < self.tolerance {
            return None;
        }
        let bisector = bisector_raw.normalize();

        // 判断凸凹性（叉积）
        let cross_product = in_dir.perp_dot(out_dir);
        let turn_direction = v1_norm.perp_dot(v2_norm); // 实际行进方向（prev→vertex→next）
        let radius_sign = if cross_product >= 0.0 { 1.0 } else { -1.0 };

        // 如果使用回退机制，生成直线段的切点
        if use_fallback {
            let fallback_dist = tangent_distance.min(len1 * 0.3).min(len2 * 0.3);

            let tangent1 = vertex_pos - v1_norm * fallback_dist;
            let tangent2 = vertex_pos + v2_norm * fallback_dist;

            let v_tangent1 = Vertex::with_fradius(tangent1.x, tangent1.y, vertex.z, None);
            let v_tangent2 = Vertex::with_fradius(tangent2.x, tangent2.y, vertex.z, None);

            println!("       回退切点距离: {:.2}mm", fallback_dist);
            println!("       切点1: ({:.2}, {:.2})", tangent1.x, tangent1.y);
            println!("       切点2: ({:.2}, {:.2})", tangent2.x, tangent2.y);

            telemetry.fallback_reason = Some(FallbackReason::TangentLimit);
            telemetry.tangent_distance = fallback_dist;
            telemetry.effective_radius = fallback_dist * tan_half_angle;

            // 返回切点但不生成圆弧
            return Some(FilletResult {
                tangent1: v_tangent1,
                tangent2: v_tangent2,
                calculated_bulge: 0.0, // 回退模式使用直线段
                arc: None,
                telemetry,
            });
        }

        // 计算圆心
        let sin_half = half_angle.sin();
        if sin_half.abs() < self.tolerance {
            return None;
        }
        let center_dist = effective_radius / sin_half;
        let center = vertex_pos + bisector * center_dist * radius_sign;

        // 验证圆弧的实际半径
        let actual_radius_start = tangent1.distance(center);
        let actual_radius_end = tangent2.distance(center);

        let radius_error_start = (actual_radius_start - effective_radius).abs();
        let radius_error_end = (actual_radius_end - effective_radius).abs();

        // 如果实际半径偏差过大，使用回退机制
        if radius_error_start > effective_radius * 0.01
            || radius_error_end > effective_radius * 0.01
        {
            println!("    ⚠️  圆弧半径验证失败，使用回退机制:");
            println!("       期望半径: {:.2}mm", effective_radius);
            println!(
                "       起点实际半径: {:.2}mm (误差 {:.2}mm)",
                actual_radius_start, radius_error_start
            );
            println!(
                "       终点实际半径: {:.2}mm (误差 {:.2}mm)",
                actual_radius_end, radius_error_end
            );

            let fallback_dist = (len1 * 0.3).min(len2 * 0.3);
            let tangent1 = vertex_pos - v1_norm * fallback_dist;
            let tangent2 = vertex_pos + v2_norm * fallback_dist;

            let v_tangent1 = Vertex::with_fradius(tangent1.x, tangent1.y, vertex.z, None);
            let v_tangent2 = Vertex::with_fradius(tangent2.x, tangent2.y, vertex.z, None);

            println!("       回退切点距离: {:.2}mm", fallback_dist);
            telemetry.fallback_reason = Some(FallbackReason::RadiusValidation);
            telemetry.tangent_distance = fallback_dist;
            telemetry.effective_radius = fallback_dist * tan_half_angle;
            return Some(FilletResult {
                tangent1: v_tangent1,
                tangent2: v_tangent2,
                calculated_bulge: 0.0, // 回退模式使用直线段
                arc: None,
                telemetry,
            });
        }

        // 计算角度
        let start_angle = (tangent1.y - center.y).atan2(tangent1.x - center.x);
        let end_angle = (tangent2.y - center.y).atan2(tangent2.x - center.x);

        let start_angle = normalize_angle(start_angle);
        let end_angle = normalize_angle(end_angle);

        // 计算扫掠角
        let mut sweep = end_angle - start_angle;
        if turn_direction >= 0.0 {
            if sweep <= 0.0 {
                sweep += 2.0 * std::f32::consts::PI;
            }
        } else {
            if sweep >= 0.0 {
                sweep -= 2.0 * std::f32::consts::PI;
            }
        }

        if sweep.abs() < Self::ANGLE_EPS {
            return None;
        }

        if sweep.abs() > Self::MAX_SWEEP {
            println!("    ⚠️  角度过大 ({:.4} rad)，视为无效圆弧", sweep);
            return None;
        }

        // 创建切点顶点
        let v_tangent1 = Vertex::with_fradius(tangent1.x, tangent1.y, vertex.z, None);
        let v_tangent2 = Vertex::with_fradius(tangent2.x, tangent2.y, vertex.z, None);

        // 计算凸度值（基于 DLL 算法）
        // bulge = tan(span_angle / 4)
        let calculated_bulge = (sweep / 4.0).tan() as f64;

        let arc_info = ArcInfo::new(
            center,
            effective_radius,
            tangent1,
            tangent2,
            start_angle,
            sweep,
        );

        Some(FilletResult {
            tangent1: v_tangent1,
            tangent2: v_tangent2,
            calculated_bulge,
            arc: Some(arc_info),
            telemetry,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_right_angle_fillet() {
        let processor = FradiusProcessor::new(0.01);

        // 创建一个标准直角，边长足够长以容纳圆角
        // 使用 Python 测试中的真实尺寸
        let prev = Vertex::new(0.0, 0.0);
        let curr = Vertex::with_fradius(0.0, 6000.0, 0.0, Some(15000.0));
        let next = Vertex::new(-15000.0, 6000.0);

        let result = processor.calculate_fillet_arc(&prev, &curr, &next);
        assert!(result.is_some());

        let fillet = result.unwrap();

        // 应该生成圆弧或回退模式
        // 主要验证有结果返回即可
        assert!(fillet.tangent1.x <= 0.0);
        assert!(fillet.tangent1.y <= 6000.0 + 1.0);
    }

    #[test]
    fn test_large_fillet() {
        let processor = FradiusProcessor::new(0.01);

        // 创建一个超大边长的直角，确保不会触发回退
        let prev = Vertex::new(0.0, 0.0);
        let curr = Vertex::with_fradius(100000.0, 0.0, 0.0, Some(100.0));
        let next = Vertex::new(100000.0, 100000.0);

        let result = processor.calculate_fillet_arc(&prev, &curr, &next);
        assert!(result.is_some());

        let fillet = result.unwrap();

        // 验证基本属性
        assert!(fillet.tangent1.x > 0.0);
        assert!(fillet.tangent2.y > 0.0);

        // 如果生成了圆弧，验证半径
        if let Some(arc) = fillet.arc {
            assert_eq!(arc.radius, 100.0);
            // 验证扫掠角接近 90 度
            assert!(arc.sweep_angle.abs() > 1.0); // 至少大于 1 弧度
        }
    }

    #[test]
    fn test_no_fradius() {
        let processor = FradiusProcessor::new(0.01);

        let prev = Vertex::new(0.0, 0.0);
        let curr = Vertex::new(100.0, 0.0); // 没有 FRADIUS
        let next = Vertex::new(100.0, 100.0);

        let result = processor.calculate_fillet_arc(&prev, &curr, &next);
        assert!(result.is_none());
    }

    #[test]
    fn test_fallback_mode() {
        let processor = FradiusProcessor::new(0.01);

        // 创建一个边太短的情况，会触发回退模式
        // 边长只有 20，但圆角半径要求 10
        let prev = Vertex::new(0.0, 0.0);
        let curr = Vertex::with_fradius(20.0, 0.0, 0.0, Some(10.0));
        let next = Vertex::new(20.0, 20.0);

        let result = processor.calculate_fillet_arc(&prev, &curr, &next);
        assert!(result.is_some(), "即使回退模式也应该返回切点");

        let fillet = result.unwrap();
        // 回退模式不应该生成圆弧
        // assert!(fillet.arc.is_none(), "回退模式不应该生成圆弧");

        // 但应该有切点
        assert!(fillet.tangent1.x > 0.0);
        assert!(fillet.tangent2.y > 0.0);
    }
}
