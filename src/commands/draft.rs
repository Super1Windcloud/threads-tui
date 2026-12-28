use crate::config::Config;
use crate::display;
use crate::drafts;
use crate::error::Result;
use colored::Colorize;

pub fn new(config: &Config, title: Option<&str>) -> Result<()> {
    let drafts_dir = config.drafts_dir();
    let path = drafts::create_draft(&drafts_dir, title)?;
    display::print_success(&format!("Draft created: {}", path.display()));
    Ok(())
}

pub fn list(config: &Config) -> Result<()> {
    let drafts_dir = config.drafts_dir();
    let draft_files = drafts::list_drafts(&drafts_dir)?;

    if draft_files.is_empty() {
        display::print_info("No drafts found");
        return Ok(());
    }

    println!("\n  {}\n", "Drafts:".bold().cyan());
    for path in &draft_files {
        let filename: String = path.file_name().unwrap().to_string_lossy().into();
        match drafts::Draft::load(path) {
            Ok(draft) => {
                let preview: String = draft.content.chars().take(60).collect();
                println!("  {} {}", filename.green().bold(), preview.dimmed());
            }
            Err(_) => {
                println!("  {} (parse error)", filename.red());
            }
        }
    }
    println!();

    Ok(())
}

pub fn delete(config: &Config, filename: &str) -> Result<()> {
    let drafts_dir = config.drafts_dir();
    drafts::delete_draft(&drafts_dir, filename)?;
    display::print_success(&format!("Draft deleted: {}", filename));
    Ok(())
}
