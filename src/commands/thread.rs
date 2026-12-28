use crate::api::client::ThreadsClient;
use crate::config::Config;
use crate::display;
use crate::drafts;
use crate::error::{AppError, Result};
use colored::Colorize;
use std::path::Path;

pub async fn thread(config: &Config, file: &str, yes: bool, dry_run: bool) -> Result<()> {
    let path = Path::new(file);
    if !path.exists() {
        return Err(AppError::Draft(format!("File not found: {}", file)));
    }

    let thread_draft = drafts::ThreadDraft::load(path)?;

    for (i, post) in thread_draft.posts.iter().enumerate() {
        post.validate().map_err(|e| {
            AppError::Draft(format!("Post {}: {}", i + 1, e))
        })?;
    }

    let header = format!("Thread ({} posts):", thread_draft.posts.len());
    println!("\n  {}\n", header.bold().cyan());
    for (i, post) in thread_draft.posts.iter().enumerate() {
        let image = post.frontmatter.image.as_deref();
        display::print_draft_preview(
            &format!("Post {}/{}", i + 1, thread_draft.posts.len()),
            &post.content,
            image,
        );
    }

    if dry_run {
        display::print_info("Dry run - not publishing");
        return Ok(());
    }

    if !yes {
        let confirm = dialoguer::Confirm::new()
            .with_prompt(format!("Publish {} posts as thread?", thread_draft.posts.len()))
            .default(false)
            .interact()
            .map_err(|e| AppError::Auth(e.to_string()))?;
        if !confirm {
            display::print_info("Thread publish cancelled");
            return Ok(());
        }
    }

    let (user_id, token) = config.require_auth()?;
    let client = ThreadsClient::new(token);

    let mut reply_to_id: Option<String> = None;
    let mut published_ids: Vec<String> = Vec::new();

    for (i, post) in thread_draft.posts.iter().enumerate() {
        let image = post.frontmatter.image.as_deref();

        display::print_info(&format!(
            "Publishing post {}/{}...",
            i + 1,
            thread_draft.posts.len()
        ));

        let result = client
            .publish_post(
                user_id,
                &post.content,
                image,
                reply_to_id.as_deref(),
            )
            .await?;

        let post_id = result.id;
        published_ids.push(post_id.clone());
        reply_to_id = Some(post_id.clone());

        display::print_success(&format!("Post {} published: {}", i + 1, post_id));

        if i < thread_draft.posts.len() - 1 {
            tokio::time::sleep(std::time::Duration::from_secs(1)).await;
        }
    }

    println!(
        "\n  {} Thread with {} posts published successfully!\n",
        "✓".green().bold(),
        published_ids.len()
    );

    Ok(())
}
