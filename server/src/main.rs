use axum::{
    routing::{get, post},
    Router,
};
use std::net::SocketAddr;
use std::path::PathBuf;
use tower_http::cors::{Any, CorsLayer};
use tower_http::trace::TraceLayer;

mod models;
mod routes;
mod services;

use routes::{upload_skill, search_skills, download_skill, get_categories, AppState};
use services::StorageService;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // 初始化日志
    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::INFO)
        .init();

    tracing::info!("🚀 启动 SkillMap 服务器...");

    // 初始化数据库
    let database_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| {
            let cwd = std::env::current_dir().unwrap();
            format!("{}/data/skillmap.db", cwd.display())
        });

    tracing::info!("📦 数据库: {}", database_url);

    // 确保数据目录存在
    std::fs::create_dir_all("data")?;

    let db = sqlx::SqlitePool::connect(&database_url).await?;

    // 运行迁移（创建表）
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS skills (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            name TEXT UNIQUE NOT NULL,
            category TEXT NOT NULL,
            subcategory TEXT NOT NULL,
            author TEXT NOT NULL,
            version TEXT NOT NULL,
            review_status TEXT NOT NULL DEFAULT 'pending',
            review_score INTEGER DEFAULT 0,
            security_level TEXT NOT NULL DEFAULT 'unknown',
            description TEXT,
            license TEXT,
            created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
            updated_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
            approved_at TEXT,
            approved_by TEXT,
            downloads INTEGER DEFAULT 0,
            rating REAL DEFAULT 0.0,
            file_path TEXT NOT NULL,
            depends_on TEXT,
            conflicts_with TEXT
        )
        "#,
    )
    .execute(&db)
    .await?;

    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS review_logs (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            skill_id INTEGER NOT NULL,
            skill_version TEXT NOT NULL,
            auto_review_score INTEGER,
            auto_review_issues TEXT,
            auto_review_suggestions TEXT,
            reviewer TEXT,
            manual_review_status TEXT,
            manual_review_comment TEXT,
            reviewed_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
            FOREIGN KEY (skill_id) REFERENCES skills(id)
        )
        "#,
    )
    .execute(&db)
    .await?;

    // 初始化存储服务
    let skills_dir = std::env::var("SKILLS_DIR")
        .unwrap_or_else(|_| "data/skills".to_string());
    let storage = StorageService::new(PathBuf::from(skills_dir))?;

    // 创建应用状态
    let state = AppState {
        db,
        storage,
    };

    // 构建路由
    let app = Router::new()
        // 技能相关 API
        .route("/api/v1/skills/upload", post(upload_skill))
        .route("/api/v1/skills/search", get(search_skills))
        .route("/api/v1/skills/:name/download", get(download_skill))
        .route("/api/v1/categories", get(get_categories))
        // CORS
        .layer(CorsLayer::new().allow_origin(Any).allow_methods(Any).allow_headers(Any))
        .layer(TraceLayer::new_for_http())
        .with_state(state);

    // 启动服务器（监听所有网络接口，支持局域网访问）
    let addr = SocketAddr::from(([0, 0, 0, 0], 8080));
    tracing::info!("✅ 服务器已启动: http://0.0.0.0:{}", addr.port());
    tracing::info!("🌐 局域网访问地址: http://192.168.x.x:{}", addr.port());
    tracing::info!("📚 API 端点:");
    tracing::info!("   POST /api/v1/skills/upload");
    tracing::info!("   GET  /api/v1/skills/search");
    tracing::info!("   GET  /api/v1/skills/:name/download");
    tracing::info!("   GET  /api/v1/categories");

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}
