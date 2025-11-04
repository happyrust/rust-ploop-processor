#!/usr/bin/env python3
"""
简化版SVG生成测试 - 直接按顺序连接所有顶点，圆弧起点自动识别
"""

import json
import math
import sys
from pathlib import Path

# 导入主处理器
sys.path.insert(0, str(Path(__file__).parent))
from ploop_processor import *


def generate_simple_svg(vertices, arcs, output_path):
    """简化的SVG生成：按顺序遍历，识别圆弧"""
    
    # 计算包围盒和缩放
    xs = [v.x for v in vertices]
    ys = [v.y for v in vertices]
    min_x, max_x = min(xs), max(xs)
    min_y, max_y = min(ys), max(ys)
    
    data_width = max_x - min_x
    data_height = max_y - min_y
    scale = 1500 / max(data_width, data_height)
    
    padding = 50
    width = data_width * scale + 2 * padding
    height = data_height * scale + 2 * padding
    
    def transform(x, y):
        sx = (x - min_x) * scale + padding
        sy = height - ((y - min_y) * scale + padding)
        return sx, sy
    
    # 建立圆弧起点索引
    arc_at_index = {}
    for arc in arcs:
        for i, v in enumerate(vertices):
            dist = math.sqrt((v.x - arc.start_point.x)**2 + (v.y - arc.start_point.y)**2)
            if dist < 0.1:
                arc_at_index[i] = arc
                print(f"  圆弧起点: vertices[{i}] ({v.x:.2f}, {v.y:.2f})")
                break
    
    svg_lines = [
        f'<svg xmlns="http://www.w3.org/2000/svg" width="{width:.0f}" height="{height:.0f}">',
        '  <rect width="100%" height="100%" fill="white"/>',
        f'  <!-- 顶点数: {len(vertices)}, 圆弧数: {len(arcs)} -->',
    ]
    
    # 绘制所有顶点
    for i, v in enumerate(vertices):
        tx, ty = transform(v.x, v.y)
        color = 'red' if i in arc_at_index else 'blue'
        svg_lines.append(f'  <circle cx="{tx:.2f}" cy="{ty:.2f}" r="3" fill="{color}"/>')
        svg_lines.append(f'  <text x="{tx+5:.2f}" y="{ty-5:.2f}" font-size="10">{i}</text>')
    
    # 生成路径：按顺序遍历顶点
    path_parts = []
    
    # 起点
    v0 = vertices[0]
    tx0, ty0 = transform(v0.x, v0.y)
    path_parts.append(f"M {tx0:.2f},{ty0:.2f}")
    
    i = 1
    while i < len(vertices):
        vi = vertices[i]
        txi, tyi = transform(vi.x, vi.y)
        
        # 检查是否是圆弧起点
        if i in arc_at_index:
            arc = arc_at_index[i]
            # 添加圆弧命令
            tx_end, ty_end = transform(arc.end_point.x, arc.end_point.y)
            large_arc = 1 if arc.large_arc else 0
            # Y轴翻转时需要反转sweep_flag
            svg_sweep_flag = 0 if arc.sweep_flag else 1
            scaled_r = arc.radius * scale
            path_parts.append(f"L {txi:.2f},{tyi:.2f}")  # 先到圆弧起点
            path_parts.append(f"A {scaled_r:.2f},{scaled_r:.2f} 0 {large_arc},{svg_sweep_flag} {tx_end:.2f},{ty_end:.2f}")
            i += 2  # 跳过圆弧终点
        else:
            # 普通直线
            path_parts.append(f"L {txi:.2f},{tyi:.2f}")
            i += 1
    
    path_parts.append("Z")
    
    svg_lines.append(f'  <path d="{" ".join(path_parts)}" fill="none" stroke="black" stroke-width="2"/>')
    svg_lines.append('</svg>')
    
    with open(output_path, 'w') as f:
        f.write('\n'.join(svg_lines))
    
    print(f"\n✅ 简化SVG已生成: {output_path}")


def main():
    input_file = "rust-ploop-processor/test_data/ploop_FLOOR_1762197834.json"
    output_file = "rust-ploop-processor/test_data/python_results/floor_simple.svg"
    
    print("=== 简化SVG测试 ===\n")
    
    # 加载和处理
    processor = PloopProcessor(tolerance=0.01, debug=False)
    data = processor.load_json(input_file)
    original_vertices = processor.parse_vertices(data)
    
    print(f"原始顶点: {len(original_vertices)}")
    
    processed_vertices, arcs = processor.process_ploop(original_vertices)
    
    print(f"处理后顶点: {len(processed_vertices)}")
    print(f"圆弧数: {len(arcs)}\n")
    
    generate_simple_svg(processed_vertices, arcs, output_file)
    
    # 打开SVG
    import subprocess
    subprocess.run(["open", output_file])


if __name__ == "__main__":
    main()
