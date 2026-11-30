use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct User {
    pub username: String,
    pub permissions: HashMap<String, String>, // volume_name -> "r" or "rw"
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WikiPage {
    pub path: String,
    pub content: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FileNode {
    pub name: String,
    pub path: String,
    pub is_dir: bool,
    pub children: Option<Vec<FileNode>>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct FileStatus {
    pub path: String,
    pub status: String,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct GitStatusResponse {
    pub files: Vec<FileStatus>,
    pub commits_ahead: usize,
    pub commits_behind: usize,
}

#[derive(Deserialize, Serialize, Debug, Clone, PartialEq)]
pub struct CommitRequest {
    pub message: String,
    pub files: Vec<String>,
    pub author_name: String,
    pub author_email: String,
}

#[derive(Deserialize, Serialize, Debug, Clone, PartialEq)]
pub struct RestoreRequest {
    pub files: Vec<String>,
}

#[derive(Deserialize, Serialize, Debug, Clone, PartialEq, Default)]
pub struct SyncRequest {
    pub author_name: Option<String>,
    pub author_email: Option<String>,
    pub message: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct ConflictFile {
    pub path: String,
    pub local_content: String,
    pub remote_content: String,
    pub diff: String,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct SyncResponse {
    pub synced: bool,
    pub message: String,
    pub conflicts: Vec<ConflictFile>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum ConflictResolution {
    Ours,
    Theirs,
}

#[derive(Deserialize, Serialize, Debug, Clone, PartialEq)]
pub struct ResolveConflictRequest {
    pub resolutions: HashMap<String, ConflictResolution>,
    pub author_name: Option<String>,
    pub author_email: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct ResolveConflictResponse {
    pub resolved_files: Vec<WikiPage>,
    pub message: String,
}

#[derive(Deserialize, Serialize, Debug, Clone, PartialEq)]
pub struct RenameRequest {
    pub new_path: String,
}

#[derive(Deserialize, Serialize, Debug, Clone, PartialEq)]
pub struct AppendRequest {
    pub content: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct HistoryEntry {
    pub commit_hash: String,
    pub author_name: String,
    pub author_email: String,
    pub message: String,
    pub timestamp: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct HistoryResponse {
    pub entries: Vec<HistoryEntry>,
}

#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
pub struct SearchResult {
    pub path: String,
    pub matches: Vec<String>,
    pub volume: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn test_wiki_page_serialization() {
        let page = WikiPage {
            path: "foo/bar.md".to_string(),
            content: "# Hello".to_string(),
        };

        let serialized = serde_json::to_value(&page).unwrap();
        assert_eq!(
            serialized,
            json!({
                "path": "foo/bar.md",
                "content": "# Hello"
            })
        );
    }

    #[test]
    fn test_wiki_page_deserialization() {
        let json = json!({
            "path": "foo/bar.md",
            "content": "# Hello"
        });

        let page: WikiPage = serde_json::from_value(json).unwrap();
        assert_eq!(page.path, "foo/bar.md");
        assert_eq!(page.content, "# Hello");
    }

    #[test]
    fn test_file_node_serialization() {
        let node = FileNode {
            name: "foo".to_string(),
            path: "foo".to_string(),
            is_dir: true,
            children: Some(vec![FileNode {
                name: "bar.md".to_string(),
                path: "foo/bar.md".to_string(),
                is_dir: false,
                children: None,
            }]),
        };

        let serialized = serde_json::to_value(&node).unwrap();
        assert_eq!(serialized["name"], "foo");
        assert_eq!(serialized["is_dir"], true);
        assert_eq!(serialized["children"][0]["name"], "bar.md");
    }
}
