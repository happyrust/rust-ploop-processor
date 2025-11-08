// createGeometryFromPloop 函数实现
// 原函数地址: 0x10695FB0
// 功能: 从 PLOOP 数据库元素创建几何体（ExtrusionGroup）

#include <cmath>
#include <cstring>

// 前置声明
struct DB_Element;
struct DB_Ref;
struct D3_Point;
struct D3_Vector;
struct D3_Transform;
struct D2_Profile;
struct ExtrusionGroup;
struct Combination;

// db1_dehash 函数：将哈希值转换为字符串常量
// 这个函数用于将属性哈希值转换为可读的字符串名称
const char* db1_dehash(int hash_value) {
    switch (hash_value) {
        case 837961:   return "PLOOP";      // PLOOP 元素类型
        case 900977:   return "HOLE";        // HOLE（孔洞）元素类型
        case 675926:   return "HEIGHT";      // 高度属性
        case 65553204: return "OFFSET";       // 偏移属性
        case 642215:   return "TYPE";        // 元素类型属性
        case 545713:   return "POS";         // POS（位置）属性
        case 611394:   return "BULGE";       // 凸度属性
        case 921016:   return "OTHER";       // 其他属性
        case 938380:   return "PAVE";        // PAVE 元素类型
        case 645937:   return "PAVE_ALT";    // PAVE 替代类型
        default:       return "UNKNOWN";      // 未知哈希值
    }
}

// 属性哈希常量定义（使用 db1_dehash 转换后的字符串常量）
// 这些常量用于替代原始代码中的魔法数字，提高代码可读性
const char* ATTR_PLOOP_TYPE = db1_dehash(837961);      // "PLOOP" - PLOOP 元素类型属性名
const char* ATTR_HOLE_TYPE = db1_dehash(900977);        // "HOLE" - HOLE（孔洞）元素类型属性名
const char* ATTR_HEIGHT = db1_dehash(675926);           // "HEIGHT" - 高度属性名
const char* ATTR_OFFSET = db1_dehash(65553204);         // "OFFSET" - 偏移属性名
const char* ATTR_ELEMENT_TYPE = db1_dehash(642215);     // "TYPE" - 元素类型属性名
const char* ATTR_POSITION = db1_dehash(545713);         // "POS" - 位置属性名
const char* ATTR_BULGE = db1_dehash(611394);            // "BULGE" - 凸度属性名
const char* ATTR_PAVE_TYPE = db1_dehash(938380);        // "PAVE" - PAVE 元素类型属性名
const char* ATTR_ORIENTATION = db1_dehash(921016);      // "ORIA" - 方向属性名（使用 OTHER 哈希值作为占位符）

// 元素类型常量（使用 db1_dehash 转换后的字符串进行比较）
// 注意：在实际代码中，这些值应该与 db1_dehash 返回的字符串进行比较
const int ELEMENT_TYPE_PLOOP_HASH = 837961;   // PLOOP 元素类型哈希值
const int ELEMENT_TYPE_HOLE_HASH = 900977;     // HOLE 元素类型哈希值
const int ELEMENT_TYPE_PAVE_HASH = 938380;     // PAVE 元素类型哈希值

// 几何体创建函数声明
ExtrusionGroup* gm_CreateExtrusionGroup(int profile_id, double height);
Combination* gm_CreateCombination(int operation_type);
D3_Transform* gm_CreateTransform();
void gm_ShiftTransform(D3_Transform* transform, const D3_Vector& offset);
void gm_AddMember(ExtrusionGroup* member, D3_Transform* transform, Combination* combination);
void gm_AddCurve(int profile_id, ExtrusionGroup* extrusion_group);

// 数据库操作函数声明
int DB_Element_getType(DB_Element* element);
double DB_Element_getAttributeDouble(DB_Element* element, const char* attr_name);
bool DB_Element_hasAttribute(DB_Element* element, const char* attr_name);
void DB_Element_getAttributePoint(DB_Element* element, const char* attr_name, D3_Point* point);
void DB_Element_getAttributeOrientation(DB_Element* element, const char* attr_name, D3_Vector* orientation);

// 注意：在实际实现中，ATTR_ORIENTATION 应该使用正确的哈希值
// 这里使用 921016 作为占位符，实际应该查找 "ORIA" 对应的哈希值

// Profile 提取函数声明
/**
 * 从数据库元素提取 2D Profile（截面轮廓）
 * 
 * 功能：
 * 1. 遍历 PAVE 元素（938380, 645937），提取位置和凸度
 * 2. 计算质心（几何中心）
 * 3. 确定环绕方向（顺时针/逆时针）
 * 4. 处理 FRADIUS 圆角，计算切点
 * 5. 构建 D2_Profile 对象
 * 
 * @param output_profile 输出的 Profile 对象指针
 * @return 返回提取的 Profile 对象指针
 */
D2_Profile* extractProfileFromElement(D2_Profile* output_profile);

/**
 * 获取 Profile 的面积
 * 
 * @param profile Profile 对象指针
 * @return Profile 的面积值
 */
double D2_Profile_getArea(D2_Profile* profile);

/**
 * 从点数组和凸度数组创建 Profile
 * 
 * @param profile_id 输出的 Profile ID
 * @param points 点数组指针（包含起始和结束指针）
 * @param bulges 凸度数组指针（包含起始和结束指针）
 * @param point_count 点的数量（未使用，从数组指针计算）
 * @param reverse_order 是否反向遍历（0=正向，非0=反向）
 */
void createProfileFromPoints(int* profile_id, D3_Point* points, double* bulges, int point_count, bool reverse_order);

// 数据库遍历函数声明
void DB_saveState();
void DB_restoreState();
bool DB_startTraverse(DB_Ref* ref, int direction);
bool DB_continueTraverse(DB_Ref* ref, int direction);
void DB_return();

// 最小有效面积阈值
const double MIN_PROFILE_AREA = 0.000001;

// 高度容差阈值
const double HEIGHT_TOLERANCE = 0.00001;

// 组合操作类型
const int COMBINATION_UNION = 3;

/**
 * 从 PLOOP 数据库元素创建几何体（ExtrusionGroup）
 * 
 * @param element_type 元素类型（应为 PLOOP）
 * @param flags 处理标志
 * @return 成功返回 ExtrusionGroup ID，失败返回 0
 */
unsigned int createGeometryFromPloop(int element_type_hash, int processing_flags) {
    // ============================================
    // 阶段 1: 初始化和验证
    // ============================================
    // 检查元素类型是否为 PLOOP
    // 使用 db1_dehash 转换后的字符串常量进行比较
    int current_element_type_hash = DB_Element_getType(nullptr);  // 获取当前元素的类型哈希值
    if (current_element_type_hash != ELEMENT_TYPE_PLOOP_HASH) {
        return 0;  // 失败：不是 PLOOP 类型
    }
    
    // 获取高度属性（使用 db1_dehash 转换后的字符串常量）
    double ploop_height_value = DB_Element_getAttributeDouble(nullptr, ATTR_HEIGHT);
    if (ploop_height_value <= 0.0) {
        return 0;  // 失败：高度无效或为零
    }
    
    // 初始化主 Profile 对象（用于存储提取的 2D 轮廓数据）
    D2_Profile main_profile_data;
    memset(&main_profile_data, 0, sizeof(D2_Profile));
    
    // ============================================
    // 阶段 2: 遍历 PLOOP 子元素
    // ============================================
    // 保存数据库状态，以便在遍历完成后恢复
    DB_saveState();
    
    // 初始化遍历相关的变量
    DB_Ref traversal_reference;                    // 数据库遍历引用对象
    bool is_first_profile_section = true;          // 标记是否为第一个截面
    ExtrusionGroup* main_extrusion_group = nullptr; // 主拉伸体组指针
    Combination* union_combination_group = nullptr; // 组合操作组指针（用于合并多个截面）
    int result_geometry_id = 0;                     // 返回的几何体 ID
    
    // 开始遍历 PLOOP 的子元素（PAVE、嵌套的 PLOOP 等）
    if (DB_startTraverse(&traversal_reference, 1)) {
        do {
            // 获取当前子元素的类型哈希值
            int child_element_type_hash = DB_Element_getType(nullptr);
            
            // 检查是否为 PLOOP 类型（可能是嵌套的 PLOOP）
            if (child_element_type_hash == ELEMENT_TYPE_PLOOP_HASH) {
                // 提取当前子元素的 Profile 数据（2D 轮廓）
                // 该函数会遍历 PAVE 元素，提取位置和凸度，处理 FRADIUS 圆角，并构建 Profile
                D2_Profile extracted_profile_data;
                extractProfileFromElement(&extracted_profile_data);
                
                // 验证 Profile 面积（必须大于最小阈值，避免无效的几何体）
                double extracted_profile_area = D2_Profile_getArea(&extracted_profile_data);
                if (extracted_profile_area < MIN_PROFILE_AREA) {
                    DB_return();  // 跳过无效 Profile，继续遍历下一个元素
                    continue;
                }
                
                // ============================================
                // 阶段 3: 创建 ExtrusionGroup（第一个截面）
                // ============================================
                if (is_first_profile_section) {
                    // 第一个截面：创建主 ExtrusionGroup
                    D3_Point* profile_vertex_points = nullptr;  // Profile 顶点数组
                    double* profile_bulge_values = nullptr;     // Profile 凸度值数组
                    int first_profile_geometry_id = 0;          // 第一个 Profile 的几何 ID
                    
                    // 从提取的 Profile 数据创建几何 Profile 对象
                    createProfileFromPoints(&first_profile_geometry_id, profile_vertex_points, 
                                          profile_bulge_values, 0, false);
                    
                    // 使用 Profile 和高度创建拉伸体组
                    main_extrusion_group = gm_CreateExtrusionGroup(first_profile_geometry_id, ploop_height_value);
                    result_geometry_id = (int)main_extrusion_group;
                    is_first_profile_section = false;
                } else {
                    // ============================================
                    // 阶段 4: 处理后续截面（多截面情况）
                    // ============================================
                    // 检查当前子元素是否有高度偏移属性
                    bool has_height_offset = DB_Element_hasAttribute(nullptr, ATTR_OFFSET);
                    double current_section_height = DB_Element_getAttributeDouble(nullptr, ATTR_HEIGHT);
                    
                    // 如果存在偏移且偏移量超过容差，需要创建新的 ExtrusionGroup 并应用变换
                    if (has_height_offset && (ploop_height_value - current_section_height) > HEIGHT_TOLERANCE) {
                        // 创建变换矩阵以处理高度偏移
                        D3_Transform* height_offset_transform = gm_CreateTransform();
                        D3_Vector height_offset_vector;
                        height_offset_vector.x = 0.0;
                        height_offset_vector.y = 0.0;
                        height_offset_vector.z = ploop_height_value - current_section_height;  // Z 方向偏移
                        
                        // 应用偏移变换到变换矩阵
                        gm_ShiftTransform(height_offset_transform, height_offset_vector);
                        
                        // 为当前截面创建新的 Profile
                        D3_Point* section_profile_points = nullptr;
                        double* section_profile_bulges = nullptr;
                        int section_profile_id = 0;
                        createProfileFromPoints(&section_profile_id, section_profile_points, 
                                              section_profile_bulges, 0, false);
                        
                        // 使用当前截面的 Profile 和高度创建新的 ExtrusionGroup
                        ExtrusionGroup* section_extrusion_group = gm_CreateExtrusionGroup(section_profile_id, 
                                                                                        current_section_height);
                        
                        // 将新截面添加到组合中
                        if (union_combination_group == nullptr) {
                            // 如果还没有组合组，创建一个 UNION 组合操作
                            union_combination_group = gm_CreateCombination(COMBINATION_UNION);
                            result_geometry_id = (int)union_combination_group;
                            // 将主 ExtrusionGroup 添加到组合（无变换）
                            gm_AddMember(main_extrusion_group, nullptr, union_combination_group);
                            // 将新截面添加到组合（应用高度偏移变换）
                            gm_AddMember(section_extrusion_group, height_offset_transform, union_combination_group);
                        } else {
                            // 如果组合组已存在，直接添加新截面
                            gm_AddMember(section_extrusion_group, height_offset_transform, union_combination_group);
                        }
                    } else {
                        // 无偏移或偏移很小：直接添加曲线到主 ExtrusionGroup
                        D3_Point* curve_profile_points = nullptr;
                        double* curve_profile_bulges = nullptr;
                        int curve_profile_id = 0;
                        // 注意：这里使用 reverse=true，表示反向添加曲线
                        createProfileFromPoints(&curve_profile_id, curve_profile_points, 
                                              curve_profile_bulges, 0, true);
                        gm_AddCurve(curve_profile_id, main_extrusion_group);
                    }
                }
            }
            
            // 返回当前遍历位置，继续遍历下一个子元素
            DB_return();
        } while (DB_continueTraverse(&traversal_reference, 0));  // 继续遍历直到完成
    }
    
    // 恢复数据库状态（结束子元素遍历）
    DB_restoreState();
    
    // ============================================
    // 阶段 5: 处理孔洞（Hole）元素
    // ============================================
    // 再次保存数据库状态，开始遍历孔洞元素
    DB_saveState();
    
    if (DB_startTraverse(&traversal_reference, 1)) {
        do {
            // 获取当前元素的类型哈希值
            int current_element_type_hash = DB_Element_getType(nullptr);
            
            // 检查是否为 HOLE（孔洞）元素类型
            if (current_element_type_hash == ELEMENT_TYPE_HOLE_HASH) {
                // 提取孔洞的位置和方向属性（使用 db1_dehash 转换后的字符串常量）
                D3_Point hole_position_point;
                D3_Vector hole_orientation_vector;
                DB_Element_getAttributePoint(nullptr, ATTR_POSITION, &hole_position_point);
                DB_Element_getAttributeOrientation(nullptr, ATTR_ORIENTATION, &hole_orientation_vector);
                
                // 提取孔洞的 Profile 数据（2D 轮廓）
                // 该函数会遍历孔洞的 PAVE 元素，提取位置和凸度，处理 FRADIUS 圆角，并构建 Profile
                D2_Profile hole_profile_data;
                extractProfileFromElement(&hole_profile_data);
                
                // 创建变换矩阵（根据孔洞的位置和方向）
                // 注意：这里需要根据位置和方向计算完整的变换矩阵
                D3_Transform hole_transform_matrix;
                // TODO: 设置变换矩阵（根据 hole_position_point 和 hole_orientation_vector）
                // ... 设置变换矩阵的具体实现 ...
                
                // 从孔洞 Profile 创建几何对象并添加到 ExtrusionGroup
                D3_Point* hole_profile_points = nullptr;
                double* hole_profile_bulges = nullptr;
                int hole_profile_geometry_id = 0;
                createProfileFromPoints(&hole_profile_geometry_id, hole_profile_points, 
                                      hole_profile_bulges, 0, false);
                // 将孔洞曲线添加到主 ExtrusionGroup（作为减法操作）
                gm_AddCurve(hole_profile_geometry_id, main_extrusion_group);
            }
            
            // 返回当前遍历位置，继续遍历下一个元素
            DB_return();
        } while (DB_continueTraverse(&traversal_reference, 0));
    }
    
    // 恢复数据库状态（结束孔洞遍历）
    DB_restoreState();
    
    // ============================================
    // 返回结果几何体 ID
    // ============================================
    // 优先返回组合组 ID（如果存在），否则返回主 ExtrusionGroup ID
    if (union_combination_group != nullptr) {
        return (unsigned int)union_combination_group;
    } else if (main_extrusion_group != nullptr) {
        return (unsigned int)main_extrusion_group;
    } else {
        return 0;  // 失败：未创建任何几何体
    }
}

