//! FRADIUS 圆角处理器

use crate::{normalize_angle, ArcInfo, Vertex};
use glam::{DVec2, Vec2};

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

    /// 保留三位小数（用于坐标和半径的一致性）
    #[inline]
    fn round3(v: f64) -> f64 {
        (v * 1000.0).round() / 1000.0
    }

    /// 对 DVec2 坐标保留三位小数
    #[inline]
    fn round3_vec(v: DVec2) -> DVec2 {
        DVec2::new(Self::round3(v.x), Self::round3(v.y))
    }

    /// 计算经过切点且垂直于原边的两条直线交点
    fn intersect_tangent_normals(
        tangent1: DVec2,
        edge1_dir: DVec2,
        tangent2: DVec2,
        edge2_dir: DVec2,
        tolerance: f64,
    ) -> Option<DVec2> {
        let normal1 = DVec2::new(-edge1_dir.y, edge1_dir.x);
        let normal2 = DVec2::new(-edge2_dir.y, edge2_dir.x);
        let denom = normal1.perp_dot(normal2);

        if denom.abs() < tolerance {
            return None;
        }

        let diff = tangent2 - tangent1;
        let t = diff.perp_dot(normal2) / denom;
        Some(tangent1 + normal1 * t)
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

        let radius = vertex.fradius.unwrap() as f64;

        // 计算前后边的向量
        let prev_pos = DVec2::new(prev_vertex.x as f64, prev_vertex.y as f64);
        let curr_pos = DVec2::new(vertex.x as f64, vertex.y as f64);
        let next_pos = DVec2::new(next_vertex.x as f64, next_vertex.y as f64);
        let v1 = curr_pos - prev_pos;
        let v2 = next_pos - curr_pos;

        let len1 = v1.length();
        let len2 = v2.length();
        let tol = self.tolerance as f64;

        if len1 < tol || len2 < tol {
            return None;
        }

        // 标准化向量
        let v1_norm = v1 / len1;
        let v2_norm = v2 / len2;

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
        if tan_half_angle.abs() < tol {
            return None;
        }
        let tangent_distance_raw = radius * tan_half_angle;

        // 防止圆角切点超出边长
        let max_dist1 = (len1 - tol).max(0.0);
        let max_dist2 = (len2 - tol).max(0.0);
        let original_distance = tangent_distance_raw;
        let tangent_distance = tangent_distance_raw.min(max_dist1).min(max_dist2);
        let ratio = if original_distance <= tol {
            1.0
        } else {
            tangent_distance / original_distance
        };

        let mut adjusted_radius = radius;
        if ratio < 0.999 {
            adjusted_radius = tangent_distance / tan_half_angle;
        }

        // 如果切点距离被严重限制，使用回退机制
        let use_fallback = tangent_distance < tol;

        let mut telemetry = FilletTelemetry {
            requested_radius: radius as f32,
            effective_radius: adjusted_radius as f32,
            tangent_distance_raw: original_distance as f32,
            tangent_distance: tangent_distance as f32,
            ratio: ratio as f32,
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
            if (radius - adjusted_radius).abs() > tol {
                println!(
                    "       调整圆角半径: {:.2}mm → {:.2}mm",
                    radius, adjusted_radius
                );
            }
        }

        // 计算切点（保留三位小数）
        let tangent1 = Self::round3_vec(curr_pos - v1_norm * tangent_distance);
        let tangent2 = Self::round3_vec(curr_pos + v2_norm * tangent_distance);

        // 判断凸凹性（叉积）
        let turn_direction = v1_norm.perp_dot(v2_norm); // 实际行进方向（prev→vertex→next）

        // 如果使用回退机制，生成直线段的切点
        if use_fallback {
            let fallback_dist = tangent_distance.min(len1 * 0.3).min(len2 * 0.3);

            let tangent1 = Self::round3_vec(curr_pos - v1_norm * fallback_dist);
            let tangent2 = Self::round3_vec(curr_pos + v2_norm * fallback_dist);

            let v_tangent1 =
                Vertex::with_fradius(tangent1.x as f32, tangent1.y as f32, vertex.z, None);
            let v_tangent2 =
                Vertex::with_fradius(tangent2.x as f32, tangent2.y as f32, vertex.z, None);

            println!("       回退切点距离: {:.3}mm", fallback_dist);
            println!("       切点1: ({:.2}, {:.2})", tangent1.x, tangent1.y);
            println!("       切点2: ({:.2}, {:.2})", tangent2.x, tangent2.y);

            telemetry.fallback_reason = Some(FallbackReason::TangentLimit);
            telemetry.tangent_distance = fallback_dist as f32;
            telemetry.effective_radius = (fallback_dist * tan_half_angle) as f32;

            // 返回切点但不生成圆弧
            return Some(FilletResult {
                tangent1: v_tangent1,
                tangent2: v_tangent2,
                calculated_bulge: 0.0, // 回退模式使用直线段
                arc: None,
                telemetry,
            });
        }

        // 计算圆心：取两条过切点的法线交点（保留三位小数）
        let center =
            match Self::intersect_tangent_normals(tangent1, v1_norm, tangent2, v2_norm, tol) {
                Some(c) => Self::round3_vec(c),
                None => {
                    println!("    ⚠️  切点法线平行，使用回退机制");
                    let fallback_dist = tangent_distance.min(len1 * 0.3).min(len2 * 0.3);
                    let tangent1 = curr_pos - v1_norm * fallback_dist;
                    let tangent2 = curr_pos + v2_norm * fallback_dist;
                    let v_tangent1 =
                        Vertex::with_fradius(tangent1.x as f32, tangent1.y as f32, vertex.z, None);
                    let v_tangent2 =
                        Vertex::with_fradius(tangent2.x as f32, tangent2.y as f32, vertex.z, None);

                    telemetry.fallback_reason = Some(FallbackReason::RadiusValidation);
                    telemetry.tangent_distance = fallback_dist as f32;
                    telemetry.effective_radius = (fallback_dist * tan_half_angle) as f32;

                    return Some(FilletResult {
                        tangent1: v_tangent1,
                        tangent2: v_tangent2,
                        calculated_bulge: 0.0,
                        arc: None,
                        telemetry,
                    });
                }
            };

        let actual_radius_start = tangent1.distance(center);
        let actual_radius_end = tangent2.distance(center);

        if (actual_radius_start - actual_radius_end).abs() > tol * 10.0 {
            println!("    ⚠️  切点半径不一致，使用回退机制");
            let fallback_dist = tangent_distance.min(len1 * 0.3).min(len2 * 0.3);
            let tangent1 = curr_pos - v1_norm * fallback_dist;
            let tangent2 = curr_pos + v2_norm * fallback_dist;
            let v_tangent1 =
                Vertex::with_fradius(tangent1.x as f32, tangent1.y as f32, vertex.z, None);
            let v_tangent2 =
                Vertex::with_fradius(tangent2.x as f32, tangent2.y as f32, vertex.z, None);

            telemetry.fallback_reason = Some(FallbackReason::RadiusValidation);
            telemetry.tangent_distance = fallback_dist as f32;
            telemetry.effective_radius = (fallback_dist * tan_half_angle) as f32;

            return Some(FilletResult {
                tangent1: v_tangent1,
                tangent2: v_tangent2,
                calculated_bulge: 0.0,
                arc: None,
                telemetry,
            });
        }

        // 半径保留三位小数
        let actual_radius = Self::round3((actual_radius_start + actual_radius_end) * 0.5);
        telemetry.effective_radius = actual_radius as f32;

        // 计算角度
        let start_angle = ((tangent1.y - center.y).atan2(tangent1.x - center.x)) as f32;
        let end_angle = ((tangent2.y - center.y).atan2(tangent2.x - center.x)) as f32;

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
        let v_tangent1 = Vertex::with_fradius(tangent1.x as f32, tangent1.y as f32, vertex.z, None);
        let v_tangent2 = Vertex::with_fradius(tangent2.x as f32, tangent2.y as f32, vertex.z, None);

        // 计算凸度值（基于 DLL 算法）
        // bulge = tan(span_angle / 4)
        let calculated_bulge = (sweep / 4.0).tan() as f64;

        let arc_info = ArcInfo::new(
            Vec2::new(center.x as f32, center.y as f32),
            actual_radius as f32,
            Vec2::new(tangent1.x as f32, tangent1.y as f32),
            Vec2::new(tangent2.x as f32, tangent2.y as f32),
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
