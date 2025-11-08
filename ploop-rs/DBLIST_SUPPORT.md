# DBList 格式支持

## 概述

本库现已支持解析 E3D 导出的 DBList 格式文件（包含 FRMWORK/PANEL/PLOOP 层级结构），可处理包含多个 PANEL 和 PLOOP 的复杂框架数据。

## 功能特性

- ✅ 解析 FRMWORK 层级结构
- ✅ 支持多个 PANEL
- ✅ 支持每个 PANEL 包含多个 PLOOP
- ✅ 处理 PANEL 的位置 (POS) 和方向 (ORI) 转换
- ✅ 解析 PAVERT（面板顶点）及其 FRADIUS 属性
- ✅ 自动坐标变换（从局部坐标到世界坐标）
- ✅ 为每个 PLOOP 生成独立的 SVG 和报告
- ✅ 生成组合视图显示所有 PLOOP

## 文件格式示例

```
NEW FRMWORK
NEW PANEL
POS X 0mm Y 2782.05mm Z -2600mm
ORI Y is -Y and Z is Z

NEW PLOOP
HEIG 2550mm
SJUS DBOT

NEW PAVERT
POS X 0mm Y 0.05mm Z 0mm
END

NEW PAVERT
POS X -1604.77mm Y -0.65mm Z 0mm
FRAD 2778.67mm
END

...
END
END
END
```

## 使用方法

### 命令行处理

使用 `frmw_processor` 二进制文件处理 DBList 文件：

```bash
# 编译
cargo build --release --bin frmw_processor

# 运行
./target/release/frmw_processor test-data/frmw.txt
```

### 输出文件

处理后会在 `rust_results/` 目录生成以下文件：

1. **单个 PLOOP 文件**：
   - `frmw_ploop_1.svg` - 第一个 PLOOP 的可视化
   - `frmw_ploop_1_report.json` - 第一个 PLOOP 的详细报告
   - `frmw_ploop_2.svg` - 第二个 PLOOP 的可视化
   - `frmw_ploop_2_report.json` - 第二个 PLOOP 的详细报告
   - ...

2. **组合视图**：
   - `frmw_combined.svg` - 所有 PLOOP 的组合可视化

### 在代码中使用

```rust
use ploop_rs::{Framework, PloopProcessor};

// 1. 解析 DBList 文件
let framework = Framework::from_file("test-data/frmw.txt")?;

println!("PANEL 数量: {}", framework.panels.len());

// 2. 转换为顶点列表
let vertex_lists = framework.to_vertex_lists();

// 3. 处理每个 PLOOP
let processor = PloopProcessor::new(0.01, true);

for (idx, vertices) in vertex_lists.iter().enumerate() {
    println!("处理 PLOOP {}", idx + 1);
    let result = processor.process(vertices.clone());
    
    // 使用处理结果
    println!("  顶点数: {}", result.processed_vertices.len());
    println!("  圆弧数: {}", result.arcs.len());
}
```

## API 参考

### `Framework`

主要的 FRMWORK 结构体。

```rust
pub struct Framework {
    pub panels: Vec<Panel>,
}

impl Framework {
    // 从文件加载
    pub fn from_file<P: AsRef<Path>>(path: P) -> Result<Self>;
    
    // 解析内容
    pub fn parse(content: &str) -> Result<Self>;
    
    // 转换为顶点列表（每个 PLOOP 一个列表）
    pub fn to_vertex_lists(&self) -> Vec<Vec<Vertex>>;
}
```

### `Panel`

表示一个 PANEL（面板）。

```rust
pub struct Panel {
    pub position: Vec3,          // 面板位置
    pub orientation: Orientation, // 面板方向
    pub ploops: Vec<PanelLoop>,  // PLOOP 列表
}

impl Panel {
    // 将局部坐标转换为世界坐标
    pub fn transform_to_world(&self, local_pos: Vec3) -> Vec3;
}
```

### `PanelLoop`

表示一个 PLOOP（面板轮廓）。

```rust
pub struct PanelLoop {
    pub height: Option<f32>,        // HEIG 属性
    pub sjus: Option<String>,       // SJUS 属性
    pub vertices: Vec<PanelVertex>, // 顶点列表
}
```

### `Orientation`

坐标系方向定义。

```rust
pub struct Orientation {
    pub y_axis: Vec3,  // Y 轴映射
    pub z_axis: Vec3,  // Z 轴映射
}

impl Orientation {
    // 从 ORI 行解析
    // 例如: "ORI Y is -Y and Z is Z"
    pub fn parse(line: &str) -> Option<Self>;
    
    // 创建变换矩阵
    pub fn to_transform_matrix(&self) -> Mat3;
}
```

## 坐标变换说明

DBList 文件中，PAVERT 的坐标是相对于其所属 PANEL 的局部坐标系。处理时会自动进行以下转换：

1. **解析 PANEL 位置和方向**：
   - `POS X 0mm Y 2782.05mm Z -2600mm` → 平移向量
   - `ORI Y is -Y and Z is Z` → 旋转矩阵

2. **转换 PAVERT 坐标**：
   ```
   world_pos = panel_position + rotation_matrix * local_pos
   ```

3. **投影到 XY 平面**：
   - PLOOP 处理器使用 XY 坐标
   - Z 坐标保留在顶点数据中但不影响处理

## 测试结果

使用 `test-data/frmw.txt` 的测试结果：

```
✅ 解析完成:
  - PANEL 数量: 2
  - PLOOP 总数: 2
  - 有效 PLOOP 数: 2

--- PLOOP 1 ---
原始顶点数: 6
FRADIUS顶点数: 3
处理后顶点数: 9
生成圆弧数: 0

--- PLOOP 2 ---
原始顶点数: 5
FRADIUS顶点数: 2
处理后顶点数: 7
生成圆弧数: 2
```

## 注意事项

1. **坐标系统**：
   - DBList 使用 3D 坐标系（X, Y, Z）
   - PLOOP 处理器使用 2D 平面（X, Y）
   - 坐标变换自动处理

2. **单位**：
   - 支持 `mm` 和 `m` 单位
   - 自动解析并移除单位后缀

3. **闭合顶点**：
   - 文件中可能包含重复的首尾顶点
   - 处理器会自动处理闭合逻辑

4. **FRADIUS 处理**：
   - 每个 PLOOP 独立处理 FRADIUS
   - 支持多段 FRADIUS 紧邻的缩放逻辑
   - 包含回退机制确保几何有效性

## 相关文件

- `src/dblist.rs` - DBList 解析器实现
- `src/bin/frmw_processor.rs` - 命令行处理器
- `test-data/frmw.txt` - 测试数据
- `test-data/rust_results/` - 输出目录

## 扩展性

如需支持更多 DBList 属性或结构：

1. 在 `Panel` / `PanelLoop` / `PanelVertex` 中添加字段
2. 在 `Framework::parse()` 中添加解析逻辑
3. 更新 `to_vertex_lists()` 以使用新属性
4. 添加相应的单元测试

## 依赖

- `glam` - 3D 数学库（Vec3, Mat3）
- `anyhow` - 错误处理
- `serde` / `serde_json` - 序列化

## 许可证

与主项目相同。

