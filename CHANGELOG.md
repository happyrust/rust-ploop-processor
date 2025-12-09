# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [1.0.1] - 2024-12-09

### Fixed
- **FRADIUS 圆角计算修复**: 使用原始顶点计算圆角，避免相邻顶点被修改导致边长缩短，解决了极端情况下（如 fradius = 半边长）最后一个角计算异常的问题
- 修复四角圆角正方形处理时，最后一个角半径异常缩小的 bug

### Added
- **三位小数精度控制**: 切点、圆心、半径计算结果保留三位小数，保证数据一致性
- **嵌套数组格式支持**: `processor` 现支持 `[[{...}]]` 格式的 JSON 输入

### Changed
- `FradiusProcessor` 新增 `round3()` 和 `round3_vec()` 辅助函数用于精度控制
- `process_ploop()` 改为使用 `working_vertices` 而非 `adjusted_vertices` 计算圆角

---

## [Unreleased]

### Added
- Support for X/Y/Z coordinate format parsing (e.g., `POS X 0mm Y 0.05mm Z 0mm`)
- Support for multi-PANEL file structure processing
- Enhanced PLOOP naming with PANEL information (e.g., `Framework_8_Panel_1`)
- FRADIUS parameter display in SVG coordinate tables
- Multi-PLOOP processing capability for files containing multiple PANELs
- 新增 `CONCEPT_CLARIFICATION.md`，澄清连续圆弧相交与 MBXARC 回退机制的职责边界
- 新增 `Set2dStage1` 模块，提供交点分类与共线重叠检测的基础实现，并覆盖交叉、端点接触与共线重叠的单元测试
- 新增 `Set2dRepair` 模块首版骨架，支持交点类型映射与简单交叉场景的边移除修复

### Changed
- Extended coordinate parser to support both X/Y/Z and directional (E/W/N/S) formats
- Improved PLOOP naming convention to include PANEL information
- Enhanced SVG coordinate table to display FRADIUS values with color coding
- Modified parser to properly handle multiple PLOOP sections within a single file
- 扩展 SET2D 相关分析文档（`docs/analysis/SET2D_Global_Repair_Mechanism_Analysis.md`、`docs/e3d/E3D_Set2d_Algorithm_Analysis.md`），补充阶段命名、调试字段与共线处理细节
- `FradiusProcessor` 增强连续 FRADIUS 处理：批量缩放多段圆角并在切点受限时动态调整有效半径，避免过早退回直线方案
- `PloopProcessor` 与 CLI 增加 FRADIUS 回退统计，输出每个顶点的半径压缩比与回退原因，便于排查 MBXARC 退化场景
- `PloopProcessor` 处理管线在执行几何修改前会运行 Set2dStage1 并暴露交点分类统计，CLI 报告同步输出该摘要

### Fixed
- Fixed issue where only the last PLOOP in multi-PANEL files was processed
- Resolved coordinate parsing failures for X/Y/Z format files
- Maintained full backward compatibility with existing directional coordinate files
- 修复 SVG 生成器在 Y 轴翻转后未反转 sweep-flag 的问题，以及 FRADIUS 输出总是使用逆时针扫掠角的缺陷，确保如 FLOOR 案例中 T3s→T3e 等圆弧按顺时针正确绘制

### Technical Details
- Added PANEL detection and counting logic in parser
- Implemented proper PLOOP completion and storage before starting new PLOOP
- Extended `parse_position` method with X/Y/Z format support as primary parser
- Enhanced SVG generator to display FRADIUS information in coordinate tables
- Preserved all existing FRADIUS processing and arc generation functionality

### Files Processed Successfully
- All existing K701-K718 files continue to work perfectly
- New support for `frmw.txt` with 2 PANELs containing 5 total FRADIUS arcs
- Generated correct SVG files for both `Framework_8_Panel_1` and `Framework_8_Panel_2`

## [Previous Versions]
- Initial implementation with directional coordinate support
- FRADIUS arc processing and SVG generation
- AVEVA-style collinear processing
- Comprehensive test suite with K701-K718 files
