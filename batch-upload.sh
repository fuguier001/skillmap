#!/bin/bash
# SkillMap 批量上传工具

SERVER_URL="${SERVER_URL:-http://localhost:8080}"
API_KEY="${API_KEY:-test-key-123}"
SKILLS_DIR="${SKILLS_DIR:-$HOME/.claude/skills}"

echo "================================"
echo "  SkillMap 批量上传工具"
echo "================================"
echo "服务器: $SERVER_URL"
echo "Skills 目录: $SKILLS_DIR"
echo ""

# 统计信息
total=0
uploaded=0
skipped=0
failed=0

# 查找所有 SKILL.md 文件
while IFS= read -r -d '' skill_file; do
  ((total++))

  # 获取技能路径（相对于 skills 目录）
  relative_path="${skill_file#$SKILLS_DIR/}"
  skill_dir=$(dirname "$relative_path")
  skill_name=$(basename "$skill_dir")

  echo ""
  echo "[$total] 处理: $skill_name"
  echo "    路径: $skill_dir"

  # 提取元数据
  category=$(echo "$skill_dir" | cut -d'/' -f1)
  subcategory=$(echo "$skill_dir" | cut -d'/' -f2)

  # 读取文件内容
  content=$(cat "$skill_file")

  # 提取 frontmatter 信息
  author=$(echo "$content" | grep "^author:" | head -1 | cut -d':' -f2- | xargs || echo "Unknown")
  version=$(echo "$content" | grep "^version:" | head -1 | cut -d':' -f2- | xargs || echo "1.0.0")
  description=$(echo "$content" | grep "^description:" | head -1 | cut -d':' -f2- | xargs || echo "无描述")

  echo "    分类: $category / $subcategory"
  echo "    作者: $author"

  # 执行上传
  response=$(curl -s -X POST "$SERVER_URL/api/v1/skills/upload" \
    -H "X-API-Key: $API_KEY" \
    -F "skill_name=$skill_name" \
    -F "category=$category" \
    -F "subcategory=$subcategory" \
    -F "author=$author" \
    -F "version=$version" \
    -F "description=$description" \
    -F "content=@$skill_file" 2>&1)

  # 解析响应
  success=$(echo "$response" | grep -o '"success":[^,]*' | cut -d':' -f2)
  score=$(echo "$response" | grep -o '"score":[0-9]*' | cut -d':' -f2)

  if [ "$success" = "true" ]; then
    ((uploaded++))
    echo "    ✅ 上传成功 (评分: ${score:-0}/100)"

    # 自动审批高分技能（可选）
    if [ -n "$score" ] && [ "$score" -ge 90 ]; then
      echo "    🎯 自动审批 (分数 >= 90)"
      skill_id=$(echo "$response" | grep -o '"skill_id":[0-9]*' | cut -d':' -f2)
      sqlite3 "$HOME/skillmap/server/data/skillmap.db" \
        "UPDATE skills SET review_status = 'approved', approved_by = 'auto-approve', approved_at = datetime('now') WHERE id = $skill_id;" 2>/dev/null
    fi
  else
    ((failed++))
    echo "    ❌ 上传失败"
    echo "$response" | head -3
  fi

  # 避免请求过快
  sleep 0.5

done < <(find "$SKILLS_DIR" -name "SKILL.md" -print0)

echo ""
echo "================================"
echo "  上传完成"
echo "================================"
echo "总计: $total"
echo "成功: $uploaded"
echo "跳过: $skipped"
echo "失败: $failed"
echo ""

# 显示待审批技能
pending=$(sqlite3 "$HOME/skillmap/server/data/skillmap.db" "SELECT COUNT(*) FROM skills WHERE review_status = 'pending';" 2>/dev/null || echo "0")
if [ "$pending" -gt 0 ]; then
  echo "💡 提示: 有 $pending 个技能待审批"
  echo "   运行: ~/skillmap/admin-tools.sh"
fi
