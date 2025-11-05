//! PLOOP Processor - Rust Implementation
//! 
//! 支持 FRADIUS 圆角处理和 Set2d 自相交检测

pub mod vertex;
pub mod arc;
pub mod fradius;
pub mod intersection;
pub mod processor;
pub mod svg;
pub mod set2d;

pub use vertex::Vertex;
pub use arc::ArcInfo;
pub use fradius::FradiusProcessor;
pub use intersection::IntersectionDetector;
pub use processor::PloopProcessor;
pub use svg::{SvgGenerator, AnnotatedSvgGenerator};
pub use set2d::{
    ClassifiedIntersection, EndpointContact, EndpointPosition, IntersectionCategory,
    OverlapSegment, Set2dStage1, Set2dStage1Report,
};

/// 默认容差值
pub const DEFAULT_TOLERANCE: f32 = 0.01;

/// 角度归一化到 [-π, π]
pub fn normalize_angle(mut angle: f32) -> f32 {
    use std::f32::consts::PI;
    while angle > PI {
        angle -= 2.0 * PI;
    }
    while angle < -PI {
        angle += 2.0 * PI;
    }
    angle
}

#[cfg(test)]
mod tests {
    use super::*;
    use approx::assert_relative_eq;
    use std::f32::consts::PI;

    #[test]
    fn test_normalize_angle() {
        assert_relative_eq!(normalize_angle(0.0), 0.0);
        assert_relative_eq!(normalize_angle(PI), PI);
        assert_relative_eq!(normalize_angle(-PI), -PI);
        assert_relative_eq!(normalize_angle(2.0 * PI), 0.0, epsilon = 0.0001);
        assert_relative_eq!(normalize_angle(3.0 * PI), PI, epsilon = 0.0001);
    }
}
