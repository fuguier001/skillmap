# 🚀 SkillMap 快速启动指南

## 当前状态

项目已完成，代码正在编译中...

## 📋 可用脚本

我已经为你创建了以下脚本来方便测试：

### 1. 状态检查脚本 ✅
```bash
~/skillmap/status.sh
```
快速检查 SkillMap 的运行状态。

### 2. 完整测试脚本 ✅
```bash
~/skillmap/run-tests.sh
```
自动完成：
- 编译服务端和客户端
- 启动服务端
- 运行监控

### 3. 实时监控脚本 ✅
```bash
~/skillmap/monitor.sh
```
实时显示：
- 服务端/客户端状态
- 数据库统计
- API 可访问性
- 最近操作记录

### 4. 启动服务端脚本 ✅
```bash
~/skillmap/start-server.sh
```
直接启动服务端。

## 🔧 手动启动步骤

如果脚本运行有问题，可以手动执行：

### 终端 1: 启动服务端
```bash
cd ~/skillmap/server

# 编译（如果还没编译）
cargo build

# 启动服务端
cargo run
```

你应该看到：
```
🚀 启动 SkillMap 服务器...
📦 数据库: sqlite:data/skillmap.db
✅ 服务器已启动: http://127.0.0.1:8080
📚 API 端点:
   POST /api/v1/skills/upload
   GET  /api/v1/skills/search
   GET  /api/v1/skills/:name/download
   GET  /api/v1/categories
```

### 终端 2: 启动客户端
```bash
cd ~/skillmap/client

# 编译（如果还没编译）
cargo build

# 启动客户端
cargo run
```

首次运行会配置：
```
🚀 SkillMap - AI 技能共享平台

📡 请输入服务器地址: [默认: http://localhost:8080]
🔑 请输入 API Key: [默认: test-key-123]
```

直接按回车使用默认值。

## 🧪 测试流程

### 1. 上传技能

在客户端中：
1. 选择 **"上传技能"**
2. 输入技能名称: `django-rest-api`
3. 输入路径: `~/skillmap/test-skill/django-rest-api`
4. 确认上传

### 2. 查看审查结果

上传后会显示：
```
✅ 上传成功!
   技能 ID: 1
   状态: 待审核
   自动审查得分: 85/100
   安全等级: Safe
```

### 3. 批准技能（手动）

打开新终端：
```bash
sqlite3 ~/skillmap/server/data/skillmap.db

# 查看所有技能
SELECT name, review_status FROM skills;

# 批准技能
UPDATE skills SET review_status = 'approved' WHERE name = 'django-rest-api';

# 退出
.quit
```

### 4. 下载技能

在客户端中：
1. 选择 **"下载技能"**
2. 浏览分类: `programming` → `python`
3. 选择技能: `django-rest-api`
4. 确认下载

### 5. 验证安装

```bash
ls -la ~/.claude/skills/programming/python/django-rest-api/
cat ~/.claude/skills/programming/python/django-rest-api/SKILL.md
```

## 📊 监控状态

在另一个终端运行监控：
```bash
~/skillmap/monitor.sh
```

会实时显示：
- 服务端/客户端运行状态
- 数据库技能统计
- API 可访问性
- 最近操作记录

## 🛑 停止服务

```bash
# 停止服务端
pkill -f skillmap-server

# 停止客户端
pkill -f skillmap

# 或停止所有
pkill -f skillmap
```

## 🔍 查看日志

```bash
# 服务端日志
tail -f /tmp/skillmap-server.log

# 或如果直接运行
# 查看终端输出
```

## ⚠️ 常见问题

### Q: 编译太慢怎么办？

A: Rust 首次编译需要下载依赖并编译，大约需要 5-10 分钟。请耐心等待。

### Q: 端口被占用？

A: 修改端口或杀死占用进程：
```bash
# 查找占用进程
lsof -i :8080

# 杀死进程
kill -9 <PID>
```

### Q: 客户端连接失败？

A: 确认：
1. 服务端正在运行
2. 端口 8080 可访问
3. 检查配置文件 `~/.skillmap.toml`

## 📚 完整文档

- **TESTING.md** - 详细测试步骤
- **DEPLOYMENT.md** - 新电脑部署指南
- **PROJECT-SUMMARY.md** - 项目总结

---

**准备好测试时，运行:**
```bash
~/skillmap/run-tests.sh
```

或者分别启动：
```bash
# 终端 1
cd ~/skillmap/server && cargo run

# 终端 2
cd ~/skillmap/client && cargo run
```

祝测试顺利！🚀
