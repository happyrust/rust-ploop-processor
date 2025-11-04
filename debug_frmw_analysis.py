#!/usr/bin/env python3
"""
分析 frmw.txt 的几何问题
"""

import math

def analyze_frmw_geometry():
    """分析 frmw.txt Panel_1 的几何结构"""
    
    # 原始顶点数据
    vertices = [
        (0.00, 0.05),           # 顶点0
        (-1604.77, -0.65),      # 顶点1 + FRAD 2778.67mm
        (-3210.00, 2778.67),    # 顶点2 + FRAD 2778.67mm  
        (-1604.77, 5558.05),    # 顶点3 + FRAD 2778.67mm
        (0.00, 5557.34),        # 顶点4
        (0.00, 0.05)            # 顶点5 (闭合)
    ]
    
    fradius_vertices = [1, 2, 3]  # 有FRADIUS的顶点索引
    radius = 2778.67
    
    print("=== FRMW.TXT Panel_1 几何分析 ===")
    print(f"原始顶点数: {len(vertices)}")
    print(f"FRADIUS顶点: {fradius_vertices}")
    print(f"圆弧半径: {radius}mm")
    print()
    
    # 分析每个FRADIUS顶点
    for i in fradius_vertices:
        prev_idx = (i - 1) % len(vertices)
        next_idx = (i + 1) % len(vertices)
        
        prev_v = vertices[prev_idx]
        curr_v = vertices[i]
        next_v = vertices[next_idx]
        
        print(f"--- FRADIUS顶点 {i}: {curr_v} ---")
        print(f"前一顶点 {prev_idx}: {prev_v}")
        print(f"后一顶点 {next_idx}: {next_v}")
        
        # 计算边长
        v1_len = math.sqrt((curr_v[0] - prev_v[0])**2 + (curr_v[1] - prev_v[1])**2)
        v2_len = math.sqrt((next_v[0] - curr_v[0])**2 + (next_v[1] - curr_v[1])**2)
        
        print(f"边长1: {v1_len:.2f}mm")
        print(f"边长2: {v2_len:.2f}mm")
        
        # 计算向量
        v1 = (curr_v[0] - prev_v[0], curr_v[1] - prev_v[1])
        v2 = (next_v[0] - curr_v[0], next_v[1] - curr_v[1])
        
        # 标准化向量
        v1_norm = (v1[0] / v1_len, v1[1] / v1_len)
        v2_norm = (v2[0] / v2_len, v2[1] / v2_len)
        
        # 计算夹角
        dot_product = v1_norm[0] * v2_norm[0] + v1_norm[1] * v2_norm[1]
        dot_product = max(-1.0, min(1.0, dot_product))  # 限制范围
        angle = math.acos(abs(dot_product))
        half_angle = angle / 2.0
        
        print(f"夹角: {math.degrees(angle):.2f}°")
        print(f"半角: {math.degrees(half_angle):.2f}°")
        
        # 计算理论切点距离
        if half_angle > 0.001:
            tangent_distance = radius / math.tan(half_angle)
            print(f"理论切点距离: {tangent_distance:.2f}mm")
            
            # 检查是否超出边长
            max_dist1 = v1_len * 0.9
            max_dist2 = v2_len * 0.9
            actual_distance = min(tangent_distance, max_dist1, max_dist2)
            
            print(f"实际切点距离: {actual_distance:.2f}mm (限制: {max_dist1:.2f}, {max_dist2:.2f})")
            
            if actual_distance < tangent_distance:
                print("⚠️  切点距离被限制，可能导致几何问题")
        
        print()

def check_path_intersections():
    """检查路径是否可能相交"""
    print("=== 路径相交检查 ===")
    
    # 处理后的顶点（从调试输出获得）
    processed_vertices = [
        (0.00, 0.05),           # 0: 起点
        (-160.48, -0.02),       # 1: 第一个圆弧起点切点
        (-2327.12, 1250.03),    # 2: 第一个圆弧终点切点
        (-1765.29, 277.28),     # 3: 第二个圆弧起点切点
        (-1765.32, 5280.07),    # 4: 第二个圆弧终点切点
        (-2327.10, 4307.36),    # 5: 第三个圆弧起点切点
        (-160.48, 5557.41),     # 6: 第三个圆弧终点切点
        (0.00, 5557.34)         # 7: 终点
    ]
    
    print("处理后的顶点:")
    for i, v in enumerate(processed_vertices):
        print(f"  {i}: ({v[0]:8.2f}, {v[1]:8.2f})")
    
    print()
    print("路径分析:")
    print("0 → 1: 直线")
    print("1 → 2: 圆弧 (FRADIUS)")
    print("2 → 3: 直线")
    print("3 → 4: 圆弧 (FRADIUS)")
    print("4 → 5: 直线")
    print("5 → 6: 圆弧 (FRADIUS)")
    print("6 → 7: 直线")
    print("7 → 0: 闭合")
    
    # 检查可能的问题
    print("\n问题分析:")
    print("1. 顶点2和顶点3的X坐标接近 (-2327.12 vs -1765.29)")
    print("2. 顶点4和顶点5的X坐标接近 (-1765.32 vs -2327.10)")
    print("3. 这可能导致路径在左侧区域出现交叉")

if __name__ == "__main__":
    analyze_frmw_geometry()
    print()
    check_path_intersections()
