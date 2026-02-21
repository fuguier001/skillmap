use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::{IntoResponse, Json},
    extract::Multipart,
};
use serde::{Deserialize, Serialize};
use crate::models::*;
use crate::services::SecurityService;
use sqlx::SqlitePool;
use crate::services::StorageService;

// 复制定义 AppState（避免循环导入）
#[derive(Clone)]
pub struct AppState {
    pub db: SqlitePool,
    pub storage: StorageService,
}

/// 上传技能
pub async fn upload_skill(
    State(state): State<AppState>,
    mut multipart: Multipart,
) -> Result<Json<UploadResponse>, ApiError> {
    let db = state.db;
    let storage = state.storage;
    let mut skill_name = None;
    let mut category = None;
    let mut subcategory = None;
    let mut author = None;
    let mut version = None;
    let mut description = None;
    let mut license = None;
    let mut content = None;

    // 解析 multipart 表单
    while let Some(field) = multipart.next_field().await.unwrap() {
        let name = field.name().unwrap().to_string();

        match name.as_str() {
            "skill_name" => {
                skill_name = Some(field.text().await.unwrap());
            }
            "category" => {
                category = Some(field.text().await.unwrap());
            }
            "subcategory" => {
                subcategory = Some(field.text().await.unwrap());
            }
            "author" => {
                author = Some(field.text().await.unwrap());
            }
            "version" => {
                version = Some(field.text().await.unwrap());
            }
            "description" => {
                description = Some(field.text().await.unwrap());
            }
            "license" => {
                license = Some(field.text().await.ok());
            }
            "content" => {
                content = Some(field.text().await.unwrap());
            }
            _ => {}
        }
    }

    // 验证必填字段
    let skill_name = skill_name.ok_or(ApiError::MissingField("skill_name"))?;
    let category = category.ok_or(ApiError::MissingField("category"))?;
    let subcategory = subcategory.ok_or(ApiError::MissingField("subcategory"))?;
    let author = author.ok_or(ApiError::MissingField("author"))?;
    let version = version.ok_or(ApiError::MissingField("version"))?;
    let description = description.ok_or(ApiError::MissingField("description"))?;
    let content = content.ok_or(ApiError::MissingField("content"))?;

    // 自动审查
    let auto_review = SecurityService::review_skill(&content);

    // 如果审查得分过低，直接拒绝
    if auto_review.score < 60 {
        return Ok(Json(UploadResponse {
            success: false,
            skill_id: 0,
            review_status: ReviewStatus::Rejected,
            auto_review,
        }));
    }

    // 保存文件
    let file_path = storage
        .save_skill(&category, &subcategory, &skill_name, &content)
        .map_err(|e| ApiError::StorageError(e.to_string()))?;

    let file_path_str = file_path.to_string_lossy().to_string();

    // 保存到数据库
    let result = sqlx::query(
        r#"
        INSERT INTO skills (
            name, category, subcategory, author, version,
            description, license, file_path, review_score, security_level
        )
        VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
        "#,
    )
    .bind(&skill_name)
    .bind(&category)
    .bind(&subcategory)
    .bind(&author)
    .bind(&version)
    .bind(&description)
    .bind(&license)
    .bind(&file_path_str)
    .bind(auto_review.score)
    .bind(format!("{:?}", auto_review.security_level).to_lowercase())
    .execute(&db)
    .await
    .map_err(|e| ApiError::DatabaseError(e.to_string()))?;

    let skill_id = result.last_insert_rowid();

    // 记录审查日志
    let issues_json = serde_json::to_string(&auto_review.issues).unwrap();
    let suggestions_json = serde_json::to_string(&auto_review.suggestions).unwrap();

    sqlx::query(
        r#"
        INSERT INTO review_logs (
            skill_id, skill_version, auto_review_score,
            auto_review_issues, auto_review_suggestions
        )
        VALUES (?, ?, ?, ?, ?)
        "#,
    )
    .bind(skill_id)
    .bind(&version)
    .bind(auto_review.score)
    .bind(&issues_json)
    .bind(&suggestions_json)
    .execute(&db)
    .await
    .map_err(|e| ApiError::DatabaseError(e.to_string()))?;

    Ok(Json(UploadResponse {
        success: true,
        skill_id,
        review_status: ReviewStatus::Pending,
        auto_review,
    }))
}

/// 搜索技能
#[derive(Deserialize)]
pub struct SearchParams {
    q: Option<String>,
    category: Option<String>,
    status: Option<String>,
    limit: Option<i64>,
    offset: Option<i64>,
}

pub async fn search_skills(
    State(state): State<AppState>,
    Query(params): Query<SearchParams>,
) -> Result<Json<SkillSearchResponse>, ApiError> {
    let db = state.db;
    let limit = params.limit.unwrap_or(20);
    let offset = params.offset.unwrap_or(0);

    let mut sql = "SELECT id, name, category, subcategory, description, version, author, downloads, rating, review_score FROM skills WHERE review_status = 'approved'".to_string();
    let mut count_sql = "SELECT COUNT(*) FROM skills WHERE review_status = 'approved'".to_string();

    if let Some(q) = &params.q {
        let pattern = format!("%{}%", q);
        sql.push_str(&format!(" AND (name LIKE ? OR description LIKE ?)"));
        count_sql.push_str(&format!(" AND (name LIKE '{}' OR description LIKE '{}')", pattern, pattern));
    }

    if let Some(cat) = &params.category {
        sql.push_str(&format!(" AND category = ?"));
        count_sql.push_str(&format!(" AND category = '{}'", cat));
    }

    // 获取总数
    let total: i64 = sqlx::query_scalar(&count_sql)
        .fetch_one(&db)
        .await
        .map_err(|e| ApiError::DatabaseError(e.to_string()))?;

    // 获取技能列表
    sql.push_str(&format!(" ORDER BY downloads DESC LIMIT ? OFFSET ?"));

    let skills = match (&params.q, &params.category) {
        (Some(q), Some(cat)) => {
            let pattern = format!("%{}%", q);
            sqlx::query_as::<_, SkillSummary>(&sql)
                .bind(&pattern)
                .bind(&pattern)
                .bind(cat)
                .bind(limit)
                .bind(offset)
                .fetch_all(&db)
                .await
                .map_err(|e| ApiError::DatabaseError(e.to_string()))?
        }
        (Some(q), None) => {
            let pattern = format!("%{}%", q);
            sqlx::query_as::<_, SkillSummary>(&sql)
                .bind(&pattern)
                .bind(&pattern)
                .bind(limit)
                .bind(offset)
                .fetch_all(&db)
                .await
                .map_err(|e| ApiError::DatabaseError(e.to_string()))?
        }
        (None, Some(cat)) => {
            sqlx::query_as::<_, SkillSummary>(&sql)
                .bind(cat)
                .bind(limit)
                .bind(offset)
                .fetch_all(&db)
                .await
                .map_err(|e| ApiError::DatabaseError(e.to_string()))?
        }
        (None, None) => {
            sqlx::query_as::<_, SkillSummary>(&sql)
                .bind(limit)
                .bind(offset)
                .fetch_all(&db)
                .await
                .map_err(|e| ApiError::DatabaseError(e.to_string()))?
        }
    };

    Ok(Json(SkillSearchResponse {
        total,
        skills,
    }))
}

/// 下载技能
pub async fn download_skill(
    State(state): State<AppState>,
    Path(skill_name): Path<String>,
) -> Result<Json<DownloadResponse>, ApiError> {
    let db = state.db;
    let storage = state.storage;
    let skill = sqlx::query_as::<_, Skill>(
        "SELECT * FROM skills WHERE name = ? AND review_status = 'approved'"
    )
    .bind(&skill_name)
    .fetch_optional(&db)
    .await
    .map_err(|e| ApiError::DatabaseError(e.to_string()))?
    .ok_or(ApiError::NotFound("技能不存在".to_string()))?;

    // 增加下载次数
    sqlx::query("UPDATE skills SET downloads = downloads + 1 WHERE id = ?")
        .bind(skill.id)
        .execute(&db)
        .await
        .map_err(|e| ApiError::DatabaseError(e.to_string()))?;

    // 打包技能文件
    let files = storage
        .pack_skill(&skill.category, &skill.subcategory, &skill_name)
        .map_err(|e| ApiError::StorageError(e.to_string()))?;

    let install_path = format!("{}/{}", skill.category, skill.subcategory);

    Ok(Json(DownloadResponse {
        success: true,
        skill: SkillDetail {
            files,
            install_path,
        },
    }))
}

/// 获取技能分类树
pub async fn get_categories(
    State(state): State<AppState>,
) -> Result<Json<Vec<CategoryNode>>, ApiError> {
    let storage = state.storage;

    let categories = storage
        .list_categories()
        .map_err(|e| ApiError::StorageError(e.to_string()))?;

    let mut tree = Vec::new();

    for (idx, category) in categories.iter().enumerate() {
        let code = format!("{:02}", idx + 1);

        let subcategories = storage
            .list_subcategories(category)
            .map_err(|e| ApiError::StorageError(e.to_string()))?;

        let children = if subcategories.is_empty() {
            None
        } else {
            let mut sub_nodes = Vec::new();
            for (sub_idx, sub) in subcategories.iter().enumerate() {
                let sub_code = format!("{}-{:02}", code, sub_idx + 1);

                let skills = storage
                    .list_skills(category, sub)
                    .map_err(|e| ApiError::StorageError(e.to_string()))?;

                let skill_nodes: Vec<CategoryNode> = skills
                    .iter()
                    .enumerate()
                    .map(|(skill_idx, skill)| CategoryNode {
                        code: format!("{}-{:02}", sub_code, skill_idx + 1),
                        name: skill.clone(),
                        path: format!("{}.{}.{}", category, sub, skill),
                        node_type: "skill".to_string(),
                        children: None,
                    })
                    .collect();

                sub_nodes.push(CategoryNode {
                    code: sub_code,
                    name: sub.clone(),
                    path: format!("{}.{}", category, sub),
                    node_type: "subcategory".to_string(),
                    children: if skill_nodes.is_empty() {
                        None
                    } else {
                        Some(skill_nodes)
                    },
                });
            }
            Some(sub_nodes)
        };

        tree.push(CategoryNode {
            code,
            name: category.clone(),
            path: category.clone(),
            node_type: "category".to_string(),
            children,
        });
    }

    Ok(Json(tree))
}

#[derive(Serialize)]
pub struct CategoryNode {
    pub code: String,
    pub name: String,
    pub path: String,
    #[serde(rename = "type")]
    pub node_type: String,
    pub children: Option<Vec<CategoryNode>>,
}

/// API 错误类型
#[derive(Debug)]
pub enum ApiError {
    MissingField(&'static str),
    DatabaseError(String),
    StorageError(String),
    NotFound(String),
}

impl IntoResponse for ApiError {
    fn into_response(self) -> axum::response::Response {
        let (status, message) = match self {
            ApiError::MissingField(field) => (StatusCode::BAD_REQUEST, format!("缺少字段: {}", field)),
            ApiError::DatabaseError(msg) => (StatusCode::INTERNAL_SERVER_ERROR, format!("数据库错误: {}", msg)),
            ApiError::StorageError(msg) => (StatusCode::INTERNAL_SERVER_ERROR, format!("存储错误: {}", msg)),
            ApiError::NotFound(msg) => (StatusCode::NOT_FOUND, msg),
        };

        let body = Json(serde_json::json!({
            "success": false,
            "error": message
        }));

        (status, body).into_response()
    }
}
