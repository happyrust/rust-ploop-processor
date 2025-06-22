import os

# 测试路径计算
current_dir = os.path.dirname(os.path.abspath(__file__))
root_dir = os.path.dirname(current_dir)
svg_dir = os.path.join(root_dir, "python-svg")

print(f"当前文件: {__file__}")
print(f"当前目录: {current_dir}")
print(f"根目录: {root_dir}")
print(f"SVG目录: {svg_dir}")
print(f"SVG目录存在: {os.path.exists(svg_dir)}")

# 列出SVG目录内容
if os.path.exists(svg_dir):
    print(f"SVG目录内容: {os.listdir(svg_dir)}")
