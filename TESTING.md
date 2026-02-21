# SkillMap - 快速测试指南

## 🎯 测试目标

测试完整的上传→审查→下载流程。

## 📋 前置条件

1. **安装 Rust**
   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   ```

2. **克隆/进入项目**
   ```bash
   cd ~/skillmap
   ```

## 🚀 测试步骤

### 步骤 1: 启动服务端

**方式 A：使用脚本**
```bash
./start-server.sh
```

**方式 B：手动启动**
```bash
cd server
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

**保持服务端运行！** 打开新的终端窗口继续下一步。

---

### 步骤 2: 编译并运行客户端

在新终端中：

```bash
cd ~/skillmap/client
cargo run
```

首次运行会提示配置：
```
🚀 SkillMap - AI 技能共享平台

📡 请输入服务器地址: [默认: http://localhost:8080]
🔑 请输入 API Key: [默认: test-key-123]
```

直接按回车使用默认值。

---

### 步骤 3: 上传测试技能

客户端启动后，选择操作：

```
请选择操作:
  ▲ 上传技能
  ▼ 下载技能
  ▼ 退出
```

选择 **"上传技能"**：

```
技能名称: django-rest-api

技能目录路径: ~/skillmap/test-skill/django-rest-api
```

确认信息：
```
📋 技能信息:
   名称: django-rest-api
   分类: programming / python
   作者: SkillMap Team
   版本: 1.0.0
   描述: Django REST Framework 快速开发技能

确认上传?
  ▲ 是
  ▼ 否
```

选择 **"是"** 确认上传。

上传成功后会显示：
```
✅ 上传成功!
   技能 ID: 1
   状态: 待审核
   自动审查得分: 85/100
   安全等级: Safe

   优化建议:
     • 建议添加使用示例

⏳ 请耐心等待管理员审核通过...
```

---

### 步骤 4: 检查服务端日志

回到服务端终端，你应该能看到上传的日志：

```
POST /api/v1/skills/upload - 200 OK
```

---

### 步骤 5: 审批技能（手动）

由于我们还没有实现管理员界面，直接通过 SQLite 命令行审批：

```bash
cd ~/skillmap/server/data
sqlite3 skillmap.db

# 更新技能状态为已批准
UPDATE skills SET review_status = 'approved' WHERE name = 'django-rest-api';

# 退出
.quit
```

---

### 步骤 6: 下载技能

回到客户端终端，选择 **"下载技能"**：

```
请选择操作:
  ▼ 上传技能
  ▲ 下载技能
  ▼ 退出
```

```
正在获取技能分类...

选择分类:
  01 - programming
```

选择 **programming**：

```
选择子分类:
  01 - python
```

选择 **python**：

```
选择技能:
  01 - django-rest-api
```

选择 **django-rest-api**：

```
正在下载: django-rest-api
  ✅ SKILL.md
✅ 安装成功!
📂 安装路径: ~/.claude/skills/programming/python/django-rest-api
```

---

### 步骤 7: 验证下载

检查技能是否成功安装：

```bash
ls -la ~/.claude/skills/programming/python/django-rest-api/
cat ~/.claude/skills/programming/python/django-rest-api/SKILL.md
```

---

## 🧪 使用 curl 测试 API

### 1. 上传技能

```bash
curl -X POST http://localhost:8080/api/v1/skills/upload \
  -H "X-API-Key: test-key-123" \
  -F "skill_name=test-skill" \
  -F "category=programming" \
  -F "subcategory=python" \
  -F "author=Test User" \
  -F "version=1.0.0" \
  -F "description=测试技能" \
  -F "content=$(cat ~/skillmap/test-skill/django-rest-api/SKILL.md)"
```

### 2. 搜索技能

```bash
curl "http://localhost:8080/api/v1/skills/search?q=django"
```

### 3. 获取分类

```bash
curl http://localhost:8080/api/v1/categories
```

### 4. 下载技能

```bash
curl -X GET http://localhost:8080/api/v1/skills/django-rest-api/download \
  -H "X-API-Key: test-key-123"
```

---

## 🐛 故障排查

### 服务端无法启动

**问题**: 端口 8080 被占用

**解决**:
```bash
# 查找占用进程
lsof -i :8080

# 杀死进程
kill -9 <PID>

# 或修改端口
export PORT=8081
```

### 客户端无法连接

**问题**: 连接被拒绝

**解决**:
1. 确认服务端正在运行
2. 检查配置文件 `~/.skillmap.toml` 中的 `server_url`

### 上传失败

**问题**: 技能未通过审查

**解决**:
- 检查 SKILL.md 格式是否正确
- 确保包含必需字段：name, description, version
- 避免包含危险代码（eval, exec 等）

### 下载失败

**问题**: 技能未找到

**解决**:
```bash
# 检查技能状态
sqlite3 server/data/skillmap.db "SELECT name, review_status FROM skills;"

# 如果是 pending 状态，手动批准：
sqlite3 server/data/skillmap.db "UPDATE skills SET review_status = 'approved';"
```

---

## 📝 测试检查清单

- [ ] 服务端成功启动
- [ ] 客户端成功连接
- [ ] 成功上传技能
- [ ] 自动审查通过（得分 >= 60）
- [ ] 手动审批技能
- [ ] 成功下载技能
- [ ] 技能文件正确安装到 ~/.claude/skills/

---

## 🎉 下一步

测试成功后，你可以：

1. **部署到新电脑**
   - 复制整个 `~/skillmap` 目录
   - 在新电脑上安装 Rust
   - 运行服务端和客户端

2. **创建更多技能**
   - 使用 `test-skill/django-rest-api` 作为模板
   - 创建自己的技能包

3. **实现管理员界面**
   - 添加 Web UI 审批技能
   - 查看技能统计

4. **优化用户体验**
   - 添加技能搜索功能
   - 实现技能评分系统

---

**祝测试顺利！** 🚀
