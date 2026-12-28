use crate::api::cert;
use crate::api::types::TokenResponse;
use crate::config::Config;
use crate::error::{AppError, Result};
use colored::Colorize;
use reqwest::Client;
use std::sync::Arc;
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio_rustls::TlsAcceptor;

const BASE_URL: &str = "https://graph.threads.net/v1.0";
const SCOPES: &str = "threads_basic,threads_content_publish,threads_manage_insights";
const REDIRECT_URI: &str = "https://localhost:8420/callback";
const CALLBACK_TIMEOUT_SECS: u64 = 90;

pub async fn login(config: &mut Config) -> Result<()> {
    println!("\n{}", "=== Threads CLI Login ===".bold().cyan());
    println!("\n  Before continuing, make sure you have:");
    println!(
        "  1. Created a Meta App at {}",
        "https://developers.facebook.com/".cyan()
    );
    println!(
        "  2. Added the {} product to your app",
        "Threads API".cyan()
    );
    println!(
        "  3. Added {} as an OAuth redirect URI\n",
        REDIRECT_URI.cyan()
    );

    // Prompt for app credentials if not stored
    if config.app_id.is_none() {
        let app_id: String = dialoguer::Input::new()
            .with_prompt("Threads App ID")
            .interact_text()
            .map_err(|e| AppError::Auth(e.to_string()))?;
        if app_id.trim().is_empty() {
            return Err(AppError::Auth("App ID cannot be empty".into()));
        }
        config.app_id = Some(app_id.trim().to_string());
    }
    if config.app_secret.is_none() {
        let app_secret: String = dialoguer::Input::new()
            .with_prompt("Threads App Secret")
            .interact_text()
            .map_err(|e| AppError::Auth(e.to_string()))?;
        if app_secret.trim().is_empty() {
            return Err(AppError::Auth("App Secret cannot be empty".into()));
        }
        config.app_secret = Some(app_secret.trim().to_string());
    }

    let app_id = config.app_id.clone().unwrap();
    let app_secret = config.app_secret.clone().unwrap();

    println!("\n  App ID: {}", app_id.yellow());

    let auth_url = format!(
        "https://threads.net/oauth/authorize?client_id={}&redirect_uri={}&scope={}&response_type=code",
        app_id, REDIRECT_URI, SCOPES
    );

    // Try HTTPS callback server if CA is trusted
    let code = if cert::is_ca_trusted() {
        println!("\n  {}", "CA trusted — using automatic HTTPS callback".green());
        match try_https_callback(&auth_url).await {
            Ok(code) => code,
            Err(e) => {
                println!(
                    "  {} {}",
                    "HTTPS callback failed:".yellow(),
                    e.to_string().dimmed()
                );
                println!("  {}", "Falling back to manual paste...".yellow());
                manual_paste_code(&auth_url)?
            }
        }
    } else {
        println!(
            "\n  {}",
            "Tip: Run `threads-cli setup` for automatic login (installs local CA).".dimmed()
        );
        manual_paste_code(&auth_url)?
    };

    // Exchange code for tokens
    exchange_and_store(config, &app_id, &app_secret, &code).await?;

    // Ensure draft and archive dirs exist
    std::fs::create_dir_all(config.drafts_dir())?;
    std::fs::create_dir_all(config.archive_dir())?;

    println!("{}", "\n  Successfully logged in! ✓".green());
    Ok(())
}

/// Start HTTPS TLS server, open browser, wait for callback.
async fn try_https_callback(auth_url: &str) -> Result<String> {
    let issuer = cert::load_ca_for_signing()?;
    let acceptor = build_tls_acceptor(&issuer)?;
    let listener = TcpListener::bind("127.0.0.1:8420")
        .await
        .map_err(|e| AppError::Auth(format!("Failed to bind port 8420: {}", e)))?;

    println!("  Opening browser for authorization...");
    println!("  Waiting for callback on {}...\n", REDIRECT_URI.bright_blue());
    let _ = webbrowser::open(auth_url);

    let acceptor = Arc::new(acceptor);

    tokio::select! {
        result = accept_one_callback(acceptor, listener) => result,
        _ = tokio::time::sleep(Duration::from_secs(CALLBACK_TIMEOUT_SECS)) => {
            Err(AppError::Auth(format!(
                "Timeout waiting for callback ({}s)",
                CALLBACK_TIMEOUT_SECS
            )))
        }
    }
}

/// Accept one TLS connection, extract auth code from HTTP request.
async fn accept_one_callback(
    acceptor: Arc<TlsAcceptor>,
    listener: TcpListener,
) -> Result<String> {
    let (stream, _) = listener.accept().await.map_err(|e| {
        AppError::Auth(format!("Failed to accept connection: {}", e))
    })?;

    let mut tls_stream = acceptor
        .accept(stream)
        .await
        .map_err(|e| AppError::Auth(format!("TLS handshake failed: {}", e)))?;

    // Read HTTP request
    let mut buf = vec![0u8; 4096];
    let n = tls_stream
        .read(&mut buf)
        .await
        .map_err(|e| AppError::Auth(format!("Failed to read request: {}", e)))?;
    let request = String::from_utf8_lossy(&buf[..n]);

    // Extract code from request line: GET /callback?code=XXX HTTP/1.1
    let code = extract_code_from_request(&request)?;

    // Send success page
    let response = "HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nConnection: close\r\n\r\n\
        <html><body style=\"font-family:system-ui;display:flex;justify-content:center;align-items:center;height:100vh;margin:0;background:#f0f2f5\">\
        <div style=\"text-align:center\"><h2 style=\"color:#1db954\">✓ Login Successful!</h2>\
        <p style=\"color:#666\">You can close this tab now.</p></div></body></html>";
    tls_stream.write_all(response.as_bytes()).await.ok();
    tls_stream.shutdown().await.ok();

    println!("  {}", "Authorization code received via HTTPS callback ✓".green());
    Ok(code)
}

fn build_tls_acceptor(issuer: &rcgen::Issuer<'_, rcgen::KeyPair>) -> Result<TlsAcceptor> {
    let (cert, key) = cert::issue_cert(issuer)?;
    let config = rustls::ServerConfig::builder_with_provider(
        rustls::crypto::aws_lc_rs::default_provider().into(),
    )
    .with_safe_default_protocol_versions()
    .map_err(|e| AppError::Auth(format!("TLS protocol error: {}", e)))?
    .with_no_client_auth()
    .with_single_cert(vec![cert], key.into())
    .map_err(|e| AppError::Auth(format!("TLS config error: {}", e)))?;

    Ok(TlsAcceptor::from(Arc::new(config)))
}

/// Manual paste fallback: prompt user to paste callback URL.
fn manual_paste_code(auth_url: &str) -> Result<String> {
    println!("\n  Opening browser for authorization...");
    let _ = webbrowser::open(auth_url);
    println!(
        "{}",
        "  After authorizing, your browser will show a connection error.".dimmed()
    );
    println!(
        "{}",
        "  That's expected! Copy the full URL from your browser's address bar\n  and paste it below.\n"
            .dimmed()
    );

    let callback_url: String = dialoguer::Input::new()
        .with_prompt("Paste the URL from your browser")
        .interact_text()
        .map_err(|e| AppError::Auth(e.to_string()))?;

    extract_code(&callback_url)
}

/// Exchange authorization code for tokens and save config.
async fn exchange_and_store(
    config: &mut Config,
    app_id: &str,
    app_secret: &str,
    code: &str,
) -> Result<()> {
    println!("\n  {}", "Exchanging authorization code...".cyan());

    // Exchange code for short-lived token
    let client = Client::new();
    let resp = client
        .post(format!("{}/oauth/access_token", BASE_URL))
        .form(&[
            ("client_id", app_id),
            ("client_secret", app_secret),
            ("grant_type", "authorization_code"),
            ("redirect_uri", REDIRECT_URI),
            ("code", code),
        ])
        .send()
        .await?;

    let body = resp
        .text()
        .await
        .map_err(|e| AppError::Auth(format!("Failed to read response: {}", e)))?;

    if !body.contains("\"access_token\"") {
        return Err(AppError::Auth(format!("Token exchange failed: {}", body)));
    }

    let token_resp: TokenResponse = serde_json::from_str(&body).map_err(|e| {
        AppError::Auth(format!(
            "Failed to parse token response: {} - Body: {}",
            e,
            &body[..body.len().min(300)]
        ))
    })?;
    let short_lived_token = token_resp.access_token.unwrap();
    // user_id comes from short-lived token response (long-lived response doesn't include it)
    let user_id = token_resp
        .user_id
        .map(|v| v.to_string().trim_matches('"').to_string())
        .unwrap_or_default();

    // Exchange for long-lived token (GET request per Threads API spec)
    let resp = client
        .get("https://graph.threads.net/access_token")
        .query(&[
            ("grant_type", "th_exchange_token"),
            ("client_secret", app_secret),
            ("access_token", &short_lived_token),
        ])
        .send()
        .await?;

    if !resp.status().is_success() {
        let body = resp.text().await.unwrap_or_default();
        return Err(AppError::Auth(format!(
            "Long-lived token exchange failed: {}",
            body
        )));
    }

    let long_lived: TokenResponse = resp.json().await?;

    let expires_in = long_lived.expires_in.unwrap_or(5184000); // 60 days default
    let expires_at = chrono::Utc::now() + chrono::Duration::seconds(expires_in as i64);

    config.user_id = Some(user_id);
    config.access_token = long_lived.access_token;
    config.refresh_token = long_lived.refresh_token;
    config.expires_at = Some(expires_at.to_rfc3339());

    config.save()?;
    Ok(())
}

/// Extract authorization code from HTTP request line.
/// Expects: GET /callback?code=XXX&... HTTP/1.1
fn extract_code_from_request(request: &str) -> Result<String> {
    // Find the request line
    let first_line = request
        .lines()
        .next()
        .ok_or_else(|| AppError::Auth("Empty HTTP request".into()))?;

    // Extract path with query from: GET /callback?code=XXX&... HTTP/1.1
    let path = first_line
        .split_whitespace()
        .nth(1)
        .ok_or_else(|| AppError::Auth("Malformed HTTP request".into()))?;

    // Find code parameter in query string
    if let Some(query) = path.split('?').nth(1) {
        for param in query.split('&') {
            if let Some(code) = param.strip_prefix("code=") {
                if !code.is_empty() {
                    return Ok(code.to_string());
                }
            }
        }
    }

    Err(AppError::Auth(
        "No authorization code found in callback request".into(),
    ))
}

/// Extract authorization code from pasted URL.
/// Accepts full URLs like `https://localhost:8420/callback?code=XXX&...`
/// or just the code parameter value directly.
fn extract_code(input: &str) -> Result<String> {
    let trimmed = input.trim();

    // If it looks like a URL, extract the code query parameter
    if trimmed.contains("code=") {
        let code = if let Some(start) = trimmed.find("code=") {
            let start = start + 5;
            let end = trimmed[start..]
                .find(['&', '#', ' ', '\n'])
                .map(|i| start + i)
                .unwrap_or(trimmed.len());
            trimmed[start..end].to_string()
        } else {
            String::new()
        };

        if code.is_empty() {
            return Err(AppError::Auth(
                "Could not find authorization code in the URL. Make sure you copied the full URL."
                    .into(),
            ));
        }
        return Ok(code);
    }

    // Maybe they just pasted the code itself
    if !trimmed.is_empty() && trimmed.len() > 10 {
        return Ok(trimmed.to_string());
    }

    Err(AppError::Auth(
        "Invalid input. Please paste the full URL from your browser's address bar.".into(),
    ))
}

#[allow(dead_code)]
pub async fn refresh_token(config: &mut Config) -> Result<()> {
    let token = config
        .access_token
        .as_ref()
        .ok_or_else(|| AppError::Auth("No access token".into()))?;

    let client = Client::new();
    let resp = client
        .get(format!(
            "https://graph.threads.net/refresh_access_token?grant_type=th_refresh_token&access_token={}",
            token
        ))
        .send()
        .await?;

    if !resp.status().is_success() {
        let body = resp.text().await.unwrap_or_default();
        return Err(AppError::Auth(format!("Token refresh failed: {}", body)));
    }

    let refreshed: TokenResponse = resp.json().await?;
    let expires_in = refreshed.expires_in.unwrap_or(5184000);
    let expires_at = chrono::Utc::now() + chrono::Duration::seconds(expires_in as i64);

    config.access_token = refreshed.access_token;
    config.refresh_token = refreshed.refresh_token;
    config.expires_at = Some(expires_at.to_rfc3339());
    config.save()?;

    Ok(())
}

#[allow(dead_code)]
pub async fn get_valid_token(config: &mut Config) -> Result<String> {
    let expires_at = config
        .expires_at
        .as_ref()
        .ok_or_else(|| AppError::Auth("Not authenticated. Run: threads-cli auth login".into()))?;

    let expires = chrono::DateTime::parse_from_rfc3339(expires_at)
        .map_err(|e| AppError::Auth(format!("Invalid expiry date: {}", e)))?;

    // Refresh if less than 1 day remaining
    if chrono::Utc::now() + chrono::Duration::days(1) > expires.to_utc() {
        refresh_token(config).await?;
    }

    config
        .access_token
        .clone()
        .ok_or_else(|| AppError::Auth("No access token".into()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn callback_tls_accepts_localhost_and_loopback() -> anyhow::Result<()> {
        let key = rcgen::KeyPair::generate()?;
        let params = cert::ca_params()?;
        let mut roots = rustls::RootCertStore::empty();
        roots.add(params.self_signed(&key)?.der().clone())?;
        let issuer = rcgen::Issuer::new(params, rcgen::KeyPair::from_pem(&key.serialize_pem())?);
        let acceptor = build_tls_acceptor(&issuer)?;
        let client = rustls::ClientConfig::builder_with_provider(
            rustls::crypto::aws_lc_rs::default_provider().into(),
        )
        .with_safe_default_protocol_versions()?
        .with_root_certificates(roots)
        .with_no_client_auth();
        let connector = tokio_rustls::TlsConnector::from(Arc::new(client));

        for host in ["localhost", "127.0.0.1"] {
            let (server, client) = tokio::io::duplex(16384);
            tokio::try_join!(
                acceptor.accept(server),
                connector.connect(host.try_into()?, client)
            )?;
        }
        Ok(())
    }
}
