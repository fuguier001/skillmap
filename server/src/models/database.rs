use sqlx::{SqlitePool, Row};
use anyhow::Result;
use crate::models::{Skill, ReviewStatus, SecurityLevel, ReviewLog, SkillSummary};

pub struct Database {
    pool: SqlitePool,
}

impl Database {
    pub async fn new(database_url: &str) -> Result<Self> {
        let pool = SqlitePool::connect(database_url).await?;

        // 初始化数据库表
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
        .execute(&pool)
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
        .execute(&pool)
        .await?;

        // 创建索引
        sqlx::query("CREATE INDEX IF NOT EXISTS idx_category ON skills(category)")
            .execute(&pool)
            .await?;
        sqlx::query("CREATE INDEX IF NOT EXISTS idx_status ON skills(review_status)")
            .execute(&pool)
            .await?;
        sqlx::query("CREATE INDEX IF NOT EXISTS idx_author ON skills(author)")
            .execute(&pool)
            .await?;

        Ok(Self { pool })
    }

    /// 创建技能
    pub async fn create_skill(
        &self,
        name: &str,
        category: &str,
        subcategory: &str,
        author: &str,
        version: &str,
        description: &str,
        license: Option<&str>,
        file_path: &str,
    ) -> Result<i64> {
        let result = sqlx::query(
            r#"
            INSERT INTO skills (
                name, category, subcategory, author, version,
                description, license, file_path
            )
            VALUES (?, ?, ?, ?, ?, ?, ?, ?)
            "#,
        )
        .bind(name)
        .bind(category)
        .bind(subcategory)
        .bind(author)
        .bind(version)
        .bind(description)
        .bind(license)
        .bind(file_path)
        .execute(&self.pool)
        .await?;

        Ok(result.last_insert_rowid())
    }

    /// 根据 ID 获取技能
    pub async fn get_skill_by_id(&self, id: i64) -> Result<Option<Skill>> {
        let skill = sqlx::query_as::<_, Skill>(
            "SELECT * FROM skills WHERE id = ?"
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await?;

        Ok(skill)
    }

    /// 根据名称获取技能
    pub async fn get_skill_by_name(&self, name: &str) -> Result<Option<Skill>> {
        let skill = sqlx::query_as::<_, Skill>(
            "SELECT * FROM skills WHERE name = ?"
        )
        .bind(name)
        .fetch_optional(&self.pool)
        .await?;

        Ok(skill)
    }

    /// 搜索技能
    pub async fn search_skills(
        &self,
        query: Option<&str>,
        category: Option<&str>,
        status: Option<ReviewStatus>,
        limit: i64,
        offset: i64,
    ) -> Result<(Vec<SkillSummary>, i64)> {
        let mut sql = "SELECT id, name, category, subcategory, description, version, author, downloads, rating, review_score FROM skills WHERE 1=1".to_string();
        let mut count_sql = "SELECT COUNT(*) FROM skills WHERE 1=1".to_string();

        if let Some(q) = query {
            let pattern = format!("%{}%", q);
            sql.push_str(&format!(" AND (name LIKE ? OR description LIKE ?)"));
            count_sql.push_str(&format!(" AND (name LIKE '{}' OR description LIKE '{}')", pattern, pattern));
        }

        if let Some(cat) = category {
            sql.push_str(&format!(" AND category = ?"));
            count_sql.push_str(&format!(" AND category = '{}'", cat));
        }

        if let Some(s) = status {
            let status_str = format!("{:?}", s).to_lowercase();
            sql.push_str(&format!(" AND review_status = ?"));
            count_sql.push_str(&format!(" AND review_status = '{}'", status_str));
        }

        // 获取总数
        let total: (i64,) = sqlx::query_as(&count_sql)
            .fetch_one(&self.pool)
            .await?;

        // 获取技能列表
        sql.push_str(&format!(" ORDER BY downloads DESC LIMIT ? OFFSET ?"));

        let skills = if let (Some(q), Some(cat), Some(s)) = (query, category, status) {
            let status_str = format!("{:?}", s).to_lowercase();
            let pattern = format!("%{}%", q);
            sqlx::query_as::<_, SkillSummary>(&sql)
                .bind(&pattern)
                .bind(&pattern)
                .bind(cat)
                .bind(&status_str)
                .bind(limit)
                .bind(offset)
                .fetch_all(&self.pool)
                .await?
        } else {
            sqlx::query_as::<_, SkillSummary>(&sql)
                .bind(limit)
                .bind(offset)
                .fetch_all(&self.pool)
                .await?
        };

        Ok((skills, total.0))
    }

    /// 更新审核状态
    pub async fn update_review_status(
        &self,
        skill_id: i64,
        status: ReviewStatus,
        reviewer: Option<&str>,
    ) -> Result<()> {
        let status_str = format!("{:?}", status).to_lowercase();

        sqlx::query(
            r#"
            UPDATE skills
            SET review_status = ?, approved_by = ?, approved_at = CURRENT_TIMESTAMP
            WHERE id = ?
            "#,
        )
        .bind(&status_str)
        .bind(reviewer)
        .bind(skill_id)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    /// 更新审查得分
    pub async fn update_review_score(
        &self,
        skill_id: i64,
        score: i32,
        security_level: SecurityLevel,
    ) -> Result<()> {
        let level_str = format!("{:?}", security_level).to_lowercase();

        sqlx::query(
            "UPDATE skills SET review_score = ?, security_level = ? WHERE id = ?"
        )
        .bind(score)
        .bind(&level_str)
        .bind(skill_id)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    /// 增加下载次数
    pub async fn increment_downloads(&self, skill_id: i64) -> Result<()> {
        sqlx::query("UPDATE skills SET downloads = downloads + 1 WHERE id = ?")
            .bind(skill_id)
            .execute(&self.pool)
            .await?;

        Ok(())
    }

    /// 创建审查日志
    pub async fn create_review_log(
        &self,
        skill_id: i64,
        skill_version: &str,
        auto_review_score: Option<i32>,
        auto_review_issues: Option<&str>,
        auto_review_suggestions: Option<&str>,
    ) -> Result<i64> {
        let result = sqlx::query(
            r#"
            INSERT INTO review_logs (
                skill_id, skill_version, auto_review_score,
                auto_review_issues, auto_review_suggestions
            )
            VALUES (?, ?, ?, ?, ?)
            "#,
        )
        .bind(skill_id)
        .bind(skill_version)
        .bind(auto_review_score)
        .bind(auto_review_issues)
        .bind(auto_review_suggestions)
        .execute(&self.pool)
        .await?;

        Ok(result.last_insert_rowid())
    }

    /// 获取待审核队列
    pub async fn get_pending_reviews(&self) -> Result<Vec<Skill>> {
        let skills = sqlx::query_as::<_, Skill>(
            "SELECT * FROM skills WHERE review_status = 'pending' ORDER BY created_at ASC"
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(skills)
    }
}
