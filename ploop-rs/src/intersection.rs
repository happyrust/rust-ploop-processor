//! 自相交检测

use glam::Vec2;

/// 自相交检测器
#[derive(Debug, Clone)]
pub struct IntersectionDetector {
    /// 容差
    pub tolerance: f32,
}

/// 交点信息
#[derive(Debug, Clone)]
pub struct Intersection {
    /// 边1的索引
    pub edge1: usize,
    /// 边2的索引
    pub edge2: usize,
    /// 交点坐标
    pub point: Vec2,
}

impl IntersectionDetector {
    /// 创建新的检测器
    pub fn new(tolerance: f32) -> Self {
        Self { tolerance }
    }

    /// 检测两条线段是否相交
    /// 
    /// # Arguments
    /// 
    /// * `p1`, `p2` - 线段1的两个端点
    /// * `p3`, `p4` - 线段2的两个端点
    /// 
    /// # Returns
    /// 
    /// 返回交点坐标或 `None`
    pub fn line_segments_intersect(
        &self,
        p1: Vec2,
        p2: Vec2,
        p3: Vec2,
        p4: Vec2,
    ) -> Option<Vec2> {
        let d1 = p2 - p1;
        let d2 = p4 - p3;

        let cross = d1.perp_dot(d2);

        // 平行或共线
        if cross.abs() < self.tolerance {
            return None;
        }

        let t1 = (p3 - p1).perp_dot(d2) / cross;
        let t2 = (p3 - p1).perp_dot(d1) / cross;

        // 检查是否在线段范围内
        if (0.0..=1.0).contains(&t1) && (0.0..=1.0).contains(&t2) {
            Some(p1 + d1 * t1)
        } else {
            None
        }
    }

    /// 检测所有边的相交情况
    /// 
    /// # Arguments
    /// 
    /// * `edges` - 边的列表，每条边由两个点表示
    /// 
    /// # Returns
    /// 
    /// 返回所有交点的列表
    pub fn detect_intersections(&self, edges: &[(Vec2, Vec2)]) -> Vec<Intersection> {
        let mut intersections = Vec::new();
        let n = edges.len();

        for i in 0..n {
            for j in (i + 2)..n {
                // 跳过相邻边
                if j == (i + 1) % n || i == (j + 1) % n {
                    continue;
                }

                let (p1, p2) = edges[i];
                let (p3, p4) = edges[j];

                if let Some(point) = self.line_segments_intersect(p1, p2, p3, p4) {
                    intersections.push(Intersection {
                        edge1: i,
                        edge2: j,
                        point,
                    });
                }
            }
        }

        intersections
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_line_intersection() {
        let detector = IntersectionDetector::new(0.01);

        // 相交的两条线段
        let p1 = Vec2::new(0.0, 0.0);
        let p2 = Vec2::new(10.0, 10.0);
        let p3 = Vec2::new(0.0, 10.0);
        let p4 = Vec2::new(10.0, 0.0);

        let result = detector.line_segments_intersect(p1, p2, p3, p4);
        assert!(result.is_some());

        let intersection = result.unwrap();
        assert!((intersection.x - 5.0).abs() < 0.1);
        assert!((intersection.y - 5.0).abs() < 0.1);
    }

    #[test]
    fn test_parallel_lines() {
        let detector = IntersectionDetector::new(0.01);

        // 平行线段
        let p1 = Vec2::new(0.0, 0.0);
        let p2 = Vec2::new(10.0, 0.0);
        let p3 = Vec2::new(0.0, 5.0);
        let p4 = Vec2::new(10.0, 5.0);

        let result = detector.line_segments_intersect(p1, p2, p3, p4);
        assert!(result.is_none());
    }

    #[test]
    fn test_non_intersecting_lines() {
        let detector = IntersectionDetector::new(0.01);

        // 不相交的线段
        let p1 = Vec2::new(0.0, 0.0);
        let p2 = Vec2::new(5.0, 0.0);
        let p3 = Vec2::new(10.0, 0.0);
        let p4 = Vec2::new(15.0, 0.0);

        let result = detector.line_segments_intersect(p1, p2, p3, p4);
        assert!(result.is_none());
    }
}
