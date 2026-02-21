use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};

/// 技能状态
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "review_status", rename_all = "lowercase")]
pub enum ReviewStatus {
    Pending,
    Approved,
    Rejected,
}

/// 安全等级
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "security_level", rename_all = "lowercase")]
pub enum SecurityLevel {
    Safe,
    Warning,
    Dangerous,
}

/// 技能实体
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Skill {
    pub id: i64,
    pub name: String,
    pub category: String,
    pub subcategory: String,  // 二级分类
    pub author: String,
    pub version: String,

    // 审核状态
    pub review_status: ReviewStatus,
    pub review_score: i32,
    pub security_level: SecurityLevel,

    // 元数据
    pub description: String,
    pub license: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub approved_at: Option<DateTime<Utc>>,
    pub approved_by: Option<String>,

    // 统计
    pub downloads: i64,
    pub rating: f64,

    // 文件路径
    pub file_path: String,

    // 依赖（JSON 字符串）
    pub depends_on: Option<String>,
    pub conflicts_with: Option<String>,
}

/// 创建技能请求
#[derive(Debug, Deserialize)]
pub struct CreateSkillRequest {
    pub name: String,
    pub category: String,
    pub subcategory: String,
    pub author: String,
    pub version: String,
    pub description: String,
    pub license: Option<String>,
    pub content: String,  // SKILL.md 内容
}

/// 自动审查结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AutoReviewResult {
    pub score: i32,
    pub issues: Vec<String>,
    pub suggestions: Vec<String>,
    pub security_level: SecurityLevel,
}

/// 上传响应
#[derive(Debug, Serialize)]
pub struct UploadResponse {
    pub success: bool,
    pub skill_id: i64,
    pub review_status: ReviewStatus,
    pub auto_review: AutoReviewResult,
}

/// 技能搜索响应
#[derive(Debug, Serialize)]
pub struct SkillSearchResponse {
    pub total: i64,
    pub skills: Vec<SkillSummary>,
}

/// 技能摘要
#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct SkillSummary {
    pub id: i64,
    pub name: String,
    pub category: String,
    pub subcategory: String,
    pub description: String,
    pub version: String,
    pub author: String,
    pub downloads: i64,
    pub rating: f64,
    pub review_score: i32,
}

/// 技能树节点
#[derive(Debug, Clone, Serialize)]
pub struct SkillTreeNode {
    pub code: String,      // 例如 "01-02-01"
    pub name: String,      // 例如 "Django 开发"
    pub path: String,      // 例如 "programming.python.django"
    pub r#type: String,    // "category" 或 "skill"
    pub has_children: bool,
}

/// 技能下载响应
#[derive(Debug, Serialize)]
pub struct DownloadResponse {
    pub success: bool,
    pub skill: SkillDetail,
}

/// 技能详情
#[derive(Debug, Serialize)]
pub struct SkillDetail {
    pub files: std::collections::HashMap<String, String>,
    pub install_path: String,
}

/// 审批记录
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct ReviewLog {
    pub id: i64,
    pub skill_id: i64,
    pub skill_version: String,

    // 自动审查
    pub auto_review_score: Option<i32>,
    pub auto_review_issues: Option<String>,
    pub auto_review_suggestions: Option<String>,

    // 人工审查
    pub reviewer: Option<String>,
    pub manual_review_status: Option<ReviewStatus>,
    pub manual_review_comment: Option<String>,

    pub reviewed_at: DateTime<Utc>,
}

/// 审批请求
#[derive(Debug, Deserialize)]
pub struct ReviewRequest {
    pub action: String,  // "approve" or "reject"
    pub comment: Option<String>,
}
