# Rust PLOOP Processor

基于 Rust 的高性能 PLOOP 处理器，支持 FRADIUS 圆角和 Set2d 几何处理。

![Status](https://img.shields.io/badge/status-production--ready-green)
![Rust](https://img.shields.io/badge/rust-1.70%2B-orange)
![Python](https://img.shields.io/badge/python-3.8%2B-blue)
![License](https://img.shields.io/badge/license-MIT-blue)

## 📖 项目概述

本项目提供了 PLOOP（参数化循环）处理的完整实现，包括：

- ✅ **Python 版本** - 快速原型和研究验证
- ✅ **Rust 版本** - 生产环境高性能实现
- ✅ **完整的 E3D FRADIUS 算法支持**
- ✅ **连续冲突检测与自动修复**
- ✅ **自相交检测**
- ✅ **SVG 可视化生成**

### 性能对比

| 指标 | Python | Rust (release) | 提升 |
|------|--------|----------------|------|
| 处理速度 | ~26ms | ~3.5ms | **7.4x** |
| 内存使用 | ~15MB | ~2MB | **7.5x** |

## 🚀 快速开始

### 使用 Rust 版本（推荐）

```bash
cd ploop-rs

# 构建
cargo build --release

# 处理 PLOOP 文件
cargo run --release --bin ploop-processor -- \
  ../test-data/FLOOR/ploop_FLOOR_1762197834.json

# 查看结果
open ../test-data/FLOOR/rust_results/ploop_FLOOR_1762197834.svg
```

### 使用 Python 版本

```bash
# 处理文件
python scripts/ploop_processor.py \
  rust-ploop-processor/test_data/ploop_FLOOR_1762197834.json

# 生成详细标注
python scripts/generate_annotated_svg.py
```

详细使用说明请查看：
- [Rust 快速开始](ploop-rs/QUICKSTART.md)
- [Python 处理器指南](docs/guides/PYTHON_PROCESSOR_SUMMARY.md)

## 📚 文档导航

### 核心文档
- **[文档索引](docs/INDEX.md)** - 完整文档导航
- **[Rust 项目说明](ploop-rs/README.md)** - Rust 库文档
- **[快速开始](ploop-rs/QUICKSTART.md)** - 5分钟上手指南
- **[架构设计](ploop-rs/docs/ARCHITECTURE.md)** - 详细设计文档
- **[Python vs Rust 对比](ploop-rs/docs/COMPARISON.md)** - 性能对比

### 算法分析
- [E3D FRADIUS 流程](docs/e3d/E3D_FRADIUS_Processing_Pipeline.md)
- [FRADIUS 核心分析](docs/analysis/FRADIUS_Core_DLL_Analysis.md)
- [MBXARC 函数分析](docs/analysis/MBXARC_Function_Analysis.md)
- [Set2d 算法分析](docs/e3d/E3D_Set2d_Algorithm_Analysis.md)

### 问题解决
- [V8-V9 连续冲突解决方案](docs/solutions/V8_V9_SOLUTION.md)
- [圆弧方向修复](docs/solutions/ARC_DIRECTION_FIX.md)
- [FLOOR 案例分析](docs/analysis/FLOOR_CASE_ANALYSIS.md)

## 🏗️ 项目结构

```
rust-ploop-processor/
├── ploop-rs/              # Rust 实现（生产版本）
│   ├── src/               # 源代码
│   ├── examples/          # 使用示例
│   └── docs/              # Rust 文档
│
├── scripts/               # Python 实现（原型版本）
│   ├── ploop_processor.py
│   ├── generate_annotated_svg.py
│   └── verify_arc_direction.py
│
├── test-data/             # 测试数据
│   ├── FLOOR/             # FLOOR 案例
│   └── *.txt              # PLOOP 文本文件
│
├── docs/                  # 项目文档
│   ├── INDEX.md           # 文档索引
│   ├── e3d/               # E3D 算法分析
│   ├── analysis/          # 深度分析文档
│   ├── solutions/         # 问题解决方案
│   └── guides/            # 使用指南
│
└── examples/              # 集成示例
```

## ✨ 核心功能

### 1. FRADIUS 圆角处理
- ✅ 完整的 E3D FRADIUS 算法实现
- ✅ 回退机制（MBXARC 兼容）
- ✅ 圆角参数验证
- ✅ 自动切点计算

### 2. 连续冲突检测
- ✅ 自动检测连续 FRADIUS 冲突
- ✅ 智能修复策略（缩放/移除）
- ✅ 极端角度处理
- ✅ 边长验证

### 3. 几何处理
- ✅ Set2d 自相交检测
- ✅ 线段相交判定
- ✅ 重复顶点合并
- ✅ 轮廓闭合验证

### 4. 可视化输出
- ✅ 标准 SVG 生成
- ✅ 详细标注 SVG（圆心、半径线、角度）
- ✅ 简化 SVG
- ✅ 坐标系自动转换

### 5. 验证工具
- ✅ 圆弧参数验证
- ✅ 半径精度检查
- ✅ 角度方向验证
- ✅ 处理报告生成

## 🎯 使用场景

### Rust 版本适合：
- 🚀 生产环境部署
- ⚡ 批量处理大量数据
- 🔒 需要类型安全
- 🎯 性能关键应用
- 🔧 系统集成

### Python 版本适合：
- 🔬 快速原型开发
- 📊 数据分析和可视化
- 🧪 算法研究验证
- 📖 教学和演示
- 🐍 Python 生态集成

## 🧪 测试

### Rust 测试
```bash
cd ploop-rs

# 运行所有测试
cargo test

# 查看测试输出
cargo test -- --nocapture

# 运行特定测试
cargo test fradius
```

### Python 测试
```bash
# 运行 FLOOR 案例
python scripts/ploop_processor.py \
  rust-ploop-processor/test_data/ploop_FLOOR_1762197834.json

# 验证圆弧
python scripts/verify_arc_direction.py
```

## 📊 验证结果

使用 FLOOR 案例（16 顶点，7 FRADIUS）测试：

### Python 输出
```
原始顶点数: 16
处理后顶点数: 20
生成圆弧数: 5
检测冲突: 1 个
```

### Rust 输出
```
原始顶点数: 16
处理后顶点数: 20
生成圆弧数: 5
检测冲突: 1 个
```

✅ **完全一致！**

圆弧验证：
```
============================================================
✅ 所有圆弧验证通过
============================================================
```

## 🛠️ 开发

### 环境要求

**Rust:**
- Rust 1.70+
- Cargo

**Python:**
- Python 3.8+
- 依赖: 见 `scripts/` 中的导入

### 构建

```bash
# Rust
cd ploop-rs
cargo build --release

# Python（无需构建）
python scripts/ploop_processor.py --help
```

### 代码格式化

```bash
# Rust
cd ploop-rs
cargo fmt
cargo clippy

# Python
cd scripts
black *.py
```

## 📖 API 使用

### Rust 库

```rust
use ploop_rs::{PloopProcessor, SvgGenerator};

fn main() -> anyhow::Result<()> {
    let processor = PloopProcessor::new(0.01, true);
    let data = processor.load_json("input.json")?;
    let result = processor.process(data.vertices);
    
    let svg_gen = SvgGenerator::default();
    svg_gen.generate(
        &result.processed_vertices,
        &result.arcs,
        Some(&result.original_vertices),
        "output.svg",
    )?;
    
    Ok(())
}
```

### Python 库

```python
from ploop_processor import PloopProcessor

processor = PloopProcessor(tolerance=0.01, debug=True)
data = processor.load_json("input.json")
original_vertices = processor.parse_vertices(data)

processed_vertices, arcs = processor.process_ploop(original_vertices)
processor.generate_svg(processed_vertices, arcs, "output.svg", original_vertices)
```

## 📈 性能测试

运行 benchmark：

```bash
# Rust
cd ploop-rs
cargo build --release
time cargo run --release --bin ploop-processor -- \
  ../test-data/FLOOR/ploop_FLOOR_1762197834.json

# Python
time python scripts/ploop_processor.py \
  rust-ploop-processor/test_data/ploop_FLOOR_1762197834.json
```

## 🤝 贡献

欢迎贡献！请：

1. Fork 项目
2. 创建功能分支
3. 提交更改
4. 推送到分支
5. 创建 Pull Request

请确保：
- ✅ 代码通过所有测试
- ✅ 遵循代码风格
- ✅ 更新相关文档
- ✅ 添加测试用例

## 📝 版本历史

查看 [CHANGELOG.md](CHANGELOG.md) 了解版本历史。

Rust 版本历史: [ploop-rs/CHANGELOG.md](ploop-rs/CHANGELOG.md)

## 📄 许可证

MIT License - 查看 [LICENSE](LICENSE) 文件了解详情。

## 🙏 致谢

- E3D 团队 - FRADIUS 算法参考
- Rust 社区 - 优秀的生态系统
- glam 库 - 高性能向量数学

## 📮 联系方式

- 查看 [文档索引](docs/INDEX.md)
- 阅读 [快速开始](ploop-rs/QUICKSTART.md)
- 查看源代码注释

---

**快速链接:**
- [📖 文档索引](docs/INDEX.md)
- [🚀 快速开始](ploop-rs/QUICKSTART.md)
- [🏗️ 架构设计](ploop-rs/docs/ARCHITECTURE.md)
- [📊 性能对比](ploop-rs/docs/COMPARISON.md)
- [✅ 项目总结](ploop-rs/PROJECT_SUMMARY.md)

---

⭐ 如果这个项目对您有帮助，请给个 Star！

