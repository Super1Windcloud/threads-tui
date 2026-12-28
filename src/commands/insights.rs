use crate::api::client::ThreadsClient;
use crate::commands::posts::extract_id;
use crate::config::Config;
use crate::display;
use crate::error::Result;

pub async fn insights(config: &Config, id: &str) -> Result<()> {
    let (_, token) = config.require_auth()?;
    let client = ThreadsClient::new(token);

    let media_id = extract_id(id)?;
    let response = client.get_insights(&media_id).await?;
    display::print_insights(&response.data);
    Ok(())
}
