#!/bin/bash
# 启动 SkillMap 服务端

cd "$(dirname "$0")/server"

echo "🚀 启动 SkillMap 服务器..."
cargo run
