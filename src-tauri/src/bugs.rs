use crate::util::{atomic_write, neo_data_dir};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BugTicket {
    pub id: String,
    pub site_name: String,
    pub title: String,
    #[serde(default)]
    pub description: String,
    pub severity: String, // "critical" | "high" | "medium" | "low"
    pub status: String,   // "open" | "in_progress" | "resolved" | "closed"
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub file_path: Option<String>,
    #[serde(default)]
    pub line_number: Option<u32>,
    #[serde(default)]
    pub log_excerpt: Option<String>,
    #[serde(default)]
    pub php_version: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CreateBugInput {
    pub site_name: String,
    pub title: String,
    #[serde(default)]
    pub description: String,
    #[serde(default = "default_severity")]
    pub severity: String,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub file_path: Option<String>,
    #[serde(default)]
    pub line_number: Option<u32>,
    #[serde(default)]
    pub log_excerpt: Option<String>,
    #[serde(default)]
    pub php_version: Option<String>,
}

fn default_severity() -> String {
    "medium".into()
}

#[derive(Debug, Clone, Deserialize)]
pub struct UpdateBugInput {
    pub id: String,
    pub title: Option<String>,
    pub description: Option<String>,
    pub severity: Option<String>,
    pub status: Option<String>,
    pub tags: Option<Vec<String>>,
    pub site_name: Option<String>,
}

pub fn bugs_file_path() -> PathBuf {
    neo_data_dir().join("bugs.json")
}

pub fn load_bugs_from(path: &Path) -> Vec<BugTicket> {
    fs::read_to_string(path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn save_bugs_to(path: &Path, bugs: &[BugTicket]) -> Result<(), String> {
    let bytes = serde_json::to_vec_pretty(bugs)
        .map_err(|e| format!("Failed to serialize bugs: {e}"))?;
    atomic_write(path, &bytes)
}

pub fn create_bug_in(path: &Path, input: CreateBugInput) -> Result<BugTicket, String> {
    if input.title.trim().is_empty() {
        return Err("Bug title is required".into());
    }
    let now = Utc::now().to_rfc3339();
    let ticket = BugTicket {
        id: format!("BUG-{}", &uuid::Uuid::new_v4().simple().to_string()[..6].to_ascii_uppercase()),
        site_name: if input.site_name.trim().is_empty() {
            "global".into()
        } else {
            input.site_name.trim().to_string()
        },
        title: input.title.trim().to_string(),
        description: input.description,
        severity: input.severity,
        status: "open".into(),
        tags: input.tags,
        file_path: input.file_path,
        line_number: input.line_number,
        log_excerpt: input.log_excerpt,
        php_version: input.php_version,
        created_at: now.clone(),
        updated_at: now,
    };
    let mut bugs = load_bugs_from(path);
    bugs.insert(0, ticket.clone());
    save_bugs_to(path, &bugs)?;
    Ok(ticket)
}

pub fn update_bug_in(path: &Path, input: UpdateBugInput) -> Result<BugTicket, String> {
    let mut bugs = load_bugs_from(path);
    let Some(item) = bugs.iter_mut().find(|b| b.id == input.id) else {
        return Err(format!("Bug ticket {} not found", input.id));
    };
    if let Some(t) = input.title {
        if !t.trim().is_empty() {
            item.title = t.trim().to_string();
        }
    }
    if let Some(d) = input.description {
        item.description = d;
    }
    if let Some(s) = input.severity {
        item.severity = s;
    }
    if let Some(st) = input.status {
        item.status = st;
    }
    if let Some(tg) = input.tags {
        item.tags = tg;
    }
    if let Some(sn) = input.site_name {
        item.site_name = sn;
    }
    item.updated_at = Utc::now().to_rfc3339();
    let updated = item.clone();
    save_bugs_to(path, &bugs)?;
    Ok(updated)
}

pub fn delete_bug_in(path: &Path, id: &str) -> Result<(), String> {
    let mut bugs = load_bugs_from(path);
    let before = bugs.len();
    bugs.retain(|b| b.id != id);
    if bugs.len() == before {
        return Err(format!("Bug ticket {id} not found"));
    }
    save_bugs_to(path, &bugs)
}

pub fn export_bugs_markdown(bugs: &[BugTicket]) -> String {
    let mut md = String::from("# NeoLocalServer Bug Report\n\n");
    if bugs.is_empty() {
        md.push_str("_No bugs recorded._\n");
        return md;
    }
    for b in bugs {
        md.push_str(&format!(
            "## [{}] {} (`{}`)\n- **Site:** {}\n- **Severity:** {}\n- **Status:** {}\n",
            b.id, b.title, b.status, b.site_name, b.severity, b.status
        ));
        if let Some(ref f) = b.file_path {
            md.push_str(&format!(
                "- **Location:** `{}`{}\n",
                f,
                b.line_number.map(|l| format!(":{l}")).unwrap_or_default()
            ));
        }
        if !b.description.trim().is_empty() {
            md.push_str(&format!("\n{}\n", b.description.trim()));
        }
        if let Some(ref ex) = b.log_excerpt {
            if !ex.trim().is_empty() {
                md.push_str(&format!("\n```text\n{}\n```\n", ex.trim()));
            }
        }
        md.push_str("\n---\n\n");
    }
    md
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crud_bug_tickets_round_trip() {
        let dir = std::env::temp_dir().join(format!("nls_bugs_test_{}", uuid::Uuid::new_v4()));
        let path = dir.join("bugs.json");
        let b = create_bug_in(
            &path,
            CreateBugInput {
                site_name: "shop.test".into(),
                title: "Fatal undefined function".into(),
                description: "Triggered on checkout".into(),
                severity: "critical".into(),
                tags: vec!["php".into()],
                file_path: Some("checkout.php".into()),
                line_number: Some(42),
                log_excerpt: Some("PHP Fatal error...".into()),
                php_version: Some("8.4.5".into()),
            },
        )
        .unwrap();
        assert_eq!(load_bugs_from(&path).len(), 1);
        let u = update_bug_in(
            &path,
            UpdateBugInput {
                id: b.id.clone(),
                title: None,
                description: None,
                severity: None,
                status: Some("resolved".into()),
                tags: None,
                site_name: None,
            },
        )
        .unwrap();
        assert_eq!(u.status, "resolved");
        assert!(export_bugs_markdown(&[u]).contains("Fatal undefined function"));
        delete_bug_in(&path, &b.id).unwrap();
        assert!(load_bugs_from(&path).is_empty());
        let _ = fs::remove_dir_all(&dir);
    }
}
