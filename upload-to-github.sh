#!/bin/bash
# SkillMap GitHub 上传助手

echo "================================"
echo "  SkillMap GitHub 上传助手"
echo "================================"
echo ""

REPO_NAME="skillmap"
USERNAME="fuguier001"
GIT_REMOTE="origin"

echo "当前状态:"
echo "  仓库名称: $REPO_NAME"
echo "  GitHub 用户: $USERNAME"
echo ""

# 检查是否已配置远程仓库
if git remote | grep -q "$GIT_REMOTE"; then
  echo "✅ 远程仓库已配置"
  echo "  远程 URL: $(git remote get-url $GIT_REMOTE)"
  echo ""
  read -p "是否推送到 GitHub? (yes/no): " confirm
  if [ "$confirm" != "yes" ]; then
    echo "❌ 取消上传"
    exit 0
  fi
else
  echo "⚠️  未配置远程仓库"
  echo ""
  echo "请先在 GitHub 上创建仓库:"
  echo "  1. 访问: https://github.com/new"
  echo "  2. 仓库名称: $REPO_NAME"
  echo "  3. 不要勾选任何初始化选项"
  echo "  4. 点击创建"
  echo ""
  read -p "创建完成后，按回车继续..."
  echo ""

  # 添加远程仓库
  echo "选择连接方式:"
  echo "  1. HTTPS (https://github.com/$USERNAME/$REPO_NAME.git)"
  echo "  2. SSH (git@github.com:$USERNAME/$REPO_NAME.git) [推荐]"
  echo ""
  read -p "请选择 (1/2): " choice

  if [ "$choice" = "2" ]; then
    git remote add $GIT_REMOTE "git@github.com:$USERNAME/$REPO_NAME.git"
  else
    git remote add $GIT_REMOTE "https://github.com/$USERNAME/$REPO_NAME.git"
  fi

  echo "✅ 远程仓库已配置"
fi

echo ""
echo "正在推送到 GitHub..."

# 推送到 master
git push -u $GIT_REMOTE master

if [ $? -eq 0 ]; then
  echo ""
  echo "================================"
  echo "  ✅ 上传成功！"
  echo "================================"
  echo ""
  echo "仓库地址:"
  echo "  https://github.com/$USERNAME/$REPO_NAME"
  echo ""
  echo "下一步:"
  echo "  1. 访问上面的地址查看仓库"
  echo "  2. 更新仓库描述（Settings → About）"
  echo "  3. 添加 Topics: rust, ai, skills, mcp"
  echo ""
else
  echo ""
  echo "❌ 推送失败"
  echo ""
  echo "可能的原因:"
  echo "  - 网络连接问题"
  echo "  - GitHub 认证失败"
  echo "  - 仓库不存在"
  echo ""
  echo "解决方法:"
  echo "  1. 检查网络连接"
  echo "  2. 配置 GitHub CLI: gh auth login"
  echo "  3. 确认已在 GitHub 创建仓库"
  echo ""
  echo "详细指南: cat ~/skillmap/GITHUB-UPLOAD-GUIDE.md"
fi
