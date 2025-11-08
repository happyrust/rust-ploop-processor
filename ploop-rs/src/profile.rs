//! Profile 模块 - 2D 轮廓表示
//!
//! 基于 DLL 的 extractProfileFromElement 算法设计

use glam::Vec2;
use serde::{Deserialize, Serialize};

/// Profile 中的一个段（Span）
/// 表示从起点到终点的直线或圆弧
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProfileSpan {
    /// 起点
    pub start: Vec2,
    /// 终点
    pub end: Vec2,
    /// 凸度值（Bulge）
    /// - bulge = 0.0: 直线段
    /// - bulge > 0.0: 圆弧段（顺时针方向）
    /// - bulge < 0.0: 圆弧段（逆时针方向）
    /// - 公式：bulge = tan(span_angle / 4)
    pub bulge: f64,
}

impl ProfileSpan {
    /// 创建新的段
    pub fn new(start: Vec2, end: Vec2, bulge: f64) -> Self {
        Self { start, end, bulge }
    }

    /// 计算段的长度
    pub fn length(&self) -> f32 {
        self.start.distance(self.end)
    }

    /// 是否为直线段
    pub fn is_straight(&self) -> bool {
        self.bulge.abs() < 1e-9
    }

    /// 是否为圆弧段
    pub fn is_arc(&self) -> bool {
        !self.is_straight()
    }
}

/// 2D Profile（轮廓）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Profile2D {
    /// 所有的段
    pub spans: Vec<ProfileSpan>,
    /// 质心（几何中心）
    pub centroid: Vec2,
    /// 是否为顺时针方向
    pub is_clockwise: bool,
    /// 是否已闭合
    pub is_closed: bool,
}

impl Profile2D {
    /// 创建新的 Profile
    pub fn new(centroid: Vec2, is_clockwise: bool) -> Self {
        Self {
            spans: Vec::new(),
            centroid,
            is_clockwise,
            is_closed: false,
        }
    }

    /// 添加段
    pub fn add_span(&mut self, start: Vec2, end: Vec2, bulge: f64) {
        self.spans.push(ProfileSpan::new(start, end, bulge));
    }

    /// 闭合 Profile
    pub fn close(&mut self, closing_bulge: f64) {
        if let (Some(first), Some(last)) = (self.spans.first(), self.spans.last()) {
            // 如果首尾点不重合，添加闭合段
            if first.start.distance(last.end) > 1e-6 {
                self.spans
                    .push(ProfileSpan::new(last.end, first.start, closing_bulge));
            }
        }
        self.is_closed = true;
    }

    /// 计算 Profile 的面积（使用 Shoelace 公式）
    pub fn area(&self) -> f64 {
        let mut area = 0.0;
        for span in &self.spans {
            area += (span.end.x as f64 * span.start.y as f64
                - span.start.x as f64 * span.end.y as f64)
                / 2.0;
        }
        area.abs()
    }

    /// 获取所有点
    pub fn get_points(&self) -> Vec<Vec2> {
        let mut points = Vec::new();
        for span in &self.spans {
            points.push(span.start);
        }
        points
    }

    /// 移动 Profile（平移）
    pub fn move_by(&mut self, offset: Vec2) {
        for span in &mut self.spans {
            span.start += offset;
            span.end += offset;
        }
        self.centroid += offset;
    }
}

/// Profile 构建器
pub struct ProfileBuilder {
    points: Vec<Vec2>,
    bulges: Vec<f64>,
    centroid: Vec2,
    is_clockwise: bool,
    tolerance: f32,
}

impl ProfileBuilder {
    /// 创建新的构建器
    pub fn new(tolerance: f32) -> Self {
        Self {
            points: Vec::new(),
            bulges: Vec::new(),
            centroid: Vec2::ZERO,
            is_clockwise: true,
            tolerance,
        }
    }

    /// 添加点和凸度值
    pub fn add_point(&mut self, point: Vec2, bulge: f64) {
        self.points.push(point);
        self.bulges.push(bulge);
    }

    /// 设置质心
    pub fn set_centroid(&mut self, centroid: Vec2) {
        self.centroid = centroid;
    }

    /// 设置环绕方向
    pub fn set_winding(&mut self, is_clockwise: bool) {
        self.is_clockwise = is_clockwise;
    }

    /// 构建 Profile
    pub fn build(self) -> Option<Profile2D> {
        if self.points.len() < 3 {
            return None;
        }

        let mut profile = Profile2D::new(self.centroid, self.is_clockwise);

        // 根据方向决定遍历顺序
        let (start, end, step): (usize, usize, isize) = if self.is_clockwise {
            (0, self.points.len(), 1)
        } else {
            (self.points.len() - 1, 0, -1)
        };

        let mut prev_point = if self.is_clockwise {
            self.points[0]
        } else {
            self.points[self.points.len() - 1]
        };

        let mut current_idx = start;
        loop {
            if current_idx == end {
                break;
            }

            let _next_idx = if step > 0 {
                (current_idx + 1) % self.points.len()
            } else {
                if current_idx == 0 {
                    self.points.len() - 1
                } else {
                    current_idx - 1
                }
            };

            let current_point = self.points[current_idx];
            let bulge = if current_idx > 0 {
                self.bulges[current_idx - 1]
            } else {
                self.bulges[self.bulges.len() - 1]
            };

            // 只添加距离足够的点
            if prev_point.distance(current_point) > self.tolerance {
                profile.add_span(prev_point, current_point, bulge);
                prev_point = current_point;
            }

            if step > 0 {
                current_idx += 1;
                if current_idx >= end {
                    break;
                }
            } else {
                if current_idx == 0 {
                    break;
                }
                current_idx = (current_idx as isize - 1) as usize;
            }
        }

        // 闭合 Profile
        let closing_bulge = if self.is_clockwise {
            self.bulges[self.bulges.len() - 1]
        } else {
            self.bulges[0]
        };
        profile.close(closing_bulge);

        Some(profile)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use approx::assert_relative_eq;

    #[test]
    fn test_profile_span_creation() {
        let span = ProfileSpan::new(Vec2::new(0.0, 0.0), Vec2::new(10.0, 0.0), 0.0);
        assert_relative_eq!(span.length(), 10.0);
        assert!(span.is_straight());
    }

    #[test]
    fn test_profile_span_arc() {
        let span = ProfileSpan::new(Vec2::new(0.0, 0.0), Vec2::new(10.0, 0.0), 1.0);
        assert!(span.is_arc());
    }

    #[test]
    fn test_profile_area() {
        let mut profile = Profile2D::new(Vec2::ZERO, true);
        profile.add_span(Vec2::new(0.0, 0.0), Vec2::new(10.0, 0.0), 0.0);
        profile.add_span(Vec2::new(10.0, 0.0), Vec2::new(10.0, 10.0), 0.0);
        profile.add_span(Vec2::new(10.0, 10.0), Vec2::new(0.0, 10.0), 0.0);
        profile.add_span(Vec2::new(0.0, 10.0), Vec2::new(0.0, 0.0), 0.0);

        let area = profile.area();
        assert_relative_eq!(area, 100.0, epsilon = 0.01);
    }

    #[test]
    fn test_profile_builder() {
        let mut builder = ProfileBuilder::new(0.01);
        builder.add_point(Vec2::new(0.0, 0.0), 0.0);
        builder.add_point(Vec2::new(10.0, 0.0), 0.0);
        builder.add_point(Vec2::new(10.0, 10.0), 0.0);
        builder.add_point(Vec2::new(0.0, 10.0), 0.0);
        builder.set_centroid(Vec2::new(5.0, 5.0));
        builder.set_winding(true);

        let profile = builder.build();
        assert!(profile.is_some());
        let profile = profile.unwrap();
        assert!(profile.is_clockwise);
        assert!(profile.is_closed);
    }
}
