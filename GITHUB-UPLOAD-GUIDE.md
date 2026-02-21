# 📤 SkillMap GitHub 上传指南

## 当前状态

✅ Git 仓库已初始化
✅ 所有文件已提交到本地仓库
✅ 共 38 个文件，6723 行代码

## 🔗 方法 1: 使用 GitHub CLI（推荐）

```bash
cd ~/skillmap

# 创建仓库（使用 SSH）
gh repo create skillmap --public --description "SkillMap - 安全的 AI 技能共享平台" --source=. --remote=origin --push

# 或使用 HTTPS
gh repo create skillmap --public --description "SkillMap - 安全的 AI 技能共享平台" --source=. --remote=origin --push
```

**如果网络连接失败**，请尝试：
- 检查网络连接
- 配置代理（如需要）
- 使用 SSH 方式（推荐）

---

## 🔗 方法 2: 手动创建（网络问题时使用）

### 步骤 1: 在 GitHub 上创建仓库

1. 访问: https://github.com/new
2. 仓库名称: `skillmap`
3. 描述: `SkillMap - 安全的 AI 技能共享平台`
4. 选择: Public 或 Private
5. **不要**勾选 "Add a README file"
6. 点击 "Create repository"

### 步骤 2: 推送到 GitHub

```bash
cd ~/skillmap

# 添加远程仓库（使用 HTTPS）
git remote add origin https://github.com/fuguier001/skillmap.git

# 或使用 SSH（推荐）
git remote add origin git@github.com:fuguier001/skillmap.git

# 推送到 GitHub
git push -u origin master

# 或推送到 main 分支
git branch -M main
git push -u origin main
```

---

## 🔗 方法 3: 使用 GitHub 网页上传

### 步骤 1: 创建仓库

在 GitHub 创建空仓库（如方法 2 步骤 1）

### 步骤 2: 上传文件

```bash
# 1. 打包项目
cd ~
tar -czf skillmap-upload.tar.gz skillmap/

# 2. 在 GitHub 网页界面：
#    - 点击 "uploading an existing file"
#    - 拖拽 skillmap-upload.tar.gz 上传
#    - 提交
```

**注意**: 此方法不会保留 Git 历史

---

## 📋 提交信息

仓库创建后，建议更新描述：

```
SkillMap - AI 技能共享平台

安全的 AI 技能共享平台，为 Claude Code 和 OpenMolt 用户提供技能云端大脑。

核心特性：
- 纯 Rust 实现（Axum + SQLite）
- 安全审查系统（自动评分 0-100）
- 双重审批机制（自动 + 人工）
- 局域网支持
- 批量上传和筛选

技术栈：Rust, Axum, SQLite, MCP
```

---

## 🏷️ 建议的 Topics

在 GitHub 仓库设置中添加：
- `rust`
- `axum`
- `sqlite`
- `mcp`
- `ai`
- `skills`
- `claude-code`
- `openmolt`
- `sharing-platform`

---

## ✅ 验证上传成功

上传完成后，检查：

1. 仓库地址: https://github.com/fuguier001/skillmap
2. 文件列表应包含：
   - server/
   - client/
   - docs/
   - *.sh 脚本
   - *.md 文档

3. README.md 应在首页显示

---

## 🔄 后续更新

```bash
# 修改文件后
git add .
git commit -m "更新描述"
git push
```

---

## 💡 提示

1. **推荐使用 SSH**: 更安全，不需要每次输入密码
2. **配置 GitHub CLI**: `gh auth login`
3. **配置 Git 用户信息**:
   ```bash
   git config --global user.name "Your Name"
   git config --global user.email "your.email@example.com"
   ```

---

**当前仓库状态**: ✅ 已准备好上传

**本地提交**: 6ebf057 - Initial commit: SkillMap - AI 技能共享平台
