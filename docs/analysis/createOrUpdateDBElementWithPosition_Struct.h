// createOrUpdateDBElementWithPosition 函数相关的结构体定义
// 用于 IDA Pro 中手动创建结构体类型

// 注意：以下结构体定义基于函数 createOrUpdateDBElementWithPosition (0x10580A50) 的分析

#ifndef CREATEORUPDATEDBELEMENTWITHPOSITION_STRUCT_H
#define CREATEORUPDATEDBELEMENTWITHPOSITION_STRUCT_H

// 前置声明（如果类型已存在）
// struct DB_Element;
// struct DB_Ref;
// struct D3_Point;
// struct DB_Noun;

// 元素创建器基类结构体
// this 指针指向的对象结构
// 偏移 +8 处包含一个 DB_Element 引用，用于创建相同引用的元素
struct ElementCreatorBase {
    // 0x0 - 0x7 (8 字节)
    // 未使用的填充区域，可能包含基类数据或其他成员
    char padding_0[8];
    
    // 0x8 (8)
    // DB_Element 引用
    // 用于创建相同引用的元素（createSameref/createSamerefAfter）
    // 实际访问: DB_Element::ref((DB_Element *)(this + 8))
    DB_Element ref_element;  // 偏移 +8
    
    // 后续可能还有其他成员...
};

// 注意：这个结构体可能与 ArcToDBElementConverter 相关
// 因为 convertArcToDatabaseElement 函数调用 createOrUpdateDBElementWithPosition
// 时传递的 this 指针可能就是 ArcToDBElementConverter 对象

// 如果 ArcToDBElementConverter 继承自 ElementCreatorBase，则结构如下：
/*
struct ArcToDBElementConverter : ElementCreatorBase {
    // 继承的成员：
    // char padding_0[8];      // 0x0-0x7
    // DB_Element ref_element;  // 0x8
    
    // 自己的成员：
    char padding_8[152];              // 0x10-0xA7 (152 字节)
    D3_Point position;                // 0xA8 (168)
    D3_Point center_position;         // 0xC0 (192)
    int curve_type;                   // 0xD8 (216)
    double radius;                     // 0xE0 (224)
    double bulge;                      // 0xE8 (232)
    char padding_233[9];               // 0xF1-0xF9
    bool process_ploo_flag;            // 0xFA (250)
    mth2Arc arc_2d;                    // 0xFB (251)
    mthOrientedPlane oriented_plane;  // 0x173 (371)
};
*/

// 函数参数结构说明

// 参数 a2: DB_Element *
// 目标数据库元素，新元素将在此元素附近或之后创建

// 参数 a3: const struct DB_Noun *
// 源类型，例如：
// - NOUN_PLOO: PLOOP 类型
// - NOUN_RPATH: 路径类型
// - NOUN_SPINE: 脊柱类型

// 参数 a4: const struct DB_Noun *
// 目标类型，例如：
// - NOUN_PAVE: 铺面类型
// - NOUN_CURVE: 曲线类型

// 参数 a5: D3_Point *
// 位置点，新元素的位置
// 结构：
// struct D3_Point {
//     double x;
//     double y;
//     double z;
// };

// 参数 a6: double *
// 半径值指针，用于设置 ATT_FRAD 属性
// 通常传递 0.0 或实际的半径值

// 数据库属性常量（根据代码分析）
// ATT_FRAD: 半径属性（FRADIUS）
// ATT_POS: 位置属性（Position）

// 元素创建方法说明

// 1. DB_Element::create(a2, v21, 1, a4)
//    在 a2 内部创建新元素（作为子元素）
//    参数: a2 - 父元素
//          v21 - DB_Ref 输出参数
//          1 - 标志或索引
//          a4 - 元素类型

// 2. DB_Element::createSameref(a2, v21, 1, a4, v8)
//    在 a2 内部创建相同引用的元素（作为子元素）
//    参数: a2 - 父元素
//          v21 - DB_Ref 输出参数
//          1 - 标志或索引
//          a4 - 元素类型
//          v8 - 引用源（来自 this+8）

// 3. DB_Element::createAfter(a2, v21, a4)
//    在 a2 之后创建新元素（作为兄弟元素）
//    参数: a2 - 参考元素
//          v21 - DB_Ref 输出参数
//          a4 - 元素类型

// 4. DB_Element::createSamerefAfter(a2, v21, a4, v13)
//    在 a2 之后创建相同引用的元素（作为兄弟元素）
//    参数: a2 - 参考元素
//          v21 - DB_Ref 输出参数
//          a4 - 元素类型
//          v13 - 引用源（来自 this+8）

// 位置容差常量
#define POSITION_TOLERANCE 0.1  // 位置接近的容差（距离 < 0.1）

#endif // CREATEORUPDATEDBELEMENTWITHPOSITION_STRUCT_H












