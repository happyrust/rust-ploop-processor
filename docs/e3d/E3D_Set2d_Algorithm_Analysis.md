# AVEVA E3D Set2d 自相交检测算法分析

## 一、算法概述

AVEVA E3D的Set2d算法是一个复杂的多边形自相交检测和修复系统，与简单的线段相交检测不同，它包含了完整的预处理、检测、后处理和修复流程。

## 二、算法流程图

```mermaid
flowchart TD
    Start([开始]) --> Init[初始化阶段]

    Init --> SetUp1[a3SetUpSet2dTri<br/>设置三角化]
    Init --> SetUp2[a4SetUpSet2dTri<br/>设置三角化参数]
    Init --> Reset[a5ResetSet2dCyc<br/>重置循环计数]

    SetUp1 --> TriggerCheck{触发器检查}
    SetUp2 --> TriggerCheck
    Reset --> TriggerCheck

    TriggerCheck --> Trigger1[aSet2dTriggerCy<br/>循环触发器]
    TriggerCheck --> Trigger2[aSet2dTriggerLe<br/>长度触发器]
    TriggerCheck --> CycleCount[aSet2dCycleCoun<br/>循环计数]

    Trigger1 --> WillTrigger[aSet2dWillTrigg<br/>触发判断]
    Trigger2 --> WillTrigger
    CycleCount --> WillTrigger

    WillTrigger --> Triggering[aSet2dTriggerin<br/>触发处理]
    Triggering --> TriggerAbort{aSet2dTriggerab<br/>触发中止?}

    TriggerAbort -->|否| MainDetection[主检测阶段]
    TriggerAbort -->|是| Exit

    MainDetection --> Intersect[aSet2dIntersect<br/>基础相交检测]
    Intersect --> AllInters[aSet2dAllInters<br/>收集所有交点]

    AllInters --> PostProcess[后处理阶段]

    PostProcess --> PostInt[aInSet2dPostInt<br/>交点后处理]
    PostInt --> PostCol1[aInSet2dPostCol<br/>共线后处理1]
    PostCol1 --> ColinearC[aSet2dColinearC<br/>共线检测-中心]
    ColinearC --> PostCol2[aInSet2dPostCol_0<br/>共线后处理2]
    PostCol2 --> ColinearM[aSet2dColinearM<br/>共线检测-合并]

    ColinearM --> PostNor[aInSet2dPostNor<br/>标准化处理]
    PostNor --> PostKni[aInSet2dPostKni<br/>结点处理]

    PostKni --> LoopProcess[循环处理阶段]

    LoopProcess --> PostLoo1[aInSet2dPostLoo<br/>循环后处理1]
    PostLoo1 --> LoopsTidi[aSet2dLoopsTidi<br/>循环整理]
    LoopsTidi --> PostInn[aInSet2dPostInn<br/>内环后处理]
    PostInn --> InnersSor[aSet2dInnersSor<br/>内环排序]
    InnersSor --> PostLoo2[aInSet2dPostLoo_0<br/>循环后处理2]
    PostLoo2 --> LoopsDele[aSet2dLoopsDele<br/>循环删除]

    LoopsDele --> EdgeProcess[边缘处理阶段]

    EdgeProcess --> PostEdg[aInSet2dPostEdg<br/>边缘后处理]
    PostEdg --> EdgesTidi[aSet2dEdgesTidi<br/>边缘整理]
    EdgesTidi --> PostStr[aInSet2dPostStr<br/>直线后处理]
    PostStr --> Straights[aSet2dStraights<br/>直线段处理]

    Straights --> FinalStage[最终阶段]

    FinalStage --> SplashCom[aSet2dSplashCom<br/>飞溅补偿]
    SplashCom --> AtExit[aInSet2dAtExit<br/>退出处理]
    AtExit --> Results[aSet2dResults<br/>输出结果]

    Results --> Exit([结束])

    style Init fill:#e1f5fe
    style MainDetection fill:#fff3e0
    style PostProcess fill:#f3e5f5
    style LoopProcess fill:#e8f5e9
    style EdgeProcess fill:#fce4ec
    style FinalStage fill:#f0f4c3
```

## 三、处理阶段详解

### 1. 初始化阶段
- **SetUpSet2dTri**: 设置三角化参数，准备几何处理
- **ResetSet2dCyc**: 重置循环检测计数器

### 2. 触发器阶段
- **循环触发器** (TriggerCy): 检测是否存在循环结构
- **长度触发器** (TriggerLe): 基于边长判断是否需要特殊处理
- **触发判断** (WillTrigg): 决定是否执行完整检测流程

### 3. 主检测阶段
- **Set2dIntersect**: 执行基础的线段相交检测
- **Set2dAllInters**: 收集所有检测到的交点

### 4. 后处理阶段（关键差异）

#### 4.1 交点处理
- **PostInt**: 入口位于 `Set2d_core` 的 `0x1078C520`，伴随调试字符串 `In SET2D:: post intersect`（`0x10AA7D50`）。该阶段调用 `Set2d_SetIntersectionField`（`0x10784030`）把 `Set2dIntersect` 采集的交点写入一个“每 5 项为一组”的数组；伴随的 `Set2d_GetIntersectionField`（`0x10783FD0`）按同样的分块规则回读数据。逆向可见 `sub_107839D0` 返回的上下文在偏移 `+48/+52` 处保存 `std::vector` 的 begin/end 指针，`(*edge_index - 1) / 5` 的计算直接确认了该数据块的宽度。
- 调试计数 `dword_14643360 / 14643374 / 14643370` 控制是否通过 `for_write_seq_lis` / `for_write_seq_lis_xmit` 把交点表写入 spool；在 IDA 中可以看到 `Set2d_DumpIntersectionTable` 与上述计数配合生成 `"set2d---intersections done"` 相关日志。
- 输出的 5 元记录按照 `[segment_id, partner_id, flags, loop_hint, payload]` 的模式排列；位运算（例如 `flags & 0x8000` 或 `flags & 0x300`）在后续 `post colinear` 阶段被大量使用，用于区分控制块、方向以及边界状态。

#### 4.2 共线处理（E3D特有）
- **post colinear chop** 对应 `sub_10786456`（`0x10786456`）。函数以 5 个整型为步长扫描交点表，`flags & 0x8000` 判定是否遇到控制记录，`flags & 0x300` 则区分主客边。发生命中时会把当前段下推到 `sub_1078606C` 维护的工作栈，必要时复位 `dword_14643080` 为 `-1_000_000` 以表示“待修复”。
- 同一阶段在启用调试计数时会调用 `sub_10777FAC`、`sub_100D8140` 与 `sub_1077DC20` 三套例程，将 chop 结果写入 spool buffer（字符串 `"set2d---colinear chopped"` / `"set2d---colinear merged"` 均位于 `0x10AA7DA8` 及附近）。
- **post colinear merge** 由 `sub_10786928` 处理。该函数把 chop 阶段得到的碎片重新扫描，调用 `sub_10783CB0` 组装连续区间，再通过多轮 `sub_1078606C` / `sub_10788B7E` 合并、打断重叠段。循环结束时，再次触发 spool 输出，保证共线段被规整成互不重叠的转折点序列。

#### 4.3 标准化处理
- **PostNor** 会把经过 chop/merge 的记录重新写回 5 元数组，并同步更新 `Set2d_GetIntersectionField` 暴露的索引。逆向可见其内部使用 `sub_10783CB0` 对应的读取接口，确保每个邻接表条目按顺序存储。
- **PostKni**（`In SET2D:: post knitting`，字符串地址 `0x10AA7E40`）通过 `sub_10794448` 构造“编织”后的拓扑：函数在进入时同样受三颗调试计数控制，随后不断从交点表读取条目，建立“进入/离开”结点链表，并在需要时调用 `sub_10794448` 内部的 `sub_10783CB0`、`sub_1078606C`、`sub_10788B7E` 等子例程拆分或合并孤立段，使 knot 形成双向链结构。

### 5. 循环处理阶段
- **LoopsTidi** 入口在 `0x1078A25A`，会遍历 spool 出来的 loop 列表，利用 `MBXADD/MBXPOI` 生成的包围盒信息计算容差，并检测各环首尾差距。若差值超标，则针对标记 `FR` 但在 `MBXARC/MBXSAN` 失败的顶点触发 fallback（`sqrt(dir² + radius²)`），必要时强制补入闭合段。
- **InnersSor** 与 **LoopsDele** 紧随其后（字符串 `"In SET2D:: post inners-sort"` / `"In SET2D:: post loop delete"` 位于 `0x10AA7E90`、`0x10AA7EC4`），通过 `sub_1077F87E`、`sub_1077F3B0` 等函数把内环按照包围盒面积排序，并清理面积过小或与外环冲突的 loop。调试日志 `"set2d---inners sorted"`、`"set2d---loops deleted"` 用于确认阶段完成。

### 6. 边缘处理阶段
- **post edge tidy** 由 `sub_1079FD2E` 驱动。该函数多次调用 `Set2d_GetIntersectionField` 读取 5 元记录，以 `flags` 字段的 `0x30/0xC0` 位区分两端邻接关系，`0x8000` 位标记处理状态。针对尚未闭合的边，函数会沿 `(*id + 3)` / `(*id + 4)` 的邻接链遍历，若过程中遇到负索引或 `dword_14643400` 被置位则视为失败；成功时把起止节点重新写回并 OR 上 `0x8000`，表示已整理。根据 `flags` 的不同组合，算法选择调用 `sub_107A1F32`（双向修复）或 `sub_107A32EA`（单向回写），从而在交点表内同步更新新旧边的索引。调试开关 `dword_14643360/74/70` 仍然决定是否通过 `for_write_seq_lis`/`sub_100D8140` 将 `"INT2D INTS 2 LINE"` 系列日志写入 spool。
- **Straights** 阶段核心是 `sub_1078E64C`。函数计算圆弧两端点的中点 `(v17, v18)`，把原圆心投影到连线方向，得到候选直线中心 `(v21, v22)`。若 `fabs(Δx)` 与 `fabs(Δy)` 均大于全局容差 `qword_146433C0`，则继续使用 `fmin/fmax` 将中心裁剪到端点包围框内，并更新全局最小容差 `dbl_146433C8 = 2 · ∥中心∥²·1e-16`。成功替换后，`sub_10783EB0` 会把新中心写回工作集，并记录 `"Arc replaced with straight"`、`"Centre moved from … to …"` 等调试信息；若未通过容差检测，则保留原圆弧，仅写入“保持圆弧”日志。开启 `dword_14643370` 时，还会调用 `sub_10779AB4` 以 “Post Adjustment” 标签导出对比数据。

### 7. 最终阶段
- **SplashCom / AtExit / Results** 在 `Set2d_core` 尾部依次触发，对应调试字符串位于 `0x10AA7F6C`、`0x10AA7F88`、`0x10AA7F9C`。`SplashCom` 汇总需要在渲染或输出阶段追加处理的“飞溅补偿”数据；`AtExit` 负责 `for_write_seq_lis_xmit` 收尾并重置调试计数，避免下一轮继承旧状态；`Results` 通过再次遍历 `Set2d_GetIntersectionField` 统计 Loop/Edge 数量，同时写出 `"set2d:: results:"` 日志，为整套管线生成阶段总结。

## 四、与简单算法的主要区别

| 特性 | 简单算法（当前Rust实现） | E3D算法 |
|------|-------------------------|---------|
| 共线处理 | 忽略 | 专门的检测和合并流程 |
| 后处理 | 无 | 多阶段复杂后处理 |
| 循环检测 | 无 | 完整的循环检测和修复 |
| 触发机制 | 无 | 条件触发优化性能 |
| 边缘处理 | 无 | 专门的边缘整理 |
| 容差处理 | 简单 | 多级容差和标准化 |

## 五、特殊情况处理

### 1. 共线重叠
```
情况：两条线段共线且部分重叠
E3D处理：
1. 检测共线（ColinearC）
2. 计算重叠区间
3. 合并处理（ColinearM）
4. 生成代表性交点
```

### 2. 循环自相交
```
情况：路径形成一个或多个循环
E3D处理：
1. 检测循环（LoopsTidi）
2. 分离内外环（InnersSor）
3. 删除无效循环（LoopsDele）
```

### 3. 端点接触
```
情况：线段端点与其他线段接触
E3D处理：
1. 动态容差判断
2. 区分真实相交和端点接触
3. 标准化处理（PostNor）
```

## 六、算法复杂度分析

- **时间复杂度**: O(n²) 基础检测 + O(n log n) 排序 + O(n) 后处理
- **空间复杂度**: O(n) 存储交点和中间结果
- **优化策略**:
  - 触发器机制减少不必要的检测
  - 包围盒预检测
  - 分阶段处理避免重复计算

## 七、还原建议

### 第一阶段：基础功能
1. 实现共线检测和处理
2. 添加交点分类（普通/共线/端点）
3. 实现基础后处理流程

### 第二阶段：高级功能
1. 添加循环检测和处理
2. 实现触发器机制
3. 完善边缘处理

### 第三阶段：优化和完善
1. 动态容差调整
2. 性能优化
3. 特殊情况处理

## 八、关键数据结构建议

在逆向实现中，`Set2d_SetIntersectionField`/`Set2d_GetIntersectionField` 维护的交点表是一个连续的 `Vec<i32>`，每 5 项构成一条记录：

```
[edge_idx, partner_idx, flags, loop_hint, payload]
```

其中 `flags` 的高位 `0x8000` 标记控制记录，`0x300` / `0x1` 等位组合则在 `post colinear` 阶段判定方向、端点归属或“是否继续合并”。调试开关 `dword_1464336*`、`dword_14643080`、`dword_146433E0` 等全局变量在 `sub_10786456`、`sub_10786928`、`sub_10794448` 中反复出现，可在 Rust 侧抽象为 `DebugSpoolConfig` 与 `IntersectionCursor` 这样的辅助结构。

```rust
pub struct Set2dContext {
    // 触发器状态
    trigger_state: TriggerState,
    cycle_count: usize,

    // 交点信息
    intersections: Vec<Intersection>,
    colinear_segments: Vec<ColinearSegment>,

    // 循环信息
    loops: Vec<Loop>,
    inner_loops: Vec<Loop>,

    // 处理参数
    tolerance: f64,
    max_iterations: usize,
}

pub enum TriggerState {
    Idle,
    Triggered,
    Processing,
    Aborted,
}

pub struct Loop {
    vertices: Vec<usize>,
    is_inner: bool,
    area: f64,
}
```

## 九、测试用例建议

1. **基础相交**: 简单X形交叉
2. **共线重叠**: T形连接、完全重叠
3. **复杂循环**: 8字形、螺旋形
4. **边界情况**: 端点接触、平行线
5. **FRADIUS特殊**: 圆弧与直线相交

## 十、性能优化建议

1. 使用空间索引（R-tree）加速相交检测
2. 实现增量式检测（只检测变化部分）
3. 并行处理独立的段组
4. 缓存中间计算结果

## 附录：函数映射表

| E3D函数名 | 功能描述 | 建议Rust实现 |
|-----------|---------|-------------|
| Set2dIntersect | 基础相交检测 | segment_intersection() |
| Set2dColinearC | 共线中心检测 | detect_colinear_center() |
| Set2dColinearM | 共线合并 | merge_colinear_segments() |
| Set2dLoopsTidi | 循环整理 | tidy_loops() |
| Set2dInnersSor | 内环排序 | sort_inner_loops() |
| Set2dEdgesTidi | 边缘整理 | tidy_edges() |
| Set2dStraights | 直线处理 | process_straight_segments() |
