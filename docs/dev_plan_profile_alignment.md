# Rust Profile 输出对齐开发计划

## 目标
将 `ploop-rs` 的 Profile 提取与导出流程完全对齐 DLL (`gmaspn`) 的行为，包括顶点顺序、FRADIUS bulge 值以及最终报告/日志输出，确保 `test-data/ploo-1.txt` 等样例能与 `prof11_manual.svg` 完全一致。

## 待办事项

1. **遍历顺序与起点旋转**
   - 在 `process_ploop` 中使用 DLL 同款逻辑：根据叉积决定 `start_index` 与 `traversal_step`，从选中点开始顺/逆向遍历。
   - 在生成 `processed_vertices`/`bulges` 后调用 `reorder_profile`，旋转到 `start_index` 并根据方向决定是否反转。

2. **去除重复闭合点**
   - 检查输入顶点首尾是否在容差内，若是，先去掉最后一个重复点，再继续处理。

3. **记录 bulge 序列**
   - 每次输出切点时同步 push bulge：入弧切点 bulge=0，出弧切点使用 `calculateFilletArc` 的 `calculated_bulge`。
   - 在 `ProcessResult` 中新增 `bulges` 字段，供 export/report 使用。

4. **消除邻近重复切点**
   - 新增 `deduplicate_vertices(&mut Vec<Vertex>, &mut Vec<f64>, tolerance)`，把距离 < 容差的相邻节点合并，去掉 bulge=0 的冗余 span。

5. **导出 GM 表达**
   - 在 CLI (`src/bin/processor.rs`) 中打印 `prof_rs := ...` 与 `gmaspn` 序列，并在 JSON 报告写入 `gm_spans`/`gm_close`。
   - 生成的序列需与 DLL (`prof11_manual.svg`) 对照一致。

6. **SVG 输出同步**
   - 确保 `SvgGenerator::build_path` 使用新的顺序直接输出 `<A>` 弧段，不再夹杂重复 `L` 指令。
   - 待 profile 顺序正确后再验证可视化。

## 验证步骤

1. `cargo run --quiet --bin ploop-processor -- /tmp/ploo-1.json`
2. 对比 CLI 打印的 `gmaspn` 与 `test-data/rust_results/prof11_manual.svg`。
3. 检查 `test-data/rust_results/ploo-1_report.json` 中的 `gm_spans`，应与 DLL 数值一致。
4. 打开 `test-data/rust_results/ploo-1.svg` 确认三段弧保持 60° / R≈2779mm。

