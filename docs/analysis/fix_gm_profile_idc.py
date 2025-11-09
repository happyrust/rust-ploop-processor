#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
IDA Pro Script: Fix GM_Profile Structure (IDA 9.x Compatible)
修正 GM_Profile 结构中 d2_ref_point_x 字段的错误定义
兼容 IDA Pro 9.x 版本
"""

import idc
import idaapi

def fix_gm_profile_structure():
    """
    修正 GM_Profile 结构，将偏移 0x1C 的 8字节 double 
    拆分为两个 4字节 int 字段
    """
    print("=" * 60)
    print("开始修正 GM_Profile 结构...")
    print("=" * 60)
    
    # 获取 GM_Profile 结构ID
    sid = idc.get_struc_id("GM_Profile")
    if sid == idc.BADADDR or sid == idaapi.BADADDR:
        print("❌ 错误: 找不到 GM_Profile 结构")
        print("   请确认结构名称是否正确")
        # 列出所有结构
        print("\n可用的结构:")
        idx = idc.get_first_struc_idx()
        count = 0
        while idx != idc.BADADDR and idx != idaapi.BADADDR:
            struct_id = idc.get_struc_by_idx(idx)
            struct_name = idc.get_struc_name(struct_id)
            if "Profile" in struct_name or "GM" in struct_name:
                print(f"  - {struct_name}")
                count += 1
            idx = idc.get_next_struc_idx(idx)
        if count == 0:
            print("  (未找到包含 'Profile' 或 'GM' 的结构)")
        return False
    
    print(f"✓ 找到 GM_Profile 结构 (ID: {sid:#x})")
    
    # 获取结构大小
    struct_size = idc.get_struc_size(sid)
    print(f"  结构大小: {struct_size} 字节")
    
    # 检查偏移 0x1C 的字段
    member_name = idc.get_member_name(sid, 0x1C)
    if not member_name:
        print("❌ 错误: 偏移 0x1C 处没有找到字段")
        return False
    
    member_size = idc.get_member_size(sid, 0x1C)
    print(f"✓ 找到字段: {member_name} (大小: {member_size} 字节)")
    
    # 如果不是 8 字节，可能已经修正过了
    if member_size != 8:
        print(f"⚠️  警告: 字段大小不是 8 字节，可能已经修正过")
        print(f"   当前大小: {member_size} 字节")
        
        # 检查是否已经有 embedded_label
        embedded_label = idc.get_member_name(sid, 0x20)
        if embedded_label and "label" in embedded_label.lower():
            print(f"✓ 看起来已经修正过了 (发现字段: {embedded_label})")
            return False
    
    # 删除偏移 0x1C 的字段
    print(f"→ 删除字段 '{member_name}' (偏移 0x1C)...")
    ret = idc.del_struc_member(sid, 0x1C)
    if ret == 0:
        print(f"❌ 错误: 删除字段失败")
        return False
    print("✓ 字段已删除")
    
    # 添加第一个字段: x_data_or_unused (int, 4 bytes) at 0x1C
    print("→ 添加字段 'x_data_or_unused' (偏移 0x1C, 4字节 int)...")
    ret = idc.add_struc_member(
        sid,                        # 结构ID
        "x_data_or_unused",         # 字段名
        0x1C,                       # 偏移
        idc.FF_DWORD,              # 标志: DWORD (4字节)
        -1,                         # 操作数
        4                           # 大小
    )
    if ret != 0:
        print(f"❌ 错误: 添加字段 'x_data_or_unused' 失败 (错误码: {ret})")
        print(f"   错误码含义:")
        if ret == idc.STRUC_ERROR_MEMBER_NAME:
            print("   - 字段名已存在")
        elif ret == idc.STRUC_ERROR_MEMBER_OFFSET:
            print("   - 偏移位置冲突")
        elif ret == idc.STRUC_ERROR_MEMBER_SIZE:
            print("   - 大小无效")
        return False
    print("✓ 字段 'x_data_or_unused' 已添加")
    
    # 添加第二个字段: embedded_label (int, 4 bytes) at 0x20
    print("→ 添加字段 'embedded_label' (偏移 0x20, 4字节 int)...")
    ret = idc.add_struc_member(
        sid,                        # 结构ID
        "embedded_label",           # 字段名
        0x20,                       # 偏移
        idc.FF_DWORD,              # 标志: DWORD (4字节)
        -1,                         # 操作数
        4                           # 大小
    )
    if ret != 0:
        print(f"❌ 错误: 添加字段 'embedded_label' 失败 (错误码: {ret})")
        return False
    print("✓ 字段 'embedded_label' 已添加")
    
    # 添加注释
    print("→ 添加字段注释...")
    ret = idc.set_member_cmt(
        sid, 
        0x20, 
        "Label value (originally accessed as HIDWORD of double)", 
        1  # repeatable comment
    )
    if ret:
        print("✓ 注释已添加")
    else:
        print("⚠️  添加注释失败（不影响使用）")
    
    # 验证修改
    print("\n" + "=" * 60)
    print("验证修改结果:")
    print("=" * 60)
    
    # 检查偏移 0x1C
    name_1c = idc.get_member_name(sid, 0x1C)
    size_1c = idc.get_member_size(sid, 0x1C)
    if name_1c:
        print(f"✓ 偏移 0x1C: {name_1c} ({size_1c} 字节)")
    else:
        print("❌ 偏移 0x1C: 未找到字段")
        return False
    
    # 检查偏移 0x20
    name_20 = idc.get_member_name(sid, 0x20)
    size_20 = idc.get_member_size(sid, 0x20)
    if name_20:
        cmt_20 = idc.get_member_cmt(sid, 0x20, 1) or "(无注释)"
        print(f"✓ 偏移 0x20: {name_20} ({size_20} 字节)")
        print(f"  注释: {cmt_20}")
    else:
        print("❌ 偏移 0x20: 未找到字段")
        return False
    
    # 检查偏移 0x24 (应该是 d2_ref_point_y)
    name_24 = idc.get_member_name(sid, 0x24)
    size_24 = idc.get_member_size(sid, 0x24)
    if name_24:
        print(f"✓ 偏移 0x24: {name_24} ({size_24} 字节)")
    else:
        print("⚠️  偏移 0x24: 未找到字段")
    
    print("\n" + "=" * 60)
    print("✅ GM_Profile 结构修正完成!")
    print("=" * 60)
    print("\n📝 后续步骤:")
    print("1. 在 gm_CreateProfile 函数窗口按 F5 重新反编译")
    print("2. 验证代码现在显示为:")
    print("   profile_obj->embedded_label = GM_User::label_;")
    print("3. 保存 IDB 文件 (Ctrl+W 或 File > Save)")
    print("\n⚠️  如果反编译结果没有更新:")
    print("   - 尝试关闭再重新打开函数窗口")
    print("   - 或使用 Edit > Functions > Reanalyze function")
    
    return True

def show_structure_layout():
    """显示修正后的结构布局"""
    print("\n" + "=" * 60)
    print("修正后的 GM_Profile 结构布局:")
    print("=" * 60)
    
    sid = idc.get_struc_id("GM_Profile")
    if sid == idc.BADADDR or sid == idaapi.BADADDR:
        print("❌ 找不到结构")
        return
    
    print(f"{'偏移':<8} {'大小':<6} {'类型':<12} {'字段名':<25} {'注释'}")
    print("-" * 80)
    
    # 重点显示偏移 0x1C-0x2F 的字段
    for offset in [0x1C, 0x20, 0x24, 0x2C]:
        name = idc.get_member_name(sid, offset)
        if name:
            size = idc.get_member_size(sid, offset)
            cmt = idc.get_member_cmt(sid, offset, 1) or ""
            
            # 简单类型推断
            if size == 4:
                type_str = "int"
            elif size == 8:
                type_str = "double"
            else:
                type_str = f"{size}bytes"
            
            marker = " ⭐" if offset == 0x20 else ""
            print(f"{offset:#06x}   {size:<6} {type_str:<12} {name:<25} {cmt}{marker}")

def check_function_decompilation():
    """检查 gm_CreateProfile 函数的反编译"""
    print("\n" + "=" * 60)
    print("检查 gm_CreateProfile 函数:")
    print("=" * 60)
    
    # 尝试找到函数
    func_addr = idc.get_name_ea_simple("?gm_CreateProfile@@YAIABVD2_Point@@@Z")
    if func_addr == idc.BADADDR or func_addr == idaapi.BADADDR:
        # 尝试其他可能的名称
        func_addr = idc.get_name_ea_simple("gm_CreateProfile")
    
    if func_addr == idc.BADADDR or func_addr == idaapi.BADADDR:
        print("⚠️  无法自动定位函数")
        print("   请手动打开函数并按 F5 反编译")
    else:
        print(f"✓ 找到函数地址: {func_addr:#x}")
        print(f"  请在该地址按 G 跳转，然后按 F5 查看反编译结果")
        
        # 尝试跳转到该地址
        idc.jumpto(func_addr)

# 主函数
if __name__ == "__main__":
    print("\n")
    print("╔" + "═" * 58 + "╗")
    print("║" + " " * 10 + "GM_Profile 结构修正脚本" + " " * 25 + "║")
    print("║" + " " * 15 + "(IDA Pro 9.x 兼容版本)" + " " * 21 + "║")
    print("╚" + "═" * 58 + "╝")
    print("\n")
    
    # 执行修正
    success = fix_gm_profile_structure()
    
    if success:
        # 显示结构布局
        show_structure_layout()
        
        # 检查函数
        check_function_decompilation()
        
        print("\n" + "🎉 " * 10)
        print("修正成功! 请按 F5 重新反编译查看效果")
        print("🎉 " * 10 + "\n")
    else:
        print("\n" + "❌ " * 10)
        print("修正失败! 请检查错误信息")
        print("❌ " * 10 + "\n")
        print("\n💡 提示: 如果结构已经修正过，这是正常的")
