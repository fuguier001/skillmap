#!/bin/bash
# SkillMap 上传监控工具

DB_PATH="$HOME/skillmap/server/data/skillmap.db"
CHECK_INTERVAL=5  # 检查间隔（秒）

echo "================================"
echo "  SkillMap 上传监控"
echo "================================"
echo "监控间隔: $CHECK_INTERVAL 秒"
echo "按 Ctrl+C 停止"
echo ""
echo "等待新技能上传..."
echo ""

# 记录上次检查的技能数量
last_count=$(sqlite3 "$DB_PATH" "SELECT COUNT(*) FROM skills;" 2>/dev/null || echo "0")

while true; do
  # 获取当前技能数量
  current_count=$(sqlite3 "$DB_PATH" "SELECT COUNT(*) FROM skills;" 2>/dev/null || echo "0")

  # 检查是否有新技能
  if [ "$current_count" -gt "$last_count" ]; then
    echo ""
    echo "🆕 检测到新技能上传！"
    echo "时间: $(date '+%Y-%m-%d %H:%M:%S')"
    echo ""

    # 显示最新上传的技能
    sqlite3 "$DB_PATH" "
      SELECT
        '技能 ID: ' || id,
        '名称: ' || name,
        '作者: ' || author,
        '评分: ' || review_score,
        '状态: ' || review_status,
        '安全等级: ' || security_level
      FROM skills
      ORDER BY id DESC
      LIMIT 1;
    "

    echo ""
    echo "💡 运行以下命令审批:"
    echo "   ~/skillmap/admin-tools.sh"
    echo ""

    # 更新计数
    last_count=$current_count

    # 可选：播放提示音（macOS）
    # afplay /System/Library/Sounds/Glass.aiff 2>/dev/null
  fi

  # 等待下次检查
  sleep $CHECK_INTERVAL
done
