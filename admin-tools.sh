#!/bin/bash
# SkillMap 服务器管理工具

DB_PATH="$HOME/skillmap/server/data/skillmap.db"

echo "================================"
echo "  SkillMap 服务器管理工具"
echo "================================"
echo ""

# 显示菜单
echo "请选择操作:"
echo "  1. 查看所有技能"
echo "  2. 查看待审核技能"
echo "  3. 审批技能"
echo "  4. 拒绝技能"
echo "  5. 查看技能详情"
echo "  6. 查看审批日志"
echo "  7. 查看统计信息"
echo "  8. 删除技能"
echo "  0. 退出"
echo ""
read -p "请输入选项: " choice

case $choice in
  1)
    echo ""
    echo "=== 所有技能 ==="
    sqlite3 "$DB_PATH" "SELECT id, name, category, subcategory, review_status, review_score, downloads FROM skills ORDER BY id;"
    ;;

  2)
    echo ""
    echo "=== 待审核技能 ==="
    sqlite3 "$DB_PATH" "SELECT id, name, author, review_score, created_at FROM skills WHERE review_status = 'pending' ORDER BY created_at DESC;"
    ;;

  3)
    echo ""
    read -p "请输入要审批的技能 ID: " skill_id
    read -p "审批人姓名: " reviewer
    sqlite3 "$DB_PATH" "UPDATE skills SET review_status = 'approved', approved_by = '$reviewer', approved_at = datetime('now') WHERE id = $skill_id;"
    echo "✅ 技能 $skill_id 已审批通过"
    ;;

  4)
    echo ""
    read -p "请输入要拒绝的技能 ID: " skill_id
    read -p "拒绝原因: " reason
    sqlite3 "$DB_PATH" "UPDATE skills SET review_status = 'rejected' WHERE id = $skill_id;"
    echo "❌ 技能 $skill_id 已拒绝"
    ;;

  5)
    echo ""
    read -p "请输入技能 ID: " skill_id
    echo ""
    sqlite3 "$DB_PATH" "
      SELECT
        'ID: ' || id,
        '名称: ' || name,
        '分类: ' || category || ' / ' || subcategory,
        '作者: ' || author,
        '版本: ' || version,
        '状态: ' || review_status,
        '评分: ' || review_score,
        '安全等级: ' || security_level,
        '下载次数: ' || downloads,
        '创建时间: ' || created_at,
        '描述: ' || substr(description, 1, 100) || '...'
      FROM skills WHERE id = $skill_id;
    "
    ;;

  6)
    echo ""
    echo "=== 审批日志 ==="
    sqlite3 "$DB_PATH" "
      SELECT
        r.id,
        s.name as skill_name,
        r.auto_review_score,
        r.manual_review_status,
        r.manual_review_comment,
        r.reviewed_at
      FROM review_logs r
      JOIN skills s ON r.skill_id = s.id
      ORDER BY r.reviewed_at DESC
      LIMIT 20;
    "
    ;;

  7)
    echo ""
    echo "=== 统计信息 ==="
    sqlite3 "$DB_PATH" "
      SELECT '总技能数: ' || COUNT(*) FROM skills
      UNION ALL
      SELECT '待审核: ' || COUNT(*) FROM skills WHERE review_status = 'pending'
      UNION ALL
      SELECT '已批准: ' || COUNT(*) FROM skills WHERE review_status = 'approved'
      UNION ALL
      SELECT '已拒绝: ' || COUNT(*) FROM skills WHERE review_status = 'rejected'
      UNION ALL
      SELECT '总下载次数: ' || SUM(downloads) FROM skills;
    "
    echo ""
    echo "=== 按分类统计 ==="
    sqlite3 "$DB_PATH" "
      SELECT category || ' / ' || subcategory as 分类, COUNT(*) as 数量
      FROM skills
      GROUP BY category, subcategory
      ORDER BY COUNT(*) DESC;
    "
    ;;

  8)
    echo ""
    read -p "请输入要删除的技能 ID: " skill_id
    read -p "确认删除? (yes/no): " confirm
    if [ "$confirm" = "yes" ]; then
      # 获取文件路径
      file_path=$(sqlite3 "$DB_PATH" "SELECT file_path FROM skills WHERE id = $skill_id;")
      # 删除数据库记录
      sqlite3 "$DB_PATH" "DELETE FROM review_logs WHERE skill_id = $skill_id; DELETE FROM skills WHERE id = $skill_id;"
      # 删除文件
      rm -rf "$HOME/skillmap/server/data/skills/$file_path"
      echo "✅ 技能 $skill_id 已删除"
    else
      echo "❌ 取消删除"
    fi
    ;;

  0)
    echo "👋 再见！"
    exit 0
    ;;

  *)
    echo "❌ 无效选项"
    ;;
esac

echo ""
echo "按任意键继续..."
read -n 1
