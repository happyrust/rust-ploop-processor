# gm_CreateProfile 入口分析 - PLOOP 到几何体转换流程

## 概述

本文档从 `gm_CreateProfile` 函数作为入口点，分析 PLOOP 数据如何转换成几何体（Profile）和截面（Cross Section）的完整处理流程。

## 1. 函数入口点

### 1.1 gm_CreateProfile 函数签名

```cpp
unsigned int __cdecl gm_CreateProfile(const D2_Point &point)
```

- **地址**: `0x106c01b4` (thunk)
- **实际实现**: 在 `libgm.dll` 中（导入函数）
- **功能**: 创建一个新的 Profile，以给定的 2D 点为起点
- **返回值**: Profile ID（无符号整数）

### 1.2 相关函数

- `gm_CreateProfile(const D2_Profile &profile)` - 从完整 Profile 对象创建
- `gm_AddSpan(double bulge, const D2_Point &point, unsigned int profile)` - 添加线段/圆弧段
- `gm_AddEndSpan(double bulge, unsigned int profile)` - 结束 Profile 定义

## 2. 调用链分析

### 2.1 主要调用者

#### 函数 1: `sub_10690A70` (从数据库元素创建 Profile)

**地址**: `0x10690A70`  
**大小**: `0x541` (1345 字节)  
**功能**: 从数据库元素（PLOOP/LOOP）创建 Profile 和 Extrusion

**关键流程**:

```cpp
sub_10690A70(unsigned int *output_geometry_id)
{
    // 1. 初始化
    DB_Ref ref;
    int point_count = 0;
    D3_Point first_point, current_point;
    D3_Vector normal_vector, direction_vector;
    
    // 2. 遍历数据库元素
    sub_1068D990();  // 保存数据库状态
    if (sub_1068E8E0(&ref, 1)) {  // 开始遍历
        do {
            // 3. 获取元素类型
            int element_type = sub_1068EBC0(642215);  // DGETI - 获取类型
            
            // 4. 检查是否为 PLOOP/LOOP 相关元素
            if (element_type == 813985 || element_type == 719964) {
                // 5. 提取位置属性 (545713 = POS 属性哈希)
                if (sub_1068ED00(&current_point, 545713, 3)) {
                    point_count++;
                    
                    // 6. 计算法向量（用于确定截面平面）
                    if (point_count == 1) {
                        first_point = current_point;
                    } else {
                        // 计算方向向量
                        direction = current_point - previous_point;
                        // 计算法向量（叉积）
                        normal = cross(previous_direction, direction);
                    }
                }
            }
            DRETUR();  // 返回，继续下一个元素
        } while (sub_1068E8E0(&ref, 0));  // 继续遍历
    }
    sub_1068D9B0();  // 恢复数据库状态
    
    // 7. 如果有足够的点（>= 3）且法向量有效
    if (point_count >= 3 && normal_vector != 0) {
        // 8. 创建坐标变换（将截面投影到 XY 平面）
        D3_Transform transform;
        transform.takeToZAxis(normal_vector);  // 将法向量对齐到 Z 轴
        D3_Transform inverse_transform = transform.invert();
        
        // 9. 第二次遍历：创建 Profile
        Profile profile_id = 0;
        sub_1068D990();
        if (sub_1068E8E0(&ref, 1)) {
            do {
                int element_type = sub_1068EBC0(642215);
                if (element_type == 813985 || element_type == 719964) {
                    if (sub_1068ED00(&current_point, 545713, 3)) {
                        // 10. 变换到 2D 平面
                        D2_Point point_2d = transform * current_point;
                        
                        // 11. 添加到 Profile
                        if (profile_id == 0) {
                            profile_id = gm_CreateProfile(point_2d);
                        } else {
                            gm_AddSpan(0.0, point_2d, profile_id);
                        }
                    }
                }
                DRETUR();
            } while (sub_1068E8E0(&ref, 0));
        }
        sub_1068D9B0();
        
        // 12. 结束 Profile
        gm_AddEndSpan(0.0, profile_id);
        
        // 13. 创建 Extrusion（拉伸体）
        unsigned int extrusion_id = gm_CreateExtrusion(profile_id, 0.99);
        
        // 14. 应用变换
        unsigned int transform_id = gm_CreateTransform();
        gm_SetTransform(transform_id, inverse_transform);
        
        // 15. 组合几何体
        gm_AddMember(extrusion_id, transform_id, *output_geometry_id);
    }
}
```

**关键属性哈希值**:
- `642215` - 元素类型属性
- `813985` - PLOOP 元素类型（推测）
- `719964` - LOOP 元素类型（推测）
- `545713` - POS（位置）属性哈希

#### 函数 2: `sub_10691300` (从点数组创建 Profile)

**地址**: `0x10691300`  
**大小**: `0x106` (262 字节)  
**功能**: 从点数组和凸度数组创建 Profile

**关键流程**:

```cpp
sub_10691300(
    D2_Point *points,      // 点数组
    double *bulges,        // 凸度数组（用于圆弧）
    unsigned int *profile_id,
    char reverse_order     // 是否反向
)
{
    int start, end, step;
    if (reverse_order) {
        start = (points_end - points_start) / 16 - 1;
        end = -1;
        step = -1;
    } else {
        start = 0;
        end = (points_end - points_start) / 16;
        step = 1;
    }
    
    bool is_first = true;
    for (int i = start; i != end; i += step) {
        D2_Point *point = points + i * 16;
        double bulge = bulges[i * 8];
        
        if (is_first) {
            *profile_id = gm_CreateProfile(*point);
            is_first = false;
        } else {
            gm_AddSpan(bulge, *point, *profile_id);
        }
    }
    
    // 添加最后一个凸度
    double last_bulge = bulges[(bulges_end - bulges_start) / 8 - 1];
    gm_AddEndSpan(last_bulge, *profile_id);
}
```

### 2.2 数据库操作函数

#### sub_1068E8E0 - 遍历数据库元素

```cpp
int sub_1068E8E0(DB_Ref *ref, int start_flag)
{
    if (start_flag) {
        // 开始遍历：查找第一个元素
        int attr_hash = 11547609;  // 可能是 PLOOP/LOOP 相关
        int direction = 1;
        DFIND(&attr_hash, &direction);
    } else {
        // 继续遍历：查找下一个元素
        int attr_hash = 942746;   // 下一个元素标记
        int direction = 1;
        DFIND(&attr_hash, &direction);
    }
    
    if (error_occurred()) return 0;
    
    // 获取找到的元素引用
    int attr_hash = 535968;
    DB_Ref found_ref;
    DGETF(&attr_hash, &found_ref);
    *ref = found_ref;
    return 1;
}
```

#### sub_1068EBC0 - 获取元素类型

```cpp
int sub_1068EBC0(int attr_hash)
{
    int type;
    DGETI(&attr_hash, &type);  // Get Integer Attribute
    return (error_occurred()) ? 0 : type;
}
```

#### sub_1068ED00 - 获取属性值

```cpp
bool sub_1068ED00(void *output, int attr_hash, int count)
{
    if (count < 1) return false;
    
    char buffer[1600];
    int actual_count = count;
    DGETRA(&attr_hash, buffer, &actual_count);  // Get Real Array Attribute
    
    if (actual_count > 0) {
        memcpy(output, buffer, 8 * actual_count);  // 复制 double 值
    }
    
    return (!error_occurred() && actual_count == count);
}
```

## 3. PLOOP 到几何体的完整转换流程

### 3.1 数据提取阶段

```
PLOOP 数据库节点
    ↓
sub_1068A1D0 (入口包装)
    ↓
sub_10690A70 (主处理函数)
    ↓
sub_1068E8E0 (遍历元素)
    ├─→ DFIND (查找 PLOOP/LOOP 元素)
    └─→ DGETF (获取元素引用)
    ↓
sub_1068EBC0 (获取类型)
    └─→ DGETI (检查是否为 813985/719964)
    ↓
sub_1068ED00 (提取坐标)
    └─→ DGETRA (获取 POS 属性，哈希 545713)
    ↓
收集所有点，计算法向量
```

### 3.2 几何构造阶段

```
计算截面平面法向量
    ├─→ 通过前三个点计算
    └─→ 使用叉积确定法向量方向
    ↓
创建坐标变换
    ├─→ takeToZAxis (将法向量对齐到 Z 轴)
    └─→ invert (保存逆变换)
    ↓
第二次遍历创建 Profile
    ├─→ 变换每个点到 2D 平面
    ├─→ gm_CreateProfile (第一个点)
    ├─→ gm_AddSpan (后续点，bulge=0 表示直线)
    └─→ gm_AddEndSpan (结束)
    ↓
创建 Extrusion
    ├─→ gm_CreateExtrusion (拉伸高度 0.99)
    ├─→ gm_CreateTransform (创建变换)
    ├─→ gm_SetTransform (应用逆变换)
    └─→ gm_AddMember (组合到输出几何体)
```

### 3.3 截面生成的关键步骤

#### 步骤 1: 确定截面平面

```cpp
// 通过前三个点计算法向量
D3_Vector v1 = point2 - point1;
D3_Vector v2 = point3 - point2;
D3_Vector normal = cross(v1, v2);
normal = normalize(normal);
```

#### 步骤 2: 投影到 2D 平面

```cpp
// 创建变换矩阵，将法向量对齐到 Z 轴
D3_Transform transform;
transform.takeToZAxis(normal);

// 变换每个点到 2D 平面
D3_Point point_3d = ...;
D3_Point point_transformed = transform * point_3d;
D2_Point point_2d = point_transformed;  // 丢弃 Z 坐标
```

#### 步骤 3: 构建 Profile

```cpp
// 创建 Profile
unsigned int profile = gm_CreateProfile(first_point_2d);

// 添加后续点
for (each remaining point) {
    gm_AddSpan(bulge, point_2d, profile);
}

// 结束 Profile
gm_AddEndSpan(last_bulge, profile);
```

#### 步骤 4: 创建 3D 几何体

```cpp
// 创建拉伸体（Extrusion）
unsigned int extrusion = gm_CreateExtrusion(profile, height);

// 应用逆变换，恢复到原始坐标系
unsigned int transform_id = gm_CreateTransform();
gm_SetTransform(transform_id, inverse_transform);

// 组合几何体
gm_AddMember(extrusion, transform_id, output_geometry);
```

## 4. 与 LISTOP 的关系

### 4.1 数据来源对比

| 函数 | 数据来源 | 处理方式 |
|------|----------|----------|
| `LISTOP` | PLOOP 节点 | 提取坐标数组和属性，使用缓存 |
| `sub_10690A70` | PLOOP 节点 | 直接遍历，实时提取坐标 |

### 4.2 可能的调用关系

虽然 `sub_10690A70` 没有直接调用 `LISTOP`，但它们都处理 PLOOP 数据：

1. **LISTOP 路径**:
   ```
   PLOOP → LISTOP → 坐标数组 → MBXARC/MBXSAN → SET2D → Profile
   ```

2. **gm_CreateProfile 路径**:
   ```
   PLOOP → sub_10690A70 → 直接提取 → gm_CreateProfile → Extrusion
   ```

### 4.3 使用场景推测

- **LISTOP**: 用于复杂的几何处理，需要 FRADIUS 处理、SET2D 整理等
- **gm_CreateProfile**: 用于简单的截面生成，直接从点创建 Profile

## 5. 关键数据结构

### 5.1 D2_Point (2D 点)

```cpp
struct D2_Point {
    double x;
    double y;
};
```

### 5.2 D3_Point (3D 点)

```cpp
struct D3_Point {
    double x;
    double y;
    double z;
};
```

### 5.3 D2_Profile (2D 轮廓)

```cpp
class D2_Profile {
    vector<D2_Span> spans;  // 线段和圆弧段
    // ...
};
```

### 5.4 D2_Span (2D 段)

```cpp
class D2_Span {
    D2_Point first;   // 起点
    D2_Point last;    // 终点
    double bulge;     // 凸度（0=直线，非0=圆弧）
    // ...
};
```

## 6. 属性哈希值参考

根据代码分析，以下哈希值对应特定属性：

- `642215` - 元素类型属性
- `813985` - PLOOP 元素类型（推测）
- `719964` - LOOP 元素类型（推测）
- `545713` - POS（位置）属性
- `11547609` - PLOOP/LOOP 遍历起始标记
- `942746` - 下一个元素标记
- `535968` - 元素引用属性

## 7. 调试和验证

### 7.1 关键断点位置

1. `0x10690A70` - 主处理函数入口
2. `0x10690EDB` - `gm_CreateProfile` 调用
3. `0x10690F26` - `gm_CreateExtrusion` 调用
4. `0x10690F5D` - `gm_AddMember` 调用

### 7.2 调试字符串

- `" gm_CreateProfile: "` (地址 `0x10b51970`) - Profile 创建日志

## 8. 与 Rust 实现的对应关系

### 8.1 当前 Rust 实现

Rust 实现主要关注：
- PLOOP 解析（`parser.rs`）
- FRADIUS 处理（`fradius.rs`）
- Set2d 处理（`set2d.rs`）
- SVG 生成（`svg_generator.rs`）

### 8.2 缺失的功能

1. **3D 几何体生成**
   - Rust 版本目前只生成 2D SVG
   - 需要实现 Extrusion 生成

2. **坐标变换**
   - 需要实现 `takeToZAxis` 等变换函数
   - 需要处理 3D 到 2D 的投影

3. **Profile 对象管理**
   - 需要实现 Profile ID 管理
   - 需要实现 Span 添加逻辑

### 8.3 建议的实现方向

1. **扩展 Processor**
   ```rust
   impl PloopProcessor {
       pub fn create_profile_3d(&self, vertices: &[Vertex]) -> Profile3D {
           // 计算法向量
           // 创建变换
           // 生成 Profile
       }
   }
   ```

2. **添加几何模块**
   ```rust
   mod geometry {
       pub struct Profile3D { ... }
       pub struct Extrusion { ... }
       pub struct Transform3D { ... }
   }
   ```

## 9. 总结

### 9.1 关键发现

1. **gm_CreateProfile 是创建 Profile 的入口**
   - 接受单个 2D 点作为起点
   - 通过 `gm_AddSpan` 添加后续点
   - 通过 `gm_AddEndSpan` 结束定义

2. **sub_10690A70 是主要的转换函数**
   - 从数据库元素提取点
   - 计算截面平面
   - 创建 Profile 和 Extrusion

3. **转换流程**
   - 提取 3D 点 → 计算法向量 → 投影到 2D → 创建 Profile → 拉伸 → 变换回 3D

### 9.2 对 Rust 实现的启示

1. **需要实现 3D 几何支持**
2. **需要实现坐标变换**
3. **可以考虑两种路径**：
   - 简单路径：直接创建 Profile（类似 `sub_10690A70`）
   - 复杂路径：通过 SET2D 处理（类似 LISTOP 路径）

## 10. 参考

- `docs/analysis/LISTOP_CallChain_Analysis.md` - LISTOP 调用链分析
- `docs/analysis/FRADIUS_Core_DLL_Analysis.md` - FRADIUS 处理流程
- IDA Pro 数据库: `Core3D.dll` (基址 `0x10000000`)


