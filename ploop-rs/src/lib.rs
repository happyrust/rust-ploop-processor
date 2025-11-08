//! PLOOP Processor - Rust Implementation
//!
//! 支持 FRADIUS 圆角处理和 Set2d 自相交检测

pub mod arc;
pub mod dblist;
pub mod fradius;
pub mod intersection;
pub mod processor;
pub mod profile;
pub mod set2d;
pub mod set2d_repair;
pub mod svg;
pub mod vertex;

pub use arc::ArcInfo;
pub use dblist::{Framework, Orientation, Panel, PanelLoop, PanelVertex};
pub use fradius::{FallbackReason, FilletResult, FilletTelemetry, FradiusProcessor};
pub use intersection::IntersectionDetector;
pub use processor::{FradiusReport, PloopProcessor};
pub use profile::{Profile2D, ProfileBuilder, ProfileSpan};
pub use set2d::{
    ClassifiedIntersection, EndpointContact, EndpointPosition, IntersectionCategory,
    OverlapSegment, Set2dStage1, Set2dStage1Report,
};
pub use set2d_repair::{IntersectionType, RepairError, RepairResult, RepairStrategy, Set2dRepair};
pub use svg::{AnnotatedSvgGenerator, SvgGenerator};
pub use vertex::Vertex;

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
