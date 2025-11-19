# FRADIUS 在 extractProfileFromElement 算法中的使用分析

## 概述

`extractProfileFromElement` 函数（地址 `0x10693A40`）是截面生成的核心函数，它从数据库元素中提取 2D Profile。FRADIUS（圆角半径）在这个算法中通过**凸度（Bulge）值**来表示和处理。

## FRADIUS 的数据表示

### 1. 凸度（Bulge）属性

FRADIUS 在数据库中存储为**凸度属性**（BULGE）：

- **属性哈希**: `611394` = `"BULGE"`
- **数据类型**: `double` (8 字节)
- **存储位置**: 每个 PAVE 元素的属性中

### 2. 凸度值的含义

凸度值表示两点之间的曲线类型：

```
bulge = tan(span_angle / 4)
```

其中：
- `span_angle`: 圆弧的跨度角（弧度）
- `bulge = 0.0`: 直线段
- `bulge > 0.0`: 圆弧段（顺时针方向）
- `bulge < 0.0`: 圆弧段（逆时针方向）
- `|bulge|`: 表示圆弧的"弯曲程度"

## FRADIUS 处理流程

### 阶段 1: 提取凸度值

```cpp
// 地址: 0x10693bed
// 提取当前 PAVE 元素的凸度属性（611394 = BULGE）
current_bulge_value = sub_1068EBF0(611394);
```

**关键代码位置**:
- `0x10693bed`: 提取凸度值
- `0x10693e7a`: 将凸度值添加到凸度数组

### 阶段 2: 存储凸度值

凸度值被存储在动态数组中：

```cpp
// v62 = bulges_array (凸度数组)
// 每个凸度值占 8 字节（double）
*bulges_array[1] = current_bulge_value;
bulges_array[1]++;  // 移动到下一个位置
```

**数据结构**:
```cpp
struct BulgesArray {
    double *start;  // 起始地址
    double *end;    // 结束地址（动态扩展）
};
```

### 阶段 3: 计算 FRADIUS 圆角切点

当遍历所有点并构建 Profile 时，对于每个有凸度的点，调用 `sub_10690FC0` 计算圆角的切点：

```cpp
// 地址: 0x10694255
sub_10690FC0(
    &prev_point,           // a1: 前一个点
    &current_point,        // a2: 当前点（有 FRADIUS）
    &next_point,          // a3: 下一个点
    prev_bulge_value,     // a4: 前一个点的凸度值（作为 FRADIUS 半径）
    &in_arc_tangent,      // a5: 输出 - 入弧切点
    &out_arc_tangent,     // a6: 输出 - 出弧切点
    &calculated_bulge     // a7: 输出 - 计算后的凸度值
);
```

### 阶段 4: 添加切点到 Profile

计算出的切点被添加到 Profile 中：

```cpp
// 地址: 0x106942ca
// 添加入弧切点（直线段，bulge=0）
if (distance(last_added_point, in_arc_tangent) > tolerance) {
    D2_Profile::addSpan(temp_profile, 0.0, &in_arc_tangent);
}

// 地址: 0x10694317
// 添加出弧切点（圆弧段，使用计算后的凸度值）
if (distance(in_arc_tangent, out_arc_tangent) > tolerance) {
    D2_Profile::addSpan(temp_profile, calculated_bulge, &out_arc_tangent);
}
```

## sub_10690FC0 函数详解

### 函数签名

```cpp
void __cdecl sub_10690FC0(
    struct D2_Point *prev_point,      // a1: 前一个点
    struct D2_Point *current_point,   // a2: 当前点（有 FRADIUS）
    struct D2_Point *next_point,      // a3: 下一个点
    long double bulge_value,          // a4: 凸度值（FRADIUS 半径）
    struct D2_Point *in_tangent,      // a5: 输出 - 入弧切点
    struct D2_Point *out_tangent,     // a6: 输出 - 出弧切点
    double *calculated_bulge          // a7: 输出 - 计算后的凸度值
)
```

### 算法步骤

#### 步骤 1: 初始化切点

```cpp
// 地址: 0x10690fd9 - 0x10691006
// 初始切点设置为当前点（如果计算失败，使用当前点作为回退）
*in_tangent = *current_point;
*out_tangent = *current_point;
*calculated_bulge = 0.0;  // 初始化为直线
```

#### 步骤 2: 计算方向向量

```cpp
// 地址: 0x10691011 - 0x1069101f
// 计算从前一个点到当前点的向量
D2_Vector v1 = current_point - prev_point;

// 计算从当前点到下一个点的向量
D2_Vector v2 = next_point - current_point;
```

#### 步骤 3: 验证条件

```cpp
// 地址: 0x10691072
// 检查以下条件：
// 1. 凸度值绝对值 > 0.000001（有有效的 FRADIUS）
// 2. v1 的长度 > 0.000001（前一条边有效）
// 3. v2 的长度 > 0.000001（后一条边有效）
if (fabs(bulge_value) > 0.000001 && 
    v1.length_squared() > 0.000001 && 
    v2.length_squared() > 0.000001) {
    // 继续计算
}
```

#### 步骤 4: 标准化方向向量

```cpp
// 地址: 0x10691081 - 0x1069108f
// 获取单位向量
D2_Vector v1_unit = v1.normalize();
D2_Vector v2_unit = v2.normalize();
```

#### 步骤 5: 计算夹角和切点距离

```cpp
// 地址: 0x106910c2 - 0x106910cb
// 计算两个向量的点积（用于计算夹角）
double dot_product = v1_unit.dot(v2_unit);

// 计算夹角的一半
double half_angle = acos(dot_product) / 2.0;

// 计算切点距离
// 如果凸度值 <= 0，直接使用绝对值
// 否则使用公式：bulge * sqrt((1+cos)/(1-cos))
double tangent_distance;
if (bulge_value <= 0.000001) {
    tangent_distance = fabs(bulge_value);
} else {
    tangent_distance = bulge_value * sqrt((dot_product + 1.0) / (1.0 - dot_product));
}
```

#### 步骤 6: 计算切点位置

```cpp
// 地址: 0x1069112d - 0x10691171
// 入弧切点：从当前点沿 v1 的反方向移动 tangent_distance
in_tangent = current_point - v1_unit * tangent_distance;

// 出弧切点：从当前点沿 v2 的方向移动 tangent_distance
out_tangent = current_point + v2_unit * tangent_distance;
```

#### 步骤 7: 计算最终的凸度值

```cpp
// 地址: 0x10691174 - 0x106911ca
// 计算两个切点之间的向量
D2_Vector tangent_vector = out_tangent - in_tangent;
double tangent_length = tangent_vector.length();

if (tangent_length >= 0.000001) {
    // 计算凸度值
    double ratio = (2.0 * bulge_value) / tangent_length;
    double ratio_squared = ratio * ratio;
    
    if (bulge_value <= 0.0) {
        // 负凸度（逆时针圆弧）
        calculated_bulge = ratio + sqrt(ratio_squared - 1.0);
        if (is_clockwise) {
            calculated_bulge = 1.0 / calculated_bulge;
        }
    } else {
        // 正凸度（顺时针圆弧）
        calculated_bulge = ratio - sqrt(ratio_squared - 1.0);
        if (is_clockwise) {
            calculated_bulge = -calculated_bulge;
        }
    }
}
```

## 在 extractProfileFromElement 中的完整流程

### 1. 数据收集阶段

```cpp
// 遍历所有 PAVE 元素
for (each PAVE element) {
    // 提取位置
    D2_Point point = extract_position(545713);  // POS 属性
    
    // 提取凸度（FRADIUS）
    double bulge = extract_bulge(611394);  // BULGE 属性
    
    // 添加到数组
    points_array.push_back(point);
    bulges_array.push_back(bulge);
    
    // 累加坐标（用于计算质心）
    centroid_sum_x += point.x;
    centroid_sum_y += point.y;
    
    // 更新最大坐标值（用于容差计算）
    max_coordinate_abs_value = max(max_coordinate_abs_value, 
                                   fabs(point.x), fabs(point.y));
}
```

### 2. 质心计算

```cpp
// 地址: 0x10693fd9
centroid_point.x = centroid_sum_x / point_count;
centroid_point.y = centroid_sum_y / point_count;
```

### 3. 环绕方向确定

```cpp
// 地址: 0x10693ff5
// 通过叉积累加法确定环绕方向
double cross_product_sum = 0.0;
for (each consecutive three points) {
    cross_product = (point2 - point1) × (point3 - point2);
    cross_product_sum += cross_product;
}

// 根据叉积累加值确定方向
if (cross_product_sum <= 0.0) {
    // 逆时针，需要反向遍历
    traversal_step = -1;
    start_index = point_count - 1;
} else {
    // 顺时针，正向遍历
    traversal_step = 1;
    start_index = 0;
}
```

### 4. FRADIUS 圆角处理循环

```cpp
// 地址: 0x106940e0 - 0x10694372
for (current_index = start_index; current_index != end_index; 
     current_index += traversal_step) {
    
    // 获取当前点及其凸度值
    current_point = points_array[current_index];
    current_bulge = bulges_array[current_index];
    
    // 获取相邻点
    prev_point = points_array[current_index - traversal_step];
    next_point = points_array[current_index + traversal_step];
    
    // 去中心化（移动到质心位置）
    current_point -= centroid_point;
    prev_point -= centroid_point;
    next_point -= centroid_point;
    
    if (current_index == start_index) {
        // 第一个点：直接使用当前点
        last_added_point = current_point;
    } else if (current_index == start_index + traversal_step) {
        // 第二个点：直接使用当前点
        next_point_storage = current_point;
    } else {
        // 中间点：计算 FRADIUS 圆角切点
        sub_10690FC0(
            &prev_point,
            &current_point,
            &next_point,
            prev_bulge_value,  // 使用前一个点的凸度值
            &in_arc_tangent,
            &out_arc_tangent,
            &calculated_bulge
        );
        
        // 添加入弧切点（如果距离足够）
        distance_tolerance = max_coordinate_abs_value * 0.00001;
        if (distance(last_added_point, in_arc_tangent) > distance_tolerance) {
            D2_Profile::addSpan(temp_profile, 0.0, &in_arc_tangent);
            last_added_point = in_arc_tangent;
        }
        
        // 添加出弧切点（如果距离足够）
        if (distance(in_arc_tangent, out_arc_tangent) > distance_tolerance) {
            D2_Profile::addSpan(temp_profile, calculated_bulge, &out_arc_tangent);
            last_added_point = out_arc_tangent;
        }
    }
}
```

### 5. 闭合处理

```cpp
// 地址: 0x1069439e - 0x10694671
// 处理最后一个点的 FRADIUS（连接回第一个点）
sub_10690FC0(
    &second_to_last_point,
    &last_point,
    &first_point,  // 闭合：使用第一个点
    last_bulge_value,
    &in_arc_tangent,
    &out_arc_tangent,
    &calculated_bulge
);

// 添加切点
// ...

// 检查首尾点距离
first_to_last_distance = distance(first_point, last_added_point);
if (first_to_last_distance > distance_tolerance) {
    // 调整最后一个点的位置以闭合 Profile
    last_point = first_point;
}

// 闭合 Profile
D2_Profile::close(temp_profile, closing_bulge_value);
```

## 关键发现

### 1. FRADIUS 与凸度的关系

- **FRADIUS 存储为凸度值**：在数据库中，FRADIUS 不是直接存储半径值，而是存储为凸度（bulge）
- **凸度值包含方向信息**：正凸度 = 顺时针圆弧，负凸度 = 逆时针圆弧
- **凸度值包含角度信息**：`bulge = tan(span_angle / 4)`

### 2. 切点计算的关键点

- **使用前一个点的凸度值**：在 `sub_10690FC0` 中，传入的是 `prev_bulge_value`，而不是当前点的凸度值
- **切点距离计算**：基于夹角和凸度值计算切点距离
- **方向判断**：通过叉积判断圆弧方向（顺时针/逆时针）

### 3. 容差处理

- **距离容差**：`distance_tolerance = max_coordinate_abs_value * 0.00001`
- **最小距离检查**：只有当切点距离超过容差时才添加到 Profile
- **避免重复点**：防止添加距离过近的点

### 4. 去中心化处理

- **移动到质心**：所有点都减去质心坐标
- **目的**：提高数值稳定性，减少浮点误差
- **最后恢复**：通过 `D2_Profile::moveBy()` 将 Profile 移回原始位置

## 与 Rust 实现的对比

### Rust 版本的 FRADIUS 处理

Rust 版本在 `fradius.rs` 中实现了类似的算法：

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
| **FRADIUS 表示** | 凸度值（bulge） | 直接半径值（f32） |
| **切点计算** | `sub_10690FC0` | `calculate_fillet_arc` |
| **凸度计算** | 在 `sub_10690FC0` 中计算 | 未实现（需要添加） |
| **去中心化** | ✅ 有 | ❌ 无 |
| **容差处理** | 基于最大坐标值 | 固定容差值 |

## 总结

FRADIUS 在 `extractProfileFromElement` 算法中的使用流程：

1. **提取阶段**：从 PAVE 元素提取凸度属性（611394 = BULGE）
2. **存储阶段**：将凸度值存储在数组中
3. **计算阶段**：调用 `sub_10690FC0` 计算圆角切点
4. **构建阶段**：将切点添加到 Profile，形成完整的 2D 轮廓

**关键点**：
- FRADIUS 通过凸度值表示，而不是直接半径
- 切点计算考虑了夹角、方向和距离
- 使用容差避免添加重复点
- 通过去中心化提高数值稳定性

这个算法确保了 FRADIUS 圆角能够正确地转换为 2D Profile 中的圆弧段，为后续的 3D 几何体生成提供了准确的截面轮廓。












