//! 圆弧信息定义

use glam::Vec2;
use serde::{Deserialize, Serialize};

/// 圆弧信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArcInfo {
    /// 圆心
    pub center: Vec2,
    /// 半径
    pub radius: f32,
    /// 起点
    pub start_point: Vec2,
    /// 终点
    pub end_point: Vec2,
    /// 起始角度
    pub start_angle: f32,
    /// 扫掠角（sweep angle）
    /// 正值：逆时针，负值：顺时针（数学坐标系）
    pub sweep_angle: f32,
    /// SVG large-arc-flag
    pub large_arc: bool,
    /// SVG sweep-flag（数学坐标系）
    pub sweep_flag: bool,
}

impl ArcInfo {
    /// 创建新的圆弧信息
    pub fn new(
        center: Vec2,
        radius: f32,
        start_point: Vec2,
        end_point: Vec2,
        start_angle: f32,
        sweep_angle: f32,
    ) -> Self {
        let large_arc = sweep_angle.abs() > std::f32::consts::PI;
        let sweep_flag = sweep_angle > 0.0;

        Self {
            center,
            radius,
            start_point,
            end_point,
            start_angle,
            sweep_angle,
            large_arc,
            sweep_flag,
        }
    }

    /// 转换为 SVG 路径字符串（不含起点）
    pub fn to_svg_path(&self) -> String {
        let large_arc_flag = if self.large_arc { 1 } else { 0 };
        let sweep_flag = if self.sweep_flag { 1 } else { 0 };
        format!(
            "A {},{} 0 {},{} {:.2},{:.2}",
            self.radius,
            self.radius,
            large_arc_flag,
            sweep_flag,
            self.end_point.x,
            self.end_point.y
        )
    }

    /// 验证圆弧半径是否正确
    pub fn validate_radius(&self, tolerance: f32) -> Result<(), String> {
        let r_start = self.start_point.distance(self.center);
        let r_end = self.end_point.distance(self.center);

        let error_start = (r_start - self.radius).abs();
        let error_end = (r_end - self.radius).abs();

        if error_start > tolerance {
            return Err(format!(
                "起点半径误差过大: 期望={:.2}, 实际={:.2}, 误差={:.2}",
                self.radius, r_start, error_start
            ));
        }

        if error_end > tolerance {
            return Err(format!(
                "终点半径误差过大: 期望={:.2}, 实际={:.2}, 误差={:.2}",
                self.radius, r_end, error_end
            ));
        }

        Ok(())
    }

    /// 获取扫掠角的度数表示
    pub fn sweep_degrees(&self) -> f32 {
        self.sweep_angle.to_degrees()
    }

    /// 获取方向描述
    pub fn direction_str(&self) -> &'static str {
        if self.sweep_angle > 0.0 {
            "逆时针↻"
        } else {
            "顺时针↺"
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use approx::assert_relative_eq;

    #[test]
    fn test_arc_creation() {
        let center = Vec2::new(0.0, 0.0);
        let start = Vec2::new(10.0, 0.0);
        let end = Vec2::new(0.0, 10.0);
        let start_angle = 0.0;
        let sweep_angle = std::f32::consts::FRAC_PI_2; // 90度

        let arc = ArcInfo::new(center, 10.0, start, end, start_angle, sweep_angle);

        assert_eq!(arc.radius, 10.0);
        assert!(!arc.large_arc);
        assert!(arc.sweep_flag);
        assert_relative_eq!(arc.sweep_degrees(), 90.0, epsilon = 0.01);
    }

    #[test]
    fn test_arc_validation() {
        let center = Vec2::new(0.0, 0.0);
        let start = Vec2::new(10.0, 0.0);
        let end = Vec2::new(0.0, 10.0);

        let arc = ArcInfo::new(center, 10.0, start, end, 0.0, std::f32::consts::FRAC_PI_2);
        assert!(arc.validate_radius(0.1).is_ok());

        // 错误的半径
        let bad_arc = ArcInfo::new(center, 5.0, start, end, 0.0, std::f32::consts::FRAC_PI_2);
        assert!(bad_arc.validate_radius(0.1).is_err());
    }
}

