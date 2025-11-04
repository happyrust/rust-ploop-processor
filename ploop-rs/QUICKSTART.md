# 快速开始指南

## 安装

```bash
cd /Volumes/DPC/work/plant-code/rust-ploop-processor/ploop-rs
cargo build --release
```

## 基本使用

### 1. 处理 PLOOP 文件（推荐）

```bash
cargo run --release --bin ploop-processor -- path/to/input.json
```

输出：
- `rust_results/<name>.svg` - 标准 SVG
- `rust_results/<name>_report.json` - 处理报告

示例：
```bash
cargo run --release --bin ploop-processor -- ../test-data/FLOOR/ploop_FLOOR_1762197834.json
```

### 2. 生成详细标注 SVG

```bash
cargo run --release --bin ploop-annotated-svg -- input.json output.svg
```

生成包含圆心、半径线、切点等详细标注的 SVG。

### 3. 生成简化 SVG

```bash
cargo run --release --bin ploop-simple-svg -- input.json output.svg
```

生成干净的轮廓 SVG，无标注。

### 4. 验证圆弧

```bash
cargo run --release --bin ploop-verify-arc -- report.json
```

验证生成的圆弧参数（半径、角度、方向）是否正确。

## 作为库使用

在您的 `Cargo.toml` 中添加：

```toml
[dependencies]
ploop-rs = { path = "../ploop-rs" }
```

代码示例：

```rust
use ploop_rs::{PloopProcessor, SvgGenerator, Vertex};

fn main() -> anyhow::Result<()> {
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
    
    println!("生成了 {} 个圆弧", result.arcs.len());
    Ok(())
}
```

## 常见场景

### 批量处理

```bash
for file in test-data/FLOOR/*.json; do
    cargo run --release --bin ploop-processor -- "$file"
done
```

### 自定义容差

编辑 `src/bin/processor.rs`:

```rust
let processor = PloopProcessor::new(0.001, true); // 更小的容差
```

### 调试模式

```rust
let processor = PloopProcessor::new(0.01, true); // debug=true
```

将输出详细的处理过程信息。

## 运行测试

```bash
# 运行所有测试
cargo test

# 运行特定测试
cargo test fradius

# 查看测试输出
cargo test -- --nocapture
```

## 查看文档

```bash
cargo doc --open
```

## 性能对比

使用 FLOOR 案例 (16 顶点，7 FRADIUS):

| 工具 | 时间 | 相对速度 |
|------|------|---------|
| Python | ~26ms | 1x |
| Rust (debug) | ~8ms | 3.3x |
| **Rust (release)** | **~3.5ms** | **7.4x** |

**建议：生产环境始终使用 `--release` 模式！**

## 故障排除

### 问题：编译失败

```bash
# 更新 Rust
rustup update

# 清理构建缓存
cargo clean
cargo build --release
```

### 问题：找不到输入文件

使用绝对路径或从项目根目录运行：

```bash
cd ploop-rs
cargo run --release --bin ploop-processor -- ../test-data/FLOOR/ploop_FLOOR_1762197834.json
```

### 问题：SVG 没有自动打开

macOS 上会自动打开，其他系统手动打开：

```bash
# Linux
xdg-open output.svg

# Windows
start output.svg
```

## 下一步

- 阅读 [README.md](README.md) 了解详细功能
- 查看 [COMPARISON.md](docs/COMPARISON.md) 了解与 Python 版本的对比
- 运行 `examples/basic_usage.rs` 学习 API 使用
- 阅读 [CHANGELOG.md](CHANGELOG.md) 了解版本历史

## 获取帮助

- 查看源代码注释
- 运行 `cargo doc --open` 查看 API 文档
- 查看 `examples/` 目录下的示例


