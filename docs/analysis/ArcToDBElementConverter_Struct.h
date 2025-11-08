// ArcToDBElementConverter 结构体定义
// 用于 IDA Pro 中手动创建结构体类型

// 注意：以下结构体定义基于函数 convertArcToDatabaseElement (0x10585850) 的分析
// 结构体大小约为 0x294 (660 字节)，具体取决于 mth2Arc 和 mthOrientedPlane 的大小

#ifndef ARCTODBELEMENTCONVERTER_STRUCT_H
#define ARCTODBELEMENTCONVERTER_STRUCT_H

// 前置声明（如果类型已存在）
// struct D3_Point;
// struct mth2Arc;
// struct mthOrientedPlane;

// 圆弧到数据库元素转换器结构体
struct ArcToDBElementConverter {
    // 偏移 0x0 - 0x9F (160 字节)
    // 未使用的填充区域，可能包含基类数据或其他成员
    char padding_0[160];
    
    // 偏移 0xA0 (160)
    // 位置点 (D3_Point，通常为 3 个 double，24 字节)
    // 类型: D3_Point position;
    // 实际访问: *(D3_Point *)(this + 160)
    double position_x;      // 0xA0
    double position_y;      // 0xA8
    double position_z;      // 0xB0
    
    // 偏移 0xB8 (184)
    // 中心位置点 (D3_Point，24 字节)
    // 类型: D3_Point center_position;
    // 实际访问: *(D3_Point *)(this + 184)
    double center_position_x;  // 0xB8
    double center_position_y;  // 0xC0
    double center_position_z;  // 0xC8
    
    // 偏移 0xD0 (208)
    // 曲线类型标识 (int，4 字节)
    // 0 = STRA (直线)
    // 1 = THRU (通过)
    // 2 = RADI (半径)
    // 3 = BULG (凸度)
    // 4 = CENT (中心)
    // 5 = FILL (填充)
    // 实际访问: *(int *)(this + 208)
    int curve_type;         // 0xD0
    
    // 偏移 0xD4 (212)
    // 填充，对齐到 8 字节边界
    int padding_212;        // 0xD4
    
    // 偏移 0xD8 (216)
    // 半径 (double，8 字节)
    // 实际访问: *(double *)(this + 216)
    double radius;          // 0xD8
    
    // 偏移 0xE0 (224)
    // 凸度 (double，8 字节)
    // 实际访问: *(double *)(this + 224)
    double bulge;           // 0xE0
    
    // 偏移 0xE8 (232)
    // 填充
    char padding_232;        // 0xE8
    
    // 偏移 0xE9 (233)
    // 是否处理 PLOO 标志 (bool，1 字节)
    // 实际访问: *(bool *)(this + 233)
    bool process_ploo_flag; // 0xE9
    
    // 偏移 0xEA - 0xEF (234-239)
    // 填充，对齐到下一个对象
    char padding_234[6];    // 0xEA
    
    // 偏移 0xF0 (240)
    // 2D 圆弧对象 (mth2Arc)
    // 实际访问: *(mth2Arc *)(this + 240)
    // 注意：mth2Arc 的实际大小未知，这里使用占位符
    // 根据代码分析，至少包含以下方法：
    // - getStart()
    // - getEnd()
    // - getPoint()
    // - getSpanAngle()
    // - getRadius()
    // - startTangent()
    // - endTangent()
    // - getTangent()
    char arc_2d[120];      // 0xF0，假设 mth2Arc 大小为 120 字节
    
    // 偏移 0x168 (360)
    // 定向平面对象 (mthOrientedPlane)
    // 用于 2D 到 3D 坐标转换
    // 实际访问: *(mthOrientedPlane *)(this + 360)
    // 注意：mthOrientedPlane 的实际大小未知，这里使用占位符
    char oriented_plane[120]; // 0x168，假设 mthOrientedPlane 大小为 120 字节
    
    // 后续可能还有其他成员...
};

// 曲线类型枚举（用于 curve_type 字段）
enum CurveType {
    CURVE_TYPE_STRA = 0,  // 直线
    CURVE_TYPE_THRU = 1,  // 通过
    CURVE_TYPE_RADI = 2,  // 半径
    CURVE_TYPE_BULG = 3,  // 凸度
    CURVE_TYPE_CENT = 4,  // 中心
    CURVE_TYPE_FILL = 5   // 填充
};

// 数据库元素类型（NOUN 类型）
// 根据代码分析，函数处理以下类型：
// - NOUN_RPATH: 路径
// - NOUN_SPINE: 脊柱
// - NOUN_PLOO: PLOOP
// - NOUN_CURVE: 曲线
// - NOUN_PAVE: 铺面

#endif // ARCTODBELEMENTCONVERTER_STRUCT_H

