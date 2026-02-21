# 📋 SkillMap 完整使用指南

## 目录
1. [局域网部署](#1-局域网部署)
2. [服务器端管理](#2-服务器端管理)
3. [批量上传和筛选](#3-批量上传和筛选)

---

## 1. 局域网部署

### 服务器配置

服务器已配置为监听所有网络接口 (`0.0.0.0:8080`)，支持局域网访问。

#### 查看服务器 IP

```bash
ifconfig | grep "inet " | grep -v 127.0.0.1
# 示例输出: 192.168.5.33
```

#### 启动服务器

```bash
cd ~/skillmap/server
./target/debug/skillmap-server

# 或后台运行
nohup ./target/debug/skillmap-server > /tmp/skillmap-server.log 2>&1 &
```

#### 验证服务器运行

```bash
# 本地测试
curl http://localhost:8080/api/v1/categories

# 局域网测试（在服务器上）
curl http://192.168.5.33:8080/api/v1/categories
```

---

### 客户端配置（其他电脑）

#### 步骤 1: 安装客户端

```bash
# 从服务器复制客户端代码
scp -r user@192.168.5.33:~/skillmap/client ~/skillmap/

# 编译
cd ~/skillmap/client
cargo build --release
```

#### 步骤 2: 配置连接

**方法 A: 交互式配置**

```bash
./target/release/skillmap

# 提示时输入:
# 📡 服务器地址: http://192.168.5.33:8080
# 🔑 API Key: test-key-123
```

**方法 B: 手动编辑配置**

编辑 `~/.skillmap.toml`:

```toml
server_url = "http://192.168.5.33:8080"
api_key = "test-key-123"
skills_dir = "/Users/yourname/.claude/skills"
```

#### 步骤 3: 测试连接

```bash
./target/release/skillmap

# 选择"下载技能"
# 应该能看到服务器上的技能
```

---

## 2. 服务器端管理

### 管理工具使用

#### 启动管理界面

```bash
~/skillmap/admin-tools.sh
```

#### 可用功能

1. **查看所有技能** - 列出所有技能及其状态
2. **查看待审核技能** - 只显示待审核的技能
3. **审批技能** - 手动审批一个技能
4. **拒绝技能** - 拒绝一个技能
5. **查看技能详情** - 查看技能完整信息
6. **查看审批日志** - 查看所有审批记录
7. **查看统计信息** - 查看服务器统计数据
8. **删除技能** - 删除一个技能

#### 快速审批单个技能

```bash
sqlite3 ~/skillmap/server/data/skillmap.db \
  "UPDATE skills SET review_status = 'approved' WHERE name = '技能名称';"
```

#### 查看待审批技能

```bash
sqlite3 ~/skillmap/server/data/skillmap.db \
  "SELECT id, name, author, review_score FROM skills WHERE review_status = 'pending';"
```

---

### 实时监控

#### 启动上传监控

```bash
~/skillmap/monitor-uploads.sh
```

这个脚本会：
- 每 5 秒检查一次新上传
- 发现新技能时显示通知
- 可选：播放提示音

#### 后台运行监控

```bash
nohup ~/skillmap/monitor-uploads.sh > /tmp/skillmap-monitor.log 2>&1 &
```

#### 停止监控

```bash
pkill -f monitor-uploads
```

---

## 3. 批量上传和筛选

### 批量上传 Skills

#### 基本用法

```bash
~/skillmap/batch-upload.sh
```

这会：
- 扫描 `~/.claude/skills/` 目录
- 上传所有 `SKILL.md` 文件
- 显示上传进度
- 统计上传结果

#### 自定义上传目录

```bash
SKILLS_DIR=/path/to/skills ~/skillmap/batch-upload.sh
```

#### 自定义服务器地址

```bash
SERVER_URL=http://192.168.5.33:8080 ~/skillmap/batch-upload.sh
```

#### 批量上传示例

```bash
# 上传整个 skills 文件夹
cd ~/skillmap
./batch-upload.sh

# 只上传特定分类
SKILLS_DIR=~/.claude/skills/00-通用工作流 ./batch-upload.sh
```

---

### 自动筛选和审批

#### 运行自动筛选

```bash
~/skillmap/auto-review.sh
```

#### 筛选规则

| 分数范围 | 安全等级 | 处理方式 |
|---------|---------|---------|
| >= 90 | Safe | 🟢 自动审批 |
| 60-89 | Safe/Warning | 🟡 人工审核 |
| <= 59 | Any | 🔴 自动拒绝 |
| Any | Dangerous | 🔴 自动拒绝 |

#### 筛选流程

1. 读取所有待审批技能
2. 根据分数和安全等级自动分类
3. 高分技能自动审批
4. 低分技能自动拒绝
5. 中等技能标记为需要人工审核

#### 自定义筛选规则

编辑 `auto-review.sh` 中的变量：

```bash
AUTO_APPROVE_SCORE=90      # 修改自动审批分数线
AUTO_REJECT_SCORE=59        # 修改自动拒绝分数线
```

---

## 工作流程示例

### 场景 1: 新用户上传技能

**客户端**:
```bash
# 用户 A 上传技能
cd ~/skillmap/client
./target/release/skillmap
# 选择"上传技能"
```

**服务器端**:
```bash
# 管理员收到通知（通过监控脚本）
~/skillmap/monitor-uploads.sh

# 管理员审批
~/skillmap/admin-tools.sh
# 选择"审批技能"，输入技能 ID
```

**其他客户端**:
```bash
# 用户 B 下载技能
./target/release/skillmap
# 选择"下载技能"
# 找到并下载新审批的技能
```

---

### 场景 2: 批量迁移旧 Skills

**步骤 1**: 备份现有 skills
```bash
tar -czf ~/skills-backup-$(date +%Y%m%d).tar.gz ~/.claude/skills/
```

**步骤 2**: 批量上传
```bash
~/skillmap/batch-upload.sh
```

**步骤 3**: 自动筛选
```bash
~/skillmap/auto-review.sh
```

**步骤 4**: 人工审核剩余技能
```bash
~/skillmap/admin-tools.sh
# 选择"查看待审核技能"
# 逐个审批
```

---

### 场景 3: 定期维护

**每日检查**:
```bash
# 运行监控
~/skillmap/monitor-uploads.sh

# 查看统计
~/skillmap/admin-tools.sh
# 选择"查看统计信息"
```

**每周清理**:
```bash
# 查看低分技能
sqlite3 ~/skillmap/server/data/skillmap.db \
  "SELECT name, review_score, review_status FROM skills WHERE review_score < 60;"

# 删除不需要的技能
~/skillmap/admin-tools.sh
# 选择"删除技能"
```

---

## 故障排查

### 客户端无法连接

1. **检查服务器运行**
   ```bash
   ps aux | grep skillmap-server
   ```

2. **检查端口监听**
   ```bash
   netstat -an | grep 8080
   ```

3. **测试网络连通**
   ```bash
   ping 192.168.5.33
   nc -zv 192.168.5.33 8080
   ```

4. **检查防火墙**
   ```bash
   # macOS
   sudo /usr/libexec/ApplicationFirewall/socketfilterfw --list

   # Linux
   sudo ufw status
   ```

### 上传失败

1. **检查 API Key**
   ```bash
   cat ~/.skillmap.toml | grep api_key
   ```

2. **查看服务器日志**
   ```bash
   tail -f /tmp/skillmap-server.log
   ```

3. **测试 API**
   ```bash
   curl -X POST http://localhost:8080/api/v1/skills/upload \
     -H "X-API-Key: test-key-123" \
     -F "skill_name=test" \
     -F "category=test" \
     -F "subcategory=test" \
     -F "content=test"
   ```

---

## 安全建议

### 1. 修改默认 API Key

```bash
# 生成新密钥
openssl rand -hex 32

# 更新客户端配置
vim ~/.skillmap.toml
```

### 2. 限制访问频率

在服务器端添加速率限制（需要开发）

### 3. 启用 HTTPS

生产环境建议使用 HTTPS（需要开发）

### 4. 定期备份

```bash
# 备份数据库
cp ~/skillmap/server/data/skillmap.db \
   ~/backups/skillmap-$(date +%Y%m%d).db

# 备份技能文件
tar -czf ~/backups/skills-$(date +%Y%m%d).tar.gz \
   ~/skillmap/server/data/skills/
```

---

## 总结

**已创建的工具**:

| 工具 | 功能 | 使用场景 |
|------|------|---------|
| `admin-tools.sh` | 服务器管理 | 日常管理、审批技能 |
| `monitor-uploads.sh` | 实时监控 | 监控新上传 |
| `batch-upload.sh` | 批量上传 | 迁移旧 skills |
| `auto-review.sh` | 自动筛选 | 快速处理大量技能 |

**推荐工作流**:

1. 服务器启动 `monitor-uploads.sh` 监控
2. 用户上传技能（单个或批量）
3. 管理员收到通知
4. 运行 `auto-review.sh` 自动筛选
5. 使用 `admin-tools.sh` 人工审核剩余技能
6. 其他用户下载已批准的技能

---

**服务器地址**: http://192.168.5.33:8080
**请根据实际网络环境修改 IP 地址**
