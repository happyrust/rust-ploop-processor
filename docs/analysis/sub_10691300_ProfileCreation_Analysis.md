# sub_10691300 截面生成算法分析

## 函数基本信息

- **地址**: `0x10691300`
- **函数名**: `sub_10691300` (建议重命名为 `createProfileFromPoints`)
- **大小**: `0x106` (262 字节)
- **调用约定**: `__cdecl`
- **功能**: 从点数组和凸度数组创建 Profile（截面轮廓）

## 函数签名

```cpp
void __cdecl sub_10691300(
    _DWORD *points_array,        // a1: 点数组指针（包含起始和结束指针）
    _DWORD *bulges_array,        // a2: 凸度数组指针（包含起始和结束指针）
    unsigned int *profile_id,    // a3: 输出的 Profile ID
    char reverse_order           // a4: 是否反向遍历（0=正向，非0=反向）
)
```

### 参数说明

- **points_array**: 指向包含两个指针的结构体
  - `points_array[0]`: 点数组起始地址
  - `points_array[1]`: 点数组结束地址
  - 每个点占 16 字节（`D2_Point` 结构，包含 x, y 坐标）

- **bulges_array**: 指向包含两个指针的结构体
  - `bulges_array[0]`: 凸度数组起始地址
  - `bulges_array[1]`: 凸度数组结束地址
  - 每个凸度值占 8 字节（`double` 类型）

- **profile_id**: 输出的 Profile ID（通过指针返回）

- **reverse_order**: 遍历方向标志
  - `0`: 正向遍历（从第一个点到最后一个点）
  - `非0`: 反向遍历（从最后一个点到第一个点）

## 算法流程详解

### 阶段 1: 初始化遍历参数

根据 `reverse_order` 参数决定遍历方向：

#### 情况 A: 反向遍历 (reverse_order != 0)

```cpp
v4 = points_array;                    // 保存点数组指针
v5 = -1;                              // 结束索引（-1表示到数组开头）
v6 = 0;                               // 步长偏移（用于计算凸度索引）
v11 = -1;                             // 步长（-1表示反向）
v7 = ((points_array[1] - points_array[0]) >> 4) - 1;  // 起始索引（最后一个点的索引）
```

**计算说明**:
- `(points_array[1] - points_array[0]) >> 4`: 计算点的数量（每个点16字节）
- `- 1`: 转换为最后一个点的索引（0-based）

#### 情况 B: 正向遍历 (reverse_order == 0)

```cpp
v6 = -1;                              // 步长偏移
v7 = 0;                                // 起始索引（第一个点）
v11 = 1;                               // 步长（1表示正向）
v5 = (points_array[1] - points_array[0]) >> 4;  // 结束索引（点数量）
v4 = points_array;                    // 保存点数组指针
```

### 阶段 2: 遍历点数组并创建 Profile

```cpp
v10 = 1;        // 标记是否为第一个点
v12 = v7;        // 当前索引

if (v7 != v5) {  // 如果起始索引不等于结束索引（有至少一个点）
    v8 = 16 * v7;                    // 计算第一个点的字节偏移
    v9 = 8 * (v7 + v6);              // 计算第一个凸度值的字节偏移
    
    while (1) {
        if (v10) {
            // 第一个点：创建 Profile
            *profile_id = gm_CreateProfile((const struct D2_Point *)(v8 + *v4));
            v10 = 0;  // 标记已创建 Profile
        } else {
            // 后续点：添加段（Span）
            double bulge = (double)v11 * *(double *)(*bulges_array + v9);
            gm_AddSpan(bulge, (const struct D2_Point *)(v8 + *v4), *profile_id);
        }
        
        // 更新索引和偏移
        v8 += 16 * v11;    // 移动到下一个点（每个点16字节）
        v9 += 8 * v11;     // 移动到下一个凸度值（每个凸度8字节）
        v12 += v11;        // 更新当前索引
        
        if (v12 == v5)     // 检查是否到达结束索引
            break;
        
        v4 = points_array; // 重新加载点数组指针
    }
}
```

**关键算法点**:

1. **第一个点的处理**:
   - 调用 `gm_CreateProfile()` 创建新的 Profile
   - 传入第一个点的地址 `(v8 + *v4)`
   - 设置 `v10 = 0` 标记后续点不再创建 Profile

2. **后续点的处理**:
   - 调用 `gm_AddSpan()` 添加段
   - 凸度值计算：`bulge = v11 * bulges_array[v9]`
     - 正向遍历：`v11 = 1`，凸度值不变
     - 反向遍历：`v11 = -1`，凸度值取反（因为方向相反）

3. **索引计算**:
   - 点偏移：`v8 = 16 * index`（每个点16字节）
   - 凸度偏移：`v9 = 8 * (index + v6)`（每个凸度8字节）
     - 正向：`v6 = -1`，所以 `v9 = 8 * (index - 1)`（使用前一个点的凸度）
     - 反向：`v6 = 0`，所以 `v9 = 8 * index`（使用当前点的凸度）

### 阶段 3: 结束 Profile

```cpp
// 计算最后一个凸度值的偏移
int last_bulge_index = (bulges_array[1] - bulges_array[0]) >> 3 - 1;
double last_bulge = (double)v11 * *(double *)(*bulges_array + 8 * last_bulge_index);

// 结束 Profile
gm_AddEndSpan(last_bulge, *profile_id);
```

**说明**:
- `(bulges_array[1] - bulges_array[0]) >> 3`: 计算凸度数组的元素数量（每个凸度8字节）
- `- 1`: 转换为最后一个凸度值的索引
- `v11 * last_bulge`: 根据遍历方向调整凸度值符号

## 数据结构

### D2_Point 结构

```cpp
struct D2_Point {
    double x;  // 8 字节
    double y;  // 8 字节
    // 总计 16 字节
};
```

### 点数组结构

```cpp
struct PointsArray {
    D2_Point *start;  // points_array[0]
    D2_Point *end;    // points_array[1]
};
```

### 凸度数组结构

```cpp
struct BulgesArray {
    double *start;  // bulges_array[0]
    double *end;    // bulges_array[1]
};
```

## 凸度（Bulge）说明

凸度值用于表示两点之间的曲线类型：

- **bulge = 0.0**: 直线段
- **bulge > 0.0**: 圆弧段（顺时针方向）
- **bulge < 0.0**: 圆弧段（逆时针方向）
- **|bulge|**: 表示圆弧的"弯曲程度"

凸度值与圆弧参数的关系：
```
bulge = tan(span_angle / 4)
```

其中 `span_angle` 是圆弧的跨度角（弧度）。

## 调用示例

### 示例 1: 正向创建 Profile

```cpp
D2_Point points[] = {
    {0.0, 0.0},
    {10.0, 0.0},
    {10.0, 10.0},
    {0.0, 10.0}
};

double bulges[] = {0.0, 0.0, 0.0, 0.0};  // 全部是直线

_DWORD points_array[2] = {(DWORD)points, (DWORD)(points + 4)};
_DWORD bulges_array[2] = {(DWORD)bulges, (DWORD)(bulges + 4)};
unsigned int profile_id = 0;

sub_10691300(points_array, bulges_array, &profile_id, 0);

// 结果：
// 1. gm_CreateProfile(points[0]) -> profile_id = 1
// 2. gm_AddSpan(0.0, points[1], 1)
// 3. gm_AddSpan(0.0, points[2], 1)
// 4. gm_AddSpan(0.0, points[3], 1)
// 5. gm_AddEndSpan(0.0, 1)
```

### 示例 2: 反向创建 Profile（用于孔洞）

```cpp
// 相同的点和凸度数组
sub_10691300(points_array, bulges_array, &profile_id, 1);

// 结果：
// 1. gm_CreateProfile(points[3]) -> profile_id = 2
// 2. gm_AddSpan(-bulges[2], points[2], 2)  // 注意凸度取反
// 3. gm_AddSpan(-bulges[1], points[1], 2)
// 4. gm_AddSpan(-bulges[0], points[0], 2)
// 5. gm_AddEndSpan(-bulges[3], 2)
```

## 在 createGeometryFromPloop 中的使用

### 调用位置 1: 创建第一个截面

```cpp
// 地址: 0x106963d2
sub_10691300(&profile_points_array, &profile_bulges_array, &profile_geometry_id, 0);
```

- **目的**: 从提取的 Profile 数据创建第一个截面
- **方向**: 正向（`reverse_order = 0`）
- **后续**: 使用创建的 Profile ID 创建 ExtrusionGroup

### 调用位置 2: 添加后续截面（无偏移）

```cpp
// 地址: 0x106963a5
sub_10691300(&profile_points_array, &profile_bulges_array, &profile_geometry_id, 1);
```

- **目的**: 直接添加曲线到主 ExtrusionGroup
- **方向**: 反向（`reverse_order = 1`）
- **原因**: 可能需要反向顺序来正确连接

### 调用位置 3: 创建新截面（有偏移）

```cpp
// 地址: 0x1069631c
sub_10691300(&section_profile_points, &section_profile_bulges, &section_profile_id, 0);
```

- **目的**: 为有高度偏移的截面创建新的 Profile
- **方向**: 正向（`reverse_order = 0`）

### 调用位置 4: 处理孔洞

```cpp
// 地址: 0x106969c7
sub_10691300(&hole_profile_points, &hole_profile_bulges, &hole_profile_geometry_id, 
              reverse_flag);
```

- **目的**: 从孔洞的 Profile 数据创建几何对象
- **方向**: 根据 `reverse_flag` 决定（可能根据方向属性确定）

## 算法复杂度

- **时间复杂度**: O(n)，其中 n 是点的数量
- **空间复杂度**: O(1)，只使用固定数量的局部变量

## 关键发现

### 1. 凸度索引的偏移

正向遍历时，凸度索引有 `-1` 的偏移：
- 点 `i` 使用凸度 `bulges[i-1]`
- 这是因为凸度值表示"从前一个点到当前点"的曲线类型

反向遍历时，凸度索引没有偏移：
- 点 `i` 使用凸度 `bulges[i]`
- 但凸度值会被取反（`v11 = -1`）

### 2. 反向遍历的凸度取反

当 `reverse_order != 0` 时：
- 凸度值会被乘以 `-1`（通过 `v11`）
- 这确保了反向遍历时圆弧方向正确

### 3. Profile 的闭合

函数通过 `gm_AddEndSpan()` 添加最后一个凸度值来闭合 Profile：
- 最后一个凸度值连接最后一个点和第一个点
- 这确保了 Profile 是一个闭合的环

## 与 Rust 实现的对应关系

### 当前 Rust 实现

Rust 版本在 `processor.rs` 中处理顶点和圆弧：

```rust
pub fn process_ploop(&self, vertices: &[Vertex]) -> (Vec<Vertex>, Vec<ArcInfo>, Vec<FradiusReport>) {
    // 处理 FRADIUS，生成圆弧
    // 但还没有创建 Profile 对象
}
```

### 需要实现的功能

1. **Profile 创建**:
   ```rust
   pub fn create_profile_from_points(
       points: &[Vec2],
       bulges: &[f64],
       reverse: bool
   ) -> ProfileId {
       // 实现 sub_10691300 的逻辑
   }
   ```

2. **凸度计算**:
   ```rust
   fn calculate_bulge(arc: &ArcInfo) -> f64 {
       // 从圆弧信息计算凸度值
       // bulge = tan(sweep_angle / 4)
   }
   ```

3. **Profile 管理**:
   ```rust
   struct Profile {
       id: ProfileId,
       spans: Vec<Span>,
   }
   
   struct Span {
       start: Vec2,
       end: Vec2,
       bulge: f64,
   }
   ```

## 总结

`sub_10691300` 是截面生成的核心算法，它：

1. **从点数组和凸度数组创建 Profile**
2. **支持正向和反向遍历**（用于处理外环和内环）
3. **正确处理凸度值的符号**（根据遍历方向调整）
4. **通过 gm_AddEndSpan 闭合 Profile**

该函数在 `createGeometryFromPloop` 中被多次调用，用于：
- 创建第一个截面
- 添加后续截面
- 处理孔洞

算法简洁高效，时间复杂度为 O(n)，是 PLOOP 到几何体转换流程中的关键环节。

