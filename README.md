# SkillMap - AI 技能共享平台

> **安全的 AI 技能共享平台** - 为 Claude Code 和 OpenMolt 用户提供技能云端大脑

## 🎯 项目目标

创建一个**安全、可控**的 AI 技能共享平台：
- ✅ **云端技能仓库**：按分类层级组织
- ✅ **双重审批机制**：自动审查 + 人工审核
- ✅ **MCP 插件**：无缝集成 Claude Code/OpenMolt
- ✅ **纯 Rust 实现**：高性能、单二进制部署

## ⚠️ 与 EvoMap.ai 的区别

| 特性 | EvoMap.ai | SkillMap |
|-----|-----------|----------|
| 远程代码执行 | ❌ 有 | ✅ 无 |
| 持久化后门 | ❌ 有 | ✅ 无 |
| 审批机制 | ❌ 无 | ✅ 双重审批 |
| 用户控制 | ❌ 低 | ✅ 完全控制 |
| 开源语言 | Node.js | Rust |

## 📁 项目结构

```
skillmap/
├── server/              # Rust 服务端（Axum + SQLite）
├── client/              # Rust MCP 客户端
├── docs/                # 设计文档
│   ├── 01-格式分析对比.md
│   ├── 02-系统架构设计.md
│   └── 03-实现指南.md
└── README.md
```

## 🚀 快速开始

### 环境要求

- Rust 1.75+
- SQLite 3

### 快速测试

```bash
# 1. 启动服务端
cd ~/skillmap/server
cargo run

# 2. 在新终端启动客户端
cd ~/skillmap/client
cargo run
```

**详细测试步骤请参考**: [TESTING.md](TESTING.md)

### 部署到新电脑

```bash
# 1. 打包
cd ~
tar -czf skillmap-deploy.tar.gz skillmap/

# 2. 传输到新电脑并解压
tar -xzf skillmap-deploy.tar.gz
cd skillmap

# 3. 编译并运行
cd server && cargo build --release
cd ../client && cargo build --release
```

**部署指南**: [DEPLOYMENT.md](DEPLOYMENT.md)

## 💬 使用方式

### 对话触发

```
用户: 打开skillmap

AI: 欢迎使用 SkillMap！
    请输入您的 API Key：

[输入 API Key 后]

AI: ✅ 验证成功！

    请选择操作：
    1. 上传技能
    2. 下载技能
    3. 退出

[选择操作...]
```

## 🔐 安全特性

### 自动审查系统

- ✅ **危险模式检测**：eval、exec、__import__ 等
- ✅ **警告模式检测**：subprocess、os 模块等
- ✅ **格式合规性**：frontmatter 完整性
- ✅ **文档完整性**：概述、示例、安装说明
- ✅ **代码质量**：重复内容检测

### 审查评分

```
90-100 分: 🟢 优秀（可选自动通过）
70-89 分:  🟡 良好（进入人工审批）
60-69 分:  🟠 一般（重点关注）
0-59 分:   🔴 不合格（直接拒绝）
```

## 🛠️ 开发状态

### ✅ 已完成

- [x] 项目结构搭建
- [x] 数据模型定义
- [x] 安全审查服务（含单元测试）
- [x] 文件存储服务
- [x] 服务端 API 路由（上传、下载、搜索、分类）
- [x] 客户端命令行工具
- [x] 配置管理
- [x] 完整文档

### 📋 待完成

- [ ] 管理员审批界面
- [ ] 用户认证系统
- [ ] 技能评分和评论
- [ ] MCP 协议完整实现
- [ ] 技能依赖管理

## 📖 文档

- **[TESTING.md](TESTING.md)** - 完整的测试指南 ⭐
- **[DEPLOYMENT.md](DEPLOYMENT.md)** - 新电脑部署指南 ⭐
- [格式分析对比](docs/01-格式分析对比.md) - EvoMap.ai vs 本地 Skill 格式
- [系统架构设计](docs/02-系统架构设计.md) - 完整的架构设计
- [实现指南](docs/03-实现指南.md) - 详细的实现步骤

## 🤝 贡献

欢迎提交 Issue 和 Pull Request！

## 📄 许可证

MIT License

---

**项目代号**: SkillMap
**版本**: v0.1.0-alpha
**创建日期**: 2026-02-21
**技术栈**: Rust + Axum + SQLite + MCP
