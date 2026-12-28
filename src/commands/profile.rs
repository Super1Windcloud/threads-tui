use crate::api::client::ThreadsClient;
use crate::config::Config;
use crate::display;
use crate::error::Result;

pub async fn profile(config: &Config) -> Result<()> {
    let (user_id, token) = config.require_auth()?;
    let client = ThreadsClient::new(token);

    let profile = client.get_profile(user_id).await?;
    let follower_count: u64 = client.get_follower_count(user_id).await.unwrap_or(0);

    display::print_profile(&profile, follower_count);
    Ok(())
}
