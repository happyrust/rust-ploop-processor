# Python vs Rust 处理策略对比

## 关键差异

### Python策略（正确）
```
1. **预处理**：detect_and_fix_consecutive_fradius_conflicts()
   - 检测连续FRADIUS顶点（如V8→V9）
   - 计算边长是否足够容纳两个半径
   - 如果不够：移除其中一个的FRADIUS（移除V9）
   
2. **标准FRADIUS处理**：
   - 逐个处理FRADIUS顶点（包括V8）
   - V8：角度49.3°，边长16500mm，半径15000mm
   - 检测到切点距离<70%理论值 → 触发回退机制
   - 生成回退切点（4949.94mm距离）
   
3. **结果**：22个顶点，5个圆弧，V8使用回退
```

### Rust策略（需要修正）
```
1. **连续FRADIUS检测**：consecutive_fradius_processor
   - 检测V7/V8/V9为连续组（3个顶点）
   - 走特殊处理路径（consecutive fradius path）
   - **跳过标准FRADIUS处理**
   
2. **问题**：
   ❌ 回退机制在标准FRADIUS处理器中实现
   ❌ 连续组走了不同的代码路径
   ❌ 回退机制未被触发
   
3. **结果**：23个顶点（与Python不一致）
```

## 解决方案

### 方案1：禁用连续FRADIUS特殊处理（快速）
```rust
// 在processor.rs中
// 注释掉consecutive_fradius_processor调用
// 让所有FRADIUS走标准处理流程
```

### 方案2：实现Python的冲突检测（推荐）
```rust
// 添加detect_and_fix_consecutive_fradius_conflicts()
// 在标准FRADIUS处理前调用
// 移除冲突顶点的FRADIUS
```

### 方案3：在连续处理器中也实现回退（复杂）
```rust
// 在fradius_consecutive.rs中添加回退逻辑
// 需要大量改动
```

## 测试用例：V8/V9

### 几何条件
```
V7(-183850, 166020) FRADIUS=15000
V8(-213930, 166020) FRADIUS=15000  
V9(-224700, 153520) FRADIUS=15000

V7→V8边长: 30080mm
V8→V9边长: 16500mm

V8→V9冲突检测:
  需要: 15000 + 15000 = 30000mm
  实际: 16500mm
  缺口: 13500mm ❌
```

### Python处理流程
```
1. 冲突检测：V8→V9边长不足
2. 修复：移除V9的FRADIUS
3. 处理V8：
   - 计算V7→V8→V9夹角：49.3°
   - 理论切点距离：32724mm
   - 实际限制：16500mm (50.4%)
   - 触发回退：生成4949.94mm切点
4. 结果：V8有2个回退切点，V9保留原顶点
```

### Rust当前处理流程
```
1. 检测：V7/V8/V9连续FRADIUS组
2. 特殊处理：consecutive_fradius路径
3. 生成：V8/V9各自的圆弧（不合理）
4. 结果：23个顶点（多1个）
```

## 建议修改

**立即修改**（processor.rs）：
```rust
// 第0步：添加冲突检测
let temp_vertices = self.detect_and_fix_consecutive_fradius_conflicts(&ploop.vertices);

// 第1步：使用修复后的顶点
let consecutive_output = self
    .consecutive_fradius_processor
    .process_consecutive_groups(&temp_vertices); // 用temp_vertices而不是ploop.vertices
```

或者更简单：
```rust
// 完全禁用连续FRADIUS特殊处理
// let consecutive_output = ...; // 注释掉
// 直接使用ploop.vertices进行标准处理
```

