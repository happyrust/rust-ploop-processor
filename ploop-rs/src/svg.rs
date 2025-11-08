//! SVG 生成器

use crate::{ArcInfo, Vertex};
use std::fs::File;
use std::io::Write;
use std::path::Path;

/// SVG 生成器
pub struct SvgGenerator {
    /// 目标尺寸
    pub target_size: f32,
    /// 边距
    pub padding: f32,
}

impl Default for SvgGenerator {
    fn default() -> Self {
        Self {
            target_size: 1500.0,
            padding: 50.0,
        }
    }
}

impl SvgGenerator {
    /// 创建新的生成器
    pub fn new(target_size: f32, padding: f32) -> Self {
        Self {
            target_size,
            padding,
        }
    }

    /// 计算包围盒
    fn calculate_bounds(vertices: &[Vertex]) -> (f32, f32, f32, f32) {
        let xs: Vec<f32> = vertices.iter().map(|v| v.x).collect();
        let ys: Vec<f32> = vertices.iter().map(|v| v.y).collect();

        let min_x = xs.iter().cloned().fold(f32::INFINITY, f32::min);
        let max_x = xs.iter().cloned().fold(f32::NEG_INFINITY, f32::max);
        let min_y = ys.iter().cloned().fold(f32::INFINITY, f32::min);
        let max_y = ys.iter().cloned().fold(f32::NEG_INFINITY, f32::max);

        (min_x, max_x, min_y, max_y)
    }

    /// 生成 SVG
    pub fn generate<P: AsRef<Path>>(
        &self,
        vertices: &[Vertex],
        arcs: &[ArcInfo],
        original_vertices: Option<&[Vertex]>,
        output_path: P,
    ) -> std::io::Result<()> {
        if vertices.is_empty() {
            return Ok(());
        }

        // 计算包围盒和缩放
        let all_vertices = original_vertices.unwrap_or(vertices);
        let (min_x, max_x, min_y, max_y) = Self::calculate_bounds(all_vertices);

        let data_width = max_x - min_x;
        let data_height = max_y - min_y;
        let scale = self.target_size / data_width.max(data_height);

        let width = data_width * scale + 2.0 * self.padding;
        let height = data_height * scale + 2.0 * self.padding;

        // 坐标转换（缩放 + Y轴翻转）
        let transform = |x: f32, y: f32| -> (f32, f32) {
            let sx = (x - min_x) * scale + self.padding;
            let sy = height - ((y - min_y) * scale + self.padding);
            (sx, sy)
        };

        let mut svg = String::new();
        svg.push_str(&format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{:.0}\" height=\"{:.0}\">\n",
            width, height
        ));
        svg.push_str("  <rect width=\"100%\" height=\"100%\" fill=\"white\"/>\n");
        svg.push_str(&format!("  <!-- 缩放比例: 1:{:.2} -->\n", 1.0 / scale));

        // 绘制圆弧标注
        svg.push_str("  <!-- 圆弧标注 -->\n");
        for (arc_idx, arc) in arcs.iter().enumerate() {
            let (cx, cy) = transform(arc.center.x, arc.center.y);
            svg.push_str(&format!(
                "  <circle cx=\"{:.2}\" cy=\"{:.2}\" r=\"4\" fill=\"orange\" stroke=\"black\" stroke-width=\"1\"/>\n",
                cx, cy
            ));
            svg.push_str(&format!(
                "  <text x=\"{:.2}\" y=\"{:.2}\" font-size=\"10\" fill=\"orange\" font-weight=\"bold\">C{}</text>\n",
                cx + 6.0,
                cy - 6.0,
                arc_idx
            ));

            let (sx, sy) = transform(arc.start_point.x, arc.start_point.y);
            svg.push_str(&format!(
                "  <line x1=\"{:.2}\" y1=\"{:.2}\" x2=\"{:.2}\" y2=\"{:.2}\" stroke=\"orange\" stroke-width=\"1\" stroke-dasharray=\"3,3\" opacity=\"0.6\"/>\n",
                cx, cy, sx, sy
            ));

            let (ex, ey) = transform(arc.end_point.x, arc.end_point.y);
            svg.push_str(&format!(
                "  <line x1=\"{:.2}\" y1=\"{:.2}\" x2=\"{:.2}\" y2=\"{:.2}\" stroke=\"orange\" stroke-width=\"1\" stroke-dasharray=\"3,3\" opacity=\"0.6\"/>\n",
                cx, cy, ex, ey
            ));

            let mid_x = (cx + sx) / 2.0;
            let mid_y = (cy + sy) / 2.0;
            svg.push_str(&format!(
                "  <text x=\"{:.2}\" y=\"{:.2}\" font-size=\"11\" fill=\"orange\" font-weight=\"bold\">R{:.0}</text>\n",
                mid_x, mid_y, arc.radius
            ));

            let sweep_deg = arc.sweep_degrees().abs();
            let direction = if arc.sweep_angle > 0.0 { "↻" } else { "↺" };
            svg.push_str(&format!(
                "  <text x=\"{:.2}\" y=\"{:.2}\" font-size=\"9\" fill=\"darkorange\">{}{:.1}°</text>\n",
                cx + 8.0,
                cy + 12.0,
                direction,
                sweep_deg
            ));
        }

        // 绘制原始顶点
        if let Some(orig_verts) = original_vertices {
            svg.push_str("  <!-- 原始顶点 -->\n");
            for (i, v) in orig_verts.iter().enumerate() {
                let (tx, ty) = transform(v.x, v.y);
                if v.has_fradius() {
                    svg.push_str(&format!(
                        "  <circle cx=\"{:.2}\" cy=\"{:.2}\" r=\"5\" fill=\"red\" stroke=\"darkred\" stroke-width=\"2\"/>\n",
                        tx, ty
                    ));
                    svg.push_str(&format!(
                        "  <text x=\"{:.2}\" y=\"{:.2}\" font-size=\"12\" fill=\"darkred\" font-weight=\"bold\">V{}</text>\n",
                        tx + 7.0,
                        ty - 7.0,
                        i
                    ));
                    svg.push_str(&format!(
                        "  <text x=\"{:.2}\" y=\"{:.2}\" font-size=\"9\" fill=\"darkred\">F={:.0}</text>\n",
                        tx + 7.0,
                        ty + 15.0,
                        v.fradius.unwrap()
                    ));
                } else {
                    svg.push_str(&format!(
                        "  <circle cx=\"{:.2}\" cy=\"{:.2}\" r=\"3\" fill=\"blue\"/>\n",
                        tx, ty
                    ));
                    svg.push_str(&format!(
                        "  <text x=\"{:.2}\" y=\"{:.2}\" font-size=\"12\" fill=\"blue\">V{}</text>\n",
                        tx + 5.0,
                        ty - 5.0,
                        i
                    ));
                }
            }
        }

        // 构建路径
        svg.push_str("  <!-- 处理后的轮廓 -->\n");
        let path = self.build_path(vertices, arcs, &transform, scale);
        svg.push_str(&format!(
            "  <path d=\"{}\" fill=\"none\" stroke=\"black\" stroke-width=\"2\"/>\n",
            path
        ));

        // 绘制圆弧切点
        svg.push_str("  <!-- 圆弧切点 -->\n");
        for (arc_idx, arc) in arcs.iter().enumerate() {
            let (sx, sy) = transform(arc.start_point.x, arc.start_point.y);
            svg.push_str(&format!(
                "  <circle cx=\"{:.2}\" cy=\"{:.2}\" r=\"3\" fill=\"cyan\" stroke=\"blue\" stroke-width=\"1\"/>\n",
                sx, sy
            ));
            svg.push_str(&format!(
                "  <text x=\"{:.2}\" y=\"{:.2}\" font-size=\"8\" fill=\"blue\">T{}s</text>\n",
                sx + 5.0,
                sy + 3.0,
                arc_idx
            ));

            let (ex, ey) = transform(arc.end_point.x, arc.end_point.y);
            svg.push_str(&format!(
                "  <circle cx=\"{:.2}\" cy=\"{:.2}\" r=\"3\" fill=\"magenta\" stroke=\"purple\" stroke-width=\"1\"/>\n",
                ex, ey
            ));
            svg.push_str(&format!(
                "  <text x=\"{:.2}\" y=\"{:.2}\" font-size=\"8\" fill=\"purple\">T{}e</text>\n",
                ex + 5.0,
                ey + 3.0,
                arc_idx
            ));
        }

        // 添加图例
        self.add_legend(&mut svg, width, height);

        svg.push_str("</svg>\n");

        // 写入文件
        let mut file = File::create(output_path)?;
        file.write_all(svg.as_bytes())?;

        Ok(())
    }

    /// 构建SVG路径
    fn build_path<F>(
        &self,
        vertices: &[Vertex],
        arcs: &[ArcInfo],
        transform: &F,
        scale: f32,
    ) -> String
    where
        F: Fn(f32, f32) -> (f32, f32),
    {
        // 建立圆弧映射
        let mut arc_map = std::collections::HashMap::new();
        for arc in arcs {
            if let Some((start_idx, end_idx)) = self.find_arc_indices(vertices, arc) {
                arc_map.insert(start_idx, (arc, end_idx));
            }
        }

        let mut path_parts = Vec::new();

        // 起点
        let v0 = &vertices[0];
        let (tx0, ty0) = transform(v0.x, v0.y);
        path_parts.push(format!("M {:.2},{:.2}", tx0, ty0));

        let mut i = 0;
        let mut processed = std::collections::HashSet::new();
        processed.insert(0);

        while processed.len() < vertices.len() {
            let next_i = (i + 1) % vertices.len();

            if let Some((arc, end_i)) = arc_map.get(&next_i) {
                if !processed.contains(&next_i) {
                    // 移动到圆弧起点
                    let v_start = &vertices[next_i];
                    let (tx_start, ty_start) = transform(v_start.x, v_start.y);
                    path_parts.push(format!("L {:.2},{:.2}", tx_start, ty_start));
                    processed.insert(next_i);

                    // 添加圆弧
                    let (tx_end, ty_end) = transform(arc.end_point.x, arc.end_point.y);
                    let large_arc = if arc.large_arc { 1 } else { 0 };
                    let svg_sweep_flag = if arc.sweep_flag { 1 } else { 0 }; // Y轴翻转：数学逆时针→SVG顺时针
                    let scaled_radius = arc.radius * scale;
                    path_parts.push(format!(
                        "A {:.2},{:.2} 0 {},{} {:.2},{:.2}",
                        scaled_radius, scaled_radius, large_arc, svg_sweep_flag, tx_end, ty_end
                    ));

                    processed.insert(*end_i);
                    i = *end_i;
                    continue;
                }
            }

            if !processed.contains(&next_i) {
                let v_next = &vertices[next_i];
                let (tx_next, ty_next) = transform(v_next.x, v_next.y);
                path_parts.push(format!("L {:.2},{:.2}", tx_next, ty_next));
                processed.insert(next_i);
                i = next_i;
            } else {
                // 寻找下一个未处理的顶点
                let mut found = false;
                for j in 1..vertices.len() {
                    let candidate = (i + j) % vertices.len();
                    if !processed.contains(&candidate) {
                        i = (candidate + vertices.len() - 1) % vertices.len();
                        found = true;
                        break;
                    }
                }
                if !found {
                    break;
                }
            }
        }

        path_parts.push("Z".to_string());
        path_parts.join(" ")
    }

    /// 查找圆弧在顶点列表中的索引
    fn find_arc_indices(&self, vertices: &[Vertex], arc: &ArcInfo) -> Option<(usize, usize)> {
        let mut start_idx = None;
        let mut end_idx = None;

        for (i, v) in vertices.iter().enumerate() {
            let dist_start =
                ((v.x - arc.start_point.x).powi(2) + (v.y - arc.start_point.y).powi(2)).sqrt();
            if dist_start < 0.1 {
                start_idx = Some(i);
            }

            let dist_end =
                ((v.x - arc.end_point.x).powi(2) + (v.y - arc.end_point.y).powi(2)).sqrt();
            if dist_end < 0.1 {
                end_idx = Some(i);
            }
        }

        match (start_idx, end_idx) {
            (Some(s), Some(e)) => Some((s, e)),
            _ => None,
        }
    }

    /// 添加图例
    fn add_legend(&self, svg: &mut String, width: f32, _height: f32) {
        let legend_x = width - 150.0;
        let legend_y = 50.0;

        svg.push_str("  <!-- 图例 -->\n");
        svg.push_str(&format!(
            "  <rect x=\"{:.0}\" y=\"{:.0}\" width=\"145\" height=\"140\" fill=\"white\" stroke=\"black\" stroke-width=\"1\" opacity=\"0.9\"/>\n",
            legend_x - 10.0,
            legend_y - 15.0
        ));
        svg.push_str(&format!(
            "  <text x=\"{:.0}\" y=\"{:.0}\" font-size=\"12\" font-weight=\"bold\">图例</text>\n",
            legend_x, legend_y
        ));

        let items = vec![
            ("blue", 3.0, "原始顶点", legend_y + 18.0),
            ("red", 5.0, "FRADIUS顶点", legend_y + 35.0),
            ("orange", 4.0, "圆弧圆心", legend_y + 52.0),
            ("cyan", 3.0, "圆弧起点", legend_y + 69.0),
            ("magenta", 3.0, "圆弧终点", legend_y + 86.0),
        ];

        for (color, radius, label, y) in items {
            svg.push_str(&format!(
                "  <circle cx=\"{:.0}\" cy=\"{:.0}\" r=\"{:.0}\" fill=\"{}\"/>\n",
                legend_x + 5.0,
                y,
                radius,
                color
            ));
            svg.push_str(&format!(
                "  <text x=\"{:.0}\" y=\"{:.0}\" font-size=\"10\">{}</text>\n",
                legend_x + 15.0,
                y + 4.0,
                label
            ));
        }

        // 半径线
        let y = legend_y + 103.0;
        svg.push_str(&format!(
            "  <line x1=\"{:.0}\" y1=\"{:.0}\" x2=\"{:.0}\" y2=\"{:.0}\" stroke=\"orange\" stroke-width=\"1\" stroke-dasharray=\"3,3\"/>\n",
            legend_x,
            y,
            legend_x + 30.0,
            y
        ));
        svg.push_str(&format!(
            "  <text x=\"{:.0}\" y=\"{:.0}\" font-size=\"10\">半径线</text>\n",
            legend_x + 35.0,
            y + 4.0
        ));
    }
}

/// 带详细标注的 SVG 生成器
pub struct AnnotatedSvgGenerator {
    base: SvgGenerator,
}

impl Default for AnnotatedSvgGenerator {
    fn default() -> Self {
        Self {
            base: SvgGenerator::new(1800.0, 100.0),
        }
    }
}

impl AnnotatedSvgGenerator {
    pub fn new() -> Self {
        Self::default()
    }

    /// 生成详细标注的 SVG
    pub fn generate<P: AsRef<Path>>(
        &self,
        original_vertices: &[Vertex],
        processed_vertices: &[Vertex],
        arcs: &[ArcInfo],
        output_path: P,
        _title: &str,
    ) -> std::io::Result<()> {
        // 这里可以实现更详细的标注逻辑
        // 目前先使用基础生成器
        self.base.generate(
            processed_vertices,
            arcs,
            Some(original_vertices),
            output_path,
        )
    }
}
