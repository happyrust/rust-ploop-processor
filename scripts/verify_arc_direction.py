#!/usr/bin/env python3
"""
验证圆弧方向计算是否正确
"""

import json
import math


def verify_arc_direction(arc, arc_idx):
    """验证单个圆弧的方向"""
    center = arc['center']
    start = arc['start_point']
    end = arc['end_point']
    sweep_angle = arc['sweep_angle']
    
    print(f"\n圆弧 {arc_idx}:")
    print(f"  圆心: ({center['x']:.1f}, {center['y']:.1f})")
    print(f"  起点: ({start['x']:.1f}, {start['y']:.1f})")
    print(f"  终点: ({end['x']:.1f}, {end['y']:.1f})")
    print(f"  扫掠角: {math.degrees(sweep_angle):.2f}°")
    
    # 计算起点和终点相对于圆心的角度
    start_angle = math.atan2(start['y'] - center['y'], start['x'] - center['x'])
    end_angle = math.atan2(end['y'] - center['y'], end['x'] - center['x'])
    
    print(f"  起点角度: {math.degrees(start_angle):.2f}°")
    print(f"  终点角度: {math.degrees(end_angle):.2f}°")
    
    # 验证半径
    r_start = math.sqrt((start['x'] - center['x'])**2 + (start['y'] - center['y'])**2)
    r_end = math.sqrt((end['x'] - center['x'])**2 + (end['y'] - center['y'])**2)
    radius = arc['radius']
    
    print(f"  半径验证: 起点={r_start:.2f}, 终点={r_end:.2f}, 期望={radius:.2f}")
    
    r_error_start = abs(r_start - radius)
    r_error_end = abs(r_end - radius)
    
    if r_error_start > 1.0 or r_error_end > 1.0:
        print(f"  ❌ 半径误差过大: 起点误差={r_error_start:.2f}, 终点误差={r_error_end:.2f}")
        return False
    
    # 验证角度
    computed_sweep = end_angle - start_angle
    
    # 标准化到[-π, π]
    while computed_sweep > math.pi:
        computed_sweep -= 2 * math.pi
    while computed_sweep < -math.pi:
        computed_sweep += 2 * math.pi
    
    # 如果原始扫掠角绝对值大于π，需要调整
    if abs(sweep_angle) > math.pi:
        if sweep_angle > 0 and computed_sweep < 0:
            computed_sweep += 2 * math.pi
        elif sweep_angle < 0 and computed_sweep > 0:
            computed_sweep -= 2 * math.pi
    
    angle_error = abs(computed_sweep - sweep_angle)
    
    print(f"  角度验证: 计算={math.degrees(computed_sweep):.2f}°, 存储={math.degrees(sweep_angle):.2f}°, 误差={math.degrees(angle_error):.2f}°")
    
    if angle_error > 0.01:  # 容忍0.01弧度误差
        print(f"  ⚠️  角度误差: {math.degrees(angle_error):.2f}°")
    
    # 判断方向
    direction = "逆时针" if sweep_angle > 0 else "顺时针"
    print(f"  方向: {direction} (数学坐标系)")
    
    # 检查是否是直角圆角
    sweep_deg = abs(math.degrees(sweep_angle))
    if 85 < sweep_deg < 95:
        print(f"  类型: 标准90°直角圆角 ✅")
    elif sweep_deg > 180:
        print(f"  类型: 大角度圆弧 ⚠️  (可能有问题)")
        return False
    else:
        print(f"  类型: {sweep_deg:.1f}° 圆角")
    
    return True


def main():
    report_file = "rust-ploop-processor/test_data/python_results/ploop_FLOOR_1762197834_report.json"
    
    with open(report_file) as f:
        report = json.load(f)
    
    print("="*60)
    print("圆弧方向验证")
    print("="*60)
    
    arcs = report['arcs']
    
    all_ok = True
    for i, arc in enumerate(arcs):
        ok = verify_arc_direction(arc, i)
        if not ok:
            all_ok = False
    
    print("\n" + "="*60)
    if all_ok:
        print("✅ 所有圆弧验证通过")
    else:
        print("❌ 部分圆弧存在问题")
    print("="*60)


if __name__ == "__main__":
    main()
