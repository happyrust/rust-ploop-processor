# Set2d 分支说明

## 🎯 分支目的

本分支专注于实现和增强 **Set2d 自相交处理功能**，包括：

- ✅ 自相交检测（已完成）
- 🔨 自相交修复
- 🔨 全局修复机制
- 🔨 回退策略
- 🔨 性能优化

## 📋 功能规划

### Phase 1: 基础检测（已完成 ✅）

- [x] 线段相交判定
- [x] 批量检测轮廓自相交
- [x] 交点坐标计算
- [x] 单元测试覆盖

**实现位置：** `ploop-rs/src/intersection.rs`

### Phase 2: 自相交修复（计划中）

#### 2.1 简单修复策略
- [x] 识别自相交类型（交叉、重叠、退化）
- [x] 移除自相交边
- [ ] 重建轮廓拓扑
- [ ] 保持轮廓方向

#### 2.2 智能修复策略
- [ ] 分析交点上下文
- [ ] 选择最佳修复路径
- [ ] 保持几何完整性
- [ ] 最小化面积变化

#### 2.3 E3D 兼容修复
- [ ] 实现 E3D Set2d 全局修复机制
- [ ] FRADIUS 相关自相交特殊处理
- [ ] 边界条件处理
- [ ] 回退机制

### Phase 3: 高级功能（未来）

- [ ] 多轮廓处理
- [ ] 并行检测
- [ ] 可视化调试
- [ ] 性能分析工具

## 🔬 技术方案

### 当前实现（intersection.rs）

```rust
pub struct IntersectionDetector {
    pub tolerance: f32,
}

pub struct Intersection {
    pub edge1: usize,      // 第一条边的索引
    pub edge2: usize,      // 第二条边的索引
    pub point: Vec2,       // 交点坐标
}

impl IntersectionDetector {
    // 检测两条线段是否相交
    pub fn line_segments_intersect(...) -> Option<Vec2>
    
    // 批量检测轮廓自相交
    pub fn detect_intersections(...) -> Vec<Intersection>
}
```

### 计划新增（set2d_repair.rs）

```rust
pub struct Set2dRepair {
    detector: IntersectionDetector,
    tolerance: f32,
}

pub enum IntersectionType {
    Crossing,      // 交叉
    Overlap,       // 重叠
    Degenerate,    // 退化
    TouchPoint,    // 接触点
}

pub struct RepairResult {
    repaired_vertices: Vec<Vertex>,
    removed_edges: Vec<usize>,
    added_vertices: Vec<Vertex>,
    repair_strategy: RepairStrategy,
}

impl Set2dRepair {
    // 分析自相交类型
    pub fn analyze_intersection_type(...) -> IntersectionType
    
    // 修复自相交
    pub fn repair_intersections(...) -> Result<RepairResult>
    
    // E3D 全局修复
    pub fn global_repair(...) -> Result<RepairResult>
}
```

## 📖 参考文档

### 已有分析文档

1. **E3D 算法分析**
   - [E3D Set2d 算法分析](docs/e3d/E3D_Set2d_Algorithm_Analysis.md)
   - [Set2d 全局修复机制](docs/analysis/SET2D_Global_Repair_Mechanism_Analysis.md)

2. **案例分析**
   - [FLOOR 案例分析](docs/analysis/FLOOR_CASE_ANALYSIS.md) - 包含自相交案例
   - [处理策略对比](docs/analysis/PROCESSING_STRATEGY_COMPARISON.md)

### E3D Set2d 核心概念

#### 1. 自相交类型

```
类型 A: 交叉 (Crossing)
    |
----+----
    |

类型 B: 重叠 (Overlap)
=========

类型 C: 接触点 (Touch Point)
----+
    |
```

#### 2. 修复策略

**策略 1: 移除法**
- 识别自相交边
- 移除造成自相交的边
- 重建最短路径

**策略 2: 分割法**
- 在交点处分割边
- 创建新的顶点
- 重组轮廓

**策略 3: 全局修复**
- 分析整体拓扑
- 识别有效区域
- 重建完整轮廓

#### 3. FRADIUS 特殊情况

当 FRADIUS 圆角导致自相交时：
- 优先调整圆角半径
- 考虑使用回退机制
- 保持轮廓连续性

## 🎯 实施计划

### Week 1: 基础架构
- [ ] 创建 `set2d_repair.rs` 模块
- [ ] 实现基本的数据结构
- [ ] 添加单元测试框架

### Week 2: 简单修复
- [ ] 实现交叉类型检测
- [ ] 实现简单移除策略
- [ ] 测试基本案例

### Week 3: 智能修复
- [ ] 实现分割策略
- [ ] 实现路径重建
- [ ] 优化修复质量

### Week 4: E3D 兼容
- [ ] 实现全局修复机制
- [ ] FRADIUS 特殊处理
- [ ] 完整测试套件

## 📊 测试策略

### 单元测试

```rust
#[cfg(test)]
mod tests {
    #[test]
    fn test_detect_crossing() { ... }
    
    #[test]
    fn test_repair_simple_crossing() { ... }
    
    #[test]
    fn test_global_repair() { ... }
}
```

### 集成测试

使用真实案例：
- FLOOR 案例（已知自相交）
- K717 案例
- 人工构造的边界案例

### 性能测试

- 大规模顶点（1000+）
- 复杂自相交（10+ 交点）
- 批量处理

## 🔧 开发工具

### 调试工具

1. **可视化输出**
   ```rust
   // 生成带自相交标记的 SVG
   pub fn generate_debug_svg(
       vertices: &[Vertex],
       intersections: &[Intersection],
       output: &str,
   )
   ```

2. **详细日志**
   ```rust
   // 使用 debug feature
   debug_println!("检测到交点: {:?}", intersection);
   ```

### 测试命令

```bash
# 运行 set2d 测试
cargo test set2d

# 运行带调试输出的测试
cargo test set2d --features debug -- --nocapture

# 测试性能
cargo bench set2d
```

## 📈 性能目标

| 指标 | 目标 |
|------|------|
| 检测速度 | < 1ms (100 顶点) |
| 修复速度 | < 5ms (100 顶点) |
| 内存使用 | < 1MB (1000 顶点) |
| 成功率 | > 95% (标准案例) |

## 🚀 使用示例

### 检测自相交（已实现）

```rust
use ploop_rs::{IntersectionDetector, Vertex};

let detector = IntersectionDetector::new(0.01);
let vertices = vec![/* ... */];

let edges: Vec<(Vec2, Vec2)> = /* 构建边列表 */;
let intersections = detector.detect_intersections(&edges);

if !intersections.is_empty() {
    println!("检测到 {} 个自相交点", intersections.len());
}
```

### 修复自相交（计划中）

```rust
use ploop_rs::{Set2dRepair, RepairStrategy};

let repair = Set2dRepair::new(0.01);
let result = repair.repair_intersections(&vertices)?;

println!("修复完成:");
println!("  原始顶点: {}", vertices.len());
println!("  修复后顶点: {}", result.repaired_vertices.len());
println!("  移除的边: {}", result.removed_edges.len());
```

## 📚 相关资源

### 算法参考

1. **Bentley-Ottmann 算法** - 高效的线段相交检测
2. **Weiler-Atherton 裁剪** - 多边形布尔运算
3. **E3D Set2d** - 官方实现参考

### 库参考

- `geo` - Rust 几何处理库
- `spade` - Delaunay 三角剖分
- `polygon-clipping` - 多边形裁剪

## 🤝 贡献指南

### 添加新功能

1. 在 `src/set2d_repair.rs` 中实现
2. 添加单元测试
3. 更新本文档
4. 提交 PR

### 报告问题

在 Issue 中包含：
- 问题描述
- 测试数据
- 期望行为
- 实际行为

## 📝 变更日志

### [Unreleased]

#### 计划新增
- [ ] Set2d 修复模块
- [ ] 全局修复机制
- [ ] 可视化调试工具

#### 已完成
- [x] 基础自相交检测 (v0.1.0)
- [x] 单元测试覆盖 (v0.1.0)
- [x] Set2d Repair 初版骨架：提供交点类型映射与基础交叉修复（移除触发边）

---

## 🎯 当前任务

**优先级：高**

1. 设计修复算法接口
2. 实现简单的交叉修复
3. 添加测试案例
4. 文档编写

**下一步：**

```bash
# 开始开发
cd ploop-rs
touch src/set2d_repair.rs

# 在 lib.rs 中添加模块
# pub mod set2d_repair;

# 开始实现
cargo test
```

---

**分支维护者：** rust-ploop-processor 团队  
**创建日期：** 2024-11-04  
**状态：** 🚧 开发中
