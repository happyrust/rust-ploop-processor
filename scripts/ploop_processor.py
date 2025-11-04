#!/usr/bin/env python3
"""
PLOOP Processor - Python Implementation
支持 FRADIUS 圆角处理和 Set2d 自相交检测
"""

import json
import math
from dataclasses import dataclass
from typing import List, Optional, Tuple
from pathlib import Path


@dataclass
class Vertex:
    """顶点类"""
    x: float
    y: float
    z: float = 0.0
    fradius: Optional[float] = None
    
    def __post_init__(self):
        """确保 fradius 为正值或 None"""
        if self.fradius is not None and self.fradius <= 0:
            self.fradius = None
    
    def has_fradius(self) -> bool:
        return self.fradius is not None and self.fradius > 0
    
    def to_vec2(self) -> Tuple[float, float]:
        return (self.x, self.y)


@dataclass
class Vec2:
    """2D向量类"""
    x: float
    y: float
    
    def length(self) -> float:
        return math.sqrt(self.x ** 2 + self.y ** 2)
    
    def normalize(self) -> 'Vec2':
        l = self.length()
        if l < 1e-10:
            return Vec2(0, 0)
        return Vec2(self.x / l, self.y / l)
    
    def dot(self, other: 'Vec2') -> float:
        return self.x * other.x + self.y * other.y
    
    def cross(self, other: 'Vec2') -> float:
        """2D叉积（返回标量）"""
        return self.x * other.y - self.y * other.x
    
    def __add__(self, other: 'Vec2') -> 'Vec2':
        return Vec2(self.x + other.x, self.y + other.y)
    
    def __sub__(self, other: 'Vec2') -> 'Vec2':
        return Vec2(self.x - other.x, self.y - other.y)
    
    def __mul__(self, scalar: float) -> 'Vec2':
        return Vec2(self.x * scalar, self.y * scalar)
    
    def __neg__(self) -> 'Vec2':
        return Vec2(-self.x, -self.y)


@dataclass
class ArcInfo:
    """圆弧信息"""
    center: Vec2
    radius: float
    start_point: Vec2
    end_point: Vec2
    start_angle: float
    sweep_angle: float
    large_arc: bool
    sweep_flag: bool
    
    def to_svg_path(self) -> str:
        """转换为SVG路径"""
        large_arc_flag = 1 if self.large_arc else 0
        sweep_flag = 1 if self.sweep_flag else 0
        return f"A {self.radius},{self.radius} 0 {large_arc_flag},{sweep_flag} {self.end_point.x:.2f},{self.end_point.y:.2f}"


class FradiusProcessor:
    """FRADIUS圆角处理器"""
    
    ANGLE_EPS = 1e-4
    MAX_SWEEP = 2 * math.pi + 1e-3
    
    def __init__(self, tolerance: float = 0.01):
        self.tolerance = tolerance
    
    @staticmethod
    def normalize_angle(angle: float) -> float:
        """归一化角度到 [-π, π]"""
        while angle > math.pi:
            angle -= 2 * math.pi
        while angle < -math.pi:
            angle += 2 * math.pi
        return angle
    
    def calculate_fillet_arc(
        self, 
        prev_vertex: Vertex, 
        vertex: Vertex, 
        next_vertex: Vertex
    ) -> Optional[Tuple[Vertex, Vertex, ArcInfo]]:
        """
        计算圆角弧线
        返回: (切点1, 切点2, 圆弧信息) 或 None
        """
        if not vertex.has_fradius():
            return None
        
        radius = vertex.fradius
        
        # 计算前后边的向量
        v1 = Vec2(vertex.x - prev_vertex.x, vertex.y - prev_vertex.y)
        v2 = Vec2(next_vertex.x - vertex.x, next_vertex.y - vertex.y)
        
        len1 = v1.length()
        len2 = v2.length()
        
        if len1 < self.tolerance or len2 < self.tolerance:
            return None
        
        # 标准化向量
        v1_norm = v1.normalize()
        v2_norm = v2.normalize()
        
        # 计算夹角
        dot_product = max(-1.0, min(1.0, v1_norm.dot(v2_norm)))
        half_angle = math.acos(abs(dot_product)) / 2.0
        
        if half_angle < 0.001:
            return None  # 角度太小
        
        # 计算切点距离
        tangent_distance = radius / math.tan(half_angle)
        
        # 防止圆角切点超出边长
        max_dist1 = max(0, len1 - self.tolerance)
        max_dist2 = max(0, len2 - self.tolerance)
        original_distance = tangent_distance
        tangent_distance = min(tangent_distance, max_dist1, max_dist2)
        
        # 如果切点距离被严重限制（小于理论值的70%），使用回退机制
        # 参考E3D MBXARC的回退机制：即使无法生成正确圆弧，也要保证路径连续性
        use_fallback = tangent_distance < original_distance * 0.7
        
        if use_fallback:
            print(f"    ⚠️  切点距离限制过大: {original_distance:.2f} → {tangent_distance:.2f}mm (仅{tangent_distance/original_distance*100:.1f}%)")
            print(f"       使用回退机制：生成等效直线段（E3D MBXARC策略）")
        
        if tangent_distance < original_distance:
            print(f"    ⚠️  切点距离限制: {original_distance:.2f} → {tangent_distance:.2f}mm")
        
        # 计算切点
        tangent1 = Vec2(
            vertex.x - v1_norm.x * tangent_distance,
            vertex.y - v1_norm.y * tangent_distance
        )
        tangent2 = Vec2(
            vertex.x + v2_norm.x * tangent_distance,
            vertex.y + v2_norm.y * tangent_distance
        )
        
        # 计算角平分线
        bisector_raw = v1_norm + (-v2_norm)
        if bisector_raw.length() < self.tolerance:
            return None
        bisector = bisector_raw.normalize()
        
        # 判断凸凹性（叉积）
        cross_product = v1_norm.cross(v2_norm)
        radius_sign = 1.0 if cross_product >= 0 else -1.0
        
        # 计算圆心
        # 注意：即使tangent_distance被限制，圆心位置仍由原始半径和角度决定
        center_dist = radius / math.sin(half_angle)
        center = Vec2(
            vertex.x + bisector.x * center_dist * radius_sign,
            vertex.y + bisector.y * center_dist * radius_sign
        )
        
        # 如果使用回退机制，跳过圆心计算，生成直线段的切点
        if use_fallback:
            # E3D MBXARC回退机制：计算等效直线段
            # fallback_value = start ± sqrt(dir² + radius²)
            # 在原始顶点前后各生成一个切点，模拟圆角效果
            
            # 使用有限的切点距离
            fallback_dist = min(tangent_distance, len1 * 0.3, len2 * 0.3)
            
            tangent1 = Vec2(
                vertex.x - v1_norm.x * fallback_dist,
                vertex.y - v1_norm.y * fallback_dist
            )
            tangent2 = Vec2(
                vertex.x + v2_norm.x * fallback_dist,
                vertex.y + v2_norm.y * fallback_dist
            )
            
            # 创建切点顶点（不生成圆弧，只是直线连接）
            v_tangent1 = Vertex(tangent1.x, tangent1.y, vertex.z)
            v_tangent2 = Vertex(tangent2.x, tangent2.y, vertex.z)
            
            print(f"       回退切点距离: {fallback_dist:.2f}mm")
            print(f"       切点1: ({tangent1.x:.2f}, {tangent1.y:.2f})")
            print(f"       切点2: ({tangent2.x:.2f}, {tangent2.y:.2f})")
            
            # 返回切点但不生成圆弧（arc_info = None表示用直线连接）
            return (v_tangent1, v_tangent2, None)
        
        # 正常情况：验证圆弧的实际半径
        actual_radius_start = math.sqrt((tangent1.x - center.x)**2 + (tangent1.y - center.y)**2)
        actual_radius_end = math.sqrt((tangent2.x - center.x)**2 + (tangent2.y - center.y)**2)
        
        radius_error_start = abs(actual_radius_start - radius)
        radius_error_end = abs(actual_radius_end - radius)
        
        # 如果实际半径偏差过大，使用回退机制而不是直接失败
        if radius_error_start > radius * 0.01 or radius_error_end > radius * 0.01:
            print(f"    ⚠️  圆弧半径验证失败，使用回退机制:")
            print(f"       期望半径: {radius:.2f}mm")
            print(f"       起点实际半径: {actual_radius_start:.2f}mm (误差 {radius_error_start:.2f}mm)")
            print(f"       终点实际半径: {actual_radius_end:.2f}mm (误差 {radius_error_end:.2f}mm)")
            
            # 回退：使用更保守的切点距离
            fallback_dist = min(len1 * 0.3, len2 * 0.3)
            tangent1 = Vec2(
                vertex.x - v1_norm.x * fallback_dist,
                vertex.y - v1_norm.y * fallback_dist
            )
            tangent2 = Vec2(
                vertex.x + v2_norm.x * fallback_dist,
                vertex.y + v2_norm.y * fallback_dist
            )
            
            v_tangent1 = Vertex(tangent1.x, tangent1.y, vertex.z)
            v_tangent2 = Vertex(tangent2.x, tangent2.y, vertex.z)
            
            print(f"       回退切点距离: {fallback_dist:.2f}mm")
            return (v_tangent1, v_tangent2, None)
        
        # 计算角度
        start_angle = math.atan2(tangent1.y - center.y, tangent1.x - center.x)
        end_angle = math.atan2(tangent2.y - center.y, tangent2.x - center.x)
        
        start_angle = self.normalize_angle(start_angle)
        end_angle = self.normalize_angle(end_angle)
        
        # 计算扫掠角
        sweep = end_angle - start_angle
        if cross_product >= 0:
            if sweep <= 0:
                sweep += 2 * math.pi
        else:
            if sweep >= 0:
                sweep -= 2 * math.pi
        
        if abs(sweep) < self.ANGLE_EPS:
            return None
        
        if abs(sweep) > self.MAX_SWEEP:
            print(f"    ⚠️  角度过大 ({sweep:.4f} rad)，视为无效圆弧")
            return None
        
        # 数学坐标系中的方向
        # sweep > 0: 逆时针（从start_angle到end_angle逆时针旋转）
        # sweep < 0: 顺时针（从start_angle到end_angle顺时针旋转）
        math_sweep_flag = sweep > 0
        
        # SVG坐标系的方向（Y轴向下）
        # 由于我们会在生成SVG时翻转Y轴，所以需要反转sweep_flag
        # 注意：这里存储的是数学坐标系的sweep_flag，在SVG生成时再反转
        sweep_flag = math_sweep_flag
        
        large_arc = abs(sweep) > math.pi
        
        # 创建切点顶点
        v_tangent1 = Vertex(tangent1.x, tangent1.y, vertex.z)
        v_tangent2 = Vertex(tangent2.x, tangent2.y, vertex.z)
        
        arc_info = ArcInfo(
            center=center,
            radius=radius,
            start_point=tangent1,
            end_point=tangent2,
            start_angle=start_angle,
            sweep_angle=sweep,
            large_arc=large_arc,
            sweep_flag=sweep_flag
        )
        
        return (v_tangent1, v_tangent2, arc_info)


class Set2dIntersectionDetector:
    """Set2d自相交检测器"""
    
    def __init__(self, tolerance: float = 0.01):
        self.tolerance = tolerance
    
    def line_segments_intersect(
        self, 
        p1: Vec2, p2: Vec2,  # 线段1
        p3: Vec2, p4: Vec2   # 线段2
    ) -> Optional[Vec2]:
        """
        检测两条线段是否相交
        返回交点坐标或None
        """
        d1 = p2 - p1
        d2 = p4 - p3
        
        cross = d1.cross(d2)
        
        # 平行或共线
        if abs(cross) < self.tolerance:
            return None
        
        t1 = (p3 - p1).cross(d2) / cross
        t2 = (p3 - p1).cross(d1) / cross
        
        # 检查是否在线段范围内
        if 0 <= t1 <= 1 and 0 <= t2 <= 1:
            return Vec2(p1.x + t1 * d1.x, p1.y + t1 * d1.y)
        
        return None
    
    def detect_intersections(self, edges: List[Tuple[Vec2, Vec2]]) -> List[Tuple[int, int, Vec2]]:
        """
        检测所有边的相交情况
        返回: [(边索引1, 边索引2, 交点)]
        """
        intersections = []
        n = len(edges)
        
        for i in range(n):
            for j in range(i + 2, n):
                # 跳过相邻边
                if j == (i + 1) % n or i == (j + 1) % n:
                    continue
                
                p1, p2 = edges[i]
                p3, p4 = edges[j]
                
                intersection = self.line_segments_intersect(p1, p2, p3, p4)
                if intersection:
                    intersections.append((i, j, intersection))
        
        return intersections


class PloopProcessor:
    """PLOOP主处理器"""
    
    def __init__(self, tolerance: float = 0.01, debug: bool = True):
        self.tolerance = tolerance
        self.debug = debug
        self.fradius_processor = FradiusProcessor(tolerance)
        self.intersection_detector = Set2dIntersectionDetector(tolerance)
    
    def load_json(self, filepath: str) -> dict:
        """加载JSON文件"""
        with open(filepath, 'r', encoding='utf-8') as f:
            return json.load(f)
    
    def parse_vertices(self, data: dict) -> List[Vertex]:
        """解析顶点数据"""
        vertices = []
        for v in data.get('vertices', []):
            vertices.append(Vertex(
                x=v['x'],
                y=v['y'],
                z=v.get('z', 0.0),
                fradius=v.get('fradius')
            ))
        return vertices
    
    def detect_and_fix_consecutive_fradius_conflicts(self, vertices: List[Vertex]) -> List[Vertex]:
        """
        检测并修复连续FRADIUS冲突
        这是预处理阶段，在生成圆弧之前调用
        """
        if len(vertices) < 3:
            return vertices
        
        n = len(vertices)
        fixed_vertices = [Vertex(v.x, v.y, v.z, v.fradius) for v in vertices]  # 深拷贝
        
        conflicts_found = []
        
        for i in range(n):
            curr = fixed_vertices[i]
            next_v = fixed_vertices[(i + 1) % n]
            
            if curr.has_fradius() and next_v.has_fradius():
                # 计算边长
                dx = next_v.x - curr.x
                dy = next_v.y - curr.y
                edge_length = math.sqrt(dx**2 + dy**2)
                
                required = curr.fradius + next_v.fradius
                
                if edge_length < required:
                    # 冲突！需要决定如何处理
                    deficit = required - edge_length
                    
                    # 计算夹角（用于判断是否是极端角度）
                    prev_i = (i - 1) % n
                    prev_v = fixed_vertices[prev_i]
                    
                    # V(i-1)→V(i) 向量
                    dx1 = curr.x - prev_v.x
                    dy1 = curr.y - prev_v.y
                    len1 = math.sqrt(dx1**2 + dy1**2)
                    
                    # V(i)→V(i+1) 向量
                    dx2 = next_v.x - curr.x
                    dy2 = next_v.y - curr.y
                    len2 = math.sqrt(dx2**2 + dy2**2)
                    
                    if len1 > 0.01 and len2 > 0.01:
                        # 计算夹角
                        v1_norm_x, v1_norm_y = dx1 / len1, dy1 / len1
                        v2_norm_x, v2_norm_y = dx2 / len2, dy2 / len2
                        dot = max(-1, min(1, abs(v1_norm_x * v2_norm_x + v1_norm_y * v2_norm_y)))
                        angle_deg = math.degrees(math.acos(dot))
                    else:
                        angle_deg = 90  # 默认假设直角
                    
                    # 策略选择
                    if angle_deg < 60 or deficit > edge_length * 0.5:
                        # 极端情况：角度太小或冲突太严重 - 移除第二个圆角
                        if self.debug:
                            print(f"\n🔧 检测到连续FRADIUS冲突: V{i}→V{(i+1)%n}")
                            print(f"   边长: {edge_length:.2f}mm, 所需: {required:.2f}mm, 不足: {deficit:.2f}mm")
                            print(f"   夹角: {angle_deg:.1f}° (极端角度)")
                            print(f"   策略: 移除V{(i+1)%n}的FRADIUS，保留V{i}的FRADIUS")
                        
                        fixed_vertices[(i + 1) % n].fradius = None
                        conflicts_found.append((i, (i+1)%n, 'remove_next'))
                    else:
                        # 一般情况：自动调整半径
                        scale = edge_length / required * 0.9  # 留10%余量
                        new_r1 = curr.fradius * scale
                        new_r2 = next_v.fradius * scale
                        
                        if self.debug:
                            print(f"\n🔧 检测到连续FRADIUS冲突: V{i}→V{(i+1)%n}")
                            print(f"   边长: {edge_length:.2f}mm, 所需: {required:.2f}mm, 不足: {deficit:.2f}mm")
                            print(f"   夹角: {angle_deg:.1f}°")
                            print(f"   策略: 自动调整半径 (缩放{scale:.2%})")
                            print(f"     V{i}: {curr.fradius:.0f}mm → {new_r1:.2f}mm")
                            print(f"     V{(i+1)%n}: {next_v.fradius:.0f}mm → {new_r2:.2f}mm")
                        
                        fixed_vertices[i].fradius = new_r1
                        fixed_vertices[(i + 1) % n].fradius = new_r2
                        conflicts_found.append((i, (i+1)%n, scale))
        
        if conflicts_found and self.debug:
            print(f"\n✅ 已修复 {len(conflicts_found)} 个连续FRADIUS冲突")
        
        return fixed_vertices
    
    def process_ploop(self, vertices: List[Vertex]) -> Tuple[List[Vertex], List[ArcInfo]]:
        """
        处理PLOOP，生成处理后的顶点和圆弧
        返回: (处理后的顶点, 圆弧列表)
        
        注意：FRADIUS顶点会被替换为前后两个切点
        例如：V0 - V1(FRADIUS) - V2 变成 V0 - 切点1 - 切点2 - V2
        """
        if len(vertices) < 3:
            return vertices, []
        
        # 预处理：修复连续FRADIUS冲突
        vertices = self.detect_and_fix_consecutive_fradius_conflicts(vertices)
        
        processed_vertices = []
        arcs = []
        
        n = len(vertices)
        
        for i in range(n):
            prev_idx = (i - 1) % n
            curr_idx = i
            next_idx = (i + 1) % n
            
            prev_v = vertices[prev_idx]
            curr_v = vertices[curr_idx]
            next_v = vertices[next_idx]
            
            if self.debug:
                print(f"\n处理顶点 {i}: ({curr_v.x:.2f}, {curr_v.y:.2f}), FRADIUS={curr_v.fradius}")
            
            if curr_v.has_fradius():
                result = self.fradius_processor.calculate_fillet_arc(prev_v, curr_v, next_v)
                
                if result:
                    tangent1, tangent2, arc_info = result
                    # 重要：切点1是从prev_v方向进入的切点，切点2是向next_v方向离开的切点
                    processed_vertices.append(tangent1)
                    processed_vertices.append(tangent2)
                    
                    if arc_info is not None:
                        # 正常圆弧
                        arcs.append(arc_info)
                        if self.debug:
                            print(f"  → 生成圆弧: 半径={arc_info.radius:.2f}mm, "
                                  f"扫掠角={math.degrees(arc_info.sweep_angle):.2f}°")
                            print(f"    切点1 (from V{prev_idx}): ({tangent1.x:.2f}, {tangent1.y:.2f})")
                            print(f"    切点2 (to V{next_idx}): ({tangent2.x:.2f}, {tangent2.y:.2f})")
                            print(f"    圆心: ({arc_info.center.x:.2f}, {arc_info.center.y:.2f})")
                    else:
                        # 回退模式：只有切点，没有圆弧（用直线连接）
                        if self.debug:
                            print(f"  → 使用回退切点（直线连接）")
                            print(f"    切点1 (from V{prev_idx}): ({tangent1.x:.2f}, {tangent1.y:.2f})")
                            print(f"    切点2 (to V{next_idx}): ({tangent2.x:.2f}, {tangent2.y:.2f})")
                else:
                    # 完全失败，保留原顶点
                    processed_vertices.append(curr_v)
                    if self.debug:
                        print(f"  → FRADIUS处理失败，保留原顶点")
            else:
                processed_vertices.append(curr_v)
        
        return processed_vertices, arcs
    
    def check_intersections(self, vertices: List[Vertex]) -> List[Tuple[int, int, Vec2]]:
        """检查自相交"""
        edges = []
        for i in range(len(vertices)):
            v1 = vertices[i]
            v2 = vertices[(i + 1) % len(vertices)]
            edges.append((Vec2(v1.x, v1.y), Vec2(v2.x, v2.y)))
        
        intersections = self.intersection_detector.detect_intersections(edges)
        
        if self.debug and intersections:
            print(f"\n⚠️  检测到 {len(intersections)} 个自相交点:")
            for i, j, pt in intersections:
                print(f"  边 {i} 与 边 {j} 相交于 ({pt.x:.2f}, {pt.y:.2f})")
        
        return intersections
    
    def merge_duplicate_vertices(self, vertices: List[Vertex], threshold: float = 1.0) -> List[Vertex]:
        """合并距离过近的重复顶点"""
        if not vertices:
            return vertices
        
        merged = [vertices[0]]
        for i in range(1, len(vertices)):
            v_curr = vertices[i]
            v_last = merged[-1]
            
            dist = math.sqrt((v_curr.x - v_last.x)**2 + (v_curr.y - v_last.y)**2)
            if dist >= threshold:
                merged.append(v_curr)
            else:
                if self.debug:
                    print(f"  合并重复顶点: [{len(merged)-1}]和[{i}] 距离={dist:.4f}mm")
        
        return merged
    
    def generate_svg(
        self, 
        vertices: List[Vertex], 
        arcs: List[ArcInfo],
        output_path: str,
        original_vertices: List[Vertex] = None
    ):
        """生成SVG文件"""
        if not vertices:
            return
        
        # 合并过近的顶点（通常是切点退化导致的）
        vertices = self.merge_duplicate_vertices(vertices, threshold=1.0)
        
        # 计算包围盒
        all_vertices = original_vertices if original_vertices else vertices
        xs = [v.x for v in all_vertices]
        ys = [v.y for v in all_vertices]
        min_x, max_x = min(xs), max(xs)
        min_y, max_y = min(ys), max(ys)
        
        # 计算缩放比例（限制SVG尺寸在1000-2000px范围内）
        data_width = max_x - min_x
        data_height = max_y - min_y
        target_size = 1500  # 目标尺寸
        scale = target_size / max(data_width, data_height)
        
        padding = 50
        width = data_width * scale + 2 * padding
        height = data_height * scale + 2 * padding
        
        # SVG坐标转换（缩放 + Y轴翻转）
        def transform(x, y):
            sx = (x - min_x) * scale + padding
            sy = height - ((y - min_y) * scale + padding)
            return sx, sy
        
        svg_parts = []
        svg_parts.append(f'<svg xmlns="http://www.w3.org/2000/svg" width="{width:.0f}" height="{height:.0f}">')
        svg_parts.append(f'  <rect width="100%" height="100%" fill="white"/>')
        svg_parts.append(f'  <!-- 缩放比例: 1:{1/scale:.2f} -->')
        
        # 绘制圆弧标注（圆心、半径线、标注文字）
        svg_parts.append('  <!-- 圆弧标注 -->')
        for arc_idx, arc in enumerate(arcs):
            # 圆心
            cx, cy = transform(arc.center.x, arc.center.y)
            svg_parts.append(f'  <circle cx="{cx:.2f}" cy="{cy:.2f}" r="4" fill="orange" stroke="black" stroke-width="1"/>')
            svg_parts.append(f'  <text x="{cx+6:.2f}" y="{cy-6:.2f}" font-size="10" fill="orange" font-weight="bold">C{arc_idx}</text>')
            
            # 半径线（从圆心到起点）
            sx, sy = transform(arc.start_point.x, arc.start_point.y)
            svg_parts.append(f'  <line x1="{cx:.2f}" y1="{cy:.2f}" x2="{sx:.2f}" y2="{sy:.2f}" stroke="orange" stroke-width="1" stroke-dasharray="3,3" opacity="0.6"/>')
            
            # 半径线（从圆心到终点）
            ex, ey = transform(arc.end_point.x, arc.end_point.y)
            svg_parts.append(f'  <line x1="{cx:.2f}" y1="{cy:.2f}" x2="{ex:.2f}" y2="{ey:.2f}" stroke="orange" stroke-width="1" stroke-dasharray="3,3" opacity="0.6"/>')
            
            # 半径标注（在起点半径线的中点）
            mid_x = (cx + sx) / 2
            mid_y = (cy + sy) / 2
            svg_parts.append(f'  <text x="{mid_x:.2f}" y="{mid_y:.2f}" font-size="11" fill="orange" font-weight="bold">R{arc.radius:.0f}</text>')
            
            # 扫掠角标注（在圆心附近）
            sweep_deg = abs(math.degrees(arc.sweep_angle))
            direction = "↻" if arc.sweep_angle > 0 else "↺"
            svg_parts.append(f'  <text x="{cx+8:.2f}" y="{cy+12:.2f}" font-size="9" fill="darkorange">{direction}{sweep_deg:.1f}°</text>')
        
        # 绘制原始顶点（如果提供）
        if original_vertices:
            svg_parts.append('  <!-- 原始顶点 -->')
            for i, v in enumerate(original_vertices):
                tx, ty = transform(v.x, v.y)
                if v.has_fradius():
                    # FRADIUS顶点用红色高亮
                    svg_parts.append(f'  <circle cx="{tx:.2f}" cy="{ty:.2f}" r="5" fill="red" stroke="darkred" stroke-width="2"/>')
                    svg_parts.append(f'  <text x="{tx+7:.2f}" y="{ty-7:.2f}" font-size="12" fill="darkred" font-weight="bold">V{i}</text>')
                    svg_parts.append(f'  <text x="{tx+7:.2f}" y="{ty+15:.2f}" font-size="9" fill="darkred">F={v.fradius:.0f}</text>')
                else:
                    svg_parts.append(f'  <circle cx="{tx:.2f}" cy="{ty:.2f}" r="3" fill="blue"/>')
                    svg_parts.append(f'  <text x="{tx+5:.2f}" y="{ty-5:.2f}" font-size="12" fill="blue">V{i}</text>')
        
        # 构建路径 - 简化逻辑
        svg_parts.append('  <!-- 处理后的轮廓 -->')
        
        path_commands = []
        
        # 建立圆弧映射表：找到每个圆弧的起点和终点在vertices中的索引
        arc_map = {}  # {起点索引: (圆弧对象, 终点索引)}
        for arc in arcs:
            start_idx = None
            end_idx = None
            
            # 查找圆弧起点
            for i, v in enumerate(vertices):
                if abs(v.x - arc.start_point.x) < 0.1 and abs(v.y - arc.start_point.y) < 0.1:
                    start_idx = i
                    break
            
            # 查找圆弧终点
            for i, v in enumerate(vertices):
                if abs(v.x - arc.end_point.x) < 0.1 and abs(v.y - arc.end_point.y) < 0.1:
                    end_idx = i
                    break
            
            if start_idx is not None and end_idx is not None:
                arc_map[start_idx] = (arc, end_idx)
        
        # 从第一个顶点开始绘制
        v0 = vertices[0]
        tx0, ty0 = transform(v0.x, v0.y)
        path_commands.append(f"M {tx0:.2f},{ty0:.2f}")
        
        i = 0
        processed = set([0])  # 已处理的顶点索引
        
        while len(processed) < len(vertices):
            next_i = (i + 1) % len(vertices)
            
            # 如果下一个顶点是圆弧起点
            if next_i in arc_map and next_i not in processed:
                arc, end_i = arc_map[next_i]
                
                # 先移动到圆弧起点
                v_start = vertices[next_i]
                tx_start, ty_start = transform(v_start.x, v_start.y)
                path_commands.append(f"L {tx_start:.2f},{ty_start:.2f}")
                processed.add(next_i)
                
                # 添加圆弧
                tx_end, ty_end = transform(arc.end_point.x, arc.end_point.y)
                large_arc = 1 if arc.large_arc else 0
                
                # 重要：Y轴翻转时，圆弧方向需要反转
                # 数学坐标系（Y向上）sweep > 0 是逆时针
                # SVG坐标系（Y向下）sweep_flag = 1 是顺时针
                # 翻转Y轴后，方向会反转，所以这里取反
                svg_sweep_flag = 0 if arc.sweep_flag else 1
                
                scaled_radius = arc.radius * scale
                path_commands.append(f"A {scaled_radius:.2f},{scaled_radius:.2f} 0 {large_arc},{svg_sweep_flag} {tx_end:.2f},{ty_end:.2f}")
                
                processed.add(end_i)
                i = end_i
            elif next_i not in processed:
                # 普通直线
                v_next = vertices[next_i]
                tx_next, ty_next = transform(v_next.x, v_next.y)
                path_commands.append(f"L {tx_next:.2f},{ty_next:.2f}")
                processed.add(next_i)
                i = next_i
            else:
                # 跳到下一个未处理的顶点
                found = False
                for j in range(1, len(vertices)):
                    candidate = (i + j) % len(vertices)
                    if candidate not in processed:
                        i = (candidate - 1) % len(vertices)
                        found = True
                        break
                if not found:
                    break
        
        path_commands.append("Z")
        
        svg_parts.append(f'  <path d="{" ".join(path_commands)}" fill="none" stroke="black" stroke-width="2"/>')
        
        # 绘制圆弧切点（高亮显示）
        svg_parts.append('  <!-- 圆弧切点 -->')
        for arc_idx, arc in enumerate(arcs):
            # 起点切点（蓝绿色）
            sx, sy = transform(arc.start_point.x, arc.start_point.y)
            svg_parts.append(f'  <circle cx="{sx:.2f}" cy="{sy:.2f}" r="3" fill="cyan" stroke="blue" stroke-width="1"/>')
            svg_parts.append(f'  <text x="{sx+5:.2f}" y="{sy+3:.2f}" font-size="8" fill="blue">T{arc_idx}s</text>')
            
            # 终点切点（紫色）
            ex, ey = transform(arc.end_point.x, arc.end_point.y)
            svg_parts.append(f'  <circle cx="{ex:.2f}" cy="{ey:.2f}" r="3" fill="magenta" stroke="purple" stroke-width="1"/>')
            svg_parts.append(f'  <text x="{ex+5:.2f}" y="{ey+3:.2f}" font-size="8" fill="purple">T{arc_idx}e</text>')
        
        # 绘制处理后的顶点（小灰点）
        svg_parts.append('  <!-- 处理后的顶点 -->')
        for i, v in enumerate(vertices):
            tx, ty = transform(v.x, v.y)
            svg_parts.append(f'  <circle cx="{tx:.2f}" cy="{ty:.2f}" r="1.5" fill="gray" opacity="0.5"/>')
        
        # 添加图例
        svg_parts.append('  <!-- 图例 -->')
        legend_x = width - 150
        legend_y = 50
        svg_parts.append(f'  <rect x="{legend_x-10}" y="{legend_y-15}" width="145" height="140" fill="white" stroke="black" stroke-width="1" opacity="0.9"/>')
        svg_parts.append(f'  <text x="{legend_x}" y="{legend_y}" font-size="12" font-weight="bold">图例</text>')
        
        # 原始顶点
        svg_parts.append(f'  <circle cx="{legend_x+5}" cy="{legend_y+18}" r="3" fill="blue"/>')
        svg_parts.append(f'  <text x="{legend_x+15}" y="{legend_y+22}" font-size="10">原始顶点</text>')
        
        # FRADIUS顶点
        svg_parts.append(f'  <circle cx="{legend_x+5}" cy="{legend_y+35}" r="5" fill="red" stroke="darkred" stroke-width="2"/>')
        svg_parts.append(f'  <text x="{legend_x+15}" y="{legend_y+39}" font-size="10">FRADIUS顶点</text>')
        
        # 圆心
        svg_parts.append(f'  <circle cx="{legend_x+5}" cy="{legend_y+52}" r="4" fill="orange" stroke="black" stroke-width="1"/>')
        svg_parts.append(f'  <text x="{legend_x+15}" y="{legend_y+56}" font-size="10">圆弧圆心</text>')
        
        # 切点
        svg_parts.append(f'  <circle cx="{legend_x+5}" cy="{legend_y+69}" r="3" fill="cyan" stroke="blue" stroke-width="1"/>')
        svg_parts.append(f'  <text x="{legend_x+15}" y="{legend_y+73}" font-size="10">圆弧起点</text>')
        
        svg_parts.append(f'  <circle cx="{legend_x+5}" cy="{legend_y+86}" r="3" fill="magenta" stroke="purple" stroke-width="1"/>')
        svg_parts.append(f'  <text x="{legend_x+15}" y="{legend_y+90}" font-size="10">圆弧终点</text>')
        
        # 半径线
        svg_parts.append(f'  <line x1="{legend_x}" y1="{legend_y+103}" x2="{legend_x+30}" y2="{legend_y+103}" stroke="orange" stroke-width="1" stroke-dasharray="3,3"/>')
        svg_parts.append(f'  <text x="{legend_x+35}" y="{legend_y+107}" font-size="10">半径线</text>')
        
        svg_parts.append('</svg>')
        
        with open(output_path, 'w', encoding='utf-8') as f:
            f.write('\n'.join(svg_parts))
        
        print(f"\n✅ SVG已生成: {output_path}")
        print(f"   尺寸: {width:.0f}x{height:.0f}px, 缩放: 1:{1/scale:.2f}")
    
    def generate_report(
        self,
        original_vertices: List[Vertex],
        processed_vertices: List[Vertex],
        arcs: List[ArcInfo],
        intersections: List[Tuple[int, int, Vec2]],
        output_path: str
    ):
        """生成处理报告"""
        report = {
            'summary': {
                'original_vertex_count': len(original_vertices),
                'processed_vertex_count': len(processed_vertices),
                'arc_count': len(arcs),
                'fradius_count': sum(1 for v in original_vertices if v.has_fradius()),
                'intersection_count': len(intersections)
            },
            'original_vertices': [
                {'x': v.x, 'y': v.y, 'z': v.z, 'fradius': v.fradius}
                for v in original_vertices
            ],
            'processed_vertices': [
                {'x': v.x, 'y': v.y, 'z': v.z}
                for v in processed_vertices
            ],
            'arcs': [
                {
                    'center': {'x': arc.center.x, 'y': arc.center.y},
                    'radius': arc.radius,
                    'start_angle': arc.start_angle,
                    'sweep_angle': arc.sweep_angle,
                    'start_point': {'x': arc.start_point.x, 'y': arc.start_point.y},
                    'end_point': {'x': arc.end_point.x, 'y': arc.end_point.y}
                }
                for arc in arcs
            ],
            'intersections': [
                {
                    'edge1': i,
                    'edge2': j,
                    'point': {'x': pt.x, 'y': pt.y}
                }
                for i, j, pt in intersections
            ]
        }
        
        with open(output_path, 'w', encoding='utf-8') as f:
            json.dump(report, f, indent=2, ensure_ascii=False)
        
        print(f"✅ 报告已生成: {output_path}")


def main():
    """主函数"""
    import sys
    
    if len(sys.argv) < 2:
        print("用法: python ploop_processor.py <input.json>")
        sys.exit(1)
    
    input_file = sys.argv[1]
    input_path = Path(input_file)
    
    if not input_path.exists():
        print(f"❌ 文件不存在: {input_file}")
        sys.exit(1)
    
    # 生成输出文件名
    output_dir = input_path.parent / "python_results"
    output_dir.mkdir(exist_ok=True)
    
    stem = input_path.stem
    svg_file = output_dir / f"{stem}.svg"
    report_file = output_dir / f"{stem}_report.json"
    
    # 处理
    processor = PloopProcessor(tolerance=0.01, debug=True)
    
    print(f"=== PLOOP Processor ===")
    print(f"输入文件: {input_file}")
    print(f"输出目录: {output_dir}")
    
    # 加载数据
    data = processor.load_json(input_file)
    original_vertices = processor.parse_vertices(data)
    
    print(f"\n原始顶点数: {len(original_vertices)}")
    print(f"FRADIUS顶点数: {sum(1 for v in original_vertices if v.has_fradius())}")
    
    # 处理PLOOP
    processed_vertices, arcs = processor.process_ploop(original_vertices)
    
    print(f"\n处理后顶点数: {len(processed_vertices)}")
    print(f"生成圆弧数: {len(arcs)}")
    
    # 检查自相交
    intersections = processor.check_intersections(processed_vertices)
    
    # 生成输出
    processor.generate_svg(processed_vertices, arcs, str(svg_file), original_vertices)
    processor.generate_report(original_vertices, processed_vertices, arcs, intersections, str(report_file))
    
    print(f"\n✅ 处理完成!")


if __name__ == "__main__":
    main()
