#!/usr/bin/env ruby

# Script to replace println! statements with debug_model_debug! macros
# in rust-ploop-processor codebase

require 'find'

# Pattern to find the specific print statements
 patterns = [
   /println!\s*\(\s*"🔧\s*rust-ploop-processor\s*处理完成，得到\s*\{\}\s*个顶点"\s*,\s*([^)]+)\s*\)/,
   /println!\s*\(\s*"✅\s*Polyline\s*转换完成，包含\s*\{\}\s*个顶点"\s*,\s*([^)]+)\s*\)/,
   /println!\s*\(\s*"🔧\s*使用\s*rust-ploop-processor\s*统一处理\s*\{\}\s*个顶点"\s*,\s*([^)]+)\s*\)/,
   /println!\s*\(\s*"🔧\s*开始处理PLOOP顶点:\s*POLYLINE_GENERATION"\s*\)/,
   /println!\s*\(\s*"\s*输入顶点数:\s*\{\}"\s*,\s*([^)]+)\s*\)/,
   /println!\s*\(\s*"\s*处理后顶点数:\s*\{\}"\s*,\s*([^)]+)\s*\)/,
   /println!\s*\(\s*"\s*其中包含\s*\{\}\s*个FRADIUS顶点"\s*,\s*([^)]+)\s*\)/,
   /println!\s*\(\s*"✅\s*PLOOP顶点处理完成，返回\s*\{\}\s*个顶点"\s*,\s*([^)]+)\s*\)/,
   /println!\s*\(\s*"\s*rust-ploop-processor\s*处理完成，得到\s*\{\}\s*个顶点"\s*,\s*([^)]+)\s*\)/
 ]

# corresponding replacements
replacements = [
   'debug_model_debug!("🔧 rust-ploop-processor 处理完成，得到 {} 个顶点", \\1)',
   'debug_model_debug!("✅ Polyline 转换完成，包含 {} 个顶点", \\1)',
   'debug_model_debug!("🔧 使用 rust-ploop-processor 统一处理 {} 个顶点", \\1)',
   'debug_model_debug!("🔧 开始处理PLOOP顶点: POLYLINE_GENERATION")',
   'debug_model_debug!("   输入顶点数: {}", \\1)',
   'debug_model_debug!("   处理后顶点数: {}", \\1)',
   'debug_model_debug!("   其中包含 {} 个FRADIUS顶点", \\1)',
   'debug_model_debug!("✅ PLOOP顶点处理完成，返回 {} 个顶点", \\1)',
   'debug_model_debug!("   rust-ploop-processor 处理完成，得到 {} 个顶点", \\1)'
]

# Find all .rs files in src directory
files_to_process = []
Find.find('./rust-ploop-processor/src') do |path|
  files_to_process << path if path.end_with?('.rs')
end

# Process each file
files_to_process.each do |file_path|
  content = File.read(file_path)
  modified = false
  
  patterns.each_with_index do |pattern, index|
    if content.match?(pattern)
      puts "Found matching pattern in #{file_path}"
      content.gsub!(pattern, replacements[index])
      modified = true
    end
  end
  
  if modified
    # Add the import statement at the top if not present
    unless content.include?("use aios_core::debug_model_debug;")
      content = "use aios_core::debug_model_debug;\n" + content
    end
    
    File.write(file_path, content)
    puts "Updated #{file_path}"
  end
end

puts "Script completed."
