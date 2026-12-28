use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Profile {
    pub id: String,
    pub username: String,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub threads_biography: Option<String>,
    #[serde(default)]
    pub threads_profile_picture_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Post {
    pub id: String,
    #[serde(default)]
    pub text: Option<String>,
    #[serde(default)]
    pub timestamp: Option<String>,
    #[serde(default)]
    pub shortcode: Option<String>,
    #[serde(default)]
    pub permalink: Option<String>,
    #[serde(default)]
    pub media_type: Option<String>,
    #[serde(default)]
    pub media_url: Option<String>,
    #[serde(default)]
    pub children: Option<PostChildren>,
    #[serde(default)]
    pub is_quote_post: Option<PostQuote>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PostChildren {
    pub data: Vec<Post>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PostQuote {
    pub id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PostsResponse {
    pub data: Vec<Post>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Reply {
    pub id: String,
    #[serde(default)]
    pub text: Option<String>,
    #[serde(default)]
    pub timestamp: Option<String>,
    #[serde(default)]
    pub username: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RepliesResponse {
    pub data: Vec<Reply>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InsightsResponse {
    pub data: Vec<MediaInsight>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MediaInsight {
    pub name: String,
    pub values: Vec<InsightValue>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InsightValue {
    pub value: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContainerResponse {
    pub id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PublishResponse {
    pub id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokenResponse {
    #[serde(default)]
    pub access_token: Option<String>,
    #[serde(default)]
    pub refresh_token: Option<String>,
    pub token_type: Option<String>,
    pub expires_in: Option<u64>,
    #[serde(default)]
    pub user_id: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetaApiError {
    pub message: String,
    #[serde(rename = "type")]
    pub error_type: Option<String>,
    pub code: u32,
    #[serde(default)]
    pub error_subcode: Option<u32>,
    #[serde(default)]
    pub fbtrace_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetaErrorResponse {
    pub error: MetaApiError,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DebugTokenResponse {
    pub data: DebugTokenData,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DebugTokenData {
    pub scopes: Vec<String>,
    #[serde(default)]
    pub expires_at: Option<u64>,
    pub is_valid: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_meta_error_response_full() {
        let json = r#"{"error":{"message":"Object does not exist","type":"OAuthException","code":100,"error_subcode":33,"fbtrace_id":"ABC123"}}"#;
        let resp: MetaErrorResponse = serde_json::from_str(json).unwrap();
        assert_eq!(resp.error.message, "Object does not exist");
        assert_eq!(resp.error.error_type.as_deref(), Some("OAuthException"));
        assert_eq!(resp.error.code, 100);
        assert_eq!(resp.error.error_subcode, Some(33));
        assert_eq!(resp.error.fbtrace_id.as_deref(), Some("ABC123"));
    }

    #[test]
    fn test_meta_error_response_minimal() {
        let json = r#"{"error":{"message":"Some error","code":190}}"#;
        let resp: MetaErrorResponse = serde_json::from_str(json).unwrap();
        assert_eq!(resp.error.message, "Some error");
        assert_eq!(resp.error.code, 190);
        assert!(resp.error.error_subcode.is_none());
        assert!(resp.error.fbtrace_id.is_none());
    }
}
