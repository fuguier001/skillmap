use std::path::PathBuf;
use std::fs;
use anyhow::{Result, Context};

/// 文件存储服务
#[derive(Clone)]
pub struct StorageService {
    base_dir: PathBuf,
}

impl StorageService {
    pub fn new(base_dir: PathBuf) -> Result<Self> {
        // 确保基础目录存在
        fs::create_dir_all(&base_dir)
            .context("无法创建存储目录")?;
        Ok(Self { base_dir })
    }

    /// 保存技能文件
    pub fn save_skill(
        &self,
        category: &str,
        subcategory: &str,
        skill_name: &str,
        content: &str,
    ) -> Result<PathBuf> {
        // 构建路径: base_dir/category/subcategory/skill_name/SKILL.md
        let skill_dir = self.base_dir
            .join(category)
            .join(subcategory)
            .join(skill_name);

        // 创建目录
        fs::create_dir_all(&skill_dir)
            .context("无法创建技能目录")?;

        // 写入 SKILL.md
        let skill_file = skill_dir.join("SKILL.md");
        fs::write(&skill_file, content)
            .context("无法写入技能文件")?;

        Ok(skill_file)
    }

    /// 读取技能文件
    pub fn read_skill(
        &self,
        category: &str,
        subcategory: &str,
        skill_name: &str,
    ) -> Result<String> {
        let skill_file = self.base_dir
            .join(category)
            .join(subcategory)
            .join(skill_name)
            .join("SKILL.md");

        fs::read_to_string(&skill_file)
            .context("无法读取技能文件")
    }

    /// 删除技能文件
    pub fn delete_skill(
        &self,
        category: &str,
        subcategory: &str,
        skill_name: &str,
    ) -> Result<()> {
        let skill_dir = self.base_dir
            .join(category)
            .join(subcategory)
            .join(skill_name);

        fs::remove_dir_all(&skill_dir)
            .context("无法删除技能目录")?;

        Ok(())
    }

    /// 获取技能相对路径
    pub fn get_skill_path(&self, category: &str, subcategory: &str, skill_name: &str) -> String {
        format!("{}/{}/{}/SKILL.md", category, subcategory, skill_name)
    }

    /// 列出所有分类
    pub fn list_categories(&self) -> Result<Vec<String>> {
        let mut categories = Vec::new();

        let entries = fs::read_dir(&self.base_dir)
            .context("无法读取存储目录")?;

        for entry in entries {
            let entry = entry?;
            if entry.path().is_dir() {
                if let Some(name) = entry.file_name().to_str() {
                    categories.push(name.to_string());
                }
            }
        }

        categories.sort();
        Ok(categories)
    }

    /// 列出指定分类下的子分类
    pub fn list_subcategories(&self, category: &str) -> Result<Vec<String>> {
        let category_dir = self.base_dir.join(category);
        let mut subcategories = Vec::new();

        if let Ok(entries) = fs::read_dir(&category_dir) {
            for entry in entries {
                let entry = entry?;
                if entry.path().is_dir() {
                    if let Some(name) = entry.file_name().to_str() {
                        subcategories.push(name.to_string());
                    }
                }
            }
        }

        subcategories.sort();
        Ok(subcategories)
    }

    /// 列出指定子分类下的所有技能
    pub fn list_skills(&self, category: &str, subcategory: &str) -> Result<Vec<String>> {
        let subcategory_dir = self.base_dir.join(category).join(subcategory);
        let mut skills = Vec::new();

        if let Ok(entries) = fs::read_dir(&subcategory_dir) {
            for entry in entries {
                let entry = entry?;
                if entry.path().is_dir() {
                    if let Some(name) = entry.file_name().to_str() {
                        // 检查是否存在 SKILL.md
                        let skill_file = entry.path().join("SKILL.md");
                        if skill_file.exists() {
                            skills.push(name.to_string());
                        }
                    }
                }
            }
        }

        skills.sort();
        Ok(skills)
    }

    /// 打包技能目录（用于下载）
    pub fn pack_skill(
        &self,
        category: &str,
        subcategory: &str,
        skill_name: &str,
    ) -> Result<std::collections::HashMap<String, String>> {
        let skill_dir = self.base_dir.join(category).join(subcategory).join(skill_name);
        let mut files = std::collections::HashMap::new();

        // 读取 SKILL.md
        let skill_file = skill_dir.join("SKILL.md");
        if skill_file.exists() {
            let content = fs::read_to_string(&skill_file)?;
            files.insert("SKILL.md".to_string(), content);
        }

        // 读取 README.md（如果存在）
        let readme_file = skill_dir.join("README.md");
        if readme_file.exists() {
            let content = fs::read_to_string(&readme_file)?;
            files.insert("README.md".to_string(), content);
        }

        // TODO: 打包 references/ 和 examples/ 目录

        Ok(files)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn test_save_and_read_skill() {
        let temp_dir = TempDir::new().unwrap();
        let storage = StorageService::new(temp_dir.path().to_path_buf()).unwrap();

        let category = "programming";
        let subcategory = "python";
        let skill_name = "django-rest-api";
        let content = r#"---
name: django-rest-api
version: 1.0.0
---

# Django REST API
"#;

        // 保存技能
        let path = storage.save_skill(category, subcategory, skill_name, content).unwrap();
        assert!(path.exists());

        // 读取技能
        let read_content = storage.read_skill(category, subcategory, skill_name).unwrap();
        assert_eq!(read_content, content);
    }

    #[test]
    fn test_list_categories() {
        let temp_dir = TempDir::new().unwrap();
        let storage = StorageService::new(temp_dir.path().to_path_buf()).unwrap();

        // 创建一些分类
        storage.save_skill("programming", "python", "skill1", "content1").unwrap();
        storage.save_skill("ops", "docker", "skill2", "content2").unwrap();

        let categories = storage.list_categories().unwrap();
        assert_eq!(categories.len(), 2);
        assert!(categories.contains(&"programming".to_string()));
        assert!(categories.contains(&"ops".to_string()));
    }
}
