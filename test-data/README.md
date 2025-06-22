# PLOOP Test Data

这个目录包含从717.txt文件中提取的各个FRMWORK（框架）的PLOOP测试数据，用于测试PLOOP处理器的功能。

## 文件列表

### 简单矩形轮廓
- `1KA-ARCH-P-R-K709.txt` - 矩形轮廓 (2600.11mm × 300.5mm)
- `1KA-ARCH-P-R-K710.txt` - 矩形轮廓 (2600.11mm × 6800mm) 
- `1KA-ARCH-P-R-K711.txt` - 矩形轮廓 (2600.11mm × 3150mm)
- `1KA-ARCH-P-R-K712.txt` - 矩形轮廓 (2600.11mm × 2949.5mm)

### 简单L形/矩形轮廓
- `1KA-ARCH-P-R-K706.txt` - 小矩形轮廓 (2000mm × 800.92mm)
- `1KA-ARCH-P-R-K707.txt` - 小矩形轮廓 (900mm × 2000mm)
- `1KA-ARCH-P-R-K708.txt` - 小矩形轮廓 (900mm × 2000mm)

### 复杂L形轮廓  
- `1KA-ARCH-P-R-K703.txt` - L形轮廓，Y is W and Z is U
- `1KA-ARCH-P-R-K704.txt` - L形轮廓，Y is W and Z is U
- `1KA-ARCH-P-R-K705.txt` - 复杂矩形带间隙
- `1KA-ARCH-P-R-K713.txt` - L形轮廓
- `1KA-ARCH-P-R-K714.txt` - L形轮廓
- `1KA-ARCH-P-R-K715.txt` - L形轮廓
- `1KA-ARCH-P-R-K716.txt` - 复杂多边形轮廓
- `1KA-ARCH-P-R-K718.txt` - L形轮廓

### 包含FRADIUS圆角的轮廓
- `1KA-ARCH-P-R-K701.txt` - 包含FRADIUS 26363.23mm的复杂多边形，面板旋转44.0548度
- `1KA-ARCH-P-R-K717.txt` - 包含多个FRADIUS圆角的超复杂轮廓:
  - FRADIUS 25797mm
  - FRADIUS 26363.23mm (两处)

### 不规则轮廓
- `1KA-ARCH-P-R-K702.txt` - 不规则7边形轮廓

## 测试用途

### 基础功能测试
- K709, K710, K711, K712: 测试简单矩形PLOOP处理
- K706, K707, K708: 测试小尺寸矩形PLOOP处理

### 几何复杂度测试
- K703, K704: 测试L形轮廓和坐标系变换
- K705, K713, K714, K715, K716, K718: 测试各种复杂几何形状
- K702: 测试不规则多边形

### FRADIUS圆角测试
- K701: 测试单个大半径圆角 + 面板旋转
- K717: 测试多个圆角的复杂情况

## 坐标系说明

- 标准坐标系: X=E/W, Y=N/S, Z=U/D
- 特殊旋转:
  - K701: Y is N 44.0548 W and Z is U (旋转44.0548度)
  - K703, K704: Y is W and Z is U  
  - K705: Y is W and Z is U
  - K706, K707, K708, K713, K714, K715, K716, K718: Y is E and Z is U
  - K717: Y is W and Z is U

## 使用方法

```rust
// 基础矩形测试
let processor = PloopProcessor::new();
let profile = processor.parse_from_file("test-data/1KA-ARCH-P-R-K712.txt")?;

// FRADIUS圆角测试  
let profile = processor.parse_from_file("test-data/1KA-ARCH-P-R-K701.txt")?;

// 超复杂圆角测试
let profile = processor.parse_from_file("test-data/1KA-ARCH-P-R-K717.txt")?;
```

## 预期结果

### K712 (简单矩形)
- 顶点数: 4个有效顶点
- 面积: 2600.11 × 2949.5 = 7,668,824.45 mm²
- 周长: 2×(2600.11 + 2949.5) = 11,099.22 mm
- 无FRADIUS圆角

### K701 (含圆角)
- 顶点数: 约20个原始顶点
- 包含1个FRADIUS: 26363.23mm
- 处理后顶点数: 根据圆弧精度增加

### K717 (多圆角)
- 顶点数: 约40个原始顶点  
- 包含3个FRADIUS: 25797mm, 26363.23mm×2
- 处理后顶点数: 根据圆弧精度大幅增加
- 最复杂的测试案例 