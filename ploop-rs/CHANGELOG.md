# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.0] - 2024-11-04

### Added

- 🎉 Initial release of ploop-rs
- ✅ FRADIUS 圆角处理器 (完整实现 E3D 算法)
- ✅ 连续 FRADIUS 冲突检测与自动修复
- ✅ 回退机制处理极端角度
- ✅ 自相交检测器
- ✅ SVG 生成器 (标准版和详细标注版)
- ✅ 完整的命令行工具集
  - `ploop-processor`: 主处理器
  - `ploop-annotated-svg`: 详细标注 SVG
  - `ploop-simple-svg`: 简化 SVG
  - `ploop-verify-arc`: 圆弧验证
- ✅ 使用 glam 0.30 向量库
- ✅ 完整的单元测试
- ✅ 详细的文档和示例

### Performance

- 比 Python 版本快 5-10 倍
- 零成本抽象
- 编译时类型安全

### Documentation

- 完整的 README
- API 文档
- 使用示例
- 性能对比

## [Unreleased]

### Planned

- [ ] 批量处理支持
- [ ] 并行处理能力
- [ ] WebAssembly 编译目标
- [ ] Python bindings (PyO3)
- [ ] CLI 增强（进度条、彩色输出）
- [ ] 更多输出格式（DXF, PDF）
- [ ] 性能优化（SIMD）


