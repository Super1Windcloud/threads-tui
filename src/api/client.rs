use crate::api::types::*;
use crate::error::{AppError, Result};
use reqwest::Client;

const BASE_URL: &str = "https://graph.threads.net/v1.0";

/// Map Meta API error codes to user-friendly messages.
fn meta_error_user_message(code: u32, subcode: Option<u32>, message: &str) -> String {
    match (code, subcode) {
        (100, Some(33)) | (100, Some(0)) => {
            format!(
                "Post not found or your token lacks permission. Run `threads-cli auth status` to check your token. (Meta: {})",
                message
            )
        }
        (190, _) => {
            "Token expired. Run `threads-cli auth login` to re-authenticate.".to_string()
        }
        (4, _) => {
            "API rate limit exceeded. Wait and try again.".to_string()
        }
        _ => message.to_string(),
    }
}

#[derive(Debug, Clone)]
pub struct ThreadsClient {
    client: Client,
    access_token: String,
}

impl ThreadsClient {
    pub fn new(access_token: &str) -> Self {
        Self {
            client: Client::new(),
            access_token: access_token.to_string(),
        }
    }

    async fn api_error(resp: reqwest::Response) -> AppError {
        let status = resp.status();
        let body = resp.text().await.unwrap_or_default();

        if let Ok(meta_err) = serde_json::from_str::<MetaErrorResponse>(&body) {
            let user_message = meta_error_user_message(
                meta_err.error.code,
                meta_err.error.error_subcode,
                &meta_err.error.message,
            );
            return AppError::MetaApi {
                code: meta_err.error.code,
                subcode: meta_err.error.error_subcode,
                message: meta_err.error.message,
                user_message,
            };
        }

        AppError::Api {
            message: format!("{}: {}", status, body),
        }
    }

    pub async fn get_profile(&self, _user_id: &str) -> Result<Profile> {
        let url = format!(
            "{}/me?fields=id,username,threads_profile_picture_url,threads_biography&access_token={}",
            BASE_URL, self.access_token
        );
        let resp = self.client.get(&url).send().await?;
        if !resp.status().is_success() {
            return Err(Self::api_error(resp).await);
        }
        let profile: Profile = resp.json().await?;
        Ok(profile)
    }

    pub async fn get_posts(&self, user_id: &str, limit: u32) -> Result<PostsResponse> {
        let url = format!(
            "{}/{}/threads?fields=id,text,timestamp,shortcode,permalink,media_type,media_url&limit={}&access_token={}",
            BASE_URL, user_id, limit, self.access_token
        );
        let resp = self.client.get(&url).send().await?;
        if !resp.status().is_success() {
            return Err(Self::api_error(resp).await);
        }
        let posts: PostsResponse = resp.json().await?;
        Ok(posts)
    }

    pub async fn get_post(&self, media_id: &str) -> Result<Post> {
        let url = format!(
            "{}/{}?fields=id,text,timestamp,shortcode,permalink,media_type,media_url&access_token={}",
            BASE_URL, media_id, self.access_token
        );
        let resp = self.client.get(&url).send().await?;
        if !resp.status().is_success() {
            return Err(Self::api_error(resp).await);
        }
        let post: Post = resp.json().await?;
        Ok(post)
    }

    pub async fn get_insights(&self, media_id: &str) -> Result<InsightsResponse> {
        let url = format!(
            "{}/{}/insights?metric=views,likes,replies,reposts,quotes&access_token={}",
            BASE_URL, media_id, self.access_token
        );
        let resp = self.client.get(&url).send().await?;
        if !resp.status().is_success() {
            return Err(Self::api_error(resp).await);
        }
        let insights: InsightsResponse = resp.json().await?;
        Ok(insights)
    }

    pub async fn get_replies(&self, media_id: &str, limit: u32) -> Result<RepliesResponse> {
        let url = format!(
            "{}/{}/replies?fields=id,text,timestamp,username&limit={}&access_token={}",
            BASE_URL, media_id, limit, self.access_token
        );
        let resp = self.client.get(&url).send().await?;
        if !resp.status().is_success() {
            return Err(Self::api_error(resp).await);
        }
        let replies: RepliesResponse = resp.json().await?;
        Ok(replies)
    }

    pub async fn create_container(
        &self,
        user_id: &str,
        media_type: &str,
        text: &str,
        image_url: Option<&str>,
        reply_to_id: Option<&str>,
    ) -> Result<ContainerResponse> {
        let url = format!("{}/{}/threads?access_token={}", BASE_URL, user_id, self.access_token);
        let mut params: Vec<(&str, String)> = vec![
            ("media_type", media_type.to_string()),
        ];
        if !text.is_empty() {
            params.push(("text", text.to_string()));
        }
        if let Some(url) = image_url {
            params.push(("image_url", url.to_string()));
        }
        if let Some(id) = reply_to_id {
            params.push(("reply_to_id", id.to_string()));
        }

        let resp = self.client.post(&url)
            .form(&params)
            .send()
            .await?;
        if !resp.status().is_success() {
            return Err(Self::api_error(resp).await);
        }
        let container: ContainerResponse = resp.json().await?;
        Ok(container)
    }

    pub async fn publish_container(&self, user_id: &str, creation_id: &str) -> Result<PublishResponse> {
        let url = format!("{}/{}/threads_publish?access_token={}", BASE_URL, user_id, self.access_token);
        let params = [("creation_id", creation_id.to_string())];
        let resp = self.client.post(&url)
            .form(&params)
            .send()
            .await?;
        if !resp.status().is_success() {
            return Err(Self::api_error(resp).await);
        }
        let published: PublishResponse = resp.json().await?;
        Ok(published)
    }

    pub async fn publish_post(
        &self,
        user_id: &str,
        text: &str,
        image_url: Option<&str>,
        reply_to_id: Option<&str>,
    ) -> Result<PublishResponse> {
        let media_type = if image_url.is_some() { "IMAGE" } else { "TEXT" };
        let container = self.create_container(user_id, media_type, text, image_url, reply_to_id).await?;
        tokio::time::sleep(std::time::Duration::from_secs(1)).await;
        self.publish_container(user_id, &container.id).await
    }

    pub async fn get_follower_count(&self, _user_id: &str) -> Result<u64> {
        let url = format!(
            "{}/me/threads_insights?metric=followers_count&access_token={}",
            BASE_URL, self.access_token
        );
        let resp = self.client.get(&url).send().await?;
        if !resp.status().is_success() {
            return Ok(0);
        }
        let data: serde_json::Value = resp.json().await?;
        let metric = data["data"].as_array()
            .and_then(|arr| arr.iter().find(|m| m["name"] == "followers_count"));
        Ok(metric
            .and_then(|m| m["total_value"]["value"].as_u64())
            .unwrap_or(0))
    }

    pub async fn debug_token(&self) -> Result<DebugTokenResponse> {
        let url = format!(
            "{}/debug_token?input_token={}&access_token={}",
            BASE_URL, self.access_token, self.access_token
        );
        let resp = self.client.get(&url).send().await?;
        if !resp.status().is_success() {
            return Err(Self::api_error(resp).await);
        }
        let token_info: DebugTokenResponse = resp.json().await?;
        Ok(token_info)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_error_code_100_33() {
        let msg = meta_error_user_message(100, Some(33), "original");
        assert!(msg.contains("Post not found or your token lacks permission"));
    }

    #[test]
    fn test_error_code_100_0() {
        let msg = meta_error_user_message(100, Some(0), "original");
        assert!(msg.contains("Post not found or your token lacks permission"));
    }

    #[test]
    fn test_error_code_190() {
        let msg = meta_error_user_message(190, None, "original");
        assert!(msg.contains("Token expired"));
    }

    #[test]
    fn test_error_code_4() {
        let msg = meta_error_user_message(4, None, "original");
        assert!(msg.contains("rate limit"));
    }

    #[test]
    fn test_error_unknown_code() {
        let msg = meta_error_user_message(999, None, "Something went wrong");
        assert_eq!(msg, "Something went wrong");
    }
}
