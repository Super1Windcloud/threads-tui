use crate::api::types::*;
use colored::*;

pub fn print_profile(profile: &Profile, follower_count: u64) {
    println!(
        "\n  {} {}",
        "Username:".bold().cyan(),
        profile.username
    );
    if let Some(name) = &profile.name {
        println!("  {} {}", "Name:".bold().cyan(), name);
    }
    if let Some(bio) = &profile.threads_biography {
        println!("  {} {}", "Bio:".bold().cyan(), bio);
    }
    println!(
        "  {} {}",
        "Followers:".bold().cyan(),
        follower_count.to_string().yellow()
    );
    if let Some(pic) = &profile.threads_profile_picture_url {
        println!("  {} {}", "Avatar:".bold().cyan(), pic);
    }
    println!("  {} {}\n", "ID:".bold().cyan(), profile.id);
}

pub fn print_posts_table(posts: &[Post]) {
    if posts.is_empty() {
        println!("{}", "No posts found.".yellow());
        return;
    }

    let mut table = comfy_table::Table::new();
    table.set_header(vec!["ID", "Text", "Type", "Timestamp", "Link"]);

    for post in posts {
        let text = post
            .text
            .as_deref()
            .unwrap_or("(no text)")
            .chars()
            .take(50)
            .collect::<String>();
        let media_type = post.media_type.as_deref().unwrap_or("-");
        let timestamp = post
            .timestamp
            .as_deref()
            .unwrap_or("-")
            .to_string();
        let link = post.permalink.as_deref().unwrap_or("-");

        table.add_row(vec![
            post.id.clone(),
            text,
            media_type.to_string(),
            timestamp,
            link.to_string(),
        ]);
    }

    println!("{table}");
}

pub fn print_post_detail(post: &Post) {
    println!("\n  {} {}", "ID:".bold().cyan(), post.id);
    if let Some(text) = &post.text {
        println!("  {} {}", "Text:".bold().cyan(), text);
    }
    println!(
        "  {} {}",
        "Type:".bold().cyan(),
        post.media_type.as_deref().unwrap_or("-")
    );
    if let Some(ts) = &post.timestamp {
        println!("  {} {}", "Timestamp:".bold().cyan(), ts);
    }
    if let Some(url) = &post.permalink {
        println!("  {} {}", "Link:".bold().cyan(), url);
    }
    if let Some(url) = &post.media_url {
        println!("  {} {}", "Media:".bold().cyan(), url);
    }
    println!();
}

pub fn print_insights(insights: &[MediaInsight]) {
    let mut table = comfy_table::Table::new();
    table.set_header(vec!["Metric", "Value"]);

    for insight in insights {
        let name = &insight.name;
        let value = insight
            .values
            .first()
            .map(|v| v.value.to_string())
            .unwrap_or_else(|| "0".to_string());
        table.add_row(vec![name.clone(), value]);
    }

    println!("{table}");
}

pub fn print_replies(replies: &[Reply]) {
    if replies.is_empty() {
        println!("{}", "No replies found.".yellow());
        return;
    }

    let mut table = comfy_table::Table::new();
    table.set_header(vec!["ID", "User", "Text", "Timestamp"]);

    for reply in replies {
        let text = reply
            .text
            .as_deref()
            .unwrap_or("(no text)")
            .chars()
            .take(60)
            .collect::<String>();
        let username = reply.username.as_deref().unwrap_or("-");
        let timestamp = reply.timestamp.as_deref().unwrap_or("-");

        table.add_row(vec![
            reply.id.clone(),
            username.to_string(),
            text,
            timestamp.to_string(),
        ]);
    }

    println!("{table}");
}

pub fn print_draft_preview(title: &str, text: &str, image: Option<&str>) {
    println!("\n  ┌─── Draft Preview ───");
    if !title.is_empty() {
        println!("  │ {}", title.bold());
    }
    println!("  │ {}", text);
    if let Some(img) = image {
        println!("  │ {} {}", "Image:".dimmed(), img);
    }
    println!("  └────────────────────\n");
}

pub fn print_success(msg: &str) {
    println!("{} {}", "✓".green().bold(), msg.green());
}

pub fn print_error(msg: &str) {
    println!("{} {}", "✗".red().bold(), msg.red());
}

pub fn print_info(msg: &str) {
    println!("{} {}", "ℹ".blue().bold(), msg.blue());
}

pub fn print_auth_status_header(user_id: &str) {
    println!("\n  {} {}", "User ID:".bold().cyan(), user_id);
}

pub fn print_auth_status_expiry(expiry: Option<&str>) {
    match expiry {
        Some("expired") => {
            println!("  {} {}", "Token:".bold().cyan(), "expired".red());
            println!("    Run {} to re-authenticate.", "threads-cli auth login".cyan());
        }
        Some(e) => {
            println!("  {} expires in {}", "Token:".bold().cyan(), e.green());
        }
        None => {
            println!("  {} expiry unknown", "Token:".bold().cyan());
        }
    }
}

pub fn print_auth_status_verified(username: &str) {
    println!("  {} {}", "Username:".bold().cyan(), username.green());
    println!("  {} token is valid {}", "Status:".bold().cyan(), "✓".green());
}

pub fn print_auth_status_unverified() {
    println!("  {} {}", "Status:".bold().cyan(), "could not verify token (network error)".yellow());
}

pub fn print_auth_status_scopes(scopes: &[String]) {
    println!("  {} {}", "Scopes:".bold().cyan(), scopes.join(", ").green());
}

pub fn print_auth_status_scopes_unavailable() {
    println!("  {} {}", "Scopes:".bold().cyan(), "unavailable (could not fetch)".yellow());
}

pub fn print_update_check(current: &str, latest: &str) {
    println!("\n  {} {}", "Current:".bold().cyan(), current);
    println!("  {} {}", "Latest:".bold().cyan(), latest.green());
}

pub fn print_update_up_to_date(version: &str) {
    println!("\n  {} Already up to date ({})", "✓".green().bold(), version.green());
}

pub fn print_update_success(old: &str, new: &str) {
    println!("  {} Updated from {} to {}", "✓".green().bold(), old.yellow(), new.green().bold());
}

