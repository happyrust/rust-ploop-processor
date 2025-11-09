# gm_CreateProfile 日志函数 Hook 方案分析

## 1. 日志机制概述

### 1.1 核心组件

| 组件 | 地址 | 类型 | 说明 |
|------|------|------|------|
| `g_logging_enabled` | 0x100B4C48 | bool | 全局日志开关（当前值：0xFF = 启用） |
| `g_log_stream_ptr` | 0x100B4F40 | int* | 全局日志流指针（指向 g_file_log_stream） |
| `g_file_log_stream` | 0x100B4DB0 | std::ofstream | 实际文件输出流对象 |
| `g_monitor_state` | 0x100B4A9C | FL_Monitor* | 监控状态管理器 |

### 1.2 日志流程

```
gm_CreateProfile (0x10019a10)
    ├─ 检查 g_logging_enabled 是否启用
    ├─ 调用 GM_UserObject_getLogName (0x1006f670) 获取对象名称
    ├─ 调用 formatOutputString (0x1000c020) 格式化流
    ├─ 调用 streamAppendString (0x100089c0) 追加字符串
    ├─ 使用 std::ostream::operator<< 输出坐标数据
    └─ 最终写入 g_file_log_stream (ofstream)
```

### 1.3 日志输出格式

```
<ObjectLogName>:= [ gmcprp rvec(<x> , <y>) ]
```

例如：
```
PROFILE 123 := [ gmcprp rvec(100.5 , 200.3) ]
```

## 2. 当前日志机制分析

### 2.1 gm_FileLogging 函数

**地址**: 0x10023b6c  
**功能**: 初始化文件日志系统

```cpp
void gm_FileLogging(const std::string& filename) {
    // 1. 检查 g_logging_enabled 开关
    if (g_logging_enabled) {
        sub_100253A0(&g_file_log_stream);  // 清理旧流
    }
    
    // 2. 打开文件流
    if (open_file_stream(filename)) {
        std::ios::clear(&g_file_log_stream, 0);
    } else {
        std::ios::setstate(&g_file_log_stream, 2);  // 设置 failbit
    }
    
    // 3. 检查流状态
    if (stream_failed(&g_file_log_stream)) {
        // 调用错误处理
        off_100AF60C(2, "GM", 2100, "GMFLOG/gm_FileLogging - Open File Failed");
        g_logging_enabled = 0;  // 禁用日志
    } else {
        // 4. 设置全局日志流指针
        g_log_stream_ptr = (int)&g_file_log_stream;
        
        // 5. 设置精度
        std::setprecision(&g_file_log_stream, 15);
        
        // 6. 启用日志
        g_logging_enabled = 1;
        
        // 7. 写入初始化信息
        streamAppendString(g_log_stream_ptr, "Running log initialised at ...");
        // ... 输出全局变量值
    }
}
```

### 2.2 被引用情况

**byte_100B4C48** 被 **120+ 个函数**引用，包括：
- `gm_CreateProfile` (两个重载)
- `gm_CreateBody`
- `gm_CreateIterator`
- `gm_CreateMark`
- `gm_AddSpan`
- 所有几何创建函数...

这说明整个 libgm.dll 都使用统一的日志机制。

## 3. Hook 方案对比

### 方案 A：Hook 全局开关 (byte_100B4C48)

**优点**：
- 简单粗暴，一处修改影响全局
- 可以通过修改内存实时启用/禁用

**缺点**：
- 无法捕获输出内容
- 只是开关，不能重定向输出

**实现**：
```cpp
// Patch: 强制启用
BYTE enable_log = 1;
WriteProcessMemory(hProcess, (LPVOID)0x100B4C48, &enable_log, 1, NULL);
```

### 方案 B：Hook 文件流对象 (g_log_stream_ptr)

**优点**：
- 可以替换为自定义流对象
- 可以重定向到控制台、管道或自定义缓冲区

**缺点**：
- 需要构造兼容的 ostream 对象
- 需要保证 ABI 兼容性

**实现**：
```cpp
// 替换流指针为自定义 ostream
std::ostream* custom_stream = new std::ostringstream();
WriteProcessMemory(hProcess, (LPVOID)0x100B4F40, &custom_stream, 4, NULL);
```

### 方案 C：Hook gm_FileLogging 函数 ⭐ **推荐**

**优点**：
- 在初始化阶段介入
- 可以指定自定义日志文件路径
- 不破坏原有机制
- 可以同时输出到多个目标

**缺点**：
- 需要在调用前注入
- 如果已经初始化需要重新调用

**实现**：
```cpp
// 1. 注入 Hook
typedef void (*gm_FileLogging_t)(const char* filename);
gm_FileLogging_t orig_gm_FileLogging = (gm_FileLogging_t)0x10023b6c;

void hooked_gm_FileLogging(const char* filename) {
    // 调用原函数，重定向到我们的日志文件
    orig_gm_FileLogging("C:\\output\\gm_debug.log");
    
    // 或者：先调用原函数，再附加自定义流
    // ...
}

// 2. 安装 Detours Hook
DetourAttach(&(PVOID&)orig_gm_FileLogging, hooked_gm_FileLogging);
```

### 方案 D：Hook streamAppendString 函数 ⭐⭐ **最佳方案**

**地址**: 0x100089c0  
**原型**: `unsigned int __cdecl streamAppendString(unsigned int stream, const char* str)`

**优点**：
- **所有日志输出的必经之路**
- 可以实时捕获所有日志字符串
- 不依赖文件系统
- 可以过滤、格式化或转发日志

**缺点**：
- 调用频繁，需要注意性能
- 需要处理字符串拼接逻辑

**实现**：
```cpp
typedef unsigned int (*streamAppendString_t)(unsigned int stream, const char* str);
streamAppendString_t orig_streamAppendString = (streamAppendString_t)0x100089c0;

unsigned int hooked_streamAppendString(unsigned int stream, const char* str) {
    // 捕获日志内容
    if (str) {
        printf("[GM_LOG] %s", str);  // 输出到控制台
        // 或者写入自定义缓冲区
        log_buffer.append(str);
    }
    
    // 调用原函数继续正常流程
    return orig_streamAppendString(stream, str);
}

// 安装 Hook
DetourAttach(&(PVOID&)orig_streamAppendString, hooked_streamAppendString);
```

### 方案 E：Hook formatOutputString 函数

**地址**: 0x1000c020  
**原型**: `unsigned int __cdecl formatOutputString(unsigned int stream, _DWORD *str_obj)`

**优点**：
- 在格式化阶段拦截
- 可以获取结构化的字符串对象

**缺点**：
- 处理 std::string 对象较复杂
- 比 streamAppendString 更底层

## 4. 最佳实践方案

### 4.1 推荐：组合方案 (C + D)

```cpp
// 步骤 1: 确保日志已启用
void ensure_logging_enabled() {
    BYTE enable = 1;
    WriteProcessMemory(hProcess, (LPVOID)0x100B4C48, &enable, 1, NULL);  // g_logging_enabled
}

// 步骤 2: Hook streamAppendString 捕获所有输出
typedef unsigned int (*streamAppendString_t)(unsigned int, const char*);
streamAppendString_t orig_streamAppendString = nullptr;

unsigned int hooked_streamAppendString(unsigned int stream, const char* str) {
    if (str) {
        // 多目标输出
        OutputDebugStringA(str);                    // 输出到调试器
        printf("%s", str);                          // 输出到控制台
        write_to_file("gm_capture.log", str);      // 输出到文件
        send_to_server(str);                        // 发送到远程服务器
    }
    return orig_streamAppendString(stream, str);
}

// 步骤 3: 初始化 Hook
void init_logging_hook() {
    ensure_logging_enabled();
    
    orig_streamAppendString = (streamAppendString_t)
        GetProcAddress(GetModuleHandle("libgm.dll"), "streamAppendString");
    
    DetourTransactionBegin();
    DetourUpdateThread(GetCurrentThread());
    DetourAttach(&(PVOID&)orig_streamAppendString, hooked_streamAppendString);
    DetourTransactionCommit();
}
```

### 4.2 轻量级方案：仅修改输出路径

如果只需要将日志输出到可访问的位置：

```python
# 使用 Frida Hook
import frida

script_code = """
Interceptor.attach(ptr(0x10023b6c), {  // gm_FileLogging
    onEnter: function(args) {
        // args[0] 是 std::string* (filename)
        var filename_ptr = ptr(args[0]).readPointer();
        console.log("[+] Original log file: " + filename_ptr.readCString());
        
        // 修改为我们的路径
        Memory.writeUtf8String(filename_ptr, "C:\\\\accessible\\\\gm_debug.log");
    }
});

// 启用日志开关 (g_logging_enabled)
Memory.writeU8(ptr(0x100B4C48), 1);
console.log("[+] Logging enabled");
"""

session = frida.attach("target.exe")
script = session.create_script(script_code)
script.load()
```

## 5. 实现注意事项

### 5.1 时机选择
- **最早时机**: 在 DLL 加载后立即 Hook
- **可选时机**: 在调用 `gm_CreateProfile` 前确保 Hook 生效
- **注意**: `gm_FileLogging` 通常在初始化阶段调用一次

### 5.2 线程安全
- 日志输出可能在多线程环境中调用
- Hook 函数需要加锁或使用线程本地存储

### 5.3 性能考虑
- `streamAppendString` 调用频繁，避免耗时操作
- 建议使用异步日志队列
- 可以添加过滤条件，只记录特定函数的日志

### 5.4 ABI 兼容性
- 函数使用 `__cdecl` 调用约定
- 需要匹配原函数的栈清理方式
- 使用 Detours 或 MinHook 库可自动处理

## 6. 调试建议

### 6.1 验证 Hook 是否生效

```cpp
// 在 Hook 函数中添加断点或日志
void hooked_streamAppendString(...) {
    static int call_count = 0;
    printf("[HOOK] Call #%d: %s\n", ++call_count, str);
    // ...
}
```

### 6.2 查看日志流状态

```cpp
// 读取流对象状态 (g_file_log_stream)
DWORD stream_flags = 0;
ReadProcessMemory(hProcess, (LPVOID)(0x100B4DB0 + offset_to_flags), 
                  &stream_flags, 4, NULL);
printf("Stream state: 0x%X\n", stream_flags);
```

### 6.3 动态启用/禁用

```cpp
// 运行时切换 (g_logging_enabled)
void toggle_logging(bool enable) {
    BYTE value = enable ? 1 : 0;
    WriteProcessMemory(hProcess, (LPVOID)0x100B4C48, &value, 1, NULL);
}
```

## 7. 完整示例代码

参见 `docs/analysis/gm_FileLogging_Console_Patch.md` 中的控制台补丁实现。

## 8. 总结

**最佳 Hook 方案排名**：

1. **方案 D (streamAppendString Hook)** - 最灵活，可捕获所有输出
2. **方案 C (gm_FileLogging Hook)** - 最安全，不破坏原有逻辑
3. **方案 B (流对象替换)** - 需要深入理解 C++ ABI
4. **方案 A (仅修改开关)** - 最简单，但功能有限

建议使用 **方案 D** 结合启用 `g_logging_enabled`，可以实现：
- ✅ 实时捕获所有日志
- ✅ 多目标输出（控制台、文件、网络）
- ✅ 过滤和格式化
- ✅ 不依赖文件系统权限
