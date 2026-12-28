use crate::api::client::ThreadsClient;
use crate::config::Config;
use crate::display;
use crate::error::Result;

pub async fn list(config: &Config, limit: u32, since: Option<&str>) -> Result<()> {
    let (user_id, token) = config.require_auth()?;
    let client = ThreadsClient::new(token);

    let response = client.get_posts(user_id, limit).await?;

    let posts: Vec<_> = response
        .data
        .into_iter()
        .filter(|p| {
            if let Some(since_date) = since {
                p.timestamp.as_deref().unwrap_or("") >= since_date
            } else {
                true
            }
        })
        .collect();

    display::print_posts_table(&posts);
    Ok(())
}

pub async fn get(config: &Config, id: &str) -> Result<()> {
    let (_, token) = config.require_auth()?;
    let client = ThreadsClient::new(token);

    let media_id = extract_id(id)?;
    let post = client.get_post(&media_id).await?;
    display::print_post_detail(&post);
    Ok(())
}

pub async fn replies(config: &Config, id: &str, limit: u32) -> Result<()> {
    let (_, token) = config.require_auth()?;
    let client = ThreadsClient::new(token);

    let media_id = extract_id(id)?;
    let response = client.get_replies(&media_id, limit).await?;
    display::print_replies(&response.data);
    Ok(())
}

pub(crate) fn extract_id(input: &str) -> crate::error::Result<String> {
    let raw = if input.starts_with("http") {
        input
            .trim_end_matches('/')
            .rsplit('/')
            .next()
            .unwrap_or(input)
    } else {
        input
    };

    if raw.chars().all(|c| c.is_ascii_digit()) && !raw.is_empty() {
        Ok(raw.to_string())
    } else {
        Err(crate::error::AppError::Api {
            message: format!(
                "Invalid ID '{}'. Use the numeric media ID from 'posts list', \
                 not a shortcode or URL slug.",
                raw
            ),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extract_id_numeric() {
        assert_eq!(extract_id("123456789").unwrap(), "123456789");
    }

    #[test]
    fn test_extract_id_from_url() {
        let id = extract_id("https://threads.net/@user/post/123456789").unwrap();
        assert_eq!(id, "123456789");
    }

    #[test]
    fn test_extract_id_shortcode_rejected() {
        assert!(extract_id("DXBiddiElj4").is_err());
    }

    #[test]
    fn test_extract_id_empty_rejected() {
        assert!(extract_id("").is_err());
    }

    #[test]
    fn test_extract_id_url_with_shortcode_rejected() {
        assert!(extract_id("https://threads.net/@user/post/DXBiddiElj4").is_err());
    }

    #[test]
    fn test_extract_id_trailing_slash() {
        let id = extract_id("https://threads.net/@user/post/123456789/").unwrap();
        assert_eq!(id, "123456789");
    }
}
