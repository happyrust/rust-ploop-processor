# 文档索引

欢迎查阅 rust-ploop-processor 项目文档。本项目包含 PLOOP 处理的完整实现（Python 和 Rust）。

## 📚 快速导航

### 🚀 新手入门
- [项目概述](../README.md) - 项目总体介绍
- [快速开始](../ploop-rs/QUICKSTART.md) - 5 分钟上手 Rust 版本
- [Python 处理器总结](guides/PYTHON_PROCESSOR_SUMMARY.md) - Python 版本使用指南

### 🔧 Rust 版本 (ploop-rs)
- [README](../ploop-rs/README.md) - Rust 库说明文档
- [快速开始](../ploop-rs/QUICKSTART.md) - 使用指南
- [架构设计](../ploop-rs/docs/ARCHITECTURE.md) - 详细架构文档
- [Python vs Rust 对比](../ploop-rs/docs/COMPARISON.md) - 性能和功能对比
- [项目总结](../ploop-rs/PROJECT_SUMMARY.md) - 完整项目总结
- [版本历史](../ploop-rs/CHANGELOG.md) - 更新日志

### 📖 E3D 算法分析
E3D FRADIUS 算法的详细分析文档：

- [E3D FRADIUS 处理流程](e3d/E3D_FRADIUS_Processing_Pipeline.md) - 核心处理流程
- [E3D Set2d 算法分析](e3d/E3D_Set2d_Algorithm_Analysis.md) - Set2d 几何处理
- [E3D V8-V9 冲突处理](e3d/E3D_V8_V9_Conflict_Handling.md) - 连续冲突案例

### 🔬 FRADIUS 算法分析
深入的 FRADIUS 圆角算法分析：

- [FRADIUS 核心 DLL 分析](analysis/FRADIUS_Core_DLL_Analysis.md) - DLL 函数分析
- [FRADIUS 分析报告](analysis/FRADIUS_Analysis_Report.md) - 完整分析报告
- [FRADIUS 解决方案报告](analysis/FRADIUS_Solution_Report.md) - 初版解决方案
- [FRADIUS 最终解决方案](analysis/FRADIUS_Final_Solution_Report.md) - 最终实现方案
- [MBXARC 函数分析](analysis/MBXARC_Function_Analysis.md) - MBXARC 函数研究
- [MBXARC 回退实现](analysis/MBXARC_FALLBACK_IMPLEMENTATION.md) - 回退机制实现

### 🎯 问题解决方案
实际问题的解决方案文档：

- [V8-V9 连续冲突解决方案](solutions/V8_V9_SOLUTION.md) - 连续 FRADIUS 冲突
- [圆弧方向修复](solutions/ARC_DIRECTION_FIX.md) - SVG 圆弧方向问题
- [Rust MBXARC 同步](solutions/RUST_MBXARC_SYNC.md) - 算法同步方案

### 📊 案例分析
实际案例的详细分析：

- [FLOOR 案例分析](analysis/FLOOR_CASE_ANALYSIS.md) - FLOOR 案例深度分析
- [SVG 分析报告](analysis/SVG_Analysis_Report.md) - SVG 生成分析
- [Set2d 全局修复机制](analysis/SET2D_Global_Repair_Mechanism_Analysis.md) - 全局修复
- [处理策略对比](analysis/PROCESSING_STRATEGY_COMPARISON.md) - 不同策略对比

### 🛠️ 开发指南
- [代理文档](../AGENTS.md) - AI 代理协作文档
- [版本变更](../CHANGELOG.md) - 项目变更历史

---

## 📂 文档结构

```
rust-ploop-processor/
├── README.md                    # 项目主页
├── CHANGELOG.md                 # 项目变更历史
├── AGENTS.md                    # AI 开发协作
│
├── docs/                        # 文档目录
│   ├── INDEX.md                 # 本文件 - 文档索引
│   │
│   ├── e3d/                     # E3D 算法分析
│   │   ├── E3D_FRADIUS_Processing_Pipeline.md
│   │   ├── E3D_Set2d_Algorithm_Analysis.md
│   │   └── E3D_V8_V9_Conflict_Handling.md
│   │
│   ├── analysis/                # 算法与案例分析
│   │   ├── FRADIUS_Core_DLL_Analysis.md
│   │   ├── FRADIUS_Analysis_Report.md
│   │   ├── FRADIUS_Solution_Report.md
│   │   ├── FRADIUS_Final_Solution_Report.md
│   │   ├── MBXARC_Function_Analysis.md
│   │   ├── MBXARC_FALLBACK_IMPLEMENTATION.md
│   │   ├── FLOOR_CASE_ANALYSIS.md
│   │   ├── SVG_Analysis_Report.md
│   │   ├── SET2D_Global_Repair_Mechanism_Analysis.md
│   │   └── PROCESSING_STRATEGY_COMPARISON.md
│   │
│   ├── solutions/               # 问题解决方案
│   │   ├── V8_V9_SOLUTION.md
│   │   ├── ARC_DIRECTION_FIX.md
│   │   └── RUST_MBXARC_SYNC.md
│   │
│   └── guides/                  # 使用指南
│       └── PYTHON_PROCESSOR_SUMMARY.md
│
├── ploop-rs/                    # Rust 实现
│   ├── README.md                # Rust 库文档
│   ├── QUICKSTART.md            # 快速开始
│   ├── PROJECT_SUMMARY.md       # 项目总结
│   ├── CHANGELOG.md             # 版本历史
│   │
│   ├── docs/                    # Rust 专属文档
│   │   ├── ARCHITECTURE.md      # 架构设计
│   │   └── COMPARISON.md        # Python vs Rust
│   │
│   ├── src/                     # 源代码
│   └── examples/                # 使用示例
│
├── scripts/                     # Python 实现
│   ├── ploop_processor.py       # 主处理器
│   ├── generate_annotated_svg.py
│   ├── simple_svg_test.py
│   └── verify_arc_direction.py
│
├── test-data/                   # 测试数据
│   ├── README.md
│   ├── FLOOR/                   # FLOOR 案例
│   └── *.txt                    # PLOOP 文本文件
│
└── examples/                    # 集成示例
    └── integration_example.rs
```

---

## 🎯 按主题浏览

### FRADIUS 圆角算法
1. [E3D FRADIUS 处理流程](e3d/E3D_FRADIUS_Processing_Pipeline.md) - 官方算法流程
2. [FRADIUS 核心 DLL 分析](analysis/FRADIUS_Core_DLL_Analysis.md) - DLL 逆向分析
3. [MBXARC 函数分析](analysis/MBXARC_Function_Analysis.md) - 核心函数研究
4. [MBXARC 回退实现](analysis/MBXARC_FALLBACK_IMPLEMENTATION.md) - 回退机制
5. [Rust 实现](../ploop-rs/src/fradius.rs) - Rust 源代码

### 连续 FRADIUS 冲突
1. [E3D V8-V9 冲突处理](e3d/E3D_V8_V9_Conflict_Handling.md) - 官方处理方案
2. [V8-V9 解决方案](solutions/V8_V9_SOLUTION.md) - 完整解决方案
3. [FLOOR 案例分析](analysis/FLOOR_CASE_ANALYSIS.md) - 实际案例

### SVG 生成
1. [SVG 分析报告](analysis/SVG_Analysis_Report.md) - SVG 生成分析
2. [圆弧方向修复](solutions/ARC_DIRECTION_FIX.md) - 方向问题解决
3. [Rust SVG 生成器](../ploop-rs/src/svg.rs) - Rust 实现

### Set2d 几何处理
1. [E3D Set2d 算法分析](e3d/E3D_Set2d_Algorithm_Analysis.md) - 算法分析
2. [Set2d 全局修复](analysis/SET2D_Global_Repair_Mechanism_Analysis.md) - 修复机制
3. [自相交检测](../ploop-rs/src/intersection.rs) - Rust 实现

---

## 📖 学习路径

### 新手入门
1. 阅读 [项目概述](../README.md)
2. 运行 [快速开始](../ploop-rs/QUICKSTART.md)
3. 查看 [Python vs Rust 对比](../ploop-rs/docs/COMPARISON.md)

### 理解算法
1. [E3D FRADIUS 流程](e3d/E3D_FRADIUS_Processing_Pipeline.md)
2. [FRADIUS 核心分析](analysis/FRADIUS_Core_DLL_Analysis.md)
3. [MBXARC 函数](analysis/MBXARC_Function_Analysis.md)

### 深入实现
1. [架构设计](../ploop-rs/docs/ARCHITECTURE.md)
2. [Rust 源代码](../ploop-rs/src/)
3. [案例分析](analysis/FLOOR_CASE_ANALYSIS.md)

### 问题解决
1. [V8-V9 冲突](solutions/V8_V9_SOLUTION.md)
2. [圆弧方向](solutions/ARC_DIRECTION_FIX.md)
3. [策略对比](analysis/PROCESSING_STRATEGY_COMPARISON.md)

---

## 🔍 搜索提示

### 查找特定主题
```bash
# 搜索 FRADIUS 相关
grep -r "FRADIUS" docs/

# 搜索圆弧相关
grep -r "arc" docs/ --include="*.md"

# 搜索冲突处理
grep -r "conflict\|冲突" docs/ --include="*.md"
```

### 查看文档列表
```bash
# 所有 markdown 文档
find docs/ -name "*.md" | sort

# 按分类查看
ls -R docs/
```

---

## 📊 文档统计

- **E3D 分析**: 3 篇
- **FRADIUS 分析**: 6 篇
- **解决方案**: 3 篇
- **案例分析**: 4 篇
- **使用指南**: 1 篇
- **Rust 文档**: 6 篇

**总计**: 23+ 篇技术文档

---

## 🤝 贡献文档

如果您想添加新文档，请遵循以下规范：

1. **文件命名**: 使用大写字母和下划线，如 `NEW_FEATURE_ANALYSIS.md`
2. **存放位置**: 根据内容放入合适的子目录
3. **更新索引**: 在本文件中添加链接
4. **格式规范**: 使用 Markdown 语法，包含标题、代码块等

---

## 📮 联系方式

如有问题或建议，请：
- 查看相关文档
- 运行示例代码
- 查看源代码注释

---

**最后更新**: 2024-11-04  
**维护者**: rust-ploop-processor 团队

