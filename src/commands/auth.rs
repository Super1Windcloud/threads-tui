use crate::api::auth;
use crate::api::client::ThreadsClient;
use crate::config::Config;
use crate::display;
use crate::error::Result;
use colored::Colorize;

pub async fn login(config: &mut Config) -> Result<()> {
    auth::login(config).await
}

pub async fn logout(config: &mut Config) -> Result<()> {
    config.clear_tokens();
    config.save()?;
    display::print_success("Logged out successfully");
    Ok(())
}

pub async fn status(config: &Config) -> Result<()> {
    if !config.is_authenticated() {
        display::print_error("Not authenticated");
        println!("  Run {} to login", "threads-cli auth login".cyan());
        return Ok(());
    }

    let user_id = config.user_id.as_deref().unwrap();
    let access_token = config.access_token.as_deref().unwrap();

    // Show cached info
    display::print_auth_status_header(user_id);

    // Show token expiry from cached config
    let mut expiry_str = None;
    if let Some(expires) = &config.expires_at {
        if let Ok(dt) = chrono::DateTime::parse_from_rfc3339(expires) {
            let remaining = dt.to_utc() - chrono::Utc::now();
            if remaining.num_seconds() > 0 {
                let days = remaining.num_days();
                expiry_str = Some(format!("{} days", days));
            } else {
                expiry_str = Some("expired".to_string());
            }
        }
    }
    display::print_auth_status_expiry(expiry_str.as_deref());

    // Try to verify token via get_profile
    let client = ThreadsClient::new(access_token);
    let profile_result = client.get_profile(user_id).await;

    match profile_result {
        Ok(profile) => {
            display::print_auth_status_verified(&profile.username);
        }
        Err(_) => {
            display::print_auth_status_unverified();
        }
    }

    // Try debug_token to show granted scopes
    match client.debug_token().await {
        Ok(token_info) => {
            display::print_auth_status_scopes(&token_info.data.scopes);
        }
        Err(_) => {
            display::print_auth_status_scopes_unavailable();
        }
    }

    Ok(())
}
