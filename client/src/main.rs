use inquire::{Select, Text};
use anyhow::Result;
use std::path::PathBuf;

mod api;
mod config;

use api::SkillMapClient;
use config::Config;

#[tokio::main]
async fn main() -> Result<()> {
    println!("🚀 SkillMap - AI 技能共享平台");
    println!();

    // 加载或创建配置
    let config_path = dirs::home_dir()
        .expect("无法获取主目录")
        .join(".skillmap.toml");

    let config = if config_path.exists() {
        Config::load(&config_path)?
    } else {
        // 首次运行，创建配置
        let server_url = Text::new("📡 请输入服务器地址:")
            .with_default("http://localhost:8080")
            .prompt()?;

        let api_key = Text::new("🔑 请输入 API Key:")
            .with_default("test-key-123")
            .prompt()?;

        let config = Config {
            server_url,
            api_key,
            skills_dir: dirs::home_dir()
                .unwrap()
                .join(".claude")
                .join("skills"),
        };

        config.save(&config_path)?;
        println!("✅ 配置已保存到: {}", config_path.display());
        config
    };

    // 创建客户端
    let client = SkillMapClient::new(config.server_url.clone(), config.api_key.clone());

    println!("✅ 已连接到服务器: {}", config.server_url);
    println!();

    loop {
        // 显示主菜单
        let options = vec!["上传技能", "下载技能", "退出"];
        let action = Select::new("请选择操作:", options).prompt()?;

        match action {
            "上传技能" => {
                if let Err(e) = upload_skill(&client, &config.skills_dir).await {
                    eprintln!("❌ 上传失败: {}", e);
                }
            }
            "下载技能" => {
                if let Err(e) = download_skill(&client, &config.skills_dir).await {
                    eprintln!("❌ 下载失败: {}", e);
                }
            }
            "退出" => {
                println!("👋 再见！");
                break;
            }
            _ => {}
        }

        println!();
    }

    Ok(())
}

async fn upload_skill(client: &SkillMapClient, skills_dir: &PathBuf) -> Result<()> {
    println!();
    println!("📤 上传技能");
    println!("-------------");

    // 输入技能名称
    let skill_name = Text::new("技能名称:")
        .prompt()?;

    // 输入技能路径
    let skill_path_str = Text::new("技能目录路径 (如: ~/.claude/skills/programming/python/my-skill):")
        .prompt()?;

    let skill_path = shellexpand::tilde(&skill_path_str).into_owned();
    let skill_path = PathBuf::from(skill_path);

    // 验证路径
    if !skill_path.exists() {
        return Err(anyhow::anyhow!("路径不存在: {}", skill_path.display()));
    }

    let skill_file = skill_path.join("SKILL.md");
    if !skill_file.exists() {
        return Err(anyhow::anyhow!("SKILL.md 文件不存在"));
    }

    // 读取技能内容
    let content = std::fs::read_to_string(&skill_file)?;

    // 解析 frontmatter
    let (category, subcategory, author, version, description) = parse_skill_metadata(&content)?;

    println!();
    println!("📋 技能信息:");
    println!("   名称: {}", skill_name);
    println!("   分类: {} / {}", category, subcategory);
    println!("   作者: {}", author);
    println!("   版本: {}", version);
    println!("   描述: {}", description);
    println!();

    let confirm = Select::new("确认上传?", vec!["是", "否"]).prompt()?;
    if confirm != "是" {
        println!("❌ 已取消");
        return Ok(());
    }

    println!("正在上传...");

    let result = client
        .upload_skill(
            &skill_name,
            &category,
            &subcategory,
            &author,
            &version,
            &description,
            None,
            &content,
        )
        .await?;

    if !result.success {
        println!("❌ 上传失败: 审查未通过");
        println!("   得分: {}", result.auto_review.score);
        println!("   问题:");
        for issue in &result.auto_review.issues {
            println!("     • {}", issue);
        }
        return Ok(());
    }

    println!("✅ 上传成功!");
    println!("   技能 ID: {}", result.skill_id);
    println!("   状态: 待审核");
    println!("   自动审查得分: {}/100", result.auto_review.score);
    println!("   安全等级: {:?}", result.auto_review.security_level);

    if !result.auto_review.suggestions.is_empty() {
        println!("   优化建议:");
        for suggestion in &result.auto_review.suggestions {
            println!("     • {}", suggestion);
        }
    }

    println!();
    println!("⏳ 请耐心等待管理员审核通过...");

    Ok(())
}

async fn download_skill(client: &SkillMapClient, skills_dir: &PathBuf) -> Result<()> {
    println!();
    println!("📥 下载技能");
    println!("-------------");

    // 获取分类列表
    println!("正在获取技能分类...");
    let categories = client.get_categories().await?;

    // 显示一级分类
    let category_options: Vec<String> = categories
        .iter()
        .map(|c| format!("{} - {}", c.code, c.name))
        .collect();

    let selected = Select::new("选择分类 (或输入技能名称搜索):", category_options)
        .prompt()?;

    // 提取 code
    let code = selected.split(" - ").next().unwrap();

    // 找到对应的分类
    let category = categories.iter().find(|c| &c.code == &code.to_string());

    if let Some(cat) = category {
        if let Some(children) = &cat.children {
            // 显示子分类
            let sub_options: Vec<String> = children
                .iter()
                .map(|s| format!("{} - {}", s.code, s.name))
                .collect();

            let sub_selected = Select::new("选择子分类:", sub_options).prompt()?;
            let sub_code = sub_selected.split(" - ").next().unwrap();

            let subcategory = children.iter().find(|s| &s.code == &sub_code.to_string());

            if let Some(sub) = subcategory {
                if let Some(skills) = &sub.children {
                    // 显示技能列表
                    let skill_options: Vec<String> = skills
                        .iter()
                        .map(|s| format!("{} - {}", s.code, s.name))
                        .collect();

                    let skill_selected = Select::new("选择技能:", skill_options).prompt()?;
                    let skill_code = skill_selected.split(" - ").next().unwrap();

                    let skill = skills.iter().find(|s| &s.code == &skill_code.to_string()).unwrap();

                    // 下载技能
                    download_skill_by_name(client, skills_dir, &skill.name).await?;
                }
            }
        }
    }

    Ok(())
}

async fn download_skill_by_name(
    client: &SkillMapClient,
    skills_dir: &PathBuf,
    skill_name: &str,
) -> Result<()> {
    println!("正在下载: {}", skill_name);

    let result = client.download_skill(skill_name).await?;

    if !result.success {
        return Err(anyhow::anyhow!("下载失败"));
    }

    // 创建目标目录
    let target_dir = skills_dir.join(&result.skill.install_path).join(skill_name);
    std::fs::create_dir_all(&target_dir)?;

    // 写入文件
    for (filename, content) in &result.skill.files {
        let file_path = target_dir.join(filename);
        std::fs::write(&file_path, content)?;
        println!("  ✅ {}", filename);
    }

    println!("✅ 安装成功!");
    println!("📂 安装路径: {}", target_dir.display());

    Ok(())
}

fn parse_skill_metadata(content: &str) -> Result<(String, String, String, String, String)> {
    // 简单解析 frontmatter
    let mut category = "未分类".to_string();
    let mut subcategory = "其他".to_string();
    let mut author = "未知".to_string();
    let mut version = "1.0.0".to_string();
    let mut description = "无描述".to_string();

    for line in content.lines() {
        if line.starts_with("category:") {
            category = line["category:".len()..].trim().to_string();
        } else if line.starts_with("subcategory:") {
            subcategory = line["subcategory:".len()..].trim().to_string();
        } else if line.starts_with("author:") {
            author = line["author:".len()..].trim().to_string();
        } else if line.starts_with("version:") {
            version = line["version:".len()..].trim().to_string();
        } else if line.starts_with("description:") {
            description = line["description:".len()..].trim().to_string();
        }
    }

    Ok((category, subcategory, author, version, description))
}
