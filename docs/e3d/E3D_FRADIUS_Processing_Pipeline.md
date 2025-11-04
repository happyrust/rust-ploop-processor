# AVEVA E3D FRADIUS 处理流程框图

本文档基于逆向工程分析，描述了 AVEVA E3D 中 FRADIUS（圆角半径）的完整处理流程。

## 流程概览

```mermaid
flowchart TD
    Start([开始: PLOOP/SCLOOP输入]) --> Init[初始化阶段<br/>0x1096CE90]
    
    Init --> |注册属性| AttrReg[DB_Attribute::DB_Attribute<br/>注册字符串 FRAD<br/>配置属性类型和取值范围<br/>全局 ATT_FRAD]
    
    AttrReg --> Semantic[PLOOP/SCLOOP 语义层<br/>0x1088F304]
    
    Semantic --> |迭代提取| ListOp[nounlib/LISTOP<br/>反复调用 DGETF/DGETI<br/>提取顶点坐标与属性]
    
    ListOp --> |哈希匹配| HashBranch{哈希常量分支<br/>0x000BE598: FRAD<br/>0x0009D65A: 坐标<br/>终止标记等}
    
    HashBranch --> |区分顶点类型| GeoConst[几何构造阶段<br/>boxlib 系列函数]
    
    GeoConst --> MBXARC[MBXARC<br/>0x10895104<br/>FRADIUS核心处理函数]
    
    MBXARC --> |角度校验| AngleCheck{角度校验}
    
    AngleCheck --> |fabs theta < 1e-4| Degenerate[判定为退化<br/>回退到直线段]
    
    AngleCheck --> |fabs theta > 6.283085307179586| OverCircle[判定为超圈<br/>回退到直线段]
    
    AngleCheck --> |正常范围| SignCalc[计算圆心方向符号<br/>sign = ±1.0<br/>保证切向一致]
    
    SignCalc --> |三次循环投影| LocalProj[投影到局部坐标<br/>比较 start, end<br/>与 start + Δt 的顺序]
    
    LocalProj --> |必要时| SqrtFallback[调用 sqrt 回退<br/>避免半径过大或方向翻转<br/>导致环不闭合]
    
    Degenerate --> MBXSAN
    OverCircle --> MBXSAN
    SqrtFallback --> MBXSAN
    
    MBXARC --> MBXSAN[MBXSAN<br/>0x108938D0<br/>合成相邻线段+FRADIUS为圆弧]
    
    MBXSAN --> |映射到局部平面| LocalMap[ZPRJPL/TRAVEC/MVMULT<br/>几何映射到局部平面]
    
    LocalMap --> |两次调用MBXARC| ArcGen[生成入弧/出弧数据]
    
    ArcGen --> |累计包围盒| BBoxAccum[MBXADD/MBXPOI<br/>0x1089241C/0x10893068<br/>累计6维包围盒]
    
    BBoxAccum --> |首次写入| BBoxInit[MBXPOI一次性填满<br/>min/max六个槽位]
    
    BBoxInit --> |后续顶点| BBoxUpdate[更新更小/更大的分量<br/>确保Loop阶段拥有全局容差]
    
    BBoxUpdate --> LoopGen[Loop生成阶段<br/>SET2D管线<br/>0x1078BCEE]
    
    LoopGen --> |阶段化处理| Stage1[post intersect]
    
    Stage1 --> Stage2[post colinear]
    
    Stage2 --> Stage3[post knitting]
    
    Stage3 --> Stage4[post loop tidy]
    
    Stage4 --> Stage5[inners sort]
    
    Stage5 --> Stage6[post edge tidy]
    
    Stage6 --> Stage7[straights concatenated]
    
    Stage7 --> |调试记录| DebugLog[for_write_seq_lis<br/>for_write_seq_lis_xmit<br/>写调试记录并遍历工作数组]
    
    DebugLog --> CollinearMerge[识别/合并共线段<br/>保证圆弧切线和相邻直线<br/>在数值上连续]
    
    CollinearMerge --> HoleDetect[sub_1078A25A<br/>sub_1077DC20<br/>检测并拆分孔洞 hole loops]
    
    HoleDetect --> |v4 += 5循环| SegRead[逐条读取段记录<br/>遇到带FR标记时<br/>保留原半径信息<br/>不回写默认值]
    
    SegRead --> LoopTidy[LoopsTidi阶段<br/>使用MBXADD/MBXPOI包围盒信息<br/>决定Loop删除/保持]
    
    LoopTidy --> |保证连续FRADIUS| PreserveFR[不被几何近似误删]
    
    PreserveFR --> Constraints[三个约束条件]
    
    Constraints --> C1[约束1: MBXARC角度裁剪<br/>与正负号控制<br/>保证多段圆弧首尾衔接]
    
    Constraints --> C2[约束2: MBXSAN差向量处理<br/>ZPRJPL检测真实曲率<br/>才生成圆弧<br/>否则退回直线]
    
    Constraints --> C3[约束3: SET2D Loop整理<br/>post loop tidy<br/>post straight-concat<br/>检测环起终点一致性<br/>FRADIUS过大时<br/>MBXARC fallback直线段保持闭合]
    
    C1 --> End([输出: 完整的Loop几何])
    C2 --> End
    C3 --> End
    
    style Init fill:#e1f5ff
    style MBXARC fill:#fff4e1
    style MBXSAN fill:#fff4e1
    style LoopGen fill:#e1ffe1
    style Constraints fill:#ffe1f5
```

## 详细流程说明

### 1. 初始化阶段 (0x1096CE90)
- **功能**: 注册 FRAD 属性到全局系统
- **操作**: 
  - 创建 `DB_Attribute` 对象
  - 配置属性类型和取值范围
  - 注册为全局 `ATT_FRAD`
- **目的**: 保证后续几何管线可以按名字/哈希取回 FRADIUS 数值

### 2. PLOOP/SCLOOP 语义层 (0x1088F304)
- **功能**: 提取顶点坐标和属性
- **操作**:
  - 使用 `nounlib/LISTOP` 迭代器
  - 反复调用 `DGETF/DGETI` 从几何记录抽取数据
  - 针对哈希常量做分支（0x000BE598、0x0009D65A 等）
- **目的**: 区分"有圆角的顶点"与普通顶点

### 3. 几何构造阶段

#### 3.1 MBXARC (0x10895104)
- **功能**: FRADIUS 的核心处理函数
- **详细分析**: 参见 [MBXARC_Function_Analysis.md](./MBXARC_Function_Analysis.md)
- **关键校验**:
  - `fabs(theta) < 1e-4` → 判定为退化
  - `fabs(theta) > 6.283085307179586` → 判定为超圈
- **处理逻辑**:
  - 计算圆心方向的符号 `sign = ±1.0` 保证切向一致
  - 三次循环投影到局部坐标（X、Y、Z 分量独立处理）
  - 比较 `(start, end)` 与 `(start + Δt)` 的顺序
  - 必要时调用 `sqrt` 回退到直线段
- **调用关系**: 被 `MBXSAN` 调用两次（生成入弧和出弧的边界点）

#### 3.2 MBXSAN (0x108938D0)
- **功能**: 合成相邻两段线段 + FRADIUS 为真正的圆弧
- **处理步骤**:
  1. 使用 `ZPRJPL/TRAVEC/MVMULT` 映射到局部平面
  2. 两次调用 `MBXARC` 分别生成入弧/出弧
  3. 通过 `MBXADD`、`MBXPOI` 累计 6 维包围盒
- **包围盒处理**:
  - `MBXPOI` 首次写入时一次性填满 min/max 六个槽位
  - 后续顶点只更新更小/更大的分量

### 4. Loop 生成阶段 (SET2D 管线, 0x1078BCEE)

#### 4.1 阶段化处理序列
按固定序列调用以下阶段：
1. **post intersect** - 交点后处理
2. **post colinear** - 共线后处理
3. **post knitting** - 编织后处理
4. **post loop tidy** - Loop整理
5. **inners sort** - 内部排序
6. **post edge tidy** - 边整理
7. **straights concatenated** - 直线连接

#### 4.2 核心操作
- **共线段识别/合并**: 保证圆弧切线和相邻直线在数值上连续
- **孔洞检测**: 通过 `sub_1078A25A`、`sub_1077DC20` 检测并拆分孔洞
- **FR标记保护**: 在 `v4 += 5` 循环中逐条读取段记录，遇到带FR标记时保留原半径信息
- **Loop删除决策**: 使用来自 `MBXADD/MBXPOI` 的包围盒信息，决定哪些Loop需要删除/保持

### 5. 三个关键约束

#### 约束1: MBXARC角度裁剪与正负号控制
- 保证多段圆弧首尾衔接
- 通过角度裁剪和符号控制维持连续性

#### 约束2: MBXSAN差向量处理
- 只有在 `ZPRJPL` 检测到真实曲率时才生成圆弧
- 否则退回直线段

#### 约束3: SET2D Loop整理
- `post loop tidy` 和 `post straight-concat` 检测每个环的起终点一致性
- 如果 FRADIUS 过大导致切点越界，流程会借助 `MBXARC fallback` 的直线段保持闭合

## 关键技术点

### 调试与验证
- 使用 `for_write_seq_lis/for_write_seq_lis_xmit` 写调试记录
- 调试字符串如 `"set2d---loops tidied"` 确认阶段顺序

### 容差与精度
- 全局容差通过 `MBXPOI` 的包围盒信息确保
- 数值连续性通过共线段合并保证
- 几何一致性通过三个阶段约束保证

### 退化处理
- 小角度（< 1e-4）→ 回退到直线
- 超圈（> 2π）→ 回退到直线
- 半径过大 → `MBXARC fallback` 直线段

## 参考

此流程框图基于对 AVEVA E3D 二进制代码的逆向工程分析，函数地址和调试字符串均来自实际二进制文件。

