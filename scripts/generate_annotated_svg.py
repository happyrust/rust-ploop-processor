#!/usr/bin/env python3
"""
生成带详细标注的SVG - 用于展示和文档
"""

import sys
from pathlib import Path
sys.path.insert(0, str(Path(__file__).parent))

from ploop_processor import *


class AnnotatedSvgGenerator:
    """生成带详细标注的SVG"""
    
    def __init__(self, processor):
        self.processor = processor
    
    def generate_detailed_svg(
        self,
        original_vertices: List[Vertex],
        processed_vertices: List[Vertex],
        arcs: List[ArcInfo],
        output_path: str,
        title: str = "PLOOP处理结果"
    ):
        """生成详细标注的SVG"""
        
        # 计算包围盒和缩放
        xs = [v.x for v in original_vertices]
        ys = [v.y for v in original_vertices]
        min_x, max_x = min(xs), max(xs)
        min_y, max_y = min(ys), max(ys)
        
        data_width = max_x - min_x
        data_height = max_y - min_y
        scale = 1800 / max(data_width, data_height)  # 更大的尺寸
        
        padding = 100  # 更大的边距用于标注
        width = data_width * scale + 2 * padding
        height = data_height * scale + 2 * padding + 100  # 底部额外空间
        
        def transform(x, y):
            sx = (x - min_x) * scale + padding
            sy = height - 100 - ((y - min_y) * scale + padding)
            return sx, sy
        
        svg_lines = []
        svg_lines.append(f'<svg xmlns="http://www.w3.org/2000/svg" width="{width:.0f}" height="{height:.0f}">')
        svg_lines.append('  <defs>')
        svg_lines.append('    <marker id="arrowhead" markerWidth="10" markerHeight="10" refX="9" refY="3" orient="auto">')
        svg_lines.append('      <polygon points="0 0, 10 3, 0 6" fill="orange"/>')
        svg_lines.append('    </marker>')
        svg_lines.append('  </defs>')
        
        # 背景
        svg_lines.append('  <rect width="100%" height="100%" fill="#f5f5f5"/>')
        
        # 标题
        svg_lines.append(f'  <text x="{width/2}" y="30" text-anchor="middle" font-size="20" font-weight="bold" fill="#333">{title}</text>')
        svg_lines.append(f'  <text x="{width/2}" y="55" text-anchor="middle" font-size="12" fill="#666">缩放: 1:{1/scale:.1f} | 原始顶点: {len(original_vertices)} | 圆弧: {len(arcs)}</text>')
        
        # 绘制网格（可选）
        svg_lines.append('  <!-- 网格 -->')
        svg_lines.append('  <g opacity="0.1">')
        grid_step = 50
        for x in range(padding, int(width - padding), grid_step):
            svg_lines.append(f'    <line x1="{x}" y1="{padding+80}" x2="{x}" y2="{height-100-padding}" stroke="#ccc" stroke-width="1"/>')
        for y in range(padding+80, int(height-100-padding), grid_step):
            svg_lines.append(f'    <line x1="{padding}" y1="{y}" x2="{width-padding}" y2="{y}" stroke="#ccc" stroke-width="1"/>')
        svg_lines.append('  </g>')
        
        # 绘制圆弧详细标注
        svg_lines.append('  <!-- 圆弧详细标注 -->')
        for arc_idx, arc in enumerate(arcs):
            cx, cy = transform(arc.center.x, arc.center.y)
            sx, sy = transform(arc.start_point.x, arc.start_point.y)
            ex, ey = transform(arc.end_point.x, arc.end_point.y)
            
            # 圆心十字标记
            cross_size = 8
            svg_lines.append(f'  <line x1="{cx-cross_size}" y1="{cy}" x2="{cx+cross_size}" y2="{cy}" stroke="orange" stroke-width="2"/>')
            svg_lines.append(f'  <line x1="{cx}" y1="{cy-cross_size}" x2="{cx}" y2="{cy+cross_size}" stroke="orange" stroke-width="2"/>')
            svg_lines.append(f'  <circle cx="{cx}" cy="{cy}" r="6" fill="orange" opacity="0.5"/>')
            
            # 圆心标签（带背景）
            svg_lines.append(f'  <rect x="{cx+10}" y="{cy-18}" width="45" height="16" fill="white" stroke="orange" stroke-width="1" rx="3"/>')
            svg_lines.append(f'  <text x="{cx+12}" y="{cy-7}" font-size="11" fill="orange" font-weight="bold">圆心C{arc_idx}</text>')
            
            # 半径线（带箭头）
            svg_lines.append(f'  <line x1="{cx}" y1="{cy}" x2="{sx}" y2="{sy}" stroke="orange" stroke-width="2" stroke-dasharray="5,3" marker-end="url(#arrowhead)"/>')
            svg_lines.append(f'  <line x1="{cx}" y1="{cy}" x2="{ex}" y2="{ey}" stroke="darkorange" stroke-width="2" stroke-dasharray="5,3" marker-end="url(#arrowhead)"/>')
            
            # 半径标注（带背景框）
            mid_x = (cx + sx) / 2
            mid_y = (cy + sy) / 2
            svg_lines.append(f'  <rect x="{mid_x-22}" y="{mid_y-12}" width="44" height="16" fill="white" stroke="orange" stroke-width="1" rx="3"/>')
            svg_lines.append(f'  <text x="{mid_x}" y="{mid_y+2}" text-anchor="middle" font-size="12" fill="orange" font-weight="bold">R{arc.radius:.0f}</text>')
            
            # 扫掠角标注
            sweep_deg = abs(math.degrees(arc.sweep_angle))
            direction = "逆时针↻" if arc.sweep_angle > 0 else "顺时针↺"
            svg_lines.append(f'  <rect x="{cx+10}" y="{cy+5}" width="80" height="16" fill="white" stroke="darkorange" stroke-width="1" rx="3"/>')
            svg_lines.append(f'  <text x="{cx+12}" y="{cy+16}" font-size="10" fill="darkorange">{direction} {sweep_deg:.1f}°</text>')
            
            # 切点标注
            svg_lines.append(f'  <circle cx="{sx}" cy="{sy}" r="5" fill="cyan" stroke="blue" stroke-width="2"/>')
            svg_lines.append(f'  <text x="{sx+8}" y="{sy+5}" font-size="9" fill="blue" font-weight="bold">起点T{arc_idx}s</text>')
            
            svg_lines.append(f'  <circle cx="{ex}" cy="{ey}" r="5" fill="magenta" stroke="purple" stroke-width="2"/>')
            svg_lines.append(f'  <text x="{ex+8}" y="{ey+5}" font-size="9" fill="purple" font-weight="bold">终点T{arc_idx}e</text>')
        
        # 绘制主轮廓路径
        svg_lines.append('  <!-- 主轮廓 -->')
        
        # 建立圆弧映射
        arc_map = {}
        for arc in arcs:
            for i, v in enumerate(processed_vertices):
                if abs(v.x - arc.start_point.x) < 0.1 and abs(v.y - arc.start_point.y) < 0.1:
                    for j, v2 in enumerate(processed_vertices):
                        if abs(v2.x - arc.end_point.x) < 0.1 and abs(v2.y - arc.end_point.y) < 0.1:
                            arc_map[i] = (arc, j)
                            break
                    break
        
        path_commands = []
        v0 = processed_vertices[0]
        tx0, ty0 = transform(v0.x, v0.y)
        path_commands.append(f"M {tx0:.2f},{ty0:.2f}")
        
        i = 0
        processed = set([0])
        
        while len(processed) < len(processed_vertices):
            next_i = (i + 1) % len(processed_vertices)
            
            if next_i in arc_map and next_i not in processed:
                arc, end_i = arc_map[next_i]
                v_start = processed_vertices[next_i]
                tx_start, ty_start = transform(v_start.x, v_start.y)
                path_commands.append(f"L {tx_start:.2f},{ty_start:.2f}")
                processed.add(next_i)
                
                tx_end, ty_end = transform(arc.end_point.x, arc.end_point.y)
                large_arc = 1 if arc.large_arc else 0
                svg_sweep_flag = 0 if arc.sweep_flag else 1
                scaled_radius = arc.radius * scale
                path_commands.append(f"A {scaled_radius:.2f},{scaled_radius:.2f} 0 {large_arc},{svg_sweep_flag} {tx_end:.2f},{ty_end:.2f}")
                
                processed.add(end_i)
                i = end_i
            elif next_i not in processed:
                v_next = processed_vertices[next_i]
                tx_next, ty_next = transform(v_next.x, v_next.y)
                path_commands.append(f"L {tx_next:.2f},{ty_next:.2f}")
                processed.add(next_i)
                i = next_i
            else:
                found = False
                for j in range(1, len(processed_vertices)):
                    candidate = (i + j) % len(processed_vertices)
                    if candidate not in processed:
                        i = (candidate - 1) % len(processed_vertices)
                        found = True
                        break
                if not found:
                    break
        
        path_commands.append("Z")
        svg_lines.append(f'  <path d="{" ".join(path_commands)}" fill="none" stroke="#333" stroke-width="3"/>')
        
        # 绘制原始顶点
        svg_lines.append('  <!-- 原始顶点 -->')
        for i, v in enumerate(original_vertices):
            tx, ty = transform(v.x, v.y)
            if v.has_fradius():
                svg_lines.append(f'  <circle cx="{tx}" cy="{ty}" r="7" fill="red" stroke="darkred" stroke-width="2"/>')
                svg_lines.append(f'  <text x="{tx+10}" y="{ty-10}" font-size="12" fill="darkred" font-weight="bold">V{i}</text>')
                svg_lines.append(f'  <text x="{tx+10}" y="{ty+20}" font-size="10" fill="darkred">FRADIUS={v.fradius:.0f}</text>')
            else:
                svg_lines.append(f'  <circle cx="{tx}" cy="{ty}" r="4" fill="blue"/>')
                svg_lines.append(f'  <text x="{tx+8}" y="{ty+5}" font-size="11" fill="blue">V{i}</text>')
        
        # 图例
        legend_x = 20
        legend_y = height - 80
        svg_lines.append('  <!-- 图例 -->')
        svg_lines.append(f'  <rect x="{legend_x}" y="{legend_y}" width="700" height="65" fill="white" stroke="#333" stroke-width="2" rx="5"/>')
        svg_lines.append(f'  <text x="{legend_x+10}" y="{legend_y+20}" font-size="14" font-weight="bold">图例</text>')
        
        # 图例项
        items = [
            (30, "blue", 4, "原始顶点"),
            (130, "red", 7, "FRADIUS顶点"),
            (250, "orange", 6, "圆弧圆心"),
            (360, "cyan", 5, "圆弧起点"),
            (460, "magenta", 5, "圆弧终点"),
            (560, None, 0, "半径线", "orange", "5,3")
        ]
        
        for x_offset, color, radius, label, *extra in items:
            x = legend_x + x_offset
            y = legend_y + 45
            if color:
                svg_lines.append(f'  <circle cx="{x}" cy="{y}" r="{radius}" fill="{color}"/>')
                svg_lines.append(f'  <text x="{x+10}" y="{y+5}" font-size="10">{label}</text>')
            else:
                line_color, dash = extra
                svg_lines.append(f'  <line x1="{x-10}" y1="{y}" x2="{x+10}" y2="{y}" stroke="{line_color}" stroke-width="2" stroke-dasharray="{dash}"/>')
                svg_lines.append(f'  <text x="{x+15}" y="{y+5}" font-size="10">{label}</text>')
        
        svg_lines.append('</svg>')
        
        with open(output_path, 'w', encoding='utf-8') as f:
            f.write('\n'.join(svg_lines))
        
        print(f"✅ 详细标注SVG已生成: {output_path}")


def main():
    input_file = "rust-ploop-processor/test_data/ploop_FLOOR_1762197834.json"
    output_file = "rust-ploop-processor/test_data/python_results/floor_annotated.svg"
    
    print("=== 生成详细标注SVG ===\n")
    
    processor = PloopProcessor(tolerance=0.01, debug=False)
    
    data = processor.load_json(input_file)
    original_vertices = processor.parse_vertices(data)
    processed_vertices, arcs = processor.process_ploop(original_vertices)
    
    # 合并重复顶点
    processed_vertices = processor.merge_duplicate_vertices(processed_vertices, threshold=1.0)
    
    print(f"原始顶点: {len(original_vertices)}")
    print(f"处理后顶点: {len(processed_vertices)}")
    print(f"圆弧数: {len(arcs)}\n")
    
    generator = AnnotatedSvgGenerator(processor)
    generator.generate_detailed_svg(
        original_vertices,
        processed_vertices,
        arcs,
        output_file,
        title=f"FLOOR案例 - {data['name']}"
    )
    
    # 打开SVG
    import subprocess
    subprocess.run(["open", output_file])


if __name__ == "__main__":
    main()
