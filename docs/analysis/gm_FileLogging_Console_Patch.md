# 修改 gm_FileLogging 以支持控制台输出

## 概述

本文档说明如何通过修改 `gm_FileLogging` 函数，使其在启用日志时自动创建控制台窗口，从而在 GUI 应用程序中也能看到日志输出。

## 方案 1: 修改 gm_FileLogging 函数（推荐）

在 `gm_FileLogging` 函数开头添加创建控制台的代码。

### 修改位置

**函数地址**: `0x10023b6c`  
**修改点**: 在函数开始处（地址 `0x10023b20` 之后）

### 修改步骤

#### 步骤 1: 创建辅助函数

首先需要创建一个辅助函数来初始化控制台。可以在代码的空白区域（如函数末尾的 padding）添加：

```cpp
// 辅助函数：创建并初始化控制台窗口
// 可以放在地址 0x10023ed3 (gm_FileLoggingClose) 之后
void InitConsole() {
    // 检查是否已有控制台
    if (GetConsoleWindow() == NULL) {
        AllocConsole();  // 创建控制台窗口
        
        // 重定向标准输出
        HANDLE hOut = GetStdHandle(STD_OUTPUT_HANDLE);
        int hCrt = _open_osfhandle((long)hOut, _O_TEXT);
        FILE* hfOut = _fdopen(hCrt, "w");
        *stdout = *hfOut;
        setvbuf(stdout, NULL, _IONBF, 0);
        
        // 重定向标准错误
        HANDLE hErr = GetStdHandle(STD_ERROR_HANDLE);
        int hCrtErr = _open_osfhandle((long)hErr, _O_TEXT);
        FILE* hfErr = _fdopen(hCrtErr, "w");
        *stderr = *hfErr;
        setvbuf(stderr, NULL, _IONBF, 0);
    }
}
```

#### 步骤 2: 修改 gm_FileLogging 函数

在 `gm_FileLogging` 函数开始处（地址 `0x10023b20`）添加调用：

```cpp
void __cdecl gm_FileLogging(_DWORD *a1)
{
    // === 新增代码：创建控制台窗口 ===
    InitConsole();  // 创建控制台（如果还没有）
    
    // === 原有代码继续 ===
    _DWORD *v1; // eax
    // ... 其余代码保持不变 ...
}
```

### IDA Pro 补丁脚本

```python
import ida_bytes
import ida_name
import ida_ua
import ida_funcs

# 方案 A: 在函数开头添加 JMP 到新代码段
def patch_gm_FileLogging_with_console():
    func_addr = 0x10023b20  # gm_FileLogging 函数地址
    
    # 1. 保存原始函数开头的 5 字节（用于 JMP）
    original_bytes = ida_bytes.get_bytes(func_addr, 5)
    
    # 2. 在函数末尾找到空白区域（用于放置新代码）
    # 假设在 0x10023ed3 + 0x100 处有空间
    new_code_addr = 0x10023fd3
    
    # 3. 编写新代码（需要手动汇编）
    # 这里只是示例，实际需要根据具体情况调整
    # 调用 AllocConsole 等 Windows API
    
    # 4. 修改函数开头为 JMP 到新代码
    # JMP rel32: E9 [相对偏移]
    jmp_offset = new_code_addr - (func_addr + 5)
    ida_bytes.patch_byte(func_addr, 0xE9)  # JMP
    ida_bytes.patch_dword(func_addr + 1, jmp_offset)
    
    print(f"Patched gm_FileLogging at {hex(func_addr)}")

# 方案 B: Hook 方式（更简单）
def hook_gm_FileLogging():
    """使用 Hook 方式，在调用前插入代码"""
    func_addr = 0x10023b20
    
    # 在函数开头添加调用
    # CALL InitConsole
    # 需要先找到或创建 InitConsole 函数
    pass
```

## 方案 2: 修改为同时输出到文件和控制台

修改 `gm_FileLogging` 函数，使其同时输出到文件和控制台：

### 修改逻辑

```cpp
void __cdecl gm_FileLogging(_DWORD *a1)
{
    // 1. 创建控制台窗口
    InitConsole();
    
    // 2. 打开文件（原有逻辑）
    if (byte_100B4C48)
        sub_100253A0(&dword_100B4DB0);
    
    sub_100230D0(v26);
    v1 = a1;
    if (a1[5] >= 0x10u)
        v1 = (_DWORD *)*a1;
    
    if (sub_10026040(v1)) {
        // 文件打开成功
        
        // 3. 创建自定义流，同时写入文件和控制台
        // 这里需要创建一个自定义的 ostream，同时写入文件和控制台
        // 或者使用 tee 流（如果可用）
        
        dword_100B4F40 = (int)&dword_100B4DB0;  // 文件流
        // 同时设置控制台输出
        // 需要自定义流包装器
        
        byte_100B4C48 = 1;
        // ... 其余代码 ...
    }
}
```

## 方案 3: 使用 DLL Hook（最简单，无需修改原代码）

创建一个 DLL，在加载时 Hook `gm_FileLogging` 函数：

### Hook DLL 代码

```cpp
// gm_logging_hook.cpp
#include <windows.h>
#include <io.h>
#include <fcntl.h>
#include <iostream>

// 原始函数指针
typedef void (__cdecl *gm_FileLogging_t)(const char*);
gm_FileLogging_t original_gm_FileLogging = nullptr;

// Hook 函数
void __cdecl hooked_gm_FileLogging(const char* filename) {
    // 创建控制台窗口
    if (GetConsoleWindow() == NULL) {
        AllocConsole();
        
        HANDLE hOut = GetStdHandle(STD_OUTPUT_HANDLE);
        int hCrt = _open_osfhandle((long)hOut, _O_TEXT);
        FILE* hfOut = _fdopen(hCrt, "w");
        *stdout = *hfOut;
        setvbuf(stdout, NULL, _IONBF, 0);
        
        HANDLE hErr = GetStdHandle(STD_ERROR_HANDLE);
        int hCrtErr = _open_osfhandle((long)hErr, _O_TEXT);
        FILE* hfErr = _fdopen(hCrtErr, "w");
        *stderr = *hfErr;
        setvbuf(stderr, NULL, _IONBF, 0);
    }
    
    // 调用原始函数
    if (original_gm_FileLogging) {
        original_gm_FileLogging(filename);
    }
    
    // 同时输出到控制台
    std::cout << "[LOG] Logging enabled, output file: " << filename << std::endl;
}

// DLL 入口点
BOOL APIENTRY DllMain(HMODULE hModule, DWORD ul_reason_for_call, LPVOID lpReserved) {
    if (ul_reason_for_call == DLL_PROCESS_ATTACH) {
        // Hook gm_FileLogging 函数
        // 使用 Detours 或其他 Hook 库
        // DetourAttach(&(PVOID&)original_gm_FileLogging, hooked_gm_FileLogging);
    }
    return TRUE;
}
```

## 方案 4: 修改为输出到控制台（不输出到文件）

如果只想输出到控制台，可以修改 `gm_FileLogging` 函数：

### 修改后的逻辑

```cpp
void __cdecl gm_FileLogging(_DWORD *a1)
{
    // 1. 创建控制台窗口
    InitConsole();
    
    // 2. 关闭之前的文件日志（如果有）
    if (byte_100B4C48) {
        gm_FileLoggingClose();
    }
    
    // 3. 设置日志流为标准输出
    GM_setLogStream(&std::cout);
    
    // 4. 启用日志标志
    byte_100B4C48 = 1;
    
    // 5. 输出初始化信息到控制台
    sub_100089C0(dword_100B4F40, "$( Setting of global variables: $)\n");
    // ... 其余初始化代码 ...
}
```

## 在 IDA Pro 中实现的具体步骤

### 方法 1: 使用 IDA Python 脚本打补丁

```python
import ida_bytes
import ida_ua
import ida_funcs

def patch_gm_FileLogging():
    """在 gm_FileLogging 函数开头添加控制台初始化"""
    
    func_addr = 0x10023b20
    func = ida_funcs.get_func(func_addr)
    
    if not func:
        print(f"Function not found at {hex(func_addr)}")
        return
    
    # 方案：在函数开头添加 CALL 指令
    # 需要先找到或创建 InitConsole 函数地址
    # 假设 InitConsole 在 0x10024000
    
    # 保存原始代码
    original = ida_bytes.get_bytes(func_addr, 5)
    print(f"Original bytes: {original.hex()}")
    
    # 插入 CALL InitConsole
    # CALL rel32: E8 [相对偏移]
    init_console_addr = 0x10024000  # 需要实际地址
    call_offset = init_console_addr - (func_addr + 5)
    
    # 注意：这会破坏原有代码，需要调整后续代码
    # 更好的方法是使用 Hook 或创建新函数
    
    print("Patch complete (this is a template, adjust as needed)")

# 运行
patch_gm_FileLogging()
```

### 方法 2: 使用 x64dbg 或类似工具

1. 在 `gm_FileLogging` 函数入口设置断点
2. 在断点处执行脚本创建控制台
3. 或者修改函数开头为 JMP 到新代码段

## 推荐方案

**最简单**: 使用 DLL Hook（方案 3）
- 不需要修改原始代码
- 可以随时启用/禁用
- 不影响原始功能

**最直接**: 修改 `gm_FileLogging` 函数（方案 1）
- 一次修改，永久生效
- 需要找到合适的代码插入位置

**最灵活**: 创建自定义日志函数
- 完全控制日志行为
- 可以同时输出到多个目标

## 注意事项

1. **代码空间**: 确保有足够的空间插入新代码
2. **函数调用约定**: 确保新代码使用正确的调用约定
3. **依赖项**: `AllocConsole` 等函数需要链接 `kernel32.dll`
4. **错误处理**: 添加适当的错误检查
5. **线程安全**: 如果多线程环境，需要考虑同步

## 测试

修改后测试步骤：

1. 启动 E3D 应用程序
2. 调用 `gm_FileLogging("test.log")`
3. 检查是否出现控制台窗口
4. 执行一些操作触发日志输出
5. 验证日志同时出现在文件和控制台

## 相关地址

- `gm_FileLogging`: `0x10023b6c`
- `gm_FileLoggingClose`: `0x10023ed3`
- `dword_100B4F40`: `0x100B4F40` (日志流指针)
- `byte_100B4C48`: `0x100B4C48` (日志开关)










