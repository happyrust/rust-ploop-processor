# calculateFilletArcTangentPoints 函数详细分析

## 函数基本信息

- **地址**: `0x10690FC0`
- **函数名**: `calculateFilletArcTangentPoints` (原 `sub_10690FC0`)
- **大小**: `0x24b` (587 字节)
- **调用约定**: `__cdecl`
- **功能**: 计算 FRADIUS 圆角的入弧和出弧切点位置

## 函数签名

```cpp
void __cdecl calculateFilletArcTangentPoints(
    struct D2_Point *prev_point,           // 前一个点
    struct D2_Point *current_point,       // 当前点（有 FRADIUS）
    struct D2_Point *next_point,          // 下一个点
    long double bulge_value,              // 凸度值（FRADIUS 半径）
    struct D2_Point *in_tangent_point,    // 输出：入弧切点
    struct D2_Point *out_tangent_point,   // 输出：出弧切点
    long double *calculated_bulge_output  // 输出：计算后的凸度值（用于 Profile）
)
```

## 算法流程详解

### 阶段 1: 初始化（回退值设置）

```cpp
// 地址: 0x10690fd9 - 0x10691009
// 目的：如果后续计算失败，使用当前点作为回退值

// 初始化入弧切点为当前点
*in_tangent_point = *current_point;

// 初始化出弧切点为当前点
*out_tangent_point = *current_point;

// 初始化输出凸度值为 0.0（表示直线段）
*calculated_bulge_output = 0.0;
```

**说明**：
- 这些初始值作为"安全回退"，如果计算失败，函数返回当前点（相当于没有圆角）
- 输出凸度值为 0.0 表示直线段

### 阶段 2: 计算方向向量

```cpp
// 地址: 0x10691011 - 0x1069101f
// 计算从前一个点到当前点的向量
D2_Vector vector_v1 = current_point - prev_point;
// vector_v1 表示前一条边的方向

// 计算从当前点到下一个点的向量
D2_Vector vector_v2 = next_point - current_point;
// vector_v2 表示后一条边的方向
```

**几何意义**：
- `vector_v1`: 前一条边的方向向量（从 prev 指向 current）
- `vector_v2`: 后一条边的方向向量（从 current 指向 next）

### 阶段 3: 验证输入条件

```cpp
// 地址: 0x10691029 - 0x10691072
abs_bulge_value = fabs(bulge_value);

// 验证三个条件：
// 1. 凸度值绝对值 > 0.000001（有有效的 FRADIUS）
// 2. 前一条边的长度平方 > 0.000001（边有效）
// 3. 后一条边的长度平方 > 0.000001（边有效）
if (abs_bulge_value > 0.000001 &&
    (vector_v1.x² + vector_v1.y²) > 0.000001 &&
    (vector_v2.x² + vector_v2.y²) > 0.000001) {
    // 继续计算
}
```

**容差说明**：
- `0.000001` (1e-6) 用于避免数值不稳定
- 如果任何条件不满足，函数返回初始化的回退值

### 阶段 4: 标准化方向向量

```cpp
// 地址: 0x10691081 - 0x1069108f
// 将方向向量标准化为单位向量
unit_vector_v1 = vector_v1.normalize();
unit_vector_v2 = vector_v2.normalize();
```

**目的**：
- 单位向量长度为 1，便于后续计算
- 单位向量只包含方向信息，不包含长度信息

### 阶段 5: 计算方向判断

```cpp
// 地址: 0x106910c2 - 0x106910cb
// 计算叉积判断方向（顺时针/逆时针）
is_clockwise = (unit_vector_v2.y * unit_vector_v1.x - 
                unit_vector_v1.y * unit_vector_v2.x) > 0.0;

// 计算点积（用于计算夹角）
dot_product = unit_vector_v1.x * unit_vector_v2.x + 
              unit_vector_v1.y * unit_vector_v2.y;
// dot_product = cos(夹角)
```

**几何意义**：
- **叉积**：`v2.y * v1.x - v1.y * v2.x`
  - `> 0`: 顺时针方向
  - `< 0`: 逆时针方向
- **点积**：`v1 · v2 = |v1| * |v2| * cos(θ) = cos(θ)`（因为单位向量）
  - 用于计算两个向量之间的夹角

### 阶段 6: 检查共线情况

```cpp
// 地址: 0x106910e2
// 检查点积是否接近 1.0（夹角接近 0 或 180 度）
if (fabs(1.0 - dot_product) > 0.001) {
    // 夹角足够大，可以计算圆角
} else {
    // 夹角太小或接近 180 度，无法计算圆角
    // 返回初始化的回退值
}
```

**说明**：
- 如果 `dot_product ≈ 1.0`，表示两条边几乎共线
- 共线情况下无法计算有意义的圆角，返回回退值

### 阶段 7: 计算切点距离

```cpp
// 地址: 0x10691102 - 0x10691110
if (bulge_value <= 0.000001) {
    // 情况 A：负凸度或零凸度
    // 直接使用绝对值作为切点距离
    tangent_distance = abs_bulge_value;
} else {
    // 情况 B：正凸度
    // 使用公式计算切点距离
    tangent_distance = bulge_value * sqrt((dot_product + 1.0) / (1.0 - dot_product));
}
```

**公式推导**：

对于正凸度，切点距离公式为：
```
tangent_distance = bulge * sqrt((1 + cos(θ)) / (1 - cos(θ)))
```

其中：
- `bulge`: 凸度值
- `cos(θ)`: 两个单位向量的点积
- `θ`: 两条边之间的夹角

**几何意义**：
- 切点距离是从当前点到切点的距离
- 这个距离取决于凸度值和夹角

### 阶段 8: 计算入弧切点

```cpp
// 地址: 0x1069112d - 0x1069114c
// 计算入弧切点的偏移向量
// 方向：沿 v1 的反方向（从 current 指向 prev）
// 距离：tangent_distance
tangent_offset_vector = unit_vector_v1 * (-tangent_distance);

// 更新入弧切点坐标
in_tangent_point = current_point + tangent_offset_vector;
// 等价于：in_tangent_point = current_point - unit_vector_v1 * tangent_distance
```

**几何意义**：
- 入弧切点是圆角与**前一条边**的切点
- 位置：从当前点沿前一条边的反方向移动 `tangent_distance` 距离

### 阶段 9: 计算出弧切点

```cpp
// 地址: 0x10691157 - 0x10691171
// 计算出弧切点的偏移向量
// 方向：沿 v2 的方向（从 current 指向 next）
// 距离：tangent_distance
tangent_offset_vector = unit_vector_v2 * tangent_distance;

// 更新出弧切点坐标
out_tangent_point = current_point + tangent_offset_vector;
```

**几何意义**：
- 出弧切点是圆角与**后一条边**的切点
- 位置：从当前点沿后一条边的方向移动 `tangent_distance` 距离

### 阶段 10: 计算切点向量和长度

```cpp
// 地址: 0x10691174 - 0x10691187
// 计算两个切点之间的向量
tangent_vector = out_tangent_point - in_tangent_point;

// 计算切点向量的长度
tangent_length = sqrt(tangent_vector.x² + tangent_vector.y²);
```

**几何意义**：
- `tangent_vector`: 从入弧切点到出弧切点的向量
- `tangent_length`: 两个切点之间的直线距离
- 这个长度用于计算最终的凸度值

### 阶段 11: 计算最终的凸度值

```cpp
// 地址: 0x10691198 - 0x106911ca
if (tangent_length >= 0.000001) {  // 避免除零错误
    // 计算凸度比率
    bulge_ratio = (2.0 * bulge_value) / tangent_length;
    bulge_ratio_squared = bulge_ratio * bulge_ratio;
    
    if (bulge_value <= 0.0) {
        // 情况 A：负凸度
        calculated_bulge_negative = bulge_ratio + sqrt(bulge_ratio_squared - 1.0);
        *calculated_bulge_output = calculated_bulge_negative;
        
        if (is_clockwise) {
            // 顺时针方向，取倒数
            *calculated_bulge_output = 1.0 / calculated_bulge_negative;
        }
    } else {
        // 情况 B：正凸度
        calculated_bulge_positive = bulge_ratio - sqrt(bulge_ratio_squared - 1.0);
        *calculated_bulge_output = calculated_bulge_positive;
        
        if (is_clockwise) {
            // 顺时针方向，取负值
            *calculated_bulge_output = -calculated_bulge_positive;
        }
    }
}
```

**公式说明**：

1. **凸度比率**：
   ```
   ratio = (2 * bulge) / tangent_length
   ```
   - 表示凸度值与切点距离的比率

2. **负凸度计算**：
   ```
   calculated_bulge = ratio + sqrt(ratio² - 1)
   ```
   - 如果顺时针，取倒数：`calculated_bulge = 1 / calculated_bulge`

3. **正凸度计算**：
   ```
   calculated_bulge = ratio - sqrt(ratio² - 1)
   ```
   - 如果顺时针，取负值：`calculated_bulge = -calculated_bulge`

**几何意义**：
- 最终的凸度值用于 Profile 中的 `gm_AddSpan()` 调用
- 这个值考虑了实际的切点位置和方向

## 关键数学公式

### 1. 切点距离公式

对于正凸度：
```
tangent_distance = bulge * sqrt((1 + cos(θ)) / (1 - cos(θ)))
```

其中：
- `bulge`: 凸度值
- `cos(θ)`: 两个单位向量的点积
- `θ`: 两条边之间的夹角

### 2. 凸度比率公式

```
ratio = (2 * bulge) / tangent_length
```

其中：
- `bulge`: 原始凸度值
- `tangent_length`: 两个切点之间的直线距离

### 3. 最终凸度值公式

**负凸度**：
```
calculated_bulge = ratio + sqrt(ratio² - 1)
```

**正凸度**：
```
calculated_bulge = ratio - sqrt(ratio² - 1)
```

## 调用示例

### 示例 1: 90 度角的圆角

```cpp
D2_Point prev = {0.0, 0.0};
D2_Point curr = {10.0, 0.0};      // 当前点
D2_Point next = {10.0, 10.0};
double bulge = 5.0;  // 凸度值（表示圆角半径）

D2_Point in_tangent, out_tangent;
double calculated_bulge;

calculateFilletArcTangentPoints(
    &prev, &curr, &next, bulge,
    &in_tangent, &out_tangent, &calculated_bulge
);

// 结果：
// in_tangent ≈ (5.0, 0.0)   // 入弧切点
// out_tangent ≈ (10.0, 5.0) // 出弧切点
// calculated_bulge ≈ 1.0    // 计算后的凸度值（90度圆弧）
```

### 示例 2: 180 度角（共线）

```cpp
D2_Point prev = {0.0, 0.0};
D2_Point curr = {10.0, 0.0};
D2_Point next = {20.0, 0.0};  // 共线
double bulge = 5.0;

// 结果：
// 由于点积接近 1.0（共线），函数返回回退值
// in_tangent = curr
// out_tangent = curr
// calculated_bulge = 0.0
```

## 在 extractProfileFromElement 中的使用

```cpp
// 地址: 0x10694255
// 在遍历所有点时，对每个有凸度的点调用此函数
sub_10690FC0(
    &prev_point,           // 前一个点
    &current_point,        // 当前点（有 FRADIUS）
    &next_point,           // 下一个点
    prev_bulge_value,      // 前一个点的凸度值
    &in_arc_tangent,       // 输出：入弧切点
    &out_arc_tangent,      // 输出：出弧切点
    &calculated_bulge      // 输出：计算后的凸度值
);

// 然后添加切点到 Profile
D2_Profile::addSpan(temp_profile, 0.0, &in_arc_tangent);      // 直线段
D2_Profile::addSpan(temp_profile, calculated_bulge, &out_arc_tangent);  // 圆弧段
```

## 与 Rust 实现的对应关系

### Rust 版本的实现

```rust
pub fn calculate_fillet_arc(
    &self,
    prev_vertex: &Vertex,
    vertex: &Vertex,
    next_vertex: &Vertex,
) -> Option<FilletResult> {
    // 1. 计算方向向量
    let v1 = Vec2::new(vertex.x - prev_vertex.x, vertex.y - prev_vertex.y);
    let v2 = Vec2::new(next_vertex.x - vertex.x, next_vertex.y - vertex.y);
    
    // 2. 标准化向量
    let v1_norm = v1.normalize();
    let v2_norm = v2.normalize();
    
    // 3. 计算夹角
    let half_angle = dot_product.acos() / 2.0;
    
    // 4. 计算切点距离
    let tangent_distance = radius / tan_half_angle;
    
    // 5. 计算切点
    let tangent1 = vertex_pos - v1_norm * tangent_distance;
    let tangent2 = vertex_pos + v2_norm * tangent_distance;
    
    // 6. 计算圆心和圆弧
    // ...
}
```

### 主要差异

| 特性 | DLL 实现 | Rust 实现 |
|------|----------|-----------|
| **输入** | 凸度值（bulge） | 直接半径值（f32） |
| **切点距离计算** | `bulge * sqrt((1+cos)/(1-cos))` | `radius / tan(half_angle)` |
| **凸度值计算** | ✅ 有（用于 Profile） | ❌ 无 |
| **方向判断** | 叉积判断 | 叉积判断 |
| **回退机制** | ✅ 有（返回当前点） | ✅ 有（返回 None） |

## 关键发现

### 1. 凸度值与半径的关系

DLL 实现使用凸度值（bulge），而 Rust 实现使用直接半径值。两者之间的转换关系：

```
bulge = tan(span_angle / 4)
radius = tangent_distance * tan(half_angle)
```

### 2. 切点距离的计算

DLL 实现使用公式：
```
tangent_distance = bulge * sqrt((1 + cos(θ)) / (1 - cos(θ)))
```

Rust 实现使用公式：
```
tangent_distance = radius / tan(half_angle)
```

两者在数学上等价，但计算方式不同。

### 3. 最终凸度值的用途

计算出的 `calculated_bulge` 值用于 Profile 的 `gm_AddSpan()` 调用：
- 这个值考虑了实际的切点位置
- 这个值包含了方向信息（正负号）
- 这个值用于在 Profile 中表示圆弧段

### 4. 回退机制

如果计算失败（共线、边长度过小等），函数返回：
- 切点 = 当前点（相当于没有圆角）
- 凸度值 = 0.0（表示直线段）

这确保了函数总是返回有效的结果。

## 总结

`calculateFilletArcTangentPoints` 函数是 FRADIUS 圆角处理的核心算法，它：

1. **计算切点位置**：根据凸度值和夹角计算入弧和出弧切点
2. **处理方向**：考虑顺时针/逆时针方向
3. **计算最终凸度值**：用于 Profile 中的圆弧表示
4. **提供回退机制**：确保总是返回有效结果

该函数在 `extractProfileFromElement` 中被调用，用于将 FRADIUS 圆角转换为 Profile 中的圆弧段，是 PLOOP 到几何体转换流程中的关键环节。












