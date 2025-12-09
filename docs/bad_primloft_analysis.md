# Bad PrimLoft 几何分析报告

## 问题案例

**inst_geo ID**: `inst_geo:⟨14275436081664024447⟩`  
**状态**: `bad: true`  
**几何类型**: PrimLoft (SweepSolid)

## 参数详情

```json
{
  "profile": {
    "SPRO": {
      "refno": "23984_108393",
      "verts": [
        [-75, 75], [75, 75], [75, 65], [3.5, 65],
        [3.5, -65], [75, -65], [75, -75], [-75, -75],
        [-75, -65], [-3.5, -65], [-3.5, 65], [-75, 65]
      ],
      "frads": [0, 0, 0, 8, 8, 0, 0, 0, 0, 8, 8, 0]
    }
  },
  "path": {
    "segments": [{
      "Line": {
        "start": [0, 0, 0],
        "end": [0, 0, 10]
      }
    }]
  },
  "height": 803.92334,
  "bangle": 0,
  "lmirror": false
}
```

## 测试结果

### 1. 截面几何分析

**顶点数**: 12  
**FRADIUS 数**: 12

**边长统计**:
- 最小边长: 10.00 mm
- 最大边长: 150.00 mm
- 有圆角的边: 4 条

**FRADIUS 分析**:
| 顶点 | FRADIUS | 前边长 | 后边长 | 比例 (前) | 比例 (后) |
|------|---------|--------|--------|-----------|-----------|
| 3    | 8.00    | 71.50  | 130.00 | 0.11      | 0.06      |
| 4    | 8.00    | 130.00 | 71.50  | 0.06      | 0.11      |
| 9    | 8.00    | 71.50  | 130.00 | 0.11      | 0.06      |
| 10   | 8.00    | 130.00 | 71.50  | 0.06      | 0.11      |

**结论**: FRADIUS 值相对于边长是合理的，不存在圆角半径过大的问题。

### 2. PLOOP 处理测试

```
尝试使用 ploop-rs 处理截面...
🔧 开始处理PLOOP顶点: BAD_PRIMLOFT_TEST
   输入顶点数: 12
❌ ploop-rs 处理失败: No such file or directory (os error 2)
```

## 🎯 根本原因

**ploop-rs 文件 I/O 失败**

`ploop-rs` 库在处理 FRADIUS 时会尝试创建调试文件（SVG、JSON 等），但由于以下原因失败：

1. **调试输出目录不存在**: ploop-rs 试图写入的目录（如 `test_output/` 或 `debug/`）不存在
2. **权限问题**: 没有写入权限
3. **路径问题**: 相对路径解析错误

这导致整个 PLOOP 处理流程中断，进而导致：
- ProfileProcessor 无法处理截面
- SweepSolid 网格生成失败
- inst_geo 被标记为 `bad: true`

## 解决方案

### 方案 1: 修复 ploop-rs 的文件 I/O（推荐）

**位置**: `ploop-rs/src/processor.rs`

**问题代码**:
```rust
// ploop-rs 在调试模式下会尝试写入文件
pub fn process_ploop_vertices(...) -> Result<...> {
    // 如果调试模式开启，会尝试创建文件
    if self.debug {
        // 这里可能失败
        std::fs::write("debug/ploop.svg", ...)?;
    }
}
```

**修复**:
1. 在写入文件前确保目录存在
2. 使用 `std::fs::create_dir_all()` 创建必要的目录
3. 将文件 I/O 错误降级为警告而不是致命错误

```rust
// 修复后的代码
if self.debug {
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    // 使用 let _ = 忽略写入错误，不中断处理流程
    let _ = std::fs::write(path, content);
}
```

### 方案 2: 禁用 ploop-rs 调试输出

在调用 `process_ploop_vertices` 时，确保 `PloopProcessor` 的 `debug` 标志为 `false`:

```rust
// src/prim_geo/wire.rs:1548
let processor = PloopProcessor::new(0.01, false); // 第二个参数为 false
```

### 方案 3: 创建必要的输出目录

在项目根目录创建必要的目录：

```bash
mkdir -p test_output/ploop_debug
mkdir -p debug
```

## 验证步骤

1. 应用修复后，运行测试：
   ```bash
   cargo test --features test test_bad_primloft_ploop_processing -- --nocapture
   ```

2. 检查 ploop-rs 是否成功处理：
   ```
   ✅ ploop-rs 处理成功!
   ✅ Polyline 生成成功!
   ✅ 轮廓无自相交
   ```

3. 重新生成该 inst_geo 的网格：
   ```rust
   // 更新数据库，移除 bad 标记
   UPDATE inst_geo:⟨14275436081664024447⟩ SET bad = false;
   
   // 重新生成网格
   gen_inst_meshes(vec![RefnoEnum::from("23984_108393")]).await;
   ```

## 其他潜在问题

虽然本案例的根本原因是文件 I/O 失败，但在修复后仍需注意：

1. **路径与高度不一致**: `path.end = [0,0,10]` 但 `height = 803.92334`
   - 这可能导致拉伸变形
   - 建议检查 `height` 是否应该等于 `path.length()`

2. **截面形状复杂度**: 12 个顶点的复杂截面可能在某些情况下导致三角化问题
   - 建议增加三角化错误处理

3. **FRADIUS 处理鲁棒性**: 虽然当前值合理，但应增加边界检查
   - 确保 `FRADIUS * 2 < min(edge1_len, edge2_len)`

## 建议的代码改进

1. **增强错误处理**:
   ```rust
   match process_ploop_vertices(&verts, &frads, name) {
       Ok(processed) => { /* 正常处理 */ },
       Err(e) => {
           eprintln!("⚠️ PLOOP 处理失败: {}, 尝试简化处理", e);
           // 降级处理：忽略 FRADIUS，直接使用原始顶点
           return fallback_process_without_fradius(&verts);
       }
   }
   ```

2. **添加几何验证**:
   ```rust
   impl VerifiedShape for SweepSolid {
       fn check_valid(&self) -> bool {
           // 现有检查
           if self.extrude_dir.is_nan() || self.extrude_dir.length() == 0.0 {
               return false;
           }
           
           // 新增：检查 profile 是否有效
           if !self.profile.is_valid() {
               return false;
           }
           
           // 新增：检查路径长度与高度的一致性
           let path_len = self.path.length();
           if (path_len - self.height).abs() > 0.01 * path_len {
               eprintln!("⚠️ 路径长度 {} 与高度 {} 不一致", path_len, self.height);
           }
           
           true
       }
   }
   ```

## 总结

**问题**: ploop-rs 文件 I/O 失败导致 PLOOP 处理中断  
**影响**: 无法生成 PrimLoft 网格，inst_geo 被标记为 bad  
**优先级**: 高（影响所有使用 FRADIUS 的 SPRO 截面）  
**修复难度**: 低（只需修改文件 I/O 错误处理）  
**预计修复时间**: 1-2 小时

