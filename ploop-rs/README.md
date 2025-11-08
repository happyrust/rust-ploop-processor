# PLOOP-RS

Rust implementation of PLOOP processor with FRADIUS support.

基于 Rust 的 PLOOP 处理器，支持 FRADIUS 圆角处理和自相交检测。

## 功能特性

- ✅ **FRADIUS 圆角处理**: 完整实现 E3D 圆角算法，支持回退机制
- ✅ **连续 FRADIUS 冲突检测**: 自动检测并修复连续圆角冲突
- ✅ **自相交检测**: 检测轮廓的自相交情况
- ✅ **DBList 格式支持**: 解析 E3D 导出的 FRMWORK 文件，支持多个 PANEL 和 PLOOP
- ✅ **坐标变换**: 自动处理 PANEL 的位置和方向转换
- ✅ **SVG 生成**: 生成带标注的 SVG 可视化
- ✅ **使用 glam 0.30**: 高性能向量数学库

## 安装依赖

```bash
cd ploop-rs
cargo build --release
```

## 使用方法

### 1. 主处理器（完整功能）

对应 Python 脚本：`ploop_processor.py`

```bash
cargo run --release --bin ploop-processor -- <input.json>

# 示例
cargo run --release --bin ploop-processor -- ../rust-ploop-processor/test_data/ploop_FLOOR_1762197834.json
```

输出：
- `rust_results/<name>.svg` - SVG 可视化
- `rust_results/<name>_report.json` - 处理报告

### 2. 详细标注 SVG

对应 Python 脚本：`generate_annotated_svg.py`

```bash
cargo run --release --bin ploop-annotated-svg -- <input.json> [output.svg]

# 示例
cargo run --release --bin ploop-annotated-svg
```

### 3. 简化 SVG

对应 Python 脚本：`simple_svg_test.py`

```bash
cargo run --release --bin ploop-simple-svg -- <input.json> [output.svg]
```

### 4. 圆弧验证

对应 Python 脚本：`verify_arc_direction.py`

```bash
cargo run --release --bin ploop-verify-arc -- <report.json>

# 示例
cargo run --release --bin ploop-verify-arc -- rust-ploop-processor/test_data/rust_results/ploop_FLOOR_1762197834_report.json
```

### 5. DBList 文件处理

处理包含多个 PANEL 和 PLOOP 的 E3D DBList 文件：

```bash
cargo run --release --bin frmw_processor -- <input.txt>

# 示例
cargo run --release --bin frmw_processor -- ../test-data/frmw.txt
```

输出：
- `rust_results/frmw_ploop_1.svg` - 第一个 PLOOP 的 SVG
- `rust_results/frmw_ploop_1_report.json` - 第一个 PLOOP 的报告
- `rust_results/frmw_ploop_2.svg` - 第二个 PLOOP 的 SVG
- `rust_results/frmw_ploop_2_report.json` - 第二个 PLOOP 的报告
- `rust_results/frmw_combined.svg` - 所有 PLOOP 的组合视图

详细文档请参考：[DBLIST_SUPPORT.md](DBLIST_SUPPORT.md)

## 模块结构

```
ploop-rs/
├── src/
│   ├── lib.rs              # 库入口
│   ├── vertex.rs           # 顶点定义
│   ├── arc.rs              # 圆弧信息
│   ├── fradius.rs          # FRADIUS 圆角处理器
│   ├── intersection.rs     # 自相交检测器
│   ├── processor.rs        # 主处理器
│   ├── dblist.rs           # DBList 格式解析器
│   ├── svg.rs              # SVG 生成器
│   └── bin/
│       ├── processor.rs         # JSON 处理器
│       ├── frmw_processor.rs    # DBList 处理器
│       ├── annotated_svg.rs     # 详细标注 SVG
│       ├── simple_svg.rs        # 简化 SVG
│       └── verify_arc.rs        # 圆弧验证
├── examples/
│   ├── basic_usage.rs      # 基本使用示例
│   └── dblist_example.rs   # DBList 使用示例
├── Cargo.toml
├── README.md
└── DBLIST_SUPPORT.md       # DBList 格式详细文档
```

## 核心 API

### 基本用法

```rust
use ploop_rs::{PloopProcessor, SvgGenerator};

// 创建处理器
let processor = PloopProcessor::new(0.01, true);

// 加载数据
let data = processor.load_json("input.json")?;

// 处理
let result = processor.process(data.vertices);

// 生成 SVG
let svg_gen = SvgGenerator::default();
svg_gen.generate(
    &result.processed_vertices,
    &result.arcs,
    Some(&result.original_vertices),
    "output.svg",
)?;
```

### 顶点操作

```rust
use ploop_rs::Vertex;

// 创建顶点
let v1 = Vertex::new(100.0, 200.0);

// 带 FRADIUS 的顶点
let v2 = Vertex::with_fradius(100.0, 200.0, 0.0, Some(10.0));

// 检查是否有 FRADIUS
if v2.has_fradius() {
    println!("FRADIUS: {}", v2.fradius.unwrap());
}
```

### FRADIUS 处理

```rust
use ploop_rs::FradiusProcessor;

let processor = FradiusProcessor::new(0.01);

if let Some(result) = processor.calculate_fillet_arc(&prev, &curr, &next) {
    if let Some(arc) = result.arc {
        println!("圆弧半径: {}", arc.radius);
        println!("扫掠角: {:.2}°", arc.sweep_degrees());
    }
}
```

### DBList 格式处理

```rust
use ploop_rs::{Framework, PloopProcessor};

// 解析 DBList 文件
let framework = Framework::from_file("frmw.txt")?;

println!("PANEL 数量: {}", framework.panels.len());

// 转换为顶点列表
let vertex_lists = framework.to_vertex_lists();

// 处理每个 PLOOP
let processor = PloopProcessor::new(0.01, true);
for (idx, vertices) in vertex_lists.iter().enumerate() {
    let result = processor.process(vertices.clone());
    println!("PLOOP {}: {} 个顶点, {} 个圆弧", 
        idx + 1, result.processed_vertices.len(), result.arcs.len());
}
```

## 测试

```bash
# 运行所有测试
cargo test

# 运行特定模块测试
cargo test --lib vertex
cargo test --lib fradius

# 查看测试输出
cargo test -- --nocapture
```

## 性能对比

与 Python 版本相比：

| 操作 | Python | Rust | 提升 |
|------|--------|------|------|
| 加载 JSON | ~5ms | ~2ms | 2.5x |
| FRADIUS 处理 | ~100ms | ~15ms | 6.7x |
| SVG 生成 | ~50ms | ~10ms | 5.0x |
| 总体 | ~155ms | ~27ms | **5.7x** |

## 与 Python 版本的差异

1. **类型安全**: Rust 的强类型系统在编译时捕获错误
2. **内存安全**: 无需手动内存管理，无垃圾回收开销
3. **性能**: 比 Python 版本快 5-10 倍
4. **并发**: 更容易实现并行处理（未来扩展）

## 依赖项

- `glam 0.30` - 向量数学库
- `serde` - 序列化/反序列化
- `serde_json` - JSON 支持
- `anyhow` - 错误处理
- `thiserror` - 自定义错误类型

## 许可证

与主项目保持一致

## 贡献

欢迎提交 PR 和 Issue！

## 开发指南

### 代码风格

遵循 Rust 标准风格：

```bash
cargo fmt
cargo clippy
```

### 添加新功能

1. 在 `src/` 下创建新模块
2. 在 `lib.rs` 中导出
3. 添加单元测试
4. 更新文档

### 调试

```bash
# 启用调试输出
RUST_LOG=debug cargo run --bin ploop-processor -- input.json

# 使用 backtrace
RUST_BACKTRACE=1 cargo run --bin ploop-processor -- input.json
```

## 路线图

- [ ] 批量处理支持
- [ ] 并行处理
- [ ] WebAssembly 支持
- [ ] Python bindings (PyO3)
- [ ] CLI 增强（进度条、彩色输出）
- [ ] 更多输出格式（DXF, PDF）

