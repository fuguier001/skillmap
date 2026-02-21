#!/bin/bash
# SkillMap 自动筛选和审批工具

DB_PATH="$HOME/skillmap/server/data/skillmap.db"

echo "================================"
echo "  SkillMap 自动筛选工具"
echo "================================"
echo ""

# 筛选规则
AUTO_APPROVE_SCORE=90      # 自动审批分数线
AUTO_REJECT_SCORE=59        # 自动拒绝分数线
MANUAL_REVIEW_MIN=60        # 人工审核最低分
MANUAL_REVIEW_MAX=89        # 人工审核最高分

echo "筛选规则:"
echo "  🟢 自动审批: 分数 >= $AUTO_APPROVE_SCORE"
echo "  🟡 人工审核: $MANUAL_REVIEW_MIN - $MANUAL_REVIEW_MAX"
echo "  🔴 自动拒绝: 分数 <= $AUTO_REJECT_SCORE"
echo ""

# 获取待审批技能
pending_skills=$(sqlite3 "$DB_PATH" "
  SELECT id, name, review_score, security_level
  FROM skills
  WHERE review_status = 'pending'
  ORDER BY review_score DESC;
")

if [ -z "$pending_skills" ]; then
  echo "✅ 没有待审批的技能"
  exit 0
fi

echo "发现 $(echo "$pending_skills" | wc -l) 个待审批技能"
echo ""

# 处理每个技能
echo "$pending_skills" | while read -r line; do
  skill_id=$(echo "$line" | awk '{print $1}')
  skill_name=$(echo "$line" | awk '{print $2}')
  score=$(echo "$line" | awk '{print $3}')
  security=$(echo "$line" | awk '{print $4}')

  echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
  echo "技能: $skill_name (ID: $skill_id)"
  echo "评分: $score/100"
  echo "安全: $security"

  # 自动审批
  if [ "$score" -ge $AUTO_APPROVE_SCORE ] && [ "$security" = "Safe" ]; then
    echo "🟢 决定: 自动审批通过"
    sqlite3 "$DB_PATH" "
      UPDATE skills
      SET review_status = 'approved',
          approved_by = 'auto-approve',
          approved_at = datetime('now')
      WHERE id = $skill_id;
    " 2>/dev/null
    echo "   ✅ 已批准"

  # 自动拒绝
  elif [ "$score" -le $AUTO_REJECT_SCORE ] || [ "$security" = "Dangerous" ]; then
    echo "🔴 决定: 自动拒绝"
    sqlite3 "$DB_PATH" "
      UPDATE skills
      SET review_status = 'rejected'
      WHERE id = $skill_id;
    " 2>/dev/null
    echo "   ❌ 已拒绝"

  # 人工审核
  else
    echo "🟡 决定: 需要人工审核"
    echo "   评分范围: $MANUAL_REVIEW_MIN-$MANUAL_REVIEW_MAX"
    echo "   建议: 请人工检查此技能"
  fi

  echo ""
done

echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo "筛选完成！"
echo ""

# 显示统计
sqlite3 "$DB_PATH" "
  SELECT
    '总技能数: ' || COUNT(*) ||
    '待审核: ' || SUM(CASE WHEN review_status = 'pending' THEN 1 ELSE 0 END) ||
    '已批准: ' || SUM(CASE WHEN review_status = 'approved' THEN 1 ELSE 0 END) ||
    '已拒绝: ' || SUM(CASE WHEN review_status = 'rejected' THEN 1 ELSE 0 END)
  FROM skills;
" 2>/dev/null

echo ""
echo "💡 运行以下命令查看详情:"
echo "   ~/skillmap/admin-tools.sh"
