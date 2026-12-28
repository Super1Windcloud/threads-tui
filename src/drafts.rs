use crate::error::{AppError, Result};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

const MAX_POST_LENGTH: usize = 500;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DraftFrontmatter {
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub image: Option<String>,
    #[serde(default)]
    pub alt: Option<String>,
    #[serde(default)]
    pub created: Option<String>,
}

#[derive(Debug, Clone)]
pub struct Draft {
    pub frontmatter: DraftFrontmatter,
    pub content: String,
    #[allow(dead_code)]
    pub path: PathBuf,
}

impl Draft {
    pub fn parse(content: &str, path: PathBuf) -> Result<Self> {
        let (frontmatter, body) = if let Some(rest) = content.strip_prefix("---") {
            if let Some(end) = rest.find("---") {
                let yaml_str = &rest[..end];
                let body = rest[end + 3..].trim().to_string();
                let fm: DraftFrontmatter =
                    serde_yaml_ng::from_str(yaml_str).unwrap_or(DraftFrontmatter {
                        title: None,
                        image: None,
                        alt: None,
                        created: None,
                    });
                (fm, body)
            } else {
                (
                    DraftFrontmatter {
                        title: None,
                        image: None,
                        alt: None,
                        created: None,
                    },
                    content.to_string(),
                )
            }
        } else {
            (
                DraftFrontmatter {
                    title: None,
                    image: None,
                    alt: None,
                    created: None,
                },
                content.to_string(),
            )
        };

        Ok(Draft {
            frontmatter,
            content: body,
            path,
        })
    }

    pub fn load(path: &Path) -> Result<Self> {
        let content = fs::read_to_string(path)?;
        Self::parse(&content, path.to_path_buf())
    }

    pub fn validate(&self) -> Result<()> {
        if self.content.is_empty() {
            return Err(AppError::Draft("Draft content is empty".into()));
        }
        if self.content.len() > MAX_POST_LENGTH {
            return Err(AppError::Draft(format!(
                "Post exceeds {} character limit ({} chars)",
                MAX_POST_LENGTH,
                self.content.len()
            )));
        }
        Ok(())
    }
}

#[derive(Debug, Clone)]
pub struct ThreadDraft {
    pub posts: Vec<Draft>,
}

impl ThreadDraft {
    pub fn parse(content: &str, path: PathBuf) -> Result<Self> {
        let parts: Vec<&str> = content.split("\n---\n").collect();
        let posts = parts
            .iter()
            .enumerate()
            .map(|(i, part)| {
                let trimmed = part.trim();
                if trimmed.is_empty() {
                    return Err(AppError::Draft(format!("Post {} is empty", i + 1)));
                }
                Draft::parse(trimmed, path.clone())
            })
            .collect::<Result<Vec<_>>>()?;

        if posts.is_empty() {
            return Err(AppError::Draft("Thread has no posts".into()));
        }

        Ok(ThreadDraft { posts })
    }

    pub fn load(path: &Path) -> Result<Self> {
        let content = fs::read_to_string(path)?;
        Self::parse(&content, path.to_path_buf())
    }
}

pub fn create_draft(drafts_dir: &Path, title: Option<&str>) -> Result<PathBuf> {
    fs::create_dir_all(drafts_dir)?;

    let timestamp = chrono::Utc::now().format("%Y%m%d-%H%M%S");
    let filename = match title {
        Some(t) => format!(
            "{}-{}.md",
            t.to_lowercase()
                .chars()
                .map(|c| if c.is_alphanumeric() { c } else { '-' })
                .collect::<String>()
                .trim_matches('-'),
            timestamp
        ),
        None => format!("draft-{}.md", timestamp),
    };

    let path = drafts_dir.join(&filename);
    let frontmatter = serde_yaml_ng::to_string(&DraftFrontmatter {
        title: title.map(String::from),
        image: None,
        alt: None,
        created: Some(chrono::Utc::now().to_rfc3339()),
    })
    .unwrap_or_default();

    let content = format!("---\n{}---\n\n", frontmatter);
    fs::write(&path, content)?;

    Ok(path)
}

pub fn list_drafts(drafts_dir: &Path) -> Result<Vec<PathBuf>> {
    if !drafts_dir.exists() {
        return Ok(vec![]);
    }
    let mut drafts: Vec<PathBuf> = fs::read_dir(drafts_dir)?
        .filter_map(|e| e.ok())
        .filter(|e| {
            e.path()
                .extension()
                .is_some_and(|ext| ext == "md")
        })
        .map(|e| e.path())
        .collect();
    drafts.sort();
    Ok(drafts)
}

pub fn delete_draft(drafts_dir: &Path, filename: &str) -> Result<()> {
    let path = drafts_dir.join(filename);

    // Path traversal protection
    let canonical_drafts = fs::canonicalize(drafts_dir).unwrap_or_else(|_| drafts_dir.to_path_buf());
    let canonical_path = fs::canonicalize(&path).map_err(|_| {
        AppError::Draft(format!("Draft not found: {}", filename))
    })?;

    if !canonical_path.starts_with(&canonical_drafts) {
        return Err(AppError::Draft("Path traversal detected".into()));
    }

    fs::remove_file(&path)?;
    Ok(())
}

pub fn archive_draft(drafts_dir: &Path, archive_dir: &Path, filename: &str) -> Result<()> {
    fs::create_dir_all(archive_dir)?;
    let src = drafts_dir.join(filename);
    let timestamp = chrono::Utc::now().format("%Y%m%d-%H%M%S");
    let dest_name = format!("{}-{}", timestamp, filename);
    let dest = archive_dir.join(&dest_name);
    fs::rename(&src, &dest)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn draft_frontmatter_round_trip() -> anyhow::Result<()> {
        let text =
            "---\ntitle: 'Hello: 世界'\nimage: null\ncreated: 2026-01-01T12:00:00Z\n---\nBody";
        let draft = Draft::parse(text, PathBuf::new())?;
        let yaml = serde_yaml_ng::to_string(&draft.frontmatter)?;
        let parsed = Draft::parse(
            &format!("---\n{yaml}---\n{}", draft.content),
            PathBuf::new(),
        )?;
        assert_eq!(parsed.frontmatter.title.as_deref(), Some("Hello: 世界"));
        assert_eq!(
            parsed.frontmatter.created.as_deref(),
            Some("2026-01-01T12:00:00Z")
        );
        assert!(parsed.frontmatter.image.is_none());
        assert_eq!(parsed.content, "Body");
        Ok(())
    }
}
