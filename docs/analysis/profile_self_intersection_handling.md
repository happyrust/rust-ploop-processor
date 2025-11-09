# Profile 自相交处理分析

## 问题

在 Profile 轮廓提取过程中，当点连接或使用 FRADIUS 圆角时，可能会出现自相交的情况。DLL 是如何处理这种情况的？

---

## 答案

**DLL 通过 `gm_ValidateObject` 进行验证，如果检测到自相交或其他错误，会删除 Profile 并返回 0（失败）。**

DLL **不会主动修复**自相交，而是采用**验证-拒绝**策略。

---

## 详细分析

### 1. Profile 创建和验证流程

#### 在 `extractProfile` 函数中（地址 0x10694770）

```c
// 第24行：调用 sub_106926F0 收集 PAVE 元素的位置和凸度数据
sub_106926F0(v10, 0, &v9, 0);

// 第29行：验证 Profile 面积（必须 >= 0.000001）
if ( fabs(D2_Profile::area((D2_Profile *)v10)) >= 0.000001 )
{
    // 第31行：创建 Profile 对象
    Profile = gm_CreateProfile((const struct D2_Profile *)v10);
    v2 = Profile;
    
    if ( Profile )
    {
        // 第35行：验证 Profile 有效性 ⭐ 关键步骤
        v3 = gm_ValidateObject(Profile);
        v4 = v3;
        
        // 第37行：检查验证结果
        if ( v3 == 4 || v3 == 5 )
        {
            // 验证通过，返回 Profile ID
            goto LABEL_14;
        }
        
        // 第39行：检查是否是特定错误
        if ( v3 != -50 )
        {
            // 第41-46行：输出错误信息
            v5 = sub_1068EBC0(642215);
            if ( v5 == 942751 || v5 == 1008005 || v5 == 968617 || v5 == 643505 )
            {
                v6 = sub_102926F0(LODWORD(std::cout), "!!! Could not create GML profile, error ");
                v7 = std::ostream::operator<<(v6, v4);
                std::ostream::operator<<(v7, std::endl);
            }
        }
        
        // 第49行：删除无效的 Profile
        gm_RemoveObject(v2);
    }
    
    // 第51行：返回 0 表示失败
    v2 = 0;
}
```

### 2. GM_Validity 枚举值

根据代码分析，`gm_ValidateObject` 返回 `GM_Validity` 枚举：

```cpp
enum GM_Validity {
    GM_INVALID = -50,        // 无效（可能是自相交等严重错误）
    GM_ERROR_UNKNOWN = 0,    // 未知错误
    // ... 其他错误码 ...
    GM_VALID_SIMPLE = 4,     // 有效（简单几何体）
    GM_VALID_COMPLEX = 5,    // 有效（复杂几何体）
};
```

**验证通过的条件**：
- `v3 == 4` - 简单有效几何体
- `v3 == 5` - 复杂有效几何体

**验证失败的情况**：
- `v3 == -50` - 严重错误（可能是自相交）
- 其他值 - 各种错误

### 3. 自相交检测位置

#### 在 `sub_106926F0` 函数中（Profile 数据收集）

这个函数负责：
1. 遍历 PAVE 元素
2. 收集位置和凸度数据
3. 处理 FRADIUS 圆角
4. **计算切点和圆弧**

```c
// 第660-667行：计算 FRADIUS 圆角的切点
calculateFilletArcTangentPoints(
    (struct D2_Point *)&v117,  // 前一个点
    (struct D2_Point *)&v109,  // 当前点（有 FRADIUS）
    (struct D2_Point *)&v103,  // 下一个点
    v130,                       // FRADIUS 值
    (struct D2_Point *)&v107,  // 输出：切点1
    (struct D2_Point *)&v122,  // 输出：切点2
    (long double *)v96         // 输出：凸度值
);

// 第676-682行：检查切点距离，避免重复点
v92 = v126 * 0.00001;  // 距离容差
if ( D2_Point::ddistance((D2_Point *)&v100, (const struct D2_Point *)&v107) > v92 )
{
    D2_Profile::addSpan((D2_Profile *)v111, 0.0, (const struct D2_Point *)&v107);
    v100 = v107;
    v101 = v108;
}
```

**关键点**：
- 使用距离容差 `v126 * 0.00001` 避免添加过近的点
- 但**不检测自相交**，只是避免重复点

#### 在 `gm_ValidateObject` 中（几何验证）

这是**真正检测自相交的地方**：

```cpp
GM_Validity gm_ValidateObject(unsigned int object_id) {
    // 1. 检查几何体的拓扑结构
    // 2. 检查边是否相交（自相交检测）⭐
    // 3. 检查面积是否有效
    // 4. 检查法向量方向
    // 5. 返回验证结果
}
```

### 4. 处理策略对比

| 策略 | DLL 实现 | Rust 实现（当前） | 建议 |
|------|---------|------------------|------|
| **检测** | ✅ `gm_ValidateObject` | ✅ `IntersectionDetector` | 保持 |
| **修复** | ❌ 不修复，直接拒绝 | ❌ 未实现 | 可选实现 |
| **回退** | ✅ 返回 0，使用备用方案 | ⚠️ 部分实现 | 需完善 |
| **日志** | ✅ 输出错误信息 | ✅ Debug 模式输出 | 保持 |

---

## DLL 的处理流程

### 完整流程图

```
1. 收集 PAVE 元素数据
   ├─ 遍历所有点
   ├─ 处理 FRADIUS 圆角
   │   ├─ 计算切点
   │   ├─ 计算凸度值
   │   └─ 检查距离容差（避免重复点）
   └─ 构建 D2_Profile 对象
   
2. 验证 Profile 面积
   ├─ 计算面积
   └─ 检查 |area| >= 0.000001
   
3. 创建 GM_Profile 对象
   └─ gm_CreateProfile()
   
4. 验证几何有效性 ⭐ 关键步骤
   ├─ gm_ValidateObject()
   │   ├─ 检查拓扑结构
   │   ├─ 检测自相交 ⭐
   │   ├─ 检查面积
   │   └─ 检查法向量
   └─ 返回 GM_Validity
   
5. 处理验证结果
   ├─ 如果 result == 4 或 5
   │   └─ 返回 Profile ID（成功）
   └─ 否则
       ├─ 输出错误信息
       ├─ gm_RemoveObject()
       └─ 返回 0（失败）
```

### 备用方案

当 Profile 创建失败时，`createGeometryFromPloop` 会使用备用方案：

```c
// 在 createGeometryFromPloop 中
int ploop_result = createGeometryFromPloop_thunk();

if (ploop_result < 0) {
    // PLOOP 创建失败，使用备用方案
    double height;
    db_getRealAttribute(ATT_HEIGHT, &height);
    
    // 提取 Profile（可能会简化处理）
    int profile_id = extractProfileFromElement_thunk(element_type, v6);
    
    if (profile_id) {
        // 创建简单的拉伸体
        int extrusion_id = createExtrusionWrapper(&profile_id, &height);
    }
}
```

---

## 自相交的常见原因

### 1. FRADIUS 半径过大

```
原始轮廓：
  A -------- B
  |          |
  |          |
  D -------- C

FRADIUS 过大时：
  A --圆弧-- B
  |    X     |  ← 圆弧相交！
  |    X     |
  D --圆弧-- C
```

**DLL 处理**：
- `calculateFilletArcTangentPoints` 会计算切点
- 如果圆弧导致自相交，`gm_ValidateObject` 会检测到
- 返回错误，删除 Profile

### 2. 点顺序错误

```
错误的点顺序：
  1 → 2
  ↓   ↑
  4 ← 3  ← 形成"8"字形，自相交
```

**DLL 处理**：
- 通过环绕方向判断（叉积累加法）
- 如果检测到自相交，验证失败

### 3. 凸度值错误

```
错误的凸度值导致圆弧方向错误：
  A --正确圆弧--> B
  A --错误圆弧--> B  ← 圆弧穿过轮廓内部
```

**DLL 处理**：
- `gm_ValidateObject` 检测边相交
- 验证失败

---

## Rust 实现的对比

### 当前 Rust 实现

#### 自相交检测（`src/intersection.rs`）

```rust
pub fn detect_intersections_skipping(
    &self,
    edges: &[(Vec2, Vec2)],
    skip_edges: &HashSet<usize>,
) -> Vec<Intersection> {
    let mut intersections = Vec::new();
    let n = edges.len();

    for i in 0..n {
        if skip_edges.contains(&i) {
            continue;  // 跳过圆弧边
        }
        for j in (i + 2)..n {
            if skip_edges.contains(&j) {
                continue;
            }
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
```

**特点**：
- ✅ 检测线段相交
- ✅ 跳过圆弧边（避免误报）
- ✅ 跳过相邻边
- ❌ **不处理自相交**，只是检测

#### 处理器中的使用（`src/processor.rs`）

```rust
pub fn check_intersections(&self, vertices: &[Vertex], arcs: &[ArcInfo]) -> Vec<Intersection> {
    let edges: Vec<(Vec2, Vec2)> = vertices
        .iter()
        .enumerate()
        .map(|(i, v1)| {
            let v2 = &vertices[(i + 1) % vertices.len()];
            (v1.to_vec2(), v2.to_vec2())
        })
        .collect();

    let mut skip_edges = std::collections::HashSet::new();
    for arc in arcs {
        if let Some((start_idx, _)) = Self::find_arc_indices_in_vertices(vertices, arc) {
            skip_edges.insert(start_idx);
        }
    }

    let intersections = self
        .intersection_detector
        .detect_intersections_skipping(&edges, &skip_edges);

    if self.debug && !intersections.is_empty() {
        println!("\n⚠️  检测到 {} 个自相交点:", intersections.len());
        for intersection in &intersections {
            println!(
                "  边 {} 与 边 {} 相交于 ({:.2}, {:.2})",
                intersection.edge1, intersection.edge2, intersection.point.x, intersection.point.y
            );
        }
    }

    intersections
}
```

**特点**：
- ✅ 检测自相交
- ✅ 输出调试信息
- ❌ **不处理自相交**，只是报告

---

## 建议的改进方案

### 方案1：对齐 DLL 行为（推荐）

```rust
pub fn extract_profile_from_vertices(&self, vertices: &[Vertex]) -> Result<ExtractProfileResult, ProfileError> {
    // ... 现有处理逻辑 ...
    
    // 检测自相交
    let intersections = self.check_intersections(&processed_vertices, &arcs);
    
    if !intersections.is_empty() {
        // 对齐 DLL：拒绝自相交的 Profile
        return Err(ProfileError::SelfIntersection {
            count: intersections.len(),
            intersections,
        });
    }
    
    // 验证面积
    if profile.area().abs() < 0.000001 {
        return Err(ProfileError::InvalidArea(profile.area()));
    }
    
    Ok(ExtractProfileResult {
        profile,
        vertices: processed_vertices,
        bulges,
        centroid,
        is_clockwise,
    })
}
```

### 方案2：自动修复（可选）

```rust
pub fn repair_self_intersections(
    &self,
    vertices: &[Vertex],
    intersections: &[Intersection],
) -> Vec<Vertex> {
    // 1. 识别相交的边
    // 2. 在交点处分割边
    // 3. 移除形成自相交的部分
    // 4. 重新连接轮廓
    
    // 注意：这是复杂的几何算法，需要谨慎实现
    todo!("自动修复自相交")
}
```

### 方案3：FRADIUS 预检查（推荐）

```rust
impl FradiusProcessor {
    pub fn process_fillet_with_validation(
        &self,
        prev: &Vertex,
        vertex: &Vertex,
        next: &Vertex,
    ) -> Option<FilletResult> {
        let radius = vertex.fradius?;
        
        // 计算边长
        let len1 = prev.to_vec2().distance(vertex.to_vec2());
        let len2 = vertex.to_vec2().distance(next.to_vec2());
        
        // 预检查：半径不能超过边长的一半
        let max_radius = (len1.min(len2) / 2.0) * 0.9;  // 留10%余量
        
        if radius > max_radius {
            println!("⚠️  FRADIUS 半径过大: {:.2} > {:.2}，使用回退机制", radius, max_radius);
            // 使用回退机制
            return self.process_fillet_fallback(prev, vertex, next, max_radius);
        }
        
        // 正常处理
        self.process_fillet(prev, vertex, next)
    }
}
```

---

## 总结

### DLL 的处理策略

1. ✅ **不主动修复自相交**
2. ✅ **通过 `gm_ValidateObject` 检测**
3. ✅ **验证失败时删除 Profile 并返回 0**
4. ✅ **调用者使用备用方案**

### Rust 实现的现状

1. ✅ **已实现自相交检测**（`IntersectionDetector`）
2. ⚠️ **检测后只报告，不处理**
3. ❌ **缺少验证-拒绝机制**
4. ❌ **缺少备用方案**

### 推荐的改进

1. **添加 Profile 验证**
   - 检测自相交
   - 检查面积有效性
   - 返回 `Result<Profile, ProfileError>`

2. **实现备用方案**
   - Profile 验证失败时使用简化处理
   - 例如：忽略 FRADIUS，使用直线连接

3. **FRADIUS 预检查**
   - 在计算圆角前检查半径是否合理
   - 避免生成自相交的圆弧

4. **可选的自动修复**
   - 作为高级功能
   - 需要复杂的几何算法
   - 可能改变原始设计意图

---

**文档版本**：1.0  
**最后更新**：2025-11-09  
**分析工具**：IDA Pro + MCP  
**目标函数**：extractProfile (0x10694770), sub_106926F0 (0x106926F0)

