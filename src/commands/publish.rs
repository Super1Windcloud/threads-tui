use crate::api::client::ThreadsClient;
use crate::config::Config;
use crate::display;
use crate::drafts;
use crate::error::{AppError, Result};
use std::path::Path;

pub async fn publish(config: &Config, file: &str, yes: bool, dry_run: bool) -> Result<()> {
    let path = Path::new(file);
    if !path.exists() {
        return Err(AppError::Draft(format!("File not found: {}", file)));
    }

    let draft = drafts::Draft::load(path)?;
    draft.validate()?;

    let title = draft.frontmatter.title.as_deref().unwrap_or("");
    let image = draft.frontmatter.image.as_deref();
    display::print_draft_preview(title, &draft.content, image);

    if dry_run {
        display::print_info("Dry run - not publishing");
        return Ok(());
    }

    if !yes {
        let confirm = dialoguer::Confirm::new()
            .with_prompt("Publish this draft?")
            .default(false)
            .interact()
            .map_err(|e| AppError::Auth(e.to_string()))?;
        if !confirm {
            display::print_info("Publish cancelled");
            return Ok(());
        }
    }

    let (user_id, token) = config.require_auth()?;
    let client = ThreadsClient::new(token);

    let result = client
        .publish_post(user_id, &draft.content, image, None)
        .await?;

    display::print_success(&format!("Post published! ID: {}", result.id));

    let drafts_path = config.drafts_dir();
    let archive_path = config.archive_dir();
    let filename = path.file_name().unwrap().to_string_lossy();
    if let Ok(canonical) = std::fs::canonicalize(path) {
        if let Ok(canonical_drafts) = std::fs::canonicalize(&drafts_path) {
            if canonical.starts_with(&canonical_drafts) {
                let _ = drafts::archive_draft(&drafts_path, &archive_path, &filename);
                display::print_info("Draft archived");
            }
        }
    }

    Ok(())
}
