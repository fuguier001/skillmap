use regex::Regex;
use crate::models::{AutoReviewResult, SecurityLevel};

/// 安全审查服务
pub struct SecurityService;

impl SecurityService {
    /// 执行自动审查
    pub fn review_skill(content: &str) -> AutoReviewResult {
        let mut issues = Vec::new();
        let mut suggestions = Vec::new();
        let mut score = 100;

        // 1. 危险模式检测（40分权重）
        let dangerous_score = Self::check_dangerous_patterns(content, &mut issues);
        score -= 40 - dangerous_score;

        // 2. 警告模式检测（20分权重）
        let warning_score = Self::check_warning_patterns(content, &mut issues);
        score -= 20 - warning_score;

        // 3. 格式合规性检查（15分）
        let format_score = Self::check_format_compliance(content, &mut suggestions);
        score -= 15 - format_score;

        // 4. 文档完整性检查（15分）
        let doc_score = Self::check_documentation(content, &mut suggestions);
        score -= 15 - doc_score;

        // 5. 代码质量检查（10分）
        let quality_score = Self::check_code_quality(content, &mut suggestions);
        score -= 10 - quality_score;

        // 确保分数在 0-100 范围内
        score = score.max(0).min(100);

        // 确定安全等级
        let security_level = if issues.iter().any(|i| i.contains("高危")) {
            SecurityLevel::Dangerous
        } else if !issues.is_empty() {
            SecurityLevel::Warning
        } else {
            SecurityLevel::Safe
        };

        AutoReviewResult {
            score,
            issues,
            suggestions,
            security_level,
        }
    }

    /// 检查危险模式
    fn check_dangerous_patterns(content: &str, issues: &mut Vec<String>) -> i32 {
        let dangerous_patterns = [
            (r"eval\s*\(", "动态代码执行 - eval()"),
            (r"exec\s*\(", "动态代码执行 - exec()"),
            (r"__import__\s*\(", "动态导入 - __import__()"),
            (r"compile\s*\(", "代码编译 - compile()"),
            (r"subprocess\.Popen", "进程操作 - subprocess.Popen"),
            (r"os\.system", "系统命令 - os.system()"),
            (r"requests\.\w+\s*\(", "网络请求 - requests"),
            (r"urllib\.\w+\s*\(", "网络请求 - urllib"),
            (r#"open\s*\([^)]*["']w"#, "文件写入模式"),
        ];

        let mut found = Vec::new();
        for (pattern, desc) in &dangerous_patterns {
            if let Ok(re) = Regex::new(pattern) {
                if re.is_match(content) {
                    found.push(format!("⚠️ 高危: {}", desc));
                }
            }
        }

        if !found.is_empty() {
            issues.extend(found);
            return 0;  // 发现高危模式，得 0 分
        }

        40  // 无高危模式，满分
    }

    /// 检查警告模式
    fn check_warning_patterns(content: &str, issues: &mut Vec<String>) -> i32 {
        let warning_patterns = [
            (r"import\s+subprocess", "导入了 subprocess 模块"),
            (r"import\s+os", "导入了 os 模块"),
            (r"from\s+os\s+import", "从 os 导入内容"),
            (r"Bash\s*\(", "使用了 Bash 工具"),
        ];

        let mut found = Vec::new();
        for (pattern, desc) in &warning_patterns {
            if let Ok(re) = Regex::new(pattern) {
                if re.is_match(content) {
                    found.push(format!("⚡ 警告: {}", desc));
                }
            }
        }

        if !found.is_empty() {
            issues.extend(found);
            return 10;  // 发现警告模式，部分得分
        }

        20  // 无警告模式，满分
    }

    /// 检查格式合规性
    fn check_format_compliance(content: &str, suggestions: &mut Vec<String>) -> i32 {
        let mut score = 15;

        // 检查是否有 frontmatter
        if !content.starts_with("---") {
            suggestions.push("❌ 缺少 YAML frontmatter".to_string());
            score -= 5;
        }

        // 检查必需字段
        let required_fields = ["name:", "description:", "version:"];
        for field in &required_fields {
            if !content.contains(field) {
                suggestions.push(format!("❌ 缺少必需字段: {}", field.trim_end_matches(':')));
                score -= 3;
            }
        }

        // 检查分类字段
        if !content.contains("category:") {
            suggestions.push("💡 建议添加 category 字段以便于分类".to_string());
            score -= 2;
        }

        score.max(0)
    }

    /// 检查文档完整性
    fn check_documentation(content: &str, suggestions: &mut Vec<String>) -> i32 {
        let mut score = 15;

        // 检查是否有概述
        if !content.contains("##") && !content.to_lowercase().contains("overview") {
            suggestions.push("💡 建议添加概述章节".to_string());
            score -= 3;
        }

        // 检查是否有使用示例
        if !content.contains("```") && !content.to_lowercase().contains("example") {
            suggestions.push("💡 建议添加使用示例".to_string());
            score -= 5;
        }

        // 检查是否有安装说明
        if !content.to_lowercase().contains("安装") && !content.to_lowercase().contains("install") {
            suggestions.push("💡 建议添加安装说明".to_string());
            score -= 3;
        }

        score.max(0)
    }

    /// 检查代码质量
    fn check_code_quality(content: &str, suggestions: &mut Vec<String>) -> i32 {
        let mut score = 10;

        // 检查是否有重复内容
        let lines: Vec<&str> = content.lines().collect();
        let unique_lines: std::collections::HashSet<_> = lines.iter().collect();
        if unique_lines.len() < lines.len() * 3 / 4 {
            suggestions.push("💡 检测到较多重复内容，建议精简".to_string());
            score -= 2;
        }

        // 检查内容长度
        if content.len() < 500 {
            suggestions.push("💡 内容较少，建议补充更多细节".to_string());
            score -= 3;
        }

        score.max(0)
    }

    /// 检查文件路径安全性
    pub fn validate_file_path(path: &str) -> Result<(), String> {
        // 防止路径遍历攻击
        if path.contains("..") {
            return Err("路径不能包含 ..".to_string());
        }

        // 防止绝对路径
        if path.starts_with('/') || path.starts_with('~') {
            return Err("不能使用绝对路径".to_string());
        }

        // 检查非法字符
        let illegal_chars = ['\0', '\n', '\r', '\t'];
        for c in illegal_chars {
            if path.contains(c) {
                return Err(format!("路径包含非法字符: {:?}", c));
            }
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dangerous_patterns() {
        let content = r#"
        eval("print('hello')")
        "#;
        let result = SecurityService::review_skill(content);
        assert!(result.issues.iter().any(|i| i.contains("eval")));
        assert_eq!(result.security_level, SecurityLevel::Dangerous);
    }

    #[test]
    fn test_safe_content() {
        let content = r#"
        ---
        name: test-skill
        description: A test skill
        version: 1.0.0
        ---

        # Test Skill

        This is a safe skill.
        "#;
        let result = SecurityService::review_skill(content);
        assert!(result.score > 70);
        assert_eq!(result.security_level, SecurityLevel::Safe);
    }
}
