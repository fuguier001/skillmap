#!/bin/bash
# SkillMap 监控脚本

echo "🔍 SkillMap 进程监控"
echo "===================="
echo

while true; do
    clear
    echo "🖥️  SkillMap 状态监控"
    echo "===================="
    date "+%Y-%m-%d %H:%M:%S"
    echo

    # 检查服务端
    echo "📡 服务端状态:"
    if pgrep -f "skillmap-server" > /dev/null; then
        echo "  ✅ 服务端运行中"
        echo "  PID: $(pgrep -f 'skillmap-server' | head -1)"
        echo "  端口: 8080"
        # 测试端口
        if curl -s http://localhost:8080/api/v1/categories > /dev/null 2>&1; then
            echo "  ✅ API 可访问"
        else
            echo "  ⚠️  API 不可访问"
        fi
    else
        echo "  ❌ 服务端未运行"
    fi
    echo

    # 检查客户端
    echo "💻 客户端状态:"
    if pgrep -f "skillmap" > /dev/null; then
        echo "  ✅ 客户端运行中"
        echo "  PID: $(pgrep -f 'skillmap' | head -1)"
    else
        echo "  ❌ 客户端未运行"
    fi
    echo

    # 检查数据库
    echo "💾 数据库状态:"
    if [ -f "$HOME/skillmap/server/data/skillmap.db" ]; then
        echo "  ✅ 数据库存在"
        # 统计技能数量
        TOTAL=$(sqlite3 ~/skillmap/server/data/skillmap.db "SELECT COUNT(*) FROM skills;" 2>/dev/null || echo "0")
        PENDING=$(sqlite3 ~/skillmap/server/data/skillmap.db "SELECT COUNT(*) FROM skills WHERE review_status='pending';" 2>/dev/null || echo "0")
        APPROVED=$(sqlite3 ~/skillmap/server/data/skillmap.db "SELECT COUNT(*) FROM skills WHERE review_status='approved';" 2>/dev/null || echo "0")
        echo "  📊 技能统计:"
        echo "     总数: $TOTAL"
        echo "     待审核: $PENDING"
        echo "     已批准: $APPROVED"
    else
        echo "  ❌ 数据库不存在"
    fi
    echo

    # 检查技能文件
    echo "📁 技能存储:"
    if [ -d "$HOME/skillmap/server/data/skills" ]; then
        COUNT=$(find ~/skillmap/server/data/skills -name "SKILL.md" 2>/dev/null | wc -l | tr -d ' ')
        echo "  ✅ 已存储 $COUNT 个技能文件"
    else
        echo "  ❌ 技能目录不存在"
    fi
    echo

    # 最近的服务端日志
    echo "📋 最近操作 (数据库):"
    sqlite3 ~/skillmap/server/data/skillmap.db "SELECT name, review_status, datetime(created_at, 'localtime') as time FROM skills ORDER BY created_at DESC LIMIT 5;" 2>/dev/null | while read line; do
        echo "  • $line"
    done
    echo

    echo "按 Ctrl+C 退出监控"
    sleep 3
done
