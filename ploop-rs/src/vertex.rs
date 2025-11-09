//! 顶点定义

use glam::Vec2;
use serde::{Deserialize, Serialize};

/// 顶点
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Vertex {
    pub x: f32,
    pub y: f32,
    #[serde(default)]
    pub z: f32,
    #[serde(default)]
    pub fradius: Option<f32>,
}

impl Vertex {
    /// 创建新顶点
    pub fn new(x: f32, y: f32) -> Self {
        Self {
            x,
            y,
            z: 0.0,
            fradius: None,
        }
    }

    /// 创建带 FRADIUS 的顶点
    pub fn with_fradius(x: f32, y: f32, z: f32, fradius: Option<f32>) -> Self {
        let fradius = fradius.filter(|&r| r > 0.0);
        Self { x, y, z, fradius }
    }

    /// 是否有有效的 FRADIUS
    pub fn has_fradius(&self) -> bool {
        self.fradius.map_or(false, |r| r > 0.0)
    }

    /// 转换为 Vec2
    pub fn to_vec2(&self) -> Vec2 {
        Vec2::new(self.x, self.y)
    }

    /// 计算到另一个顶点的距离
    pub fn distance_to(&self, other: &Vertex) -> f32 {
        let dx = self.x - other.x;
        let dy = self.y - other.y;
        (dx * dx + dy * dy).sqrt()
    }

    /// 计算到 Vec2 的距离
    pub fn distance_to_vec2(&self, other: &Vec2) -> f32 {
        let dx = self.x - other.x;
        let dy = self.y - other.y;
        (dx * dx + dy * dy).sqrt()
    }
}

impl From<(f32, f32)> for Vertex {
    fn from((x, y): (f32, f32)) -> Self {
        Self::new(x, y)
    }
}

impl From<(f32, f32, f32)> for Vertex {
    fn from((x, y, z): (f32, f32, f32)) -> Self {
        Self {
            x,
            y,
            z,
            fradius: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_vertex_creation() {
        let v = Vertex::new(1.0, 2.0);
        assert_eq!(v.x, 1.0);
        assert_eq!(v.y, 2.0);
        assert_eq!(v.z, 0.0);
        assert!(!v.has_fradius());
    }

    #[test]
    fn test_vertex_with_fradius() {
        let v = Vertex::with_fradius(1.0, 2.0, 0.0, Some(5.0));
        assert!(v.has_fradius());
        assert_eq!(v.fradius, Some(5.0));

        // 负值应该被过滤
        let v2 = Vertex::with_fradius(1.0, 2.0, 0.0, Some(-5.0));
        assert!(!v2.has_fradius());
        assert_eq!(v2.fradius, None);
    }

    #[test]
    fn test_distance() {
        let v1 = Vertex::new(0.0, 0.0);
        let v2 = Vertex::new(3.0, 4.0);
        assert_eq!(v1.distance_to(&v2), 5.0);
    }
}
