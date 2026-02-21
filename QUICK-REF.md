# 🚀 SkillMap 快速参考

## 📡 局域网配置

### 服务器端

```bash
# 启动服务器
cd ~/skillmap/server
./target/debug/skillmap-server

# 查看本机 IP
ifconfig | grep "inet " | grep -v 127.0.0.1
# 输出示例: 192.168.5.33
```

### 客户端（其他电脑）

```bash
# 配置
vim ~/.skillmap.toml

# 内容:
server_url = "http://192.168.5.33:8080"
api_key = "test-key-123"
skills_dir = "/Users/yourname/.claude/skills"
```

---

## 🛠️ 管理工具

### 服务器管理

```bash
# 管理界面
~/skillmap/admin-tools.sh

# 实时监控
~/skillmap/monitor-uploads.sh &

# 批量上传
~/skillmap/batch-upload.sh

# 自动筛选
~/skillmap/auto-review.sh
```

### 常用命令

```bash
# 查看所有技能
sqlite3 ~/skillmap/server/data/skillmap.db \
  "SELECT id, name, review_status FROM skills;"

# 查看待审批
sqlite3 ~/skillmap/server/data/skillmap.db \
  "SELECT id, name, review_score FROM skills WHERE review_status = 'pending';"

# 快速审批
sqlite3 ~/skillmap/server/data/skillmap.db \
  "UPDATE skills SET review_status = 'approved' WHERE id = 1;"

# 删除技能
sqlite3 ~/skillmap/server/data/skillmap.db \
  "DELETE FROM skills WHERE id = 1;"
rm -rf ~/skillmap/server/data/skills/category/subcategory/skill_name
```

---

## 📤 批量上传

### 基本用法

```bash
~/skillmap/batch-upload.sh
```

### 自定义

```bash
# 指定目录
SKILLS_DIR=/path/to/skills ~/skillmap/batch-upload.sh

# 指定服务器
SERVER_URL=http://192.168.5.33:8080 ~/skillmap/batch-upload.sh
```

---

## 🎯 自动筛选规则

| 分数 | 安全等级 | 处理 |
|------|---------|------|
| ≥ 90 | Safe | ✅ 自动审批 |
| 60-89 | Safe/Warning | 🟡 人工审核 |
| ≤ 59 | Any | ❌ 自动拒绝 |
| Any | Dangerous | ❌ 自动拒绝 |

---

## 🔧 故障排查

### 客户端无法连接

```bash
# 1. 检查服务器
ps aux | grep skillmap-server

# 2. 检查端口
lsof -i :8080

# 3. 测试连通
ping 192.168.5.33
nc -zv 192.168.5.33 8080

# 4. 检查防火墙
sudo /usr/libexec/ApplicationFirewall/socketfilterfw --list
```

### 查看日志

```bash
# 服务器日志
tail -f /tmp/skillmap-server.log

# 监控日志
tail -f /tmp/skillmap-monitor.log
```

---

## 📋 完整工作流

### 新用户上传技能

1. **用户上传**
   ```bash
   cd ~/skillmap/client
   ./target/release/skillmap
   # 选择"上传技能"
   ```

2. **管理员审批**
   ```bash
   ~/skillmap/admin-tools.sh
   # 选择"审批技能"
   ```

3. **其他用户下载**
   ```bash
   ./target/release/skillmap
   # 选择"下载技能"
   ```

### 批量迁移

```bash
# 1. 批量上传
~/skillmap/batch-upload.sh

# 2. 自动筛选
~/skillmap/auto-review.sh

# 3. 人工审核剩余
~/skillmap/admin-tools.sh
```

---

## 📁 文件位置

```
~/skillmap/
├── server/
│   ├── data/
│   │   ├── skillmap.db          # 数据库
│   │   └── skills/              # 技能文件
│   └── target/debug/skillmap-server
├── client/
│   └── target/debug/skillmap
├── admin-tools.sh               # 管理工具 ⭐
├── monitor-uploads.sh           # 监控工具 ⭐
├── batch-upload.sh              # 批量上传 ⭐
├── auto-review.sh               # 自动筛选 ⭐
└── MANAGEMENT-GUIDE.md          # 完整指南
```

---

## 🔐 安全建议

- ✅ 修改默认 API Key
- ✅ 配置防火墙规则
- ✅ 定期备份数据库
- ✅ 使用 HTTPS（生产环境）
- ✅ 限制访问频率

---

**快速链接**:
- 📖 完整指南: `~/skillmap/MANAGEMENT-GUIDE.md`
- 🌐 网络配置: `~/skillmap/LOCAL-NETWORK-GUIDE.md`
- 🧪 测试指南: `~/skillmap/TESTING.md`
