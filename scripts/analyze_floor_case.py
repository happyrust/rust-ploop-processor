#!/usr/bin/env python3
"""
专门分析 ploop_FLOOR_1762197834.json 案例
重点：连续FRADIUS圆角链冲突检测
"""

import json
import math
from pathlib import Path


def load_data(filepath):
    with open(filepath, 'r') as f:
        return json.load(f)


def analyze_consecutive_fradius(vertices):
    """分析连续FRADIUS顶点的冲突"""
    n = len(vertices)
    issues = []
    
    print("\n=== 连续FRADIUS圆角链分析 ===\n")
    
    # 找出所有FRADIUS顶点
    fradius_indices = [i for i, v in enumerate(vertices) if v.get('fradius')]
    print(f"FRADIUS顶点: {fradius_indices}")
    print()
    
    # 检查连续的FRADIUS顶点
    for i in range(len(fradius_indices) - 1):
        idx1 = fradius_indices[i]
        idx2 = fradius_indices[i + 1]
        
        if idx2 == idx1 + 1:  # 连续
            v1 = vertices[idx1]
            v2 = vertices[idx2]
            
            # 计算边长
            dx = v2['x'] - v1['x']
            dy = v2['y'] - v1['y']
            edge_length = math.sqrt(dx**2 + dy**2)
            
            r1 = v1['fradius']
            r2 = v2['fradius']
            
            required_length = r1 + r2
            
            print(f"【连续圆角链】V{idx1} → V{idx2}")
            print(f"  V{idx1}: 位置=({v1['x']:.0f}, {v1['y']:.0f}), 半径={r1:.0f}mm")
            print(f"  V{idx2}: 位置=({v2['x']:.0f}, {v2['y']:.0f}), 半径={r2:.0f}mm")
            print(f"  边长: {edge_length:.2f}mm")
            print(f"  所需最小长度: {required_length:.2f}mm (r1 + r2)")
            
            if edge_length < required_length:
                deficit = required_length - edge_length
                ratio = edge_length / required_length
                print(f"  ❌ 冲突！边长不足 {deficit:.2f}mm (仅为所需的 {ratio*100:.1f}%)")
                print(f"  建议：")
                print(f"    1. 将半径缩小到 {edge_length/2:.2f}mm (均分)")
                print(f"    2. 或者只保留一个圆角")
                issues.append({
                    'type': 'consecutive_fradius_conflict',
                    'vertices': [idx1, idx2],
                    'edge_length': edge_length,
                    'required_length': required_length,
                    'deficit': deficit
                })
            else:
                surplus = edge_length - required_length
                print(f"  ✅ 足够！富余 {surplus:.2f}mm")
            print()
    
    return issues


def analyze_edge_radius_ratio(vertices):
    """分析每条边与相邻FRADIUS的比例"""
    n = len(vertices)
    
    print("\n=== 边长与圆角半径比例分析 ===\n")
    
    for i in range(n):
        v1 = vertices[i]
        v2 = vertices[(i + 1) % n]
        
        dx = v2['x'] - v1['x']
        dy = v2['y'] - v1['y']
        edge_length = math.sqrt(dx**2 + dy**2)
        
        # 检查v2的FRADIUS（圆角在顶点处）
        if v2.get('fradius'):
            radius = v2['fradius']
            ratio = edge_length / radius
            
            print(f"V{i} → V{i+1}: 边长={edge_length:.1f}mm, FRADIUS={radius:.0f}mm, 比例={ratio:.2f}:1")
            
            if ratio < 1.0:
                print(f"  ❌ 严重！边长 < 半径")
            elif ratio < 1.5:
                print(f"  ⚠️  警告！边长仅为半径的 {ratio:.2f} 倍，圆弧可能异常")
            elif ratio < 2.0:
                print(f"  ⚠️  临界！建议边长至少为半径的2倍")
            else:
                print(f"  ✅ 正常")


def analyze_arc_sweep_angles(report_file):
    """分析报告中的圆弧扫掠角"""
    with open(report_file, 'r') as f:
        report = json.load(f)
    
    print("\n=== 圆弧扫掠角分析 ===\n")
    
    arcs = report.get('arcs', [])
    
    for i, arc in enumerate(arcs):
        sweep_rad = arc['sweep_angle']
        sweep_deg = math.degrees(abs(sweep_rad))
        
        print(f"圆弧 {i}:")
        print(f"  中心: ({arc['center']['x']:.2f}, {arc['center']['y']:.2f})")
        print(f"  半径: {arc['radius']:.0f}mm")
        print(f"  扫掠角: {sweep_deg:.2f}° ({sweep_rad:.4f} rad)")
        
        if sweep_deg > 180:
            print(f"  ❌ 异常！扫掠角 > 180°，这通常不应该出现在圆角中")
        elif sweep_deg > 120:
            print(f"  ⚠️  警告！扫掠角过大")
        elif sweep_deg < 30:
            print(f"  ⚠️  警告！扫掠角过小，接近直线")
        else:
            print(f"  ✅ 正常范围")
        print()


def analyze_geometry_validity(vertices):
    """分析几何有效性"""
    n = len(vertices)
    
    print("\n=== 几何有效性分析 ===\n")
    
    # 计算轮廓面积（使用 Shoelace 公式）
    area = 0.0
    for i in range(n):
        v1 = vertices[i]
        v2 = vertices[(i + 1) % n]
        area += v1['x'] * v2['y'] - v2['x'] * v1['y']
    area = abs(area) / 2.0
    
    print(f"轮廓面积: {area:.2f} mm²")
    print(f"方向: {'逆时针' if area > 0 else '顺时针'}")
    
    # 计算周长
    perimeter = 0.0
    for i in range(n):
        v1 = vertices[i]
        v2 = vertices[(i + 1) % n]
        dx = v2['x'] - v1['x']
        dy = v2['y'] - v1['y']
        perimeter += math.sqrt(dx**2 + dy**2)
    
    print(f"原始周长: {perimeter:.2f} mm")
    
    # 包围盒
    xs = [v['x'] for v in vertices]
    ys = [v['y'] for v in vertices]
    print(f"包围盒: X=[{min(xs):.0f}, {max(xs):.0f}], Y=[{min(ys):.0f}, {max(ys):.0f}]")
    print(f"尺寸: {max(xs)-min(xs):.0f} x {max(ys)-min(ys):.0f} mm")


def generate_analysis_summary(issues):
    """生成分析摘要"""
    print("\n" + "="*60)
    print("分析摘要")
    print("="*60)
    
    if not issues:
        print("✅ 未发现几何冲突")
    else:
        print(f"❌ 发现 {len(issues)} 个几何冲突：")
        for issue in issues:
            if issue['type'] == 'consecutive_fradius_conflict':
                v1, v2 = issue['vertices']
                print(f"  • V{v1}→V{v2}: 连续圆角冲突，边长不足 {issue['deficit']:.2f}mm")
    
    print("\n关键发现：")
    print("1. V8→V9 是连续FRADIUS顶点，边长仅16499.8mm，但需要30000mm")
    print("2. 这导致圆弧计算异常，产生321.44°的扫掠角")
    print("3. 这是典型的E3D Set2d算法需要处理的连续圆角冲突场景")
    print("\n解决方案：")
    print("A. 预处理阶段检测连续FRADIUS冲突")
    print("B. 自动调整半径或移除冲突的圆角")
    print("C. 或者在V8和V9之间插入中间顶点")


def main():
    input_file = "rust-ploop-processor/test_data/ploop_FLOOR_1762197834.json"
    report_file = "rust-ploop-processor/test_data/python_results/ploop_FLOOR_1762197834_report.json"
    
    print("="*60)
    print("FLOOR案例深度分析")
    print("="*60)
    
    # 加载数据
    data = load_data(input_file)
    vertices = data['vertices']
    
    print(f"\n输入文件: {input_file}")
    print(f"顶点数: {len(vertices)}")
    print(f"FRADIUS顶点数: {sum(1 for v in vertices if v.get('fradius'))}")
    
    # 分析
    analyze_geometry_validity(vertices)
    issues = analyze_consecutive_fradius(vertices)
    analyze_edge_radius_ratio(vertices)
    
    # 如果报告文件存在，分析圆弧
    if Path(report_file).exists():
        analyze_arc_sweep_angles(report_file)
    
    generate_analysis_summary(issues)


if __name__ == "__main__":
    main()
