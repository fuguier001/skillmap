use reqwest::Client;
use serde::Deserialize;
use std::collections::HashMap;

pub struct SkillMapClient {
    client: Client,
    base_url: String,
    api_key: String,
}

#[derive(Debug, Deserialize)]
pub struct AutoReviewResult {
    pub score: i32,
    pub issues: Vec<String>,
    pub suggestions: Vec<String>,
    pub security_level: String,
}

#[derive(Debug, Deserialize)]
pub struct UploadResponse {
    pub success: bool,
    pub skill_id: i64,
    pub review_status: String,
    pub auto_review: AutoReviewResult,
}

#[derive(Debug, Deserialize)]
pub struct DownloadResponse {
    pub success: bool,
    pub skill: SkillDetail,
}

#[derive(Debug, Deserialize)]
pub struct SkillDetail {
    pub files: HashMap<String, String>,
    pub install_path: String,
}

#[derive(Debug, Deserialize)]
pub struct CategoryNode {
    pub code: String,
    pub name: String,
    pub path: String,
    #[serde(rename = "type")]
    pub node_type: String,
    pub children: Option<Vec<CategoryNode>>,
}

impl SkillMapClient {
    pub fn new(base_url: String, api_key: String) -> Self {
        let client = Client::new();
        Self {
            client,
            base_url,
            api_key,
        }
    }

    pub async fn upload_skill(
        &self,
        skill_name: &str,
        category: &str,
        subcategory: &str,
        author: &str,
        version: &str,
        description: &str,
        license: Option<&str>,
        content: &str,
    ) -> Result<UploadResponse, reqwest::Error> {
        let form = reqwest::multipart::Form::new()
            .text("skill_name", skill_name.to_string())
            .text("category", category.to_string())
            .text("subcategory", subcategory.to_string())
            .text("author", author.to_string())
            .text("version", version.to_string())
            .text("description", description.to_string())
            .text("content", content.to_string());

        let form = if let Some(lic) = license {
            form.text("license", lic.to_string())
        } else {
            form
        };

        let response = self
            .client
            .post(format!("{}/api/v1/skills/upload", self.base_url))
            .header("X-API-Key", &self.api_key)
            .multipart(form)
            .send()
            .await?;

        response.json::<UploadResponse>().await
    }

    pub async fn download_skill(&self, skill_name: &str) -> Result<DownloadResponse, reqwest::Error> {
        let response = self
            .client
            .get(format!(
                "{}/api/v1/skills/{}/download",
                self.base_url, skill_name
            ))
            .header("X-API-Key", &self.api_key)
            .send()
            .await?;

        response.json::<DownloadResponse>().await
    }

    pub async fn get_categories(&self) -> Result<Vec<CategoryNode>, reqwest::Error> {
        let response = self
            .client
            .get(format!("{}/api/v1/categories", self.base_url))
            .header("X-API-Key", &self.api_key)
            .send()
            .await?;

        response.json::<Vec<CategoryNode>>().await
    }

    pub async fn search_skills(
        &self,
        query: Option<&str>,
        category: Option<&str>,
    ) -> Result<serde_json::Value, reqwest::Error> {
        let mut url = format!("{}/api/v1/skills/search?", self.base_url);

        if let Some(q) = query {
            url.push_str(&format!("q={}", urlencode(q)));
        }

        if let Some(cat) = category {
            url.push_str(&format!("&category={}", urlencode(cat)));
        }

        let response = self
            .client
            .get(&url)
            .header("X-API-Key", &self.api_key)
            .send()
            .await?;

        response.json().await
    }
}

fn urlencode(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            'A'..='Z' | 'a'..='z' | '0'..='9' | '-' | '_' | '.' | '~' => c.to_string(),
            _ => format!("%{:02X}", c as u8),
        })
        .collect()
}
