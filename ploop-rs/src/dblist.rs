//! DBList 格式解析器
//!
//! 解析 E3D DBList 导出的 FRMWORK 文件，支持多个 PANEL 和 PLOOP

use crate::vertex::Vertex;
use anyhow::{Context, Result};
use glam::{Mat3, Vec3};
use std::fs;
use std::path::Path;

/// 坐标系方向定义
#[derive(Debug, Clone)]
pub struct Orientation {
    /// Y 轴映射
    pub y_axis: Vec3,
    /// Z 轴映射
    pub z_axis: Vec3,
}

impl Default for Orientation {
    fn default() -> Self {
        Self {
            y_axis: Vec3::Y,
            z_axis: Vec3::Z,
        }
    }
}

impl Orientation {
    /// 从 ORI 行解析
    /// 例如: "ORI Y is -Y and Z is Z" 或 "ORI Y is N 44.05 W and Z is U"
    pub fn parse(line: &str) -> Option<Self> {
        let line = line.trim_start_matches("ORI").trim();
        let mut parts = line.split("and");
        let y_part = parts.next()?.trim();
        let z_part = parts.next()?.trim();

        let y_tokens: Vec<&str> = y_part
            .trim_start_matches("Y is")
            .trim()
            .split_whitespace()
            .collect();
        let z_tokens: Vec<&str> = z_part
            .trim_start_matches("Z is")
            .trim()
            .split_whitespace()
            .collect();

        let y_axis = Self::parse_direction_tokens(&y_tokens)?;
        let z_axis = Self::parse_direction_tokens(&z_tokens)?;

        Some(Self { y_axis, z_axis })
    }

    /// 创建变换矩阵（从局部坐标到世界坐标）
    pub fn to_transform_matrix(&self) -> Mat3 {
        // 计算 X 轴（叉乘）
        let x_axis = self.y_axis.cross(self.z_axis);

        // 构建旋转矩阵（列向量）
        Mat3::from_cols(x_axis, self.y_axis, self.z_axis)
    }

    fn parse_direction_tokens(tokens: &[&str]) -> Option<Vec3> {
        if tokens.is_empty() {
            return None;
        }
        if tokens.len() == 1 {
            return Some(Self::parse_axis(tokens[0])?);
        }
        if tokens.len() == 3 {
            let dir1 = Self::parse_axis(tokens[0])?;
            let angle = tokens[1].parse::<f32>().ok()? * std::f32::consts::PI / 180.0;
            let dir2 = Self::parse_axis(tokens[2])?;
            let vec = dir1 * angle.cos() + dir2 * angle.sin();
            if vec.length_squared() > 0.0 {
                return Some(vec.normalize());
            }
            return Some(vec);
        }
        None
    }

    fn parse_axis(token: &str) -> Option<Vec3> {
        let (sign, axis) = if token.starts_with('-') {
            (-1.0, &token[1..])
        } else {
            (1.0, token)
        };
        match axis {
            "X" | "E" => Some(Vec3::new(sign, 0.0, 0.0)),
            "W" => Some(Vec3::new(-sign, 0.0, 0.0)),
            "Y" | "N" => Some(Vec3::new(0.0, sign, 0.0)),
            "S" => Some(Vec3::new(0.0, -sign, 0.0)),
            "Z" | "U" => Some(Vec3::new(0.0, 0.0, sign)),
            "D" => Some(Vec3::new(0.0, 0.0, -sign)),
            _ => None,
        }
    }
}

/// PAVERT (Panel Vertex)
#[derive(Debug, Clone)]
pub struct PanelVertex {
    pub pos: Vec3,
    pub fradius: Option<f32>,
}

impl PanelVertex {
    pub fn new(pos: Vec3, fradius: Option<f32>) -> Self {
        Self { pos, fradius }
    }
}

/// PLOOP (Panel Loop)
#[derive(Debug, Clone)]
pub struct PanelLoop {
    /// HEIG 属性（高度）
    pub height: Option<f32>,
    /// SJUS 属性（侧面对齐）
    pub sjus: Option<String>,
    /// 顶点列表
    pub vertices: Vec<PanelVertex>,
}

impl PanelLoop {
    pub fn new() -> Self {
        Self {
            height: None,
            sjus: None,
            vertices: Vec::new(),
        }
    }
}

/// PANEL
#[derive(Debug, Clone)]
pub struct Panel {
    /// 位置
    pub position: Vec3,
    /// 方向
    pub orientation: Orientation,
    /// PLOOP 列表
    pub ploops: Vec<PanelLoop>,
}

impl Panel {
    pub fn new() -> Self {
        Self {
            position: Vec3::ZERO,
            orientation: Orientation::default(),
            ploops: Vec::new(),
        }
    }

    /// 将局部坐标转换为世界坐标
    pub fn transform_to_world(&self, local_pos: Vec3) -> Vec3 {
        let transform = self.orientation.to_transform_matrix();
        self.position + transform * local_pos
    }

    /// 将世界坐标转换为面板局部坐标
    pub fn transform_to_local(&self, world_pos: Vec3) -> Vec3 {
        let transform = self.orientation.to_transform_matrix();
        transform.transpose() * (world_pos - self.position)
    }
}

/// FRMWORK
#[derive(Debug, Clone)]
pub struct Framework {
    pub panels: Vec<Panel>,
}

impl Framework {
    pub fn new() -> Self {
        Self { panels: Vec::new() }
    }

    /// 从文件加载
    pub fn from_file<P: AsRef<Path>>(path: P) -> Result<Self> {
        let content = fs::read_to_string(&path)
            .with_context(|| format!("无法读取文件: {:?}", path.as_ref()))?;
        Self::parse(&content)
    }

    /// 解析 DBList 内容
    pub fn parse(content: &str) -> Result<Self> {
        let mut framework = Framework::new();
        let mut current_panel: Option<Panel> = None;
        let mut current_ploop: Option<PanelLoop> = None;
        let mut current_pavert: Option<PanelVertex> = None;

        for line in content.lines() {
            let line = line.trim();

            // 跳过注释和空行
            if line.is_empty() || line.starts_with("--") || line.starts_with("$S") {
                continue;
            }

            // 处理不同的块
            if line == "NEW PANEL" {
                // 保存上一个 panel
                if let Some(mut panel) = current_panel.take() {
                    if let Some(ploop) = current_ploop.take() {
                        panel.ploops.push(ploop);
                    }
                    framework.panels.push(panel);
                }
                current_panel = Some(Panel::new());
                current_ploop = None;
                current_pavert = None;
            } else if line == "NEW PLOOP" {
                // 保存上一个 ploop
                if let Some(ploop) = current_ploop.take() {
                    if let Some(panel) = current_panel.as_mut() {
                        panel.ploops.push(ploop);
                    }
                }
                current_ploop = Some(PanelLoop::new());
                current_pavert = None;
            } else if line == "NEW PAVERT" {
                // 保存上一个 pavert
                if let Some(pavert) = current_pavert.take() {
                    if let Some(ploop) = current_ploop.as_mut() {
                        ploop.vertices.push(pavert);
                    }
                }
                current_pavert = Some(PanelVertex::new(Vec3::ZERO, None));
            } else if line == "END" {
                // END 标记块结束
                if let Some(pavert) = current_pavert.take() {
                    if let Some(ploop) = current_ploop.as_mut() {
                        ploop.vertices.push(pavert);
                    }
                }
            } else if line.starts_with("POS ") {
                // 解析位置
                if let Some(pos) = Self::parse_position(line) {
                    if current_pavert.is_some() {
                        // PAVERT 的位置
                        if let Some(pavert) = current_pavert.as_mut() {
                            pavert.pos = pos;
                        }
                    } else if current_panel.is_some() {
                        // PANEL 的位置
                        if let Some(panel) = current_panel.as_mut() {
                            panel.position = pos;
                        }
                    }
                }
            } else if line.starts_with("ORI ") {
                // 解析方向
                if let Some(ori) = Orientation::parse(line) {
                    if let Some(panel) = current_panel.as_mut() {
                        panel.orientation = ori;
                    }
                }
            } else if line.starts_with("FRAD ") {
                // 解析 FRADIUS
                if let Some(frad) = Self::parse_fradius(line) {
                    if let Some(pavert) = current_pavert.as_mut() {
                        pavert.fradius = Some(frad);
                    }
                }
            } else if line.starts_with("HEIG ") {
                // 解析高度
                if let Some(height) = Self::parse_dimension(line, "HEIG") {
                    if let Some(ploop) = current_ploop.as_mut() {
                        ploop.height = Some(height);
                    }
                }
            } else if line.starts_with("SJUS ") {
                // 解析侧面对齐
                let parts: Vec<&str> = line.split_whitespace().collect();
                if parts.len() >= 2 {
                    if let Some(ploop) = current_ploop.as_mut() {
                        ploop.sjus = Some(parts[1].to_string());
                    }
                }
            }
        }

        // 保存最后的数据
        if let Some(pavert) = current_pavert {
            if let Some(ploop) = current_ploop.as_mut() {
                ploop.vertices.push(pavert);
            }
        }
        if let Some(ploop) = current_ploop {
            if let Some(panel) = current_panel.as_mut() {
                panel.ploops.push(ploop);
            }
        }
        if let Some(panel) = current_panel {
            framework.panels.push(panel);
        }

        Ok(framework)
    }

    /// 解析位置行
    /// 例如: "POS X 0mm Y 2782.05mm Z -2600mm"
    fn parse_position(line: &str) -> Option<Vec3> {
        let parts: Vec<&str> = line.split_whitespace().collect();
        let mut x = 0.0;
        let mut y = 0.0;
        let mut z = 0.0;

        let mut i = 1;
        while i + 1 < parts.len() {
            let axis = parts[i];
            let value_str = parts[i + 1];

            if let Some(value) = Self::parse_dimension_value(value_str) {
                match axis {
                    "X" | "E" => x = value,
                    "W" => x = -value,
                    "Y" | "N" => y = value,
                    "S" => y = -value,
                    "Z" | "U" => z = value,
                    "D" => z = -value,
                    _ => {}
                }
            }

            i += 2;
        }

        Some(Vec3::new(x, y, z))
    }

    /// 解析 FRADIUS
    /// 例如: "FRAD 2778.67mm"
    fn parse_fradius(line: &str) -> Option<f32> {
        Self::parse_dimension(line, "FRAD")
    }

    /// 解析带单位的维度值
    fn parse_dimension(line: &str, prefix: &str) -> Option<f32> {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() >= 2 && parts[0] == prefix {
            Self::parse_dimension_value(parts[1])
        } else {
            None
        }
    }

    /// 解析维度值（支持 mm、m 等单位）
    fn parse_dimension_value(value_str: &str) -> Option<f32> {
        let value_str = value_str.trim_end_matches("mm").trim_end_matches('m');
        value_str.parse::<f32>().ok()
    }

    /// 转换为处理器可用的顶点列表
    /// 返回多个 PLOOP 的顶点列表
    pub fn to_vertex_lists(&self) -> Vec<Vec<Vertex>> {
        let mut result = Vec::new();

        for panel in &self.panels {
            for ploop in &panel.ploops {
                let mut vertices = Vec::new();

                for pavert in &ploop.vertices {
                    let vertex = Vertex::with_fradius(
                        pavert.pos.x,
                        pavert.pos.y,
                        pavert.pos.z,
                        pavert.fradius,
                    );

                    vertices.push(vertex);
                }

                // 只添加有效的顶点列表（至少3个点）
                if vertices.len() >= 3 {
                    result.push(vertices);
                }
            }
        }

        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use approx::assert_relative_eq;

    #[test]
    fn test_parse_position() {
        let line = "POS X 0mm Y 2782.05mm Z -2600mm";
        let pos = Framework::parse_position(line).unwrap();
        assert_relative_eq!(pos.x, 0.0);
        assert_relative_eq!(pos.y, 2782.05);
        assert_relative_eq!(pos.z, -2600.0);
    }

    #[test]
    fn test_parse_fradius() {
        let line = "FRAD 2778.67mm";
        let frad = Framework::parse_fradius(line).unwrap();
        assert_relative_eq!(frad, 2778.67);
    }

    #[test]
    fn test_orientation_default() {
        let ori = Orientation::default();
        assert_eq!(ori.y_axis, Vec3::Y);
        assert_eq!(ori.z_axis, Vec3::Z);
    }

    #[test]
    fn test_orientation_parse() {
        let line = "ORI Y is -Y and Z is Z";
        let ori = Orientation::parse(line).unwrap();
        assert_eq!(ori.y_axis, Vec3::new(0.0, -1.0, 0.0));
        assert_eq!(ori.z_axis, Vec3::new(0.0, 0.0, 1.0));
    }

    #[test]
    fn test_panel_transform() {
        let mut panel = Panel::new();
        panel.position = Vec3::new(100.0, 200.0, 0.0);

        let local_pos = Vec3::new(10.0, 20.0, 0.0);
        let world_pos = panel.transform_to_world(local_pos);

        assert_relative_eq!(world_pos.x, 110.0);
        assert_relative_eq!(world_pos.y, 220.0);
    }
}
