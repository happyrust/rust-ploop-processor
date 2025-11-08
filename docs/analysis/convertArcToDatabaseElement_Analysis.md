# convertArcToDatabaseElement 函数分析

## 函数信息

- **地址**: `0x10585850`
- **原名**: `sub_10585850`
- **新名**: `convertArcToDatabaseElement`
- **大小**: `0x954` (2388 字节)
- **调用约定**: `__thiscall` (C++ 成员函数)

## 函数签名

```cpp
char __thiscall convertArcToDatabaseElement(
    ArcToDBElementConverter *this, 
    const struct DB_Ref *a2
)
```

**参数说明**:
- `this`: `ArcToDBElementConverter` 对象指针，包含圆弧几何数据和转换配置
- `a2`: `DB_Ref` 引用，指向目标数据库元素

**返回值**:
- `1`: 成功
- `0`: 失败

## 结构体定义

### ArcToDBElementConverter

```cpp
struct ArcToDBElementConverter {
    // 0x0 - 0x9F (160 字节): 未使用的填充区域
    char padding_0[160];
    
    // 0xA0 (160): 位置点 (D3_Point)
    D3_Point position;
    
    // 0xB8 (184): 中心位置点 (D3_Point)  
    D3_Point center_position;
    
    // 0xD0 (208): 曲线类型标识
    // 0 = STRA (直线)
    // 1 = THRU (通过)
    // 2 = RADI (半径)
    // 3 = BULG (凸度)
    // 4 = CENT (中心)
    // 5 = FILL (填充)
    int curve_type;
    
    // 0xD8 (216): 半径 (double)
    double radius;
    
    // 0xE0 (224): 凸度 (double)
    double bulge;
    
    // 0xE9 - 0xF1 (9 字节): 未使用的填充区域
    char padding_233[9];
    
    // 0xF2 (233): 是否处理 PLOO 标志 (bool)
    bool process_ploo_flag;
    
    // 0xF3 (240): 2D 圆弧对象 (mth2Arc)
    mth2Arc arc_2d;
    
    // 0x16B (360): 定向平面对象 (mthOrientedPlane)
    // 用于 2D 到 3D 坐标转换
    mthOrientedPlane oriented_plane;
};
```

## 函数处理流程

### 1. 初始化阶段 (0x1058589d)

```cpp
// 创建 DB_Ref 对象并复制输入参数 a2
DB_Ref::DB_Ref((DB_Ref *)v53, a2);
```

- 提取元素类型信息 (`v54`, `v55`)
- 初始化局部变量

### 2. 类型检查 (0x105858f4 - 0x10585972)

```cpp
// 检查元素类型：必须是 NOUN_RPATH、NOUN_SPINE 或 NOUN_PLOO 之一
if (DB_Element::type((DB_Element *)v53) != NOUN_RPATH
    && DB_Element::type((DB_Element *)v53) != NOUN_SPINE
    && DB_Element::type((DB_Element *)v53) != NOUN_PLOO)
{
    // 如果类型不匹配，尝试获取 owner 元素
    *(_DWORD *)&v44[4] = DB_Element::owner(v53, v49);
    DB_Ref::operator=(v53, *(_DWORD *)&v44[4]);
    // ...
}
```

**处理逻辑**:
- 仅处理 `NOUN_RPATH`、`NOUN_SPINE`、`NOUN_PLOO` 三种类型
- 如果类型不匹配，尝试获取 `owner` 元素
- 如果仍不匹配，返回 `0` 表示失败

### 3. 处理 RPATH/SPINE 类型 (0x105859a0 - 0x1058617e)

当元素类型为 `NOUN_RPATH` 或 `NOUN_SPINE` 时：

#### 3.1 创建 CURVE 元素

```cpp
// 优先使用 createSamerefAfter（如果存在引用）
if ((unsigned __int8)DB_Ref::operator!=(v23)) {
    SamerefAfter = DB_Element::createSamerefAfter(a2, &v52[4], NOUN_CURVE, v24);
    DB_Ref::operator=(v49, SamerefAfter);
}
// 否则使用 createAfter
if (DB_Element::isNull((DB_Element *)v49)) {
    v26 = DB_Element::createAfter(a2, &v52[4], NOUN_CURVE);
    DB_Ref::operator=(v49, v26);
}
```

#### 3.2 设置曲线属性

```cpp
// 设置位置
DB_Element::putAtt((DB_Element *)v49, ATT_POS, (const struct D3_Point *)(this + 160));

// 设置中心位置
DB_Element::putAtt((DB_Element *)v49, ATT_CPOS, (const struct D3_Point *)(this + 184));

// 设置凸度
DB_Element::putAtt((DB_Element *)v49, ATT_BULG, *(double *)(this + 224));

// 设置半径
DB_Element::putAtt((DB_Element *)v49, ATT_RADI, *(double *)(this + 216));
```

#### 3.3 设置曲线类型 (0x105860ce)

```cpp
switch (v27) {  // v27 = *(this + 208)
    case 1:
        sub_10015D70("THRU", 4u);
        break;
    case 4:
        sub_10015D70("CENT", 4u);
        break;
    case 2:
        sub_10015D70("RADI", 4u);
        break;
    case 5:
        sub_1001E720("FILL");
        break;
    case 3:
        sub_1001E720("BULG");
        break;
    case 0:
        sub_1001E720("STRA");
        break;
}
DB_Element::putAtt(v49, ATT_CURTYP, v56);
```

### 4. 处理 PLOO 类型 (0x105859ba - 0x10585f46)

当元素类型为 `NOUN_PLOO` 且 `process_ploo_flag` 为真时：

#### 4.1 特殊情况处理 (0x105859ba)

```cpp
// 如果曲线类型为 5 (FILL)，直接创建 PAVE
if (*(_DWORD *)(this + 208) == 5) {
    return sub_10580A50(a2, NOUN_PLOO, NOUN_PAVE, this + 160, this + 216);
}
```

#### 4.2 获取圆弧起点 (0x105859f6)

```cpp
// 获取圆弧起点并转换到世界坐标
Start = mth2Arc::getStart(this + 240, &v52[4]);
mthOrientedPlane::toWorld(this + 360, (char *)v34 + 4, Start);

// 创建第一个 PAVE
if (!(unsigned __int8)sub_10580A50(a2, NOUN_PLOO, NOUN_PAVE, (char *)v34 + 4, &v44[4]))
    return 0;
```

#### 4.3 根据跨度角处理 (0x10585b20)

**情况 A: 跨度角 < 180° (0x10585e31)**

```cpp
if (fabs(mthAngle::getAngle(SpanAngle)) < 180.0) {
    // 计算起点和终点切线的交点（圆心）
    D2_Line::intersects((D2_Line *)v37, (const struct D2_Line *)((char *)&v39 + 4), 
                        (struct D2_Point *)&v52[4]);
    
    // 转换到世界坐标并创建 PAVE
    v20 = mthOrientedPlane::toWorld(this + 360, v56, &v52[4]);
    if (!(unsigned __int8)sub_10580A50(v46, NOUN_PLOO, NOUN_PAVE, v20, &v44[4]))
        return 0;
    
    // 移动到下一个元素
    v21 = DB_Element::next(v46);
    DB_Ref::operator=(v46, v21);
}
```

**处理步骤**:
1. 获取起点和终点切线
2. 计算两条切线的交点（作为圆心）
3. 转换到世界坐标
4. 调用 `sub_10580A50` 创建 PAVE 元素
5. 移动到下一个元素引用

**情况 B: 跨度角 ≥ 180° (0x10585b31)**

```cpp
else {
    // 计算中点角度（跨度角的一半）
    mthAngle::mthAngle(&v48, COERCE_UNSIGNED_INT64(*v11 * 0.5), 
                       HIDWORD(COERCE_UNSIGNED_INT64(*v11 * 0.5)), 0);
    
    // 获取中点处的点和切线
    Point = mth2Arc::getPoint(this + 240, v44, &v48);
    mthOrientedPlane::toWorld(this + 360, v31, Point);
    
    // 计算多个交点并创建多个 PAVE
    // 1. 中点切线交点
    D2_Line::intersects((D2_Line *)v36, (const struct D2_Line *)v41, (struct D2_Point *)v52);
    v16 = mthOrientedPlane::toWorld(this + 360, &v55, v52);
    if (!(unsigned __int8)sub_10580A50(v46, NOUN_PLOO, NOUN_PAVE, v16, v28))
        return 0;
    
    // 2. 起点切线交点
    // 3. 终点切线交点
    // ... (类似处理)
}
```

**处理步骤**:
1. 计算中点角度（跨度角的一半）
2. 获取中点处的点和切线
3. 计算多个切线交点：
   - 中点切线交点
   - 起点切线交点  
   - 终点切线交点
4. 为每个交点创建 PAVE 元素
5. 每次创建后移动到下一个元素引用

#### 4.4 处理圆弧终点 (0x10585ef8)

```cpp
// 获取圆弧终点并转换到世界坐标
v22 = mth2Arc::getEnd(this + 240, v49);
mthOrientedPlane::toWorld(this + 360, v33, v22);

// 创建最后一个 PAVE
*(double *)&v44[4] = 0.0;
if (!(unsigned __int8)sub_10580A50(v46, NOUN_PLOO, NOUN_PAVE, v33, &v44[4]))
    return 0;
```

## 关键函数调用

### 数据库操作
- `DB_Element::type()`: 获取元素类型
- `DB_Element::owner()`: 获取元素所有者
- `DB_Element::createAfter()`: 在指定位置后创建元素
- `DB_Element::createSamerefAfter()`: 创建相同引用的元素
- `DB_Element::putAtt()`: 设置元素属性
- `DB_Element::next()`: 获取下一个元素
- `DB_Ref::operator=()`: 赋值操作
- `DB_Ref::operator!=()`: 比较操作

### 几何计算
- `mth2Arc::getStart()`: 获取圆弧起点
- `mth2Arc::getEnd()`: 获取圆弧终点
- `mth2Arc::getPoint()`: 获取指定角度处的点
- `mth2Arc::getSpanAngle()`: 获取跨度角
- `mth2Arc::getRadius()`: 获取半径
- `mth2Arc::startTangent()`: 获取起点切线
- `mth2Arc::endTangent()`: 获取终点切线
- `mth2Arc::getTangent()`: 获取指定角度处的切线
- `mthOrientedPlane::toWorld()`: 2D 到 3D 坐标转换
- `D2_Line::intersects()`: 计算两条直线的交点
- `mthAngle::getAngle()`: 获取角度值

### 辅助函数
- `sub_10580A50()`: 创建 PLOO/PAVE 元素（核心创建函数）
- `sub_10015D70()`: 创建字符串（用于 THRU/CENT/RADI）
- `sub_1001E720()`: 创建字符串（用于 FILL/BULG/STRA）

## 算法要点

### 1. 坐标转换
- 使用 `mthOrientedPlane::toWorld()` 将 2D 圆弧坐标转换为 3D 世界坐标
- 转换发生在创建每个 PAVE 元素之前

### 2. 大角度圆弧分割
- 当跨度角 ≥ 180° 时，需要分割为多个 PAVE 元素
- 通过计算中点角度和多个切线交点来实现分割
- 确保每个 PAVE 元素的跨度角 < 180°

### 3. 切线交点计算
- 使用 `D2_Line::intersects()` 计算两条切线的交点
- 交点作为圆弧的圆心或分割点

### 4. 元素链式创建
- 使用 `DB_Element::next()` 和 `DB_Ref::operator=()` 维护元素引用链
- 确保新创建的元素正确链接到现有结构中

## 返回值

- **成功**: 返回 `1`
- **失败**: 返回 `0`，可能的原因：
  - 元素类型不匹配
  - 无法创建 CURVE 元素
  - 无法创建 PAVE 元素
  - 坐标转换失败

## 使用场景

该函数主要用于将几何圆弧数据转换为数据库中的结构化元素：

1. **RPATH/SPINE → CURVE**: 将路径或脊柱转换为曲线元素
2. **PLOO → PAVE**: 将 PLOOP 转换为多个 PAVE（铺面）元素

## 注意事项

1. 函数假设 `this` 指针指向有效的 `ArcToDBElementConverter` 对象
2. 输入的 `DB_Ref` 必须指向有效的数据库元素
3. 大角度圆弧（≥180°）会被自动分割为多个 PAVE
4. 所有坐标转换都通过 `mthOrientedPlane` 对象完成

## 相关函数

- `sub_10580A50`: 创建 PLOO/PAVE 元素的核心函数
- `mth2Arc`: 2D 圆弧几何类
- `mthOrientedPlane`: 定向平面类，用于坐标转换

