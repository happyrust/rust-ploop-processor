# Set2d 自相交处理 TODO

## 🎯 总体目标

实现完整的 Set2d 自相交检测和修复功能，兼容 E3D 算法。

---

## Phase 1: 基础检测 ✅ (已完成)

- [x] 实现线段相交判定算法
- [x] 实现批量检测功能
- [x] 添加交点坐标计算
- [x] 编写单元测试
- [x] 集成到主处理流程

**完成日期：** 2024-11-04  
**文件：** `src/intersection.rs`

---

## Phase 2: 自相交修复 🚧 (进行中)

### 2.1 模块设计

- [ ] 创建 `src/set2d_repair.rs` 模块
- [ ] 定义核心数据结构
  - [ ] `Set2dRepair` 修复器
  - [ ] `IntersectionType` 枚举
  - [ ] `RepairResult` 结果结构
  - [ ] `RepairStrategy` 策略枚举
- [ ] 在 `lib.rs` 中导出模块

**预计时间：** 1-2 天

### 2.2 交叉类型识别

- [ ] 实现交叉检测 (Crossing)
- [ ] 实现重叠检测 (Overlap)
- [ ] 实现退化检测 (Degenerate)
- [ ] 实现接触点检测 (TouchPoint)
- [ ] 添加类型识别测试

**预计时间：** 2-3 天

### 2.3 基础修复策略

#### 移除法
- [ ] 识别自相交边
- [ ] 计算移除候选边
- [ ] 重建轮廓路径
- [ ] 验证修复结果
- [ ] 测试简单案例

#### 分割法
- [ ] 在交点处分割边
- [ ] 创建新顶点
- [ ] 重组轮廓
- [ ] 保持顶点顺序
- [ ] 测试复杂案例

**预计时间：** 3-5 天

---

## Phase 3: 智能修复 📋 (计划中)

### 3.1 上下文分析

- [ ] 分析交点周围顶点
- [ ] 计算边的角度关系
- [ ] 评估修复影响范围
- [ ] 选择最优修复策略

### 3.2 质量保证

- [ ] 保持轮廓方向一致
- [ ] 最小化面积变化
- [ ] 避免引入新的自相交
- [ ] 保持几何完整性

### 3.3 多交点处理

- [ ] 识别交点簇
- [ ] 优先级排序
- [ ] 批量修复
- [ ] 迭代验证

**预计时间：** 5-7 天

---

## Phase 4: E3D 兼容 🎯 (重要)

### 4.1 全局修复机制

参考：`docs/analysis/SET2D_Global_Repair_Mechanism_Analysis.md`

- [ ] 实现 E3D 全局修复算法
- [ ] 构建拓扑图
- [ ] 识别有效区域
- [ ] 重建完整轮廓

### 4.2 FRADIUS 特殊处理

- [ ] 检测 FRADIUS 导致的自相交
- [ ] 优先调整圆角半径
- [ ] 触发回退机制
- [ ] 保持路径连续性

### 4.3 回退策略

- [ ] 定义回退条件
- [ ] 实现降级策略
- [ ] 记录回退原因
- [ ] 生成警告信息

**预计时间：** 7-10 天

---

## Phase 5: 性能优化 ⚡ (可选)

### 5.1 算法优化

- [ ] 使用空间索引（R-tree）
- [ ] 减少重复计算
- [ ] 缓存中间结果
- [ ] 并行处理

### 5.2 内存优化

- [ ] 减少临时分配
- [ ] 使用对象池
- [ ] 优化数据结构
- [ ] 零拷贝优化

**预计时间：** 3-5 天

---

## Phase 6: 测试与验证 ✅ (持续)

### 6.1 单元测试

- [ ] 交叉类型测试（每种类型）
- [ ] 修复策略测试（每种策略）
- [ ] 边界条件测试
- [ ] 性能测试

### 6.2 集成测试

- [ ] FLOOR 案例完整测试
- [ ] K717 案例测试
- [ ] 批量案例测试
- [ ] 回归测试

### 6.3 性能测试

- [ ] Benchmark 套件
- [ ] 大规模测试（1000+ 顶点）
- [ ] 复杂自相交测试（10+ 交点）
- [ ] 内存泄漏测试

**预计时间：** 持续进行

---

## Phase 7: 工具与文档 📚

### 7.1 调试工具

- [ ] 实现可视化 SVG 生成
  - [ ] 标记自相交点
  - [ ] 显示修复路径
  - [ ] 对比修复前后
- [ ] 添加详细日志
- [ ] 创建调试命令行工具

### 7.2 文档

- [ ] API 文档（Rustdoc）
- [ ] 使用指南
- [ ] 算法说明
- [ ] 案例教程
- [ ] 性能报告

**预计时间：** 3-5 天

---

## 🔧 技术任务清单

### 代码实现

```rust
// src/set2d_repair.rs

/// 自相交修复器
pub struct Set2dRepair {
    detector: IntersectionDetector,
    tolerance: f32,
}

/// 自相交类型
pub enum IntersectionType {
    Crossing,      // 交叉
    Overlap,       // 重叠
    Degenerate,    // 退化
    TouchPoint,    // 接触点
}

/// 修复策略
pub enum RepairStrategy {
    Remove,        // 移除法
    Split,         // 分割法
    Global,        // 全局修复
    Fallback,      // 回退
}

/// 修复结果
pub struct RepairResult {
    pub repaired_vertices: Vec<Vertex>,
    pub removed_edges: Vec<usize>,
    pub added_vertices: Vec<Vertex>,
    pub strategy: RepairStrategy,
    pub success: bool,
}

impl Set2dRepair {
    /// 创建修复器
    pub fn new(tolerance: f32) -> Self { todo!() }
    
    /// 分析交点类型
    pub fn analyze_intersection_type(
        &self,
        intersection: &Intersection,
        vertices: &[Vertex],
    ) -> IntersectionType { todo!() }
    
    /// 修复自相交
    pub fn repair_intersections(
        &self,
        vertices: &[Vertex],
        intersections: &[Intersection],
    ) -> Result<RepairResult> { todo!() }
    
    /// E3D 全局修复
    pub fn global_repair(
        &self,
        vertices: &[Vertex],
    ) -> Result<RepairResult> { todo!() }
}
```

### 测试用例

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_detect_crossing_type() {
        // 测试交叉类型识别
    }

    #[test]
    fn test_repair_simple_crossing() {
        // 测试简单交叉修复
    }

    #[test]
    fn test_repair_complex_crossing() {
        // 测试复杂交叉修复
    }

    #[test]
    fn test_global_repair() {
        // 测试全局修复
    }

    #[test]
    fn test_fradius_induced_intersection() {
        // 测试 FRADIUS 导致的自相交
    }
}
```

---

## 📊 进度跟踪

| Phase | 任务 | 状态 | 优先级 | 预计时间 | 完成度 |
|-------|------|------|--------|---------|--------|
| 1 | 基础检测 | ✅ 完成 | P0 | - | 100% |
| 2.1 | 模块设计 | 📋 待开始 | P0 | 1-2天 | 0% |
| 2.2 | 类型识别 | 📋 待开始 | P0 | 2-3天 | 0% |
| 2.3 | 基础修复 | 📋 待开始 | P0 | 3-5天 | 0% |
| 3 | 智能修复 | 📋 待开始 | P1 | 5-7天 | 0% |
| 4 | E3D 兼容 | 📋 待开始 | P0 | 7-10天 | 0% |
| 5 | 性能优化 | 📋 待开始 | P2 | 3-5天 | 0% |
| 6 | 测试验证 | 🚧 持续 | P0 | 持续 | 20% |
| 7 | 工具文档 | 📋 待开始 | P1 | 3-5天 | 0% |

**总进度：** 10% (基础检测已完成)

---

## 🎯 里程碑

### Milestone 1: 基础功能 (Week 1-2)
- ✅ 自相交检测
- [ ] 简单修复（移除法）
- [ ] 基础测试

### Milestone 2: 完整修复 (Week 3-4)
- [ ] 所有修复策略
- [ ] 智能选择
- [ ] 完整测试

### Milestone 3: E3D 兼容 (Week 5-6)
- [ ] 全局修复
- [ ] FRADIUS 处理
- [ ] 案例验证

### Milestone 4: 生产就绪 (Week 7-8)
- [ ] 性能优化
- [ ] 完整文档
- [ ] 发布 v0.2.0

---

## 🚀 快速开始

### 1. 创建模块

```bash
cd ploop-rs
touch src/set2d_repair.rs
```

### 2. 添加到 lib.rs

```rust
pub mod set2d_repair;
pub use set2d_repair::{Set2dRepair, RepairResult, RepairStrategy};
```

### 3. 实现基础结构

```bash
# 编辑 src/set2d_repair.rs
# 复制上面的代码模板
```

### 4. 运行测试

```bash
cargo test set2d
```

---

## 📝 注意事项

1. **保持向后兼容** - 不要破坏现有 API
2. **充分测试** - 每个功能都要有测试
3. **文档先行** - 写代码前先写文档
4. **性能意识** - 注意算法复杂度
5. **E3D 兼容** - 参考官方实现

---

## 📮 联系与反馈

- 查看 [SET2D_BRANCH.md](../SET2D_BRANCH.md) 了解分支说明
- 参考 [E3D Set2d 分析](../docs/e3d/E3D_Set2d_Algorithm_Analysis.md)
- 查看 [全局修复机制](../docs/analysis/SET2D_Global_Repair_Mechanism_Analysis.md)

---

**最后更新：** 2024-11-04  
**负责人：** rust-ploop-processor 团队  
**状态：** 🚧 开发中

