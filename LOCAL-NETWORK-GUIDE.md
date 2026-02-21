# 🌐 局域网部署指南

## 服务器端配置

### 当前状态

服务器已配置为监听所有网络接口 (`0.0.0.0:8080`)，支持局域网访问。

```bash
# 查看本机 IP 地址
ifconfig | grep "inet " | grep -v 127.0.0.1

# 示例输出: 192.168.5.33
```

### 防火墙配置（重要）

确保端口 8080 允许局域网访问：

```bash
# macOS
sudo /usr/libexec/ApplicationFirewall/socketfilterfw --add /path/to/skillmap-server
sudo /usr/libexec/ApplicationFirewall/socketfilterfw --unblockapp /path/to/skillmap-server

# Linux (UFW)
sudo ufw allow 8080/tcp

# Linux (firewalld)
sudo firewall-cmd --add-port=8080/tcp --permanent
sudo firewall-cmd --reload
```

---

## 客户端配置

### 在其他电脑上连接

#### 步骤 1: 复制客户端代码

```bash
# 从服务器复制到客户端
scp -r user@192.168.5.33:~/skillmap/client ~/skillmap/

# 或使用 git
git clone <your-repo-url> skillmap
cd skillmap/client
```

#### 步骤 2: 编译客户端

```bash
cd ~/skillmap/client
cargo build --release
```

#### 步骤 3: 配置连接

首次运行时会提示配置：

```bash
./target/release/skillmap

# 提示:
# 📡 请输入服务器地址: [默认: http://localhost:8080]
# 👈 输入: http://192.168.5.33:8080
#
# 🔑 请输入 API Key: [默认: test-key-123]
# 👈 直接回车使用默认值
```

#### 步骤 4: 手动配置文件（可选）

直接编辑配置文件 `~/.skillmap.toml`：

```toml
server_url = "http://192.168.5.33:8080"
api_key = "test-key-123"
skills_dir = "/Users/yourname/.claude/skills"
```

---

## 测试连接

### 在客户端测试

```bash
# 测试 API 连接
curl http://192.168.5.33:8080/api/v1/categories

# 应该返回分类树 JSON
```

### 使用客户端

```bash
cd ~/skillmap/client
./target/release/skillmap

# 选择"下载技能"
# 应该能看到服务器上的技能列表
```

---

## 常见问题

### Q1: 客户端无法连接到服务器

**检查清单**:

```bash
# 1. 服务器是否运行？
ps aux | grep skillmap-server

# 2. 端口是否监听？
netstat -an | grep 8080
# 或
lsof -i :8080

# 3. 防火墙是否阻止？
# 查看防火墙状态

# 4. 网络是否连通？
ping 192.168.5.33

# 5. 端口是否可达？
nc -zv 192.168.5.33 8080
# 或
telnet 192.168.5.33 8080
```

### Q2: 如何查看服务器 IP

```bash
# macOS/Linux
ifconfig | grep "inet " | grep -v 127.0.0.1

# 或查看特定网卡
ifconfig en0 | grep "inet "

# Windows
ipconfig
```

### Q3: 局域网 IP 变化怎么办

**方案 1: 使用静态 IP**

在路由器配置中为服务器设置静态 IP（推荐）

**方案 2: 使用 mDNS/零配置网络**

未来可以实现 `.local` 域名访问（如 `skillmap.local`）

**方案 3: 手动更新配置**

IP 变化后，客户端重新配置即可

---

## 安全建议

### 1. 修改默认 API Key

```bash
# 在服务器端生成新的 API Key
openssl rand -hex 16

# 修改客户端配置文件中的 api_key
```

### 2. 限制访问源

如果只在内网使用，可以通过路由器 ACL 限制访问

### 3. 启用 HTTPS（生产环境）

目前使用 HTTP，生产环境建议使用 HTTPS：

```rust
// 需要配置 SSL 证书
// 使用 axum-server 搭配 rustls
```

---

## 端口说明

| 端口 | 协议 | 用途 |
|------|------|------|
| 8080 | HTTP | API 服务 |
| 可选 | HTTPS | API 服务（生产环境） |

---

**服务器地址**: http://192.168.5.33:8080
**请根据实际网络环境修改 IP 地址**
