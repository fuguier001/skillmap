# SkillMap 部署指南

## 📦 准备部署包

将以下目录打包用于新电脑部署：

```bash
cd ~
tar -czf skillmap-deploy.tar.gz skillmap/
```

部署包包含：
- `server/` - 服务端 Rust 代码
- `client/` - 客户端 Rust 代码
- `docs/` - 完整文档
- `TESTING.md` - 测试指南
- `README.md` - 项目说明

## 🚀 新电脑部署步骤

### 1. 传输部署包

```bash
# 方式 A: scp (通过网络)
scp skillmap-deploy.tar.gz user@new-computer:~/

# 方式 B: U盘
# 复制 skillmap-deploy.tar.gz 到 U盘
```

### 2. 在新电脑上解压

```bash
cd ~
tar -xzf skillmap-deploy.tar.gz
cd skillmap
```

### 3. 安装 Rust

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source ~/.cargo/env
```

### 4. 编译服务端

```bash
cd server
cargo build --release
```

编译完成后，二进制文件在：
- `target/release/skillmap-server`

### 5. 编译客户端

```bash
cd ../client
cargo build --release
```

编译完成后，二进制文件在：
- `target/release/skillmap`

### 6. 运行

**启动服务端**：
```bash
cd ~/skillmap/server
./target/release/skillmap-server
```

**启动客户端**：
```bash
cd ~/skillmap/client
./target/release/skillmap
```

## 🔧 配置为系统服务（可选）

### Linux (systemd)

创建 `/etc/systemd/system/skillmap-server.service`:

```ini
[Unit]
Description=SkillMap Server
After=network.target

[Service]
Type=simple
User=your-username
WorkingDirectory=/home/your-username/skillmap/server
ExecStart=/home/your-username/skillmap/server/target/release/skillmap-server
Restart=on-failure

[Install]
WantedBy=multi-user.target
```

启用服务：
```bash
sudo systemctl enable skillmap-server
sudo systemctl start skillmap-server
```

### macOS (launchd)

创建 `~/Library/LaunchAgents/com.skillmap.server.plist`:

```xml
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>Label</key>
    <string>com.skillmap.server</string>
    <key>ProgramArguments</key>
    <array>
        <string>/Users/your-username/skillmap/server/target/release/skillmap-server</string>
    </array>
    <key>RunAtLoad</key>
    <true/>
    <key>KeepAlive</key>
    <true/>
    <key>WorkingDirectory</key>
    <string>/Users/your-username/skillmap/server</string>
</dict>
</plist>
```

加载服务：
```bash
launchctl load ~/Library/LaunchAgents/com.skillmap.server.plist
launchctl start com.skillmap.server
```

## 🌐 公网部署

### 使用 ngrok 测试

```bash
# 安装 ngrok
brew install ngrok

# 启动隧道
ngrok http 8080
```

会得到一个公网 URL，如：`https://abc123.ngrok.io`

在客户端配置中使用这个 URL：
```toml
server_url = "https://abc123.ngrok.io"
```

### 部署到云服务器

1. **购买云服务器**（阿里云、腾讯云等）
2. **安装 Rust**
3. **上传并编译代码**
4. **配置防火墙**（开放 8080 端口）
5. **使用域名**（可选）

## 📊 监控和日志

### 查看服务端日志

```bash
# 如果使用 systemd
journalctl -u skillmap-server -f

# 如果使用 launchd
log stream --predicate 'process == "skillmap-server"'

# 或者直接运行查看 stdout
./target/release/skillmap-server
```

### 日志级别

修改 `server/src/main.rs`:
```rust
tracing_subscriber::fmt()
    .with_max_level(tracing::Level::DEBUG)  // 改为 DEBUG
    .init();
```

## 🔒 安全建议

1. **使用真实 API Key**
   - 生成随机 API Key
   - 在生产环境验证

2. **启用 HTTPS**
   - 使用 Nginx 反向代理
   - 配置 SSL 证书

3. **限流**
   - 添加速率限制
   - 防止滥用

4. **备份**
   ```bash
   # 备份数据库
   cp server/data/skillmap.db server/data/skillmap.db.bak

   # 备份技能文件
   tar -czf skills-backup.tar.gz server/data/skills/
   ```

## 🆘 常见问题

### Q: 编译时间太长？

A: 使用预编译的二进制文件：
```bash
# 在开发机上交叉编译
rustup target add x86_64-unknown-linux-musl
cargo build --release --target x86_64-unknown-linux-musl
```

### Q: 内存不足？

A: 减少 Cargo 并发编译：
```bash
export CARGO_BUILD_JOBS=2
cargo build --release
```

### Q: 端口被占用？

A: 修改端口：
```bash
export PORT=9090
./target/release/skillmap-server
```

---

**部署愉快！** 🎉
