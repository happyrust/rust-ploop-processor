# IDA core.dll 中 FRADIUS → LOOP 处理流程分析

## 1. 逆向范围与上下文
- **目标模块**：`core.dll`（基址 `0x10000000`，MD5 `099b9237a64002e46b918c18841f547a`）。
- **分析环境**：IDA Pro（MCP 接口，已加载 `.i64` 数据库）。
- **需求背景**：确认 AVEVA E3D 在 `core.dll` 内部如何把 PLOOP 顶点的 `FRADIUS` 属性转换成闭合 `LOOP`，为 Rust 版本的实现提供精确参考。

## 2. 属性装载层（FRAD 属性初始化）
- 入口函数 `sub_1096CE90`（地址 `0x1096CE90`）负责构造 `DB_Attribute("FRAD")` 并写入全局 `ATT_FRAD`（地址 `0x10F62240`）。
- 初始化过程：
  1. 通过 `operator new(0x12C)` 分配 `DB_Attribute`。
  2. 内部调用 `DB_Attribute::DB_Attribute`，使用 `"FRAD"` 标签设置半径属性的元数据。
  3. 完成后全局指针 `ATT_FRAD` 指向该结构，供几何流水线按名称检索。
- 附近还初始化了 `ATT_FRPO/ATT_FRDR/ATT_FRSTW/...`，说明 FRADIUS 系列属性在核心库中具有一整套类型，有助于保持半径相关参数的一致性。

## 3. PLOOP 解析层（LISTOP）
- 函数 `LISTOP`（地址 `0x1088F304`，所在模块 `nounlib/LISTOP`）负责迭代 PLOOP 记录，并根据属性哈希（例如 `0x000BE598`, `0x0009D65A`, `0x0009C5ED`, `0x0EA001`, `0x6793D58` 等）提取坐标与 FRADIUS。
- 核心逻辑：
  - 使用 `ATNLOG/DGETF/DGETI` 遍历 `DB_Noun` 数据。
  - 当检测到 `FRAD` 或几何终止标记时，将结果写入临时数组交给后续几何模块。
  - 特殊 case（哈希为 `0x6793D58`）会进入额外循环，逐个读取连续段，从而让连续 FRADIUS 在解析阶段保持完整。
- 该层保证 Rust 端解析时必须完整保留 FRADIUS 值及顺序，否则下游将无法恢复原本的圆弧序列。

## 4. 几何构造层（boxlib）

### 4.1 `MBXARC`（地址 `0x10895104`）
- 负责根据起点、终点、圆心向量等信息计算圆弧。
- 关键检查：
  - `fabs(theta) < 1e-4` 视为退化线段，直接退出。
  - `fabs(theta) > 6.283085307179586`（> 360°）则被判定为非法，同样回退。
  - `theta` 的符号通过 `sign = ±1.0` 控制，确保圆弧方向与外部坐标系一致。
- 处理流程：
  1. `TRAVEC/MVMULT` 把局部顶点、圆心、方向向量投影到统一坐标系。
  2. 对三轴循环（`i = 1..3`）分别比较 `(start, end)` 与 `(start + Δt)`，判断弧线是否会越界。
  3. 如果越界，则执行 `sqrt(v20² + vDC²)` 回退成与切线长度一致的直线段，避免生成自相交。
  4. 最终把可行的圆弧信息写到输出缓冲。

### 4.2 `MBXSAN`（地址 `0x108938D0`）
- 将两段线段和一个 FRADIUS 拼成真正的圆弧段。
- 步骤概览：
  1. `ZPRJPL` 把输入几何映射到局部平面，并计算切线差向量。
  2. 分别对入弧/出弧调用 `MBXARC`，生成两个切点序列。
  3. 使用 `MBXADD` 与 `MBXPOI` 累计六维包围盒，后续 Set2d 会依赖该包围盒做 Loop 过滤。
  4. 若出现数值异常，会退化为直线或直接回退，保证 G2 连续性。
- `MBXARC` + `MBXSAN` 共同实现了对连续 FRADIUS 的“切点-圆弧”转换，同时在超半径或方向反转时自动回退，这一点是 Rust 实现当前缺失的。

## 5. Loop 整理层（SET2D）
- 主控函数 `sub_1078BCEE`（包含长序列的后处理步骤），调用链覆盖：
  - `post intersect` → `post colinear chop/merge` → `post knitting` → `post loop tidy` → `inners sort` → `post edge tidy` → `post straight-concat`。
  - 对应的调试字符串 `"set2d---loops tidied"`, `"set2d---straights concatenated"` 等在 `0x10AA7D14`~`0x10AA7F6C` 区段。
- 主要职责：
  1. 利用 `MBXADD/MBXPOI` 预先生成的包围盒信息检测非法环（过大半径、交错等）。
  2. 处理孔洞：`subl_1078A25A` 等子函数会遍历 `spill list`，通过 `v4 += 5` 的循环拆分Hole Loop并记录调试文本。
  3. 最终在 `ensure loop tidy` 阶段核对首尾节点，必要时删除或合并重叠圆弧，确保输出的是闭合 Loop。

## 6. 与当前 Rust 实现的对比与问题点
1. **缺失的角度裁剪与退化策略**  
   - `FradiusProcessor::calculate_fillet_arc_info` 仅通过 `half_angle.tan()` + 边长夹断，遇到超大角度或圆弧方向翻转时不会自动回退。  
   - 建议参考 `MBXARC` 的阈值：`|theta| < 1e-4` 视为直线、`|theta| > 2π` 或切线方向与半径相反时回退。

2. **连续 FRADIUS 处理不足**  
   - 当前 `ConsecutiveFradiusProcessor` 只是在解析期保留原顶点，没有对切点、包围盒做统一处理。  
   - `MBXSAN` 在连续段中会调用两次 `MBXARC` 并把结果塞进同一包围盒，以维持 Loop 稳定。建议在 Rust 中实现等价逻辑：按段分组后共享圆心/方向，并把 `min/max` 更新到 Set2d 预处理中。

3. **Set2d 后处理未对齐**  
   - Rust 版本的 `aveva_collinear_processing` 仅包含简单的共线消除，尚未实现 `"post straight-concat"`、Hole Loop 判定等步骤。  
   - 这会导致**连续 FRADIUS 被误删**或 Loop 未闭合，在 core.dll 中这些步骤由 `sub_1078BCEE` 全面负责。

4. **代码警告与遗留问题**  
   - `cargo check` 当前输出大量未使用变量/导入的警告（例如 `FradiusProcessor` 内的 doc comment 含控制字符，`fradius_consecutive.rs` 中的 `HashMap`、`DVec2` 未使用，`resolve_self_intersections_with_global_scale` 的 `alpha` 未被读取等）。  
   - 建议清理无效注释/变量，避免调试日志影响发布配置。

## 7. 后续建议
1. 按 `MBXARC/MBXSAN` 的行为重写 Rust 圆弧生成核心，确保：
   - 统一的角度合法性检查。
   - 切点生成失败时能自动回退到直线。
   - 对连续 FRADIUS 共享包围盒并维护方向一致性。
2. 将 `SET2D` 阶段拆分成与 core.dll 对应的子步骤（交点 → 共线 → Loop → Straight），把包围盒和 Hole 信息引入决策流程。
3. 引入针对 2π、大半径、连续 FRADIUS 的单元测试，并在测试中与逆向得到的预期坐标/半径比对。
4. 清理目前的编译警告与无效注释，保证调试日志只在 `debug` feature 下输出，与 core.dll 的触发器逻辑保持一致。

## 8. 参考地址清单
| 模块 | 地址 | 作用 |
|------|------|------|
| `sub_1096CE90` | `0x1096CE90` | 初始化 `ATT_FRAD` |
| `LISTOP` | `0x1088F304` | 解析 PLOOP/LOOP 节点 |
| `MBXARC` | `0x10895104` | 单段圆弧生成与合法性检查 |
| `MBXSAN` | `0x108938D0` | 拼接两段直线并调用 `MBXARC` |
| `MBXADD` | `0x1089241C` | 更新包围盒（min/max） |
| `MBXPOI` | `0x10893068` | 首次填充分量、维护包围盒 |
| `SET2D` 主流程 | `0x1078BCEE` | Loop 整理、Hole 处理、共线合并 |
| 调试字符串区 | `0x10AA7D14`~`0x10AA7F6C` | 对应 SET2D 各阶段标识 |

## 9. 小结
core.dll 的 FRADIUS→LOOP 流程由“属性解析 → 圆弧拼接 → Set2d Loop 整理”三层组成，其中 `MBXARC/MBXSAN` 的容差与回退策略，以及 `SET2D` 的多阶段整理，是确保连续大圆角仍能生成闭合 Loop 的关键。若希望 Rust 版本表现一致，需要按上述行为补齐逻辑并保持调试/触发器的一致性。

