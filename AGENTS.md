# Repository Guidelines

本指南面向贡献者，帮助快速熟悉 Rust PLOOP Processor 及其配套工具链，便于安全、可追踪地提交变更。遵循这些说明可保持 release pipeline 稳定并缩短 code review 周期。

## 项目结构与模块组织
位于 `rust-ploop-processor/` 的主 crate 负责解析、几何处理与导出。`src/lib.rs` 汇总核心模块：解析器(`parser.rs`)、几何实体(`vertex.rs`、`set2d.rs`)、圆角算法(`fradius.rs`)、处理管线(`processor.rs`)与导出器(`svg_generator.rs`、`json_exporter.rs`)。`src/bin/` 下的多个入口（二进制）服务于不同流程，如 `k717_processor.rs` 用于单例调度，`all_cases_processor.rs` 负责批量跑遍 `test-data/`。`examples/debug_feature_demo.rs` 展示 `debug` feature 的条件日志。仓库还包含 `ploop-3d-viewer/` 子项目（生成三维网格）、`rust-svg/` 输出目录以及放置样例 PLOOP 文本的 `test-data/`。如需共享额外工具或脚本，请在 `tools/` 新建子目录并在 README 补充指引，保持 mono repo 清晰。

## 构建、测试与开发命令
- `cargo build --release`：构建所有目标，供生产或大数据量处理使用，默认输出位于 `target/release/`。
- `cargo run --bin k717_processor --release`：读取默认 `717.txt` 并在 `rust-svg/` 生成 SVG 与 JSON，可配合 `open rust-ploop-processor/rust-svg/k717_profile_with_arcs.svg` 进行人工验证。
- `cargo run --bin all_cases_processor --features debug`：批量遍历 `test-data/`，并输出调试日志供排错；必要时追加 `RUST_LOG=info` 获得更多上下文。
- `cargo run --bin generate_3d_models`：由三维子项目生成网格输出，结果位于 `ploop-3d-viewer/target/`，可与 `truck` 生态工具配合消费。
- `cargo test --all-features`：执行新增的单元测试或集成测试；若脚本依赖样例数据，请在测试中显式声明路径并mock文件系统。
- `cargo fmt --all && cargo clippy --all-targets -- -D warnings`：提交前的格式化与静态检查组合，可在 CI 中复用。

## 编码风格与命名约定
采用 Rust 默认四空格缩进与 `rustfmt.toml` 默认值。函数、模块名称使用 `snake_case`，类型、结构体使用 `CamelCase`，常量保持大写加下划线。新增日志必须调用 `debug_println!`、`debug_info!` 等宏，避免 release 模式产生额外输出。核心几何算法段落推荐补充一行注释标注坐标系或容差假设，避免重复阐述显而易见的语句。提交前执行 `cargo fmt` 可消除 diff 噪音并维持 consistent style。

## 测试指南
目前缺省集成测试，贡献者应在模块内通过 `#[cfg(test)]` 扩充单元测试，或在未来的 `tests/` 目录编排跨模块流程。重点覆盖：PLOOP 字段解析容错、FRADIUS 圆弧参数稳定性、SVG/JSON 序列化结构。可将 `test-data/` 中的小规模文本复制到 `tests/fixtures/` 便于独立运行。提交前务必记录并执行验证命令，如 `cargo test --features debug` 或特定 `cargo run`，并在 PR 描述中附上运行结论与关键日志。对于需要外部数据的测试，请使用 `tempfile` 或 `assert_cmd` 防止污染仓库。

## 提交与 PR 规范
推荐遵循 Conventional Commits 风格（如 `feat:`, `fix:`, `chore:`），书写祈使句描述，并按功能拆分提交。Pull Request 应包含：问题背景（含 issue 链接）、变更摘要与影响范围、验证步骤或截图（例如新增的 `rust-svg/*.svg` 差异）以及潜在风险说明。涉及数据或脚本的变更需指明如何复现，以及是否需要更新 `test-data/`。若 PR 影响 `ploop-3d-viewer/`，请注明与核心库的接口变更，避免 breaking change。

## 调试与数据配置
调试模式通过 `--features debug` 启用，可在任何 `cargo run` 或 `cargo test` 命令追加。批处理脚本默认从仓库根目录上两级寻找 `717.txt`，若自定义路径请在代码或 README 中同步说明。生成的 SVG/JSON 建议保留在 `rust-ploop-processor/rust-svg/` 并排除临时文件；若需要提交产出用于审查，请在 PR 中说明来源与生成命令。为保证 reproducible results，可在描述中包含操作系统版本、Rust toolchain（例如 `rustup show active-toolchain`）与关键环境变量。
