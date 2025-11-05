//! Set2d 第一阶段：交点分类与共线检测

use crate::{intersection::IntersectionDetector, vertex::Vertex};
use glam::Vec2;

/// 交点分类
#[derive(Debug, Clone, PartialEq)]
pub enum IntersectionCategory {
    /// 真正的内部相交（两条边都在非端点处相交）
    ProperCrossing { point: Vec2 },
    /// 端点接触（至少一条边在端点命中）
    EndpointTouch(EndpointContact),
    /// 共线重叠（返回重叠区间）
    ColinearOverlap(OverlapSegment),
}

/// 端点位置
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EndpointPosition {
    Start,
    End,
}

/// 端点接触信息
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EndpointContact {
    pub point: Vec2,
    pub edge1_pos: Option<EndpointPosition>,
    pub edge2_pos: Option<EndpointPosition>,
}

/// 共线重叠区间
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OverlapSegment {
    pub start: Vec2,
    pub end: Vec2,
}

impl OverlapSegment {
    /// 重叠长度
    pub fn length(&self) -> f32 {
        (self.end - self.start).length()
    }
}

/// 分类后的交点记录
#[derive(Debug, Clone, PartialEq)]
pub struct ClassifiedIntersection {
    pub edge1: usize,
    pub edge2: usize,
    pub category: IntersectionCategory,
}

/// 阶段一分析结果
#[derive(Debug, Default)]
pub struct Set2dStage1Report {
    pub classifications: Vec<ClassifiedIntersection>,
}

impl Set2dStage1Report {
    pub fn len(&self) -> usize {
        self.classifications.len()
    }

    pub fn is_empty(&self) -> bool {
        self.classifications.is_empty()
    }

    pub fn colinear_overlaps(&self) -> impl Iterator<Item = &ClassifiedIntersection> {
        self.classifications
            .iter()
            .filter(|c| matches!(c.category, IntersectionCategory::ColinearOverlap(_)))
    }
}

/// Set2d 第一阶段执行器
#[derive(Debug)]
pub struct Set2dStage1 {
    tolerance: f32,
    detector: IntersectionDetector,
}

impl Set2dStage1 {
    /// 创建执行器
    pub fn new(tolerance: f32) -> Self {
        Self {
            tolerance,
            detector: IntersectionDetector::new(tolerance),
        }
    }

    /// 读取当前容差
    pub fn tolerance(&self) -> f32 {
        self.tolerance
    }

    /// 对闭合多边形顶点执行分析
    pub fn analyze_vertices(&self, vertices: &[Vertex]) -> Set2dStage1Report {
        if vertices.len() < 2 {
            return Set2dStage1Report::default();
        }

        let mut edges = Vec::with_capacity(vertices.len());
        for window in vertices.iter().zip(vertices.iter().cycle().skip(1)).take(vertices.len()) {
            let (curr, next) = window;
            edges.push((curr.to_vec2(), next.to_vec2()));
        }

        self.analyze_internal(&edges, true)
    }

    /// 直接对边列表执行分析
    pub fn analyze_segments(&self, edges: &[(Vec2, Vec2)]) -> Set2dStage1Report {
        if edges.len() < 2 {
            return Set2dStage1Report::default();
        }
        self.analyze_internal(edges, false)
    }

    fn analyze_internal(&self, edges: &[(Vec2, Vec2)], is_closed: bool) -> Set2dStage1Report {
        let mut classifications = Vec::new();
        let len = edges.len();

        for i in 0..len {
            for j in (i + 1)..len {
                if self.edges_are_adjacent(i, j, len, is_closed) {
                    if j == i + 1 || (is_closed && i == 0 && j == len - 1) {
                        if let Some(overlap) =
                            self.detect_colinear_overlap(edges[i], edges[j])
                        {
                            classifications.push(ClassifiedIntersection {
                                edge1: i,
                                edge2: j,
                                category: IntersectionCategory::ColinearOverlap(overlap),
                            });
                        }
                    }
                    continue;
                }

                if let Some(classified) = self.classify_pair(i, j, edges[i], edges[j]) {
                    classifications.push(classified);
                }
            }
        }

        Set2dStage1Report { classifications }
    }

    fn edges_are_adjacent(&self, i: usize, j: usize, len: usize, is_closed: bool) -> bool {
        if !is_closed {
            return false;
        }
        if j == i + 1 {
            return true;
        }
        i == 0 && j == len - 1
    }

    fn classify_pair(
        &self,
        edge1_idx: usize,
        edge2_idx: usize,
        edge1: (Vec2, Vec2),
        edge2: (Vec2, Vec2),
    ) -> Option<ClassifiedIntersection> {
        let (p1, p2) = edge1;
        let (p3, p4) = edge2;

        let d1 = p2 - p1;
        let d2 = p4 - p3;
        let cross = d1.perp_dot(d2);

        if cross.abs() <= self.tolerance {
            if (p3 - p1).perp_dot(d1).abs() > self.tolerance {
                // 平行但不在同一条线上
                return None;
            }

            if let Some(overlap) = self.detect_colinear_overlap(edge1, edge2) {
                return Some(ClassifiedIntersection {
                    edge1: edge1_idx,
                    edge2: edge2_idx,
                    category: IntersectionCategory::ColinearOverlap(overlap),
                });
            }

            if let Some(point) = self.detect_colinear_touch(edge1, edge2) {
                let contact = EndpointContact {
                    point,
                    edge1_pos: self.identify_endpoint(point, p1, p2),
                    edge2_pos: self.identify_endpoint(point, p3, p4),
                };
                return Some(ClassifiedIntersection {
                    edge1: edge1_idx,
                    edge2: edge2_idx,
                    category: IntersectionCategory::EndpointTouch(contact),
                });
            }

            return None;
        }

        self.detector
            .line_segments_intersect(p1, p2, p3, p4)
            .map(|point| {
                let edge1_pos = self.identify_endpoint(point, p1, p2);
                let edge2_pos = self.identify_endpoint(point, p3, p4);

                if edge1_pos.is_some() || edge2_pos.is_some() {
                    ClassifiedIntersection {
                        edge1: edge1_idx,
                        edge2: edge2_idx,
                        category: IntersectionCategory::EndpointTouch(EndpointContact {
                            point,
                            edge1_pos,
                            edge2_pos,
                        }),
                    }
                } else {
                    ClassifiedIntersection {
                        edge1: edge1_idx,
                        edge2: edge2_idx,
                        category: IntersectionCategory::ProperCrossing { point },
                    }
                }
            })
    }

    fn identify_endpoint(
        &self,
        point: Vec2,
        start: Vec2,
        end: Vec2,
    ) -> Option<EndpointPosition> {
        if point.distance(start) <= self.tolerance {
            Some(EndpointPosition::Start)
        } else if point.distance(end) <= self.tolerance {
            Some(EndpointPosition::End)
        } else {
            None
        }
    }

    fn detect_colinear_overlap(
        &self,
        edge1: (Vec2, Vec2),
        edge2: (Vec2, Vec2),
    ) -> Option<OverlapSegment> {
        let (p1, p2) = edge1;
        let (p3, p4) = edge2;
        let d1 = p2 - p1;
        let d2 = p4 - p3;

        let len1 = d1.length();
        let len2 = d2.length();
        if len1 <= self.tolerance || len2 <= self.tolerance {
            return None;
        }

        if d1.perp_dot(d2).abs() > self.tolerance {
            return None;
        }

        if (p3 - p1).perp_dot(d1).abs() > self.tolerance {
            return None;
        }

        let dir = d1 / len1;
        let mut range1 = (0.0, len1);
        let mut range2 = ((p3 - p1).dot(dir), (p4 - p1).dot(dir));

        if range2.0 > range2.1 {
            range2 = (range2.1, range2.0);
        }
        if range1.0 > range1.1 {
            range1 = (range1.1, range1.0);
        }

        let overlap_start = range1.0.max(range2.0);
        let overlap_end = range1.1.min(range2.1);

        if overlap_end - overlap_start > self.tolerance {
            let start = p1 + dir * overlap_start;
            let end = p1 + dir * overlap_end;
            Some(OverlapSegment { start, end })
        } else {
            None
        }
    }

    fn detect_colinear_touch(
        &self,
        edge1: (Vec2, Vec2),
        edge2: (Vec2, Vec2),
    ) -> Option<Vec2> {
        let (p1, p2) = edge1;
        let (p3, p4) = edge2;

        for &candidate in &[p1, p2, p3, p4] {
            if self.point_on_segment(candidate, edge1)
                && self.point_on_segment(candidate, edge2)
            {
                return Some(candidate);
            }
        }

        None
    }

    fn point_on_segment(&self, point: Vec2, edge: (Vec2, Vec2)) -> bool {
        let (start, end) = edge;

        let min_x = start.x.min(end.x) - self.tolerance;
        let max_x = start.x.max(end.x) + self.tolerance;
        let min_y = start.y.min(end.y) - self.tolerance;
        let max_y = start.y.max(end.y) + self.tolerance;

        point.x >= min_x
            && point.x <= max_x
            && point.y >= min_y
            && point.y <= max_y
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vec2(x: f32, y: f32) -> Vec2 {
        Vec2::new(x, y)
    }

    #[test]
    fn detects_proper_crossing() {
        let stage = Set2dStage1::new(1e-3);
        let edges = [
            (vec2(0.0, 0.0), vec2(5.0, 5.0)),
            (vec2(0.0, 5.0), vec2(5.0, 0.0)),
        ];

        let report = stage.analyze_segments(&edges);
        assert_eq!(report.len(), 1);
        let entry = &report.classifications[0];
        assert!(matches!(
            entry.category,
            IntersectionCategory::ProperCrossing { .. }
        ));
    }

    #[test]
    fn detects_endpoint_touch() {
        let stage = Set2dStage1::new(1e-3);
        let edges = [
            (vec2(0.0, 0.0), vec2(2.0, 0.0)),
            (vec2(2.0, 0.0), vec2(2.0, 3.0)),
        ];

        let report = stage.analyze_segments(&edges);
        assert_eq!(report.len(), 1);
        let entry = &report.classifications[0];
        match &entry.category {
            IntersectionCategory::EndpointTouch(contact) => {
                assert!(contact.edge1_pos.is_some());
                assert!(contact.edge2_pos.is_some());
            }
            _ => panic!("expected endpoint touch"),
        }
    }

    #[test]
    fn detects_colinear_overlap() {
        let stage = Set2dStage1::new(1e-3);
        let edges = [
            (vec2(0.0, 0.0), vec2(6.0, 0.0)),
            (vec2(2.0, 0.0), vec2(8.0, 0.0)),
        ];

        let report = stage.analyze_segments(&edges);
        assert_eq!(report.len(), 1);
        let entry = &report.classifications[0];
        match &entry.category {
            IntersectionCategory::ColinearOverlap(overlap) => {
                assert!(overlap.length() > 0.0);
                assert!((overlap.start.x - 2.0).abs() < 1e-3);
                assert!((overlap.end.x - 6.0).abs() < 1e-3);
            }
            _ => panic!("expected colinear overlap"),
        }
    }

    #[test]
    fn detects_consecutive_overlap_in_closed_loop() {
        let stage = Set2dStage1::new(1e-3);
        let vertices = vec![
            Vertex::new(0.0, 0.0),
            Vertex::new(4.0, 0.0),
            Vertex::new(2.0, 0.0),
            Vertex::new(2.0, 4.0),
        ];

        let report = stage.analyze_vertices(&vertices);
        let mut overlaps = report.colinear_overlaps();
        let overlap_entry = overlaps.next().expect("missing colinear overlap");
        assert!(overlaps.next().is_none(), "expected single overlap record");

        if let IntersectionCategory::ColinearOverlap(overlap) = &overlap_entry.category {
            assert!((overlap.start.x - 2.0).abs() < 1e-3);
            assert!((overlap.end.x - 4.0).abs() < 1e-3);
        } else {
            panic!("expected colinear overlap");
        }
    }
}
