//! Set2d 第二阶段：基础修复器骨架
//!
//! 当前实现聚焦于为简单的交叉自相交提供最小可用的修复策略：
//!  1. 基于 Stage1 分类结果挑选可修复的交叉记录
//!  2. 尝试移除触发交叉的边，保留交点较少的候选方案
//!  3. 返回修复后的顶点列表及所采用的策略
//!
//! 后续迭代将补充更复杂的修复策略（回退机制、全局重建等）

use crate::{
    set2d::{IntersectionCategory, Set2dStage1},
    vertex::Vertex,
};
use std::fmt;

/// Stage1 -> Stage2 统一的交点类型
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IntersectionType {
    Crossing,
    Overlap,
    TouchPoint,
    Degenerate,
}

/// 修复策略
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RepairStrategy {
    /// 无需修复
    NoOp,
    /// 移除指定边，以断开交叉
    RemoveEdge { edge_index: usize },
}

/// 修复结果
#[derive(Debug, Clone)]
pub struct RepairResult {
    pub repaired_vertices: Vec<Vertex>,
    pub removed_edges: Vec<usize>,
    pub added_vertices: Vec<Vertex>,
    pub repair_strategy: RepairStrategy,
}

impl RepairResult {
    fn unchanged(vertices: &[Vertex]) -> Self {
        Self {
            repaired_vertices: vertices.to_vec(),
            removed_edges: Vec::new(),
            added_vertices: Vec::new(),
            repair_strategy: RepairStrategy::NoOp,
        }
    }

    fn with_removal(vertices: Vec<Vertex>, removed_edge: usize, strategy: RepairStrategy) -> Self {
        Self {
            repaired_vertices: vertices,
            removed_edges: vec![removed_edge],
            added_vertices: Vec::new(),
            repair_strategy: strategy,
        }
    }
}

/// 修复失败原因
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RepairError {
    /// 顶点数量不足以构成闭合多边形
    InsufficientVertices,
    /// 没有找到可修复的交叉类型
    NoRepairableIntersections,
    /// 所有候选方案都无法减少交点数量
    NoImprovement,
}

impl fmt::Display for RepairError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RepairError::InsufficientVertices => write!(f, "顶点数量不足，无法执行自相交修复"),
            RepairError::NoRepairableIntersections => {
                write!(f, "未找到可自动修复的交叉记录")
            }
            RepairError::NoImprovement => write!(f, "候选修复方案未能减少自相交数量"),
        }
    }
}

impl std::error::Error for RepairError {}

/// Set2d 第二阶段修复器
#[derive(Debug)]
pub struct Set2dRepair {
    tolerance: f32,
    stage1: Set2dStage1,
}

impl Set2dRepair {
    /// 创建修复器
    pub fn new(tolerance: f32) -> Self {
        Self {
            tolerance,
            stage1: Set2dStage1::new(tolerance),
        }
    }

    /// 当前容差
    pub fn tolerance(&self) -> f32 {
        self.tolerance
    }

    /// 将 Stage1 分类映射为 Stage2 使用的简化类型
    pub fn analyze_intersection_type(&self, category: &IntersectionCategory) -> IntersectionType {
        match category {
            IntersectionCategory::ProperCrossing { .. } => IntersectionType::Crossing,
            IntersectionCategory::ColinearOverlap(_) => IntersectionType::Overlap,
            IntersectionCategory::EndpointTouch(_) => IntersectionType::TouchPoint,
        }
    }

    /// 对顶点列表执行基础修复策略
    ///
    /// 当前实现：当存在 ProperCrossing 时，尝试移除触发交叉的边，
    /// 选择交点数量最少的候选方案。如果所有方案均无改进，则返回 `NoImprovement`。
    pub fn repair_intersections(&self, vertices: &[Vertex]) -> Result<RepairResult, RepairError> {
        if vertices.len() < 4 {
            return Err(RepairError::InsufficientVertices);
        }

        let initial_report = self.stage1.analyze_vertices(vertices);

        if initial_report.is_empty() {
            return Ok(RepairResult::unchanged(vertices));
        }

        let initial_count = initial_report.len();
        let crossing = initial_report
            .classifications
            .iter()
            .find(|c| matches!(c.category, IntersectionCategory::ProperCrossing { .. }))
            .ok_or(RepairError::NoRepairableIntersections)?;

        let mut best: Option<(RepairResult, usize, f32)> = None;
        let candidate_edges = [crossing.edge1, crossing.edge2];

        for &edge_idx in &candidate_edges {
            if let Some(candidate) = self.evaluate_candidate(vertices, edge_idx) {
                let (repaired_vertices, report_len) = candidate;
                if report_len >= initial_count {
                    continue;
                }

                let edge_length = self.edge_length(vertices, edge_idx);
                let result = RepairResult::with_removal(
                    repaired_vertices,
                    edge_idx,
                    RepairStrategy::RemoveEdge {
                        edge_index: edge_idx,
                    },
                );

                match &best {
                    Some((_, best_len, best_edge_length)) => {
                        if report_len < *best_len
                            || (report_len == *best_len && edge_length < *best_edge_length)
                        {
                            best = Some((result, report_len, edge_length));
                        }
                    }
                    None => {
                        best = Some((result, report_len, edge_length));
                    }
                }
            }
        }

        match best {
            Some((result, _, _)) => Ok(result),
            None => Err(RepairError::NoImprovement),
        }
    }

    fn evaluate_candidate(
        &self,
        vertices: &[Vertex],
        edge_idx: usize,
    ) -> Option<(Vec<Vertex>, usize)> {
        if vertices.len() <= 3 || edge_idx >= vertices.len() {
            return None;
        }

        let remove_vertex_idx = (edge_idx + 1) % vertices.len();
        if vertices.len() - 1 < 3 {
            return None;
        }

        let mut candidate = Vec::with_capacity(vertices.len() - 1);
        for (idx, vertex) in vertices.iter().enumerate() {
            if idx == remove_vertex_idx {
                continue;
            }
            candidate.push(vertex.clone());
        }

        let report = self.stage1.analyze_vertices(&candidate);
        Some((candidate, report.len()))
    }

    fn edge_length(&self, vertices: &[Vertex], edge_idx: usize) -> f32 {
        let next = (edge_idx + 1) % vertices.len();
        vertices[edge_idx].distance_to(&vertices[next])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(x: f32, y: f32) -> Vertex {
        Vertex::new(x, y)
    }

    #[test]
    fn maps_intersection_category() {
        let repair = Set2dRepair::new(1e-3);
        let category = IntersectionCategory::ProperCrossing {
            point: glam::Vec2::new(0.0, 0.0),
        };
        assert_eq!(
            repair.analyze_intersection_type(&category),
            IntersectionType::Crossing
        );
    }

    #[test]
    fn noop_when_no_intersections() {
        let repair = Set2dRepair::new(1e-3);
        let vertices = vec![v(0.0, 0.0), v(4.0, 0.0), v(4.0, 3.0), v(0.0, 3.0)];

        let result = repair.repair_intersections(&vertices).unwrap();
        assert_eq!(result.repaired_vertices.len(), 4);
        assert!(result.removed_edges.is_empty());
        assert!(matches!(result.repair_strategy, RepairStrategy::NoOp));
    }

    #[test]
    fn repairs_simple_crossing_by_removing_edge() {
        let repair = Set2dRepair::new(1e-3);
        let vertices = vec![v(0.0, 0.0), v(2.0, 2.0), v(0.0, 2.0), v(2.0, 0.0)];

        let result = repair.repair_intersections(&vertices).unwrap();
        assert_eq!(result.repaired_vertices.len(), 3);
        assert_eq!(result.removed_edges.len(), 1);
        assert!(matches!(
            result.repair_strategy,
            RepairStrategy::RemoveEdge { .. }
        ));

        let report_after = Set2dStage1::new(1e-3).analyze_vertices(&result.repaired_vertices);
        assert!(
            report_after.is_empty(),
            "expected repaired polygon to be free of intersections"
        );
    }

    #[test]
    fn errors_when_only_overlap_exists() {
        let repair = Set2dRepair::new(1e-3);
        let vertices = vec![v(0.0, 0.0), v(6.0, 0.0), v(2.0, 0.0), v(2.0, 3.0)];

        let err = repair.repair_intersections(&vertices).unwrap_err();
        assert_eq!(err, RepairError::NoRepairableIntersections);
    }
}
