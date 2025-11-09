# IDA Pro ENUM 类型参考文档

本文档列出了为 Core3D.dll 逆向分析创建的所有 ENUM 类型定义，用于提高代码可读性。

---

## 1. GeometryType_Hash - 几何类型哈希值

用于标识各种几何体类型的哈希值常量。

### 基本几何体

| 枚举名称 | 值 | 解码字符串 | 中文描述 |
|---------|-----|-----------|---------|
| GEOM_PLOOP | 837961 | PLOOP | 主轮廓元素 |
| GEOM_CYLINDER_1 | 718014 | CYLINDER | 圆柱体（变体1） |
| GEOM_CYLINDER_2 | 785957 | CYLINDER | 圆柱体（变体2） |
| GEOM_CONE_1 | 703003 | CONE | 圆锥体（变体1） |
| GEOM_CONE_2 | 912101 | CONE | 圆锥体（变体2） |
| GEOM_BOX_1 | 640470 | BOX | 长方体（变体1） |
| GEOM_BOX_2 | 818033 | BOX | 长方体（变体2） |
| GEOM_RBOX_1 | 956116 | RBOX | 圆角长方体（变体1） |
| GEOM_RBOX_2 | 837419 | RBOX | 圆角长方体（变体2） |
| GEOM_SPHERE | 959395 | SPHERE | 球体 |

### 封头和环面

| 枚举名称 | 值 | 解码字符串 | 中文描述 |
|---------|-----|-----------|---------|
| GEOM_DISH_1 | 549344 | DISH | 碟形封头（变体1） |
| GEOM_DISH_2 | 1014836 | DISH | 碟形封头（变体2） |
| GEOM_CTORUS | 779182 | CTORUS | 圆环体 |

### 复杂几何体

| 枚举名称 | 值 | 解码字符串 | 中文描述 |
|---------|-----|-----------|---------|
| GEOM_COMPOSITE_1 | 790729 | COMPOSITE | 复合几何体（变体1） |
| GEOM_COMPOSITE_2 | 636109 | COMPOSITE | 复合几何体（变体2） |
| GEOM_LOOP | 832210 | LOOP | 循环/环路 |
| GEOM_PYRAMID_1 | 564937 | PYRAMID | 棱锥体（变体1） |
| GEOM_PYRAMID_2 | 904406 | PYRAMID | 棱锥体（变体2） |
| GEOM_SNOUT_STRAIGHT_1 | 897213 | SNOUT | 渐缩管-无倾斜（变体1） |
| GEOM_SNOUT_STRAIGHT_2 | 841361 | SNOUT | 渐缩管-无倾斜（变体2） |
| GEOM_SNOUT_OFFSET_1 | 897228 | SNOUT | 渐缩管-带倾斜（变体1） |
| GEOM_SNOUT_OFFSET_2 | 841766 | SNOUT | 渐缩管-带倾斜（变体2） |
| GEOM_SLCYLINDER_1 | 1026046 | SLCYLINDER | 斜圆柱体（变体1） |
| GEOM_SLCYLINDER_2 | 599765 | SLCYLINDER | 斜圆柱体（变体2） |
| GEOM_NOZZLE | 560322 | NOZZLE | 管嘴/接管 |
| GEOM_EXTRUSION_1 | 822719 | EXTRUSION | 拉伸体（变体1） |
| GEOM_EXTRUSION_2 | 985369 | EXTRUSION | 拉伸体（变体2） |

### 高级几何类型

| 枚举名称 | 值 | 解码字符串 | 中文描述 |
|---------|-----|-----------|---------|
| GEOM_VERTEX_LOOP | 207879217 | VERTEX_LOOP | 顶点循环 |
| GEOM_POLYHEDRON | 621502 | POLYHEDRON | 多面体（顶点数组） |
| GEOM_POLYHEDRON_REF | 621505 | POLYHEDRON_REF | 多面体（引用） |
| GEOM_VERTEX_ARRAY_1 | 312510241 | VERTEX_ARRAY | 顶点数组（变体1） |
| GEOM_VERTEX_ARRAY_2 | 312510247 | VERTEX_ARRAY | 顶点数组（变体2） |
| GEOM_VERTEX_ARRAY_3 | 312510290 | VERTEX_ARRAY | 顶点数组（变体3） |
| GEOM_PLOOP_VARIANT_1 | 719964 | PLOOP_VARIANT | PLOOP变体1 |
| GEOM_PLOOP_VARIANT_2 | 719975 | PLOOP_VARIANT | PLOOP变体2 |
| GEOM_PLOOP_VARIANT_3 | 813985 | PLOOP_VARIANT | PLOOP变体3 |
| GEOM_HOLE_1 | 900968 | HOLE | 孔洞（变体1） |
| GEOM_HOLE_2 | 900977 | HOLE | 孔洞（变体2） |
| GEOM_PROFILE_1 | 914751 | PROFILE | 轮廓（变体1） |
| GEOM_PROFILE_2 | 783446 | PROFILE | 轮廓（变体2） |
| GEOM_CURVE_1 | 842877 | CURVE | 曲线（变体1） |
| GEOM_CURVE_2 | 968612 | CURVE | 曲线（变体2） |
| GEOM_REFERENCE_1 | 77028748 | REFERENCE | 引用（变体1） |
| GEOM_REFERENCE_2 | 128856299 | REFERENCE | 引用（变体2） |
| GEOM_PROFILE_ELEMENT | 857721 | PROFILE_ELEMENT | Profile元素 |

### 使用示例

```c
// 在 processGeometryEntity 函数中
if (element_type == GEOM_PLOOP) {
    // 处理 PLOOP 几何体
    createGeometryFromPloop();
}
else if (element_type == GEOM_CYLINDER_1 || element_type == GEOM_CYLINDER_2) {
    // 处理圆柱体
    createCylinderWrapper(...);
}
```

---

## 2. AttributeType_Hash - 属性类型哈希值

用于标识数据库元素属性的哈希值常量。

| 枚举名称 | 值 | 解码字符串 | 中文描述 | 数据类型 |
|---------|-----|-----------|---------|---------|
| ATT_TYPE | 642215 | TYPE | 元素类型属性 | Integer |
| ATT_HEIGHT | 675926 | HEIGHT | 高度属性 | Real |
| ATT_OFFSET | 65553204 | OFFSET | 偏移属性 | Real |
| ATT_POS | 545713 | POS | 位置属性 | Point |
| ATT_BULGE | 611394 | BULGE | 凸度属性 | Real |
| ATT_FRADIUS | 611394 | FRADIUS | 圆角半径属性 | Real |
| ATT_OTHER | 921016 | OTHER | 其他属性 | Integer |
| ATT_PAVE | 938380 | PAVE | 铺面元素类型 | Integer |
| ATT_PAVE_ALT | 645937 | PAVE_ALT | 铺面替代类型 | Integer |
| ATT_REF | 535968 | REF | 引用属性 | Reference |

### 使用示例

```c
// 获取元素类型
int element_type = db_getIntegerAttribute(ATT_TYPE);

// 获取高度属性
double height = db_getRealAttribute(ATT_HEIGHT);

// 获取位置属性
D3_Point position;
db_getPointAttribute(ATT_POS, &position);
```

---

## 3. ElementType_Hash - 元素类型哈希值

用于标识特定元素类型和子类型的哈希值常量。

| 枚举名称 | 值 | 解码字符串 | 中文描述 | 用途 |
|---------|-----|-----------|---------|------|
| ELEM_PAVE | 938380 | PAVE | 铺面元素 | Profile构建 |
| ELEM_PAVE_ALT | 645937 | PAVE_ALT | 铺面替代元素 | Profile构建 |
| ELEM_HOLE | 900977 | HOLE | 孔洞元素 | 布尔减法 |
| ELEM_PROFILE | 857721 | PROFILE_ELEMENT | Profile元素 | 轮廓定义 |
| ELEM_TYPE_1 | 543530 | - | 元素子类型1 | 高度偏移计算 |
| ELEM_TYPE_2 | 857865 | - | 元素子类型2 | 高度偏移计算 |
| ELEM_TYPE_3 | 857848 | - | 元素子类型3 | 高度偏移计算 |
| ELEM_TYPE_4 | 935445 | - | 元素子类型4 | 高度/2偏移 |
| ELEM_TYPE_5 | 810750 | - | 元素子类型5 | 高度/2偏移 |
| ELEM_TYPE_6 | 810733 | - | 元素子类型6 | 高度/2偏移 |

### 使用示例

```c
// 检查元素是否需要特殊高度偏移处理
int other_type = db_getIntegerAttribute(ATT_OTHER);
if (other_type == ELEM_TYPE_1 || 
    other_type == ELEM_TYPE_2 || 
    other_type == ELEM_TYPE_3) {
    // 使用完整高度作为偏移
    offset = height;
}
else if (other_type == ELEM_TYPE_4 || 
         other_type == ELEM_TYPE_5 || 
         other_type == ELEM_TYPE_6) {
    // 使用高度的一半作为偏移
    offset = height * 0.5;
}
```

---

## 4. IteratorType_Hash - 遍历器类型哈希值

用于数据库元素遍历的标记常量。

| 枚举名称 | 值 | 解码字符串 | 中文描述 | 用途 |
|---------|-----|-----------|---------|------|
| DB_ITER_START | 11547609 | - | 遍历起始标记 | 开始遍历子元素 |
| DB_ITER_NEXT | 942746 | - | 遍历下一个标记 | 获取下一个子元素 |

### 使用示例

```c
// 遍历 PLOOP 子元素
db_find_integer(
    is_first ? DB_ITER_START : DB_ITER_NEXT,  // 第一次用START，后续用NEXT
    ATT_TYPE,                                   // 查找TYPE属性
    GEOM_PLOOP,                                 // 值为PLOOP
    GEOM_PLOOP                                  // 值为PLOOP
);
```

---

## 使用指南

### 1. 在反汇编视图中应用 ENUM

在 IDA Pro 中，当遇到这些常量值时：
1. 将光标移动到常量上
2. 按 `M` 键打开 "Set operand type" 对话框
3. 选择 "Enum member"
4. 选择对应的 ENUM 类型（如 `GeometryType_Hash`）
5. IDA 会自动将数字替换为枚举名称

### 2. 在伪代码视图中应用 ENUM

在 Hex-Rays 反编译视图中：
1. 右键点击常量
2. 选择 "Convert to enum"
3. 选择对应的 ENUM 类型

### 3. 批量应用

对于函数参数或变量：
1. 右键点击变量名
2. 选择 "Convert to enum"
3. 选择对应的 ENUM 类型
4. IDA 会自动将该变量的所有使用处转换为 ENUM

---

## 代码示例对比

### 应用 ENUM 前

```c
if ( sub_1068EBC0(642215) != 837961 || 
     (v92 = sub_1068EBF0(675926), v92 <= 0.0) )
{
    return 0;
}
```

### 应用 ENUM 后

```c
if ( db_getIntegerAttribute(ATT_TYPE) != GEOM_PLOOP || 
     (v92 = db_getRealAttribute(ATT_HEIGHT), v92 <= 0.0) )
{
    return 0;
}
```

---

## 相关工具

### db1_dehash.py

使用 Python 脚本验证哈希值映射：

```bash
python scripts/db1_dehash.py
```

输入哈希值可以查看对应的字符串名称。

### ENUM 导出

可以从 IDA Pro 导出这些 ENUM 定义：
1. View → Open subviews → Local Types
2. 选择 ENUM 类型
3. 右键 → Export to header file

---

## 注意事项

1. **变体编号**：许多几何类型有多个变体（如 CYLINDER_1, CYLINDER_2），这些变体在不同版本的 PDMS/E3D 中可能有不同的含义。

2. **属性重复**：`ATT_BULGE` 和 `ATT_FRADIUS` 使用相同的哈希值（611394），因为它们在不同上下文中表示相同的概念。

3. **未解码值**：某些元素类型（ELEM_TYPE_1 到 ELEM_TYPE_6）的字符串名称尚未确定，但它们的用途已知（用于高度偏移计算）。

4. **ENUM 大小**：所有 ENUM 都使用 32 位整数（int），与原始哈希值类型一致。

---

**最后更新**: 2025-11-09  
**IDA Pro 版本**: 7.x+  
**目标文件**: Core3D.dll

