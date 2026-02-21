#!/bin/bash
# SkillMap 测试启动脚本

SKILLMAP_DIR=~/skillmap
SERVER_LOG=/tmp/skillmap-server.log
CLIENT_LOG=/tmp/skillmap-client.log

echo "🚀 SkillMap 测试启动脚本"
echo "========================"
echo

# 检查目录
if [ ! -d "$SKILLMAP_DIR" ]; then
    echo "❌ SkillMap 目录不存在: $SKILLMAP_DIR"
    exit 1
fi

cd "$SKILLMAP_DIR"

# 停止已有进程
echo "1️⃣  停止已有进程..."
pkill -f "skillmap-server" 2>/dev/null
pkill -f "skillmap" "cargo run" 2>/dev/null
sleep 2
echo "   ✅ 已清理旧进程"
echo

# 编译服务端
echo "2️⃣  编译服务端..."
cd server
cargo build 2>&1 | tee /tmp/cargo-build-server.log | tail -20
if [ ${PIPESTATUS[0]} -eq 0 ]; then
    echo "   ✅ 服务端编译成功"
else
    echo "   ❌ 服务端编译失败"
    exit 1
fi
echo

# 编译客户端
echo "3️⃣  编译客户端..."
cd ../client
cargo build 2>&1 | tee /tmp/cargo-build-client.log | tail -20
if [ ${PIPESTATUS[0]} -eq 0 ]; then
    echo "   ✅ 客户端编译成功"
else
    echo "   ❌ 客户端编译失败"
    exit 1
fi
echo

# 启动服务端
echo "4️⃣  启动服务端..."
cd "$SKILLMAP_DIR/server"
nohup cargo run > "$SERVER_LOG" 2>&1 &
SERVER_PID=$!
echo "   ✅ 服务端已启动 (PID: $SERVER_PID)"
echo "   日志: $SERVER_LOG"
sleep 3

# 检查服务端是否启动成功
if ! pgrep -f "skillmap-server" > /dev/null; then
    echo "   ❌ 服务端启动失败，查看日志:"
    tail -20 "$SERVER_LOG"
    exit 1
fi

# 等待服务端完全启动
echo "   等待服务端初始化..."
sleep 3

# 测试 API
echo "5️⃣  测试服务端 API..."
if curl -s http://localhost:8080/api/v1/categories > /dev/null 2>&1; then
    echo "   ✅ API 可访问"
else
    echo "   ⚠️  API 不可访问，可能还在启动中..."
    sleep 2
fi
echo

echo "✅ 准备完成！"
echo
echo "📋 下一步操作:"
echo "   1. 打开新终端运行客户端: cd ~/skillmap/client && cargo run"
echo "   2. 或者运行监控脚本: ~/skillmap/monitor.sh"
echo
echo "🔍 查看服务端日志:"
echo "   tail -f $SERVER_LOG"
echo
echo "🛑 停止服务端:"
echo "   pkill -f skillmap-server"
echo
echo "💡 提示: 使用 ~/skillmap/monitor.sh 实时监控状态"
echo

# 显示监控
echo "启动监控（按 Ctrl+C 退出）..."
sleep 2
exec ~/skillmap/monitor.sh
