# 架构设计文档

## 概述

`ploop-rs` 是一个模块化的 PLOOP 处理库，使用 Rust 实现，专注于性能、类型安全和可维护性。

## 模块结构

```
ploop-rs/
├── src/
│   ├── lib.rs              # 库入口，导出公共 API
│   ├── vertex.rs           # 顶点数据结构
│   ├── arc.rs              # 圆弧信息
│   ├── fradius.rs          # FRADIUS 圆角处理核心
│   ├── intersection.rs     # 自相交检测
│   ├── processor.rs        # 主处理流程
│   ├── svg.rs              # SVG 生成
│   └── bin/                # 命令行工具
│       ├── processor.rs
│       ├── annotated_svg.rs
│       ├── simple_svg.rs
│       └── verify_arc.rs
├── examples/               # 使用示例
├── docs/                   # 文档
└── tests/                  # 集成测试（未来）
```

## 核心模块详解

### 1. vertex.rs - 顶点模块

**职责：**
- 定义顶点数据结构
- 提供顶点操作方法
- 支持 FRADIUS 属性

**关键类型：**
```rust
pub struct Vertex {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub fradius: Option<f32>,  // 圆角半径
}
```

**设计决策：**
- 使用 `Option<f32>` 表示可选的 FRADIUS
- 提供 `has_fradius()` 便捷方法
- 实现 `From` trait 支持多种构造方式

### 2. arc.rs - 圆弧模块

**职责：**
- 存储圆弧几何信息
- 提供 SVG 路径转换
- 验证圆弧参数

**关键类型：**
```rust
pub struct ArcInfo {
    pub center: Vec2,          // 圆心
    pub radius: f32,           // 半径
    pub start_point: Vec2,     // 起点
    pub end_point: Vec2,       // 终点
    pub start_angle: f32,      // 起始角度
    pub sweep_angle: f32,      // 扫掠角
    pub large_arc: bool,       // SVG large-arc-flag
    pub sweep_flag: bool,      // SVG sweep-flag
}
```

**设计决策：**
- 使用 `glam::Vec2` 提供高性能向量运算
- 存储数学坐标系的参数，转换在 SVG 生成时进行
- 提供验证方法确保几何正确性

### 3. fradius.rs - FRADIUS 处理模块

**职责：**
- 实现 E3D FRADIUS 算法
- 处理圆角冲突
- 实现回退机制

**关键类型：**
```rust
pub struct FradiusProcessor {
    pub tolerance: f32,
}

pub struct FilletResult {
    pub tangent1: Vertex,     // 第一个切点
    pub tangent2: Vertex,     // 第二个切点
    pub arc: Option<ArcInfo>, // 圆弧（None 表示回退模式）
}
```

**算法流程：**

```
输入：prev_vertex, vertex (with FRADIUS), next_vertex
  ↓
1. 计算前后边向量 v1, v2
  ↓
2. 计算夹角 half_angle = acos(|v1·v2|) / 2
  ↓
3. 计算理论切点距离 d = radius / tan(half_angle)
  ↓
4. 检查边长限制
  ├─→ 记录压缩比例 ratio = d_after / d_raw
  │     ├─→ ratio < 0.2 或 d_after ≈ 0 → 直接触发回退（直线连接）
  │     └─→ ratio < 1 时同步缩放有效半径 radius' = d_after * tan(half_angle)
  ↓
5. 计算切点位置
  ↓
6. 计算角平分线和圆心（使用入射边的反向向量求平分线）
  ↓
7. 验证圆弧半径
  ├─→ 误差 < 1%？
  │     ├─→ 是：生成圆弧（半径为 radius'）
  │     └─→ 否：使用回退机制
  ↓
输出：FilletResult
```

**回退机制：**

当无法生成正确的圆弧时（边太短、角度太小等），算法会：
1. 生成保守的切点（减小切点距离）
2. 返回 `arc = None`
3. 在轮廓中用直线连接两个切点

这确保了路径的连续性，避免算法失败。若发生在连续 FRADIUS 簇中，`PloopProcessor` 会先统一压缩半径比率，再进入上述流程。

### 4. intersection.rs - 自相交检测模块

**职责：**
- 检测线段相交
- 批量检测轮廓自相交

**算法：**
```rust
线段相交判定（参数方程法）：
  给定线段 P1-P2 和 P3-P4
  
  1. 计算方向向量
     d1 = P2 - P1
     d2 = P4 - P3
  
  2. 计算叉积
     cross = d1 × d2
     
  3. 如果 cross ≈ 0，线段平行/共线，返回 None
  
  4. 计算参数
     t1 = (P3 - P1) × d2 / cross
     t2 = (P3 - P1) × d1 / cross
  
  5. 如果 0 ≤ t1 ≤ 1 且 0 ≤ t2 ≤ 1
     交点 = P1 + t1 * d1
```

### 5. processor.rs - 主处理模块

**职责：**
- 协调各模块
- 实现完整处理流程
- 处理连续 FRADIUS 冲突

**处理流程：**

```
输入：原始顶点列表
  ↓
0. Set2dStage1 预分析
   ├─→ 生成 `ClassifiedIntersection` 列表
   ├─→ 统计内部交叉 / 端点接触 / 共线重叠
   └─→ 结果写入 `ProcessResult.stage1_report`
  ↓
1. 连续 FRADIUS 冲突检测
   ├─→ V(i) 和 V(i+1) 都有 FRADIUS？
   │     ├─→ 边长 < 两圆角半径之和？
   │     │     ├─→ 角度 < 60° 或冲突严重？
   │     │     │     └─→ 移除 V(i+1) 的 FRADIUS
   │     │     └─→ 自动调整半径（缩放90%）
   ↓
2. 遍历每个顶点
   ├─→ 有 FRADIUS？
   │     ├─→ 计算圆角
   │     │     ├─→ 成功？
   │     │     │     ├─→ 添加两个切点
   │     │     │     └─→ 可能添加圆弧
   │     │     └─→ 失败？保留原顶点
   │     └─→ 无 FRADIUS：保留原顶点
   ↓
3. 合并重复顶点（距离 < 1mm）
  ↓
4. 自相交检测
  ↓
输出：ProcessResult {
    original_vertices,
    processed_vertices,
    arcs,
    intersections,
    stage1_report
}
```

### 6. svg.rs - SVG 生成模块

**职责：**
- 生成 SVG 图形
- 添加可视化标注
- 坐标系转换

**坐标转换：**

```
数学坐标系（处理用） → SVG坐标系（显示用）

数学坐标系：
  Y ↑
    |
    |___→ X

SVG坐标系：
    ___→ X
    |
    ↓ Y

转换公式：
  svg_x = (x - min_x) * scale + padding
  svg_y = height - ((y - min_y) * scale + padding)
  
圆弧方向：
  sweep_flag 需要反转（Y轴翻转导致）
```

**SVG 路径构建：**

```rust
路径生成算法：
  
1. 建立圆弧映射表
   arc_map: {起点索引 → (圆弧, 终点索引)}

2. 从第一个顶点开始
   path += "M x0,y0"

3. 遍历顶点
   ├─→ 下一个顶点是圆弧起点？
   │     ├─→ path += "L x_start,y_start"  (到圆弧起点)
   │     └─→ path += "A ..." (圆弧命令)
   └─→ 否则：path += "L x,y" (直线)

4. 闭合路径
   path += "Z"
```

## 依赖关系

```
         lib.rs
            ↓
    ┌───────┴───────┐
    ↓               ↓
processor    命令行工具
    ↓               ↓
┌───┴────┐      使用库API
↓   ↓    ↓
fradius  intersection  svg
↓        ↓              ↓
vertex   arc         vertex
↓        ↓
glam     glam
```

## 数据流

```
JSON文件
  ↓ serde_json
PloopData { vertices: Vec<Vertex> }
  ↓ processor.process()
  ├─→ 冲突检测与修复
  ├─→ FRADIUS 处理
  │     ↓ fradius_processor
  │   FilletResult { tangent1, tangent2, arc }
  ├─→ 自相交检测
  │     ↓ intersection_detector
  │   Vec<Intersection>
  ↓
ProcessResult {
  original_vertices,
  processed_vertices,
  arcs,
  intersections
}
  ↓ svg_generator
SVG文件
```

## 性能优化

### 1. 零拷贝
- 使用引用传递 (`&Vertex`) 避免复制
- 仅在必要时克隆 (`.clone()`)

### 2. 内联优化
- 小函数使用 `#[inline]`
- 编译器自动内联优化

### 3. SIMD（未来）
- `glam` 支持 SIMD 向量运算
- 可通过 feature flags 启用

### 4. 并行处理（未来）
- 使用 `rayon` 并行处理多个顶点
- 线程安全的数据结构

## 错误处理

使用 `anyhow::Result` 统一错误处理：

```rust
// 库级别：返回 Option/Result
pub fn calculate_fillet_arc(...) -> Option<FilletResult>

// 应用级别：使用 anyhow
pub fn load_json(...) -> Result<PloopData>
```

## 测试策略

### 单元测试
- 每个模块独立测试
- 使用 `approx` 进行浮点数比较
- 覆盖边界条件

### 集成测试（未来）
- `tests/` 目录下的完整流程测试
- 使用真实数据验证

### 属性测试（未来）
- 使用 `proptest` 生成随机测试数据
- 验证不变性（如圆弧半径）

## 扩展点

### 1. 新的输出格式
实现新的生成器：
```rust
pub struct DxfGenerator { ... }
impl DxfGenerator {
    pub fn generate(...) -> Result<()> { ... }
}
```

### 2. 自定义算法
实现 trait：
```rust
pub trait FilletAlgorithm {
    fn calculate(...) -> Option<FilletResult>;
}
```

### 3. Python bindings
使用 PyO3：
```rust
#[pyclass]
struct PyPloopProcessor { ... }

#[pymethods]
impl PyPloopProcessor {
    #[new]
    fn new() -> Self { ... }
}
```

## 未来改进

1. **性能**
   - [ ] SIMD 优化
   - [ ] 并行处理
   - [ ] 缓存优化

2. **功能**
   - [ ] 更多输出格式（DXF, PDF）
   - [ ] 交互式编辑器
   - [ ] 3D 支持

3. **工具**
   - [ ] GUI 应用
   - [ ] Web 服务
   - [ ] VSCode 扩展

4. **质量**
   - [ ] Benchmark 套件
   - [ ] Fuzzing 测试
   - [ ] CI/CD 集成
