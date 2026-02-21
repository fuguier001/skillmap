#!/bin/bash
# 快速检查 SkillMap 状态

echo "🔍 SkillMap 状态检查"
echo "===================="
echo

# 检查进程
echo "📡 进程状态:"
if pgrep -f "skillmap-server|cargo run.*skillmap" > /dev/null; then
    echo "  ✅ 服务端运行中"
else
    echo "  ❌ 服务端未运行"
fi

if pgrep -f "skillmap" > /dev/null 2>&1; then
    echo "  ✅ 客户端运行中"
else
    echo "  ⚠️  客户端未运行"
fi
echo

# 检查端口
echo "🌐 端口状态:"
if lsof -i :8080 > /dev/null 2>&1; then
    echo "  ✅ 端口 8080 已监听"
else
    echo "  ❌ 端口 8080 未监听"
fi
echo

# 检查数据库
echo "💾 数据库:"
DB=~/skillmap/server/data/skillmap.db
if [ -f "$DB" ]; then
    echo "  ✅ 数据库存在"
    TOTAL=$(sqlite3 "$DB" "SELECT COUNT(*) FROM skills;" 2>/dev/null || echo "0")
    echo "  📊 技能总数: $TOTAL"
else
    echo "  ❌ 数据库不存在"
fi
echo

# 检查编译状态
echo "🔧 编译状态:"
if [ -f ~/skillmap/server/target/debug/skillmap-server ]; then
    echo "  ✅ 服务端已编译"
else
    echo "  ⏳ 服务端未编译或编译中"
fi

if [ -f ~/skillmap/client/target/debug/skillmap ]; then
    echo "  ✅ 客户端已编译"
else
    echo "  ⏳ 客户端未编译或编译中"
fi
echo

# 最近日志
echo "📋 最近日志:"
if [ -f /tmp/skillmap-server.log ]; then
    echo "  服务端:"
    tail -3 /tmp/skillmap-server.log | sed 's/^/    /'
fi

echo
echo "💡 快速命令:"
echo "   启动测试:  ~/skillmap/run-tests.sh"
echo "   监控状态:  ~/skillmap/monitor.sh"
echo "   查看日志:  tail -f /tmp/skillmap-server.log"
echo "   停止服务:  pkill -f skillmap-server"
