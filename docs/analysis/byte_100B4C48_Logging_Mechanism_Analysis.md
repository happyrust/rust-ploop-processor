# byte_100B4C48 日志机制分析

## 概述

`byte_100B4C48` 是一个全局布尔标志，控制是否启用 GM 库的日志输出功能。当该标志为 `true` 时，所有通过日志系统输出的信息都会写入到指定的日志文件中。

## 关键全局变量

### byte_100B4C48
- **地址**: `0x100B4C48`
- **类型**: `bool` (1 字节)
- **作用**: 日志开关标志
- **默认值**: `0` (false，日志关闭)
- **启用后**: `1` (true，日志开启)

### dword_100B4F40
- **地址**: `0x100B4F40`
- **类型**: `std::ostream*` (4 字节指针)
- **作用**: 存储当前日志输出流的指针
- **默认值**: 可能指向标准输出流或其他流
- **文件日志模式**: 指向 `&dword_100B4DB0` (文件流对象)

### dword_100B4DB0
- **地址**: `0x100B4DB0`
- **类型**: `std::ofstream` (文件输出流对象)
- **作用**: 文件日志输出流对象
- **初始化**: 通过 `gm_FileLogging()` 函数打开文件时初始化

## 日志输出流程

### 1. 启用文件日志

```cpp
// 函数: gm_FileLogging(const std::string &filename)
// 地址: 0x10023b6c

void gm_FileLogging(const std::string &filename)
{
    // 1. 如果之前已打开文件，先关闭
    if (byte_100B4C48)
        sub_100253A0(&dword_100B4DB0);  // 关闭文件流
    
    // 2. 打开文件
    sub_100230D0(v26);  // 准备时间戳字符串
    if (sub_10026040(&dword_100B4DB0, filename.c_str())) {
        // 文件打开成功
        
        // 3. 设置日志流指针
        dword_100B4F40 = (int)&dword_100B4DB0;
        
        // 4. 设置输出精度
        std::setprecision(15);
        
        // 5. 启用日志标志
        byte_100B4C48 = 1;
        
        // 6. 写入初始化信息
        sub_100089C0(dword_100B4F40, "$( Setting of global variables: $)\n");
        sub_100089C0(dword_100B4F40, "\n");
        sub_100089C0(dword_100B4F40, "wrtstr 'Running log initialised at ");
        // ... 写入时间戳和全局变量值 ...
    } else {
        // 文件打开失败
        byte_100B4C48 = 0;
    }
}
```

**关键函数**:
- `sub_10026040`: 打开文件流（内部调用 `std::_Fiopen(filename, 10, 64)`）
  - 参数 `10` = `std::ios::out | std::ios::app` (追加模式)
  - 参数 `64` = 文件共享模式标志

### 2. 日志输出

当 `byte_100B4C48 == 1` 时，所有使用 `dword_100B4F40` 的日志输出都会写入文件：

```cpp
// 示例：gm_CreateProfile 中的日志输出
if (byte_100B4C48) {
    v4 = GM_UserObject::logName(v16);  // 获取对象日志名称
    v14 = *((double *)a1 + 1);         // 获取 y 坐标
    v13 = *(double *)a1;                // 获取 x 坐标
    
    // 通过 dword_100B4F40 输出日志
    v5 = sub_1000C020(dword_100B4F40, v4);
    v6 = sub_100089C0(v5, ":= [ gmcprp rvec(");
    v7 = std::ostream::operator<<(v6, v13);  // 输出 x
    v8 = sub_100089C0(v7, " , ");
    v9 = std::ostream::operator<<(v8, v14);  // 输出 y
    v10 = sub_100089C0(v9, ") ]");
    std::ostream::operator<<(v10, std::endl);
}
```

**日志格式示例**:

```
:= [ gmcprp rvec(123.456 , 789.012) ]
```

### 3. 关闭文件日志

```cpp
// 函数: gm_FileLoggingClose()
// 地址: 0x10023ed3

void gm_FileLoggingClose()
{
    if (byte_100B4C48) {
        sub_100253A0(&dword_100B4DB0);  // 关闭文件流
    }
    byte_100B4C48 = 0;  // 禁用日志标志
}
```

## 日志文件路径

**重要**: 日志文件路径**不是硬编码的**，而是由调用 `gm_FileLogging(filename)` 时传入的文件名参数决定的。

### 调用方式

```cpp
// 示例：将日志输出到指定文件
gm_FileLogging("C:\\path\\to\\logfile.log");

// 之后所有日志都会写入该文件
// ...

// 处理完成后关闭日志
gm_FileLoggingClose();
```

### 文件打开模式

- **模式**: `std::ios::out | std::ios::app` (追加写入模式)
- **行为**: 
  - 如果文件不存在，会创建新文件
  - 如果文件存在，会在文件末尾追加内容
  - 不会覆盖现有文件内容

## 日志输出函数

### GM_log()
- **地址**: `0x10032930`
- **返回**: `dword_100B4F40` (当前日志流指针)
- **用法**: `GM_log() << "message" << std::endl;`

### GM_setLogStream()
- **地址**: `0x10032956`
- **功能**: 手动设置日志输出流
- **用法**: `GM_setLogStream(&some_ostream);`

### sub_1000C020()
- **地址**: `0x1000C020`
- **功能**: 输出流操作辅助函数（内部使用 `std::streambuf::sputn`）
- **参数**: 
  - `a1`: 输出流指针
  - `a2`: 字符串对象指针

### sub_100089C0()
- **地址**: `0x100089C0`
- **功能**: 字符串输出函数（内部使用 `std::ostream::operator<<`）

## 使用场景

### 场景 1: 文件日志模式

```cpp
// 1. 启用文件日志
gm_FileLogging("debug.log");

// 2. 执行操作（日志自动写入文件）
unsigned int profile = gm_CreateProfile(point);
gm_AddSpan(0.0, point2, profile);

// 3. 关闭日志
gm_FileLoggingClose();
```

### 场景 2: 控制台输出模式

要让日志输出到控制台，需要同时设置日志流和启用日志标志：

```cpp
// 方法 1: 使用 GM_setLogStream() 设置标准输出流
GM_setLogStream(&std::cout);  // 设置日志流为标准输出
byte_100B4C48 = 1;             // 启用日志标志

// 方法 2: 直接设置全局变量（如果知道 std::cout 的地址）
// dword_100B4F40 = (int)&std::cout;  // 设置日志流指针
// byte_100B4C48 = 1;                 // 启用日志标志
```

**注意事项**:
- 必须同时设置 `dword_100B4F40` 和 `byte_100B4C48`
- `byte_100B4C48 = 1` 是必需的，否则即使设置了流也不会输出
- 如果之前调用了 `gm_FileLogging()`，需要先调用 `gm_FileLoggingClose()` 关闭文件流

### 场景 3: 条件日志输出

许多 GM 函数都会检查 `byte_100B4C48` 来决定是否输出日志：

```cpp
if (byte_100B4C48) {
    // 输出调试信息
    GM_log() << "Debug: " << value << std::endl;
}
```

## 日志内容示例

当启用日志后，文件可能包含以下内容：

```text
$( Setting of global variables: $)

wrtstr 'Running log initialised at Mon Jan 15 10:30:45 2024'
writenl

gmstol 0.01
gmsnmt 0.001
gmstnt 0.0001
gmsrst 0.00001
gmslab 100
gmsclm 0

$( Direct logging: $)

:= [ gmcprp rvec(123.456 , 789.012) ]
:= [ gmcprp rvec(234.567 , 890.123) ]
...
```

## 与 Rust 实现的对应关系

在 Rust 实现中，可以使用类似的方式实现日志功能：

```rust
pub struct GMLogger {
    enabled: bool,
    output: Option<Box<dyn Write>>,
}

impl GMLogger {
    pub fn enable_file_logging(&mut self, path: &Path) -> Result<()> {
        let file = File::create(path)?;
        self.output = Some(Box::new(file));
        self.enabled = true;
        Ok(())
    }
    
    pub fn log(&mut self, message: &str) {
        if self.enabled {
            if let Some(ref mut out) = self.output {
                writeln!(out, "{}", message).ok();
            }
        }
    }
}
```

## 如何让日志在控制台输出

要让日志输出到控制台而不是文件，需要执行以下步骤：

### 步骤 1: 关闭文件日志（如果已启用）

```cpp
if (byte_100B4C48) {
    gm_FileLoggingClose();  // 关闭文件流并禁用日志
}
```

### 步骤 2: 设置日志流为标准输出

```cpp
// 使用 GM_setLogStream() 函数
GM_setLogStream(&std::cout);

// 或者直接设置全局变量（需要知道 std::cout 的地址）
// dword_100B4F40 = (int)&std::cout;
```

### 步骤 3: 启用日志标志

```cpp
byte_100B4C48 = 1;  // 启用日志输出
```

### 完整示例

```cpp
// 1. 如果之前有文件日志，先关闭
if (byte_100B4C48) {
    gm_FileLoggingClose();
}

// 2. 设置日志流为标准输出
GM_setLogStream(&std::cout);

// 3. 启用日志
byte_100B4C48 = 1;

// 4. 现在所有日志都会输出到控制台
unsigned int profile = gm_CreateProfile(point);
// 日志会显示在控制台: ":= [ gmcprp rvec(x , y) ]"
```

### 重要：GUI 应用程序的控制台输出问题

**问题**: 如果 E3D 是 Win32 GUI 应用程序（没有控制台窗口），即使设置了 `std::cout`，输出也不会显示，因为 GUI 应用程序默认没有控制台窗口。

**解决方案**:

#### 方案 1: 创建控制台窗口（推荐用于调试）

在应用程序启动时调用 `AllocConsole()` 创建控制台窗口：

```cpp
#include <windows.h>
#include <io.h>
#include <fcntl.h>

// 在应用程序初始化时调用
void CreateConsoleWindow() {
    AllocConsole();  // 创建控制台窗口
    
    // 重定向标准输出到控制台
    HANDLE hOut = GetStdHandle(STD_OUTPUT_HANDLE);
    int hCrt = _open_osfhandle((long)hOut, _O_TEXT);
    FILE* hfOut = _fdopen(hCrt, "w");
    *stdout = *hfOut;
    setvbuf(stdout, NULL, _IONBF, 0);
    
    // 重定向标准错误到控制台
    HANDLE hErr = GetStdHandle(STD_ERROR_HANDLE);
    int hCrtErr = _open_osfhandle((long)hErr, _O_TEXT);
    FILE* hfErr = _fdopen(hCrtErr, "w");
    *stderr = *hfErr;
    setvbuf(stderr, NULL, _IONBF, 0);
    
    // 现在 std::cout 会输出到控制台窗口
}
```

#### 方案 2: 使用文件日志（最简单）

直接使用 `gm_FileLogging()` 将日志输出到文件：

```cpp
// 启用文件日志
gm_FileLogging("C:\\temp\\e3d_debug.log");

// 现在所有日志都会写入文件
// 可以用文本编辑器或 tail 命令实时查看
```

#### 方案 3: 使用调试器输出

如果使用调试器（如 IDA Pro、x64dbg），输出会显示在调试器的输出窗口中，即使没有控制台窗口。

#### 方案 4: 从命令行启动（如果支持）

如果 E3D 支持从命令行启动，可以：
1. 打开命令提示符
2. 导航到 E3D 目录
3. 运行: `e3d.exe` 或 `start e3d.exe`

某些应用程序在从命令行启动时会自动创建控制台窗口。

### 在 IDA Pro 中设置

如果要在 IDA Pro 中直接修改：

1. **找到 `std::cout` 的地址**:
   - 搜索 `std::cout` 或查找导入的符号
   - 通常在 C++ 标准库中

2. **设置全局变量**:
   ```
   dword_100B4F40 = std::cout 的地址
   byte_100B4C48 = 1
   ```

3. **或者使用脚本**:
   ```python
   import ida_bytes
   import ida_name
   
   # 获取 std::cout 地址（需要根据实际情况调整）
   cout_addr = ida_name.get_name_ea(ida_name.get_name_ea(0, "std::cout"))
   
   # 设置日志流指针
   ida_bytes.patch_dword(0x100B4F40, cout_addr)
   
   # 启用日志标志
   ida_bytes.patch_byte(0x100B4C48, 1)
   ```

**注意**: 即使设置了 `std::cout`，如果应用程序是 GUI 应用且没有控制台窗口，输出也不会显示。需要使用上述方案之一。

## 总结

1. **`byte_100B4C48` 是日志开关**
   - `0` = 日志关闭
   - `1` = 日志开启

2. **日志文件路径由 `gm_FileLogging(filename)` 参数决定**
   - 不是硬编码的
   - 可以指定任意路径和文件名

3. **日志输出流程**:

   ```text
   gm_FileLogging(filename) 
   → 打开文件 
   → 设置 dword_100B4F40 = &dword_100B4DB0 
   → 设置 byte_100B4C48 = 1 
   → 所有日志写入文件
   ```

4. **控制台输出流程**:

   ```text
   GM_setLogStream(&std::cout)
   → 设置 dword_100B4F40 = &std::cout
   → 设置 byte_100B4C48 = 1
   → 所有日志输出到控制台
   ```

5. **文件模式**: 追加写入（不会覆盖现有文件）

6. **关闭日志**: 调用 `gm_FileLoggingClose()` 关闭文件并禁用日志，或设置 `byte_100B4C48 = 0`

## 相关函数地址

- `gm_FileLogging`: `0x10023b6c`
- `gm_FileLoggingClose`: `0x10023ed3`
- `GM_log`: `0x10032930`
- `GM_setLogStream`: `0x10032956`
- `sub_1000C020`: `0x1000C020` (日志输出辅助函数)
- `sub_100089C0`: `0x100089C0` (字符串输出函数)
- `sub_10026040`: `0x10026040` (文件打开函数)

