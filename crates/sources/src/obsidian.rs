//! Harvests Markdown daily notes from an Obsidian vault.

use async_trait::async_trait;
use harvester_core::{HarvestError, HarvestedItem, Source, SourceId};
use std::path::PathBuf;
use walkdir::WalkDir;

pub struct ObsidianSource {
    daily_dir: PathBuf,
}

impl ObsidianSource {
    /// Creates a source that reads daily notes from `daily_dir`.
    pub fn new(daily_dir: PathBuf) -> Self {
        Self { daily_dir }
    }

    /// Returns the default vault `_daily` path from `OBSIDIAN_VAULT_PATH`.
    /// Returns `None` if the env var is not set. No hardcoded machine-specific fallback.
    pub fn default_path() -> Option<PathBuf> {
        std::env::var("OBSIDIAN_VAULT_PATH")
            .map(|v| PathBuf::from(v).join("_daily"))
            .ok()
    }
}

#[async_trait]
impl Source for ObsidianSource {
    fn id(&self) -> &str {
        "obsidian"
    }

    async fn harvest(&self) -> Result<Vec<HarvestedItem>, HarvestError> {
        let mut items = Vec::new();
        for entry in WalkDir::new(&self.daily_dir)
            .max_depth(1)
            .into_iter()
            .filter_map(|e| e.ok())
            .filter(|e| e.path().extension().is_some_and(|x| x == "md"))
        {
            let content = std::fs::read_to_string(entry.path())
                .map_err(HarvestError::Io)?
                .trim()
                .to_string();
            if content.is_empty() {
                continue;
            }
            let date = entry
                .path()
                .file_stem()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_default();

            items.push(HarvestedItem::new(
                SourceId("obsidian".into()),
                content,
                serde_json::json!({ "date": date }),
            ));
        }
        Ok(items)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use harvester_core::Source;
    use std::fs;
    use tempfile::TempDir;

    #[tokio::test]
    async fn harvests_daily_note_content() {
        let dir = TempDir::new().unwrap();
        fs::write(
            dir.path().join("2026-03-30.md"),
            "# 2026-03-30\n\nFixed rl_prompt test failures.",
        )
        .unwrap();

        let source = ObsidianSource::new(dir.path().to_path_buf());
        let items = source.harvest().await.unwrap();

        assert_eq!(items.len(), 1);
        assert!(items[0].content.contains("Fixed rl_prompt test failures."));
        assert_eq!(items[0].source.0, "obsidian");
    }

    #[tokio::test]
    async fn skips_empty_notes() {
        let dir = TempDir::new().unwrap();
        fs::write(dir.path().join("2026-03-29.md"), "").unwrap();

        let source = ObsidianSource::new(dir.path().to_path_buf());
        let items = source.harvest().await.unwrap();
        assert_eq!(items.len(), 0);
    }
}
