#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
IDA Pro Script: Fix GM_Profile Structure
修正 GM_Profile 结构中 d2_ref_point_x 字段的错误定义
"""

import ida_struct
import ida_bytes
import idaapi
import ida_typeinf

def fix_gm_profile_structure():
    """
    修正 GM_Profile 结构，将偏移 0x1C 的 8字节 double 
    拆分为两个 4字节 int 字段
    """
    print("=" * 60)
    print("开始修正 GM_Profile 结构...")
    print("=" * 60)
    
    # 获取 GM_Profile 结构ID
    sid = ida_struct.get_struc_id("GM_Profile")
    if sid == idaapi.BADADDR:
        print("❌ 错误: 找不到 GM_Profile 结构")
        return False
    
    struc = ida_struct.get_struc(sid)
    print(f"✓ 找到 GM_Profile 结构 (ID: {sid:#x})")
    
    # 检查偏移 0x1C 的字段
    member = ida_struct.get_member(struc, 0x1C)
    if not member:
        print("❌ 错误: 偏移 0x1C 处没有找到字段")
        return False
    
    member_name = ida_struct.get_member_name(member.id)
    member_size = ida_struct.get_member_size(member)
    print(f"✓ 找到字段: {member_name} (大小: {member_size} 字节)")
    
    # 如果不是 8 字节，可能已经修正过了
    if member_size != 8:
        print(f"⚠️  警告: 字段大小不是 8 字节，可能已经修正过")
        print(f"   当前大小: {member_size} 字节")
        return False
    
    # 删除偏移 0x1C 的字段
    print(f"→ 删除字段 '{member_name}' (偏移 0x1C, 8字节)...")
    ret = ida_struct.del_struc_member(struc, 0x1C)
    if ret != 1:
        print(f"❌ 错误: 删除字段失败 (返回值: {ret})")
        return False
    print("✓ 字段已删除")
    
    # 添加第一个字段: x_data_or_unused (int, 4 bytes) at 0x1C
    print("→ 添加字段 'x_data_or_unused' (偏移 0x1C, 4字节 int)...")
    ret = ida_struct.add_struc_member(
        struc, 
        "x_data_or_unused",     # 字段名
        0x1C,                   # 偏移
        ida_bytes.FF_DWORD | ida_bytes.FF_DATA,  # 类型标志
        None,                   # 操作数
        4                       # 大小
    )
    if ret != 0:
        print(f"❌ 错误: 添加字段 'x_data_or_unused' 失败 (返回值: {ret})")
        return False
    print("✓ 字段 'x_data_or_unused' 已添加")
    
    # 添加第二个字段: embedded_label (int, 4 bytes) at 0x20
    print("→ 添加字段 'embedded_label' (偏移 0x20, 4字节 int)...")
    ret = ida_struct.add_struc_member(
        struc, 
        "embedded_label",       # 字段名
        0x20,                   # 偏移
        ida_bytes.FF_DWORD | ida_bytes.FF_DATA,  # 类型标志
        None,                   # 操作数
        4                       # 大小
    )
    if ret != 0:
        print(f"❌ 错误: 添加字段 'embedded_label' 失败 (返回值: {ret})")
        return False
    print("✓ 字段 'embedded_label' 已添加")
    
    # 添加注释
    print("→ 添加字段注释...")
    member = ida_struct.get_member(struc, 0x20)
    if member:
        ida_struct.set_member_cmt(
            member, 
            "Label value (originally accessed as HIDWORD of double)", 
            1  # repeatable comment
        )
        print("✓ 注释已添加")
    
    # 验证修改
    print("\n" + "=" * 60)
    print("验证修改结果:")
    print("=" * 60)
    
    # 检查偏移 0x1C
    member_1c = ida_struct.get_member(struc, 0x1C)
    if member_1c:
        name_1c = ida_struct.get_member_name(member_1c.id)
        size_1c = ida_struct.get_member_size(member_1c)
        print(f"✓ 偏移 0x1C: {name_1c} ({size_1c} 字节)")
    else:
        print("❌ 偏移 0x1C: 未找到字段")
        return False
    
    # 检查偏移 0x20
    member_20 = ida_struct.get_member(struc, 0x20)
    if member_20:
        name_20 = ida_struct.get_member_name(member_20.id)
        size_20 = ida_struct.get_member_size(member_20)
        cmt_20 = ida_struct.get_member_cmt(member_20.id, 1) or "(无注释)"
        print(f"✓ 偏移 0x20: {name_20} ({size_20} 字节)")
        print(f"  注释: {cmt_20}")
    else:
        print("❌ 偏移 0x20: 未找到字段")
        return False
    
    # 检查偏移 0x24 (应该是 d2_ref_point_y)
    member_24 = ida_struct.get_member(struc, 0x24)
    if member_24:
        name_24 = ida_struct.get_member_name(member_24.id)
        size_24 = ida_struct.get_member_size(member_24)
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
    print("   - 尝试 Edit > Functions > Refresh function")
    print("   - 或重新打开函数窗口")
    
    return True

def show_structure_layout():
    """显示修正后的结构布局"""
    print("\n" + "=" * 60)
    print("修正后的 GM_Profile 结构布局:")
    print("=" * 60)
    
    sid = ida_struct.get_struc_id("GM_Profile")
    if sid == idaapi.BADADDR:
        print("❌ 找不到结构")
        return
    
    struc = ida_struct.get_struc(sid)
    
    print(f"{'偏移':<8} {'大小':<6} {'类型':<12} {'字段名':<25} {'注释'}")
    print("-" * 80)
    
    # 重点显示偏移 0x1C-0x2F 的字段
    for offset in [0x1C, 0x20, 0x24, 0x2C]:
        member = ida_struct.get_member(struc, offset)
        if member:
            name = ida_struct.get_member_name(member.id)
            size = ida_struct.get_member_size(member)
            cmt = ida_struct.get_member_cmt(member.id, 1) or ""
            
            # 简单类型推断
            if size == 4:
                type_str = "int"
            elif size == 8:
                type_str = "double"
            else:
                type_str = f"{size}bytes"
            
            marker = " ⭐" if offset == 0x20 else ""
            print(f"{offset:#06x}   {size:<6} {type_str:<12} {name:<25} {cmt}{marker}")

# 主函数
if __name__ == "__main__":
    print("\n")
    print("╔" + "═" * 58 + "╗")
    print("║" + " " * 10 + "GM_Profile 结构修正脚本" + " " * 25 + "║")
    print("╚" + "═" * 58 + "╝")
    print("\n")
    
    # 执行修正
    success = fix_gm_profile_structure()
    
    if success:
        # 显示结构布局
        show_structure_layout()
        
        print("\n" + "🎉 " * 10)
        print("修正成功! 请按 F5 重新反编译查看效果")
        print("🎉 " * 10 + "\n")
    else:
        print("\n" + "❌ " * 10)
        print("修正失败! 请检查错误信息")
        print("❌ " * 10 + "\n")
