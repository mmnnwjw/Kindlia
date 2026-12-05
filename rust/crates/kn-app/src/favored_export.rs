//! 云端 Web/文库收藏夹导出，协议对齐 AutoNovel `GET /api/user/favored/export`。
use crate::{api::encode, store::atomic_write};
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FavoredExport {
    pub version: u32,
    pub exported_at: String,
    pub folders: Vec<FavoredExportFolder>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FavoredExportFolder {
    #[serde(rename = "type")]
    pub kind: String,
    pub id: String,
    pub title: String,
    pub novels: Vec<FavoredExportItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FavoredExportItem {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provider_id: Option<String>,
    pub novel_id: String,
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title_zh: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ExportJsonOutput<'a> {
    version: u32,
    exported_at: &'a str,
    folders: Vec<ExportJsonFolder<'a>>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ExportJsonFolder<'a> {
    #[serde(rename = "type")]
    kind: &'a str,
    id: &'a str,
    title: &'a str,
    novels: Vec<ExportJsonItem<'a>>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ExportJsonItem<'a> {
    #[serde(skip_serializing_if = "Option::is_none")]
    provider_id: &'a Option<String>,
    novel_id: &'a str,
    title: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    title_zh: &'a Option<String>,
    url: String,
}

fn novel_url(base: &str, folder_type: &str, item: &FavoredExportItem) -> String {
    let base = base.trim_end_matches('/');
    if folder_type == "web" {
        let provider = item.provider_id.as_deref().unwrap_or("");
        format!(
            "{base}/novel/{}/{}",
            encode(provider),
            encode(&item.novel_id)
        )
    } else {
        format!("{base}/wenku/{}", encode(&item.novel_id))
    }
}

pub fn sanitize_filename(name: &str) -> String {
    name.chars()
        .map(|c| {
            if matches!(c, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*')
                || c as u32 <= 0x1f
            {
                '_'
            } else {
                c
            }
        })
        .collect()
}

pub fn format_txt(base: &str, data: &FavoredExport) -> String {
    let mut lines = vec![
        "收藏夹备份".to_string(),
        format!("导出时间：{}", data.exported_at),
    ];
    for folder in &data.folders {
        let kind_label = if folder.kind == "wenku" {
            "文库"
        } else {
            "网络"
        };
        lines.push(String::new());
        lines.push(format!("【{kind_label} / {}】", folder.title));
        if folder.novels.is_empty() {
            lines.push("（空）".into());
        } else {
            for (i, novel) in folder.novels.iter().enumerate() {
                let shown = novel
                    .title_zh
                    .as_deref()
                    .filter(|s| !s.is_empty())
                    .unwrap_or(&novel.title);
                lines.push(format!("{}. {shown}", i + 1));
                if let Some(zh) = novel.title_zh.as_deref().filter(|s| !s.is_empty()) {
                    let _ = zh;
                    lines.push(format!("   原名：{}", novel.title));
                }
                lines.push(format!(
                    "   链接：{}",
                    novel_url(base, &folder.kind, novel)
                ));
            }
        }
    }
    lines.push(String::new());
    lines.join("\n")
}

pub fn format_json(base: &str, data: &FavoredExport) -> Result<String, String> {
    let folders = data
        .folders
        .iter()
        .map(|f| ExportJsonFolder {
            kind: &f.kind,
            id: &f.id,
            title: &f.title,
            novels: f
                .novels
                .iter()
                .map(|n| ExportJsonItem {
                    provider_id: &n.provider_id,
                    novel_id: &n.novel_id,
                    title: &n.title,
                    title_zh: &n.title_zh,
                    url: novel_url(base, &f.kind, n),
                })
                .collect(),
        })
        .collect();
    serde_json::to_string_pretty(&ExportJsonOutput {
        version: data.version,
        exported_at: &data.exported_at,
        folders,
    })
    .map_err(|e| e.to_string())
}

pub fn build_filename(data: &FavoredExport, single_folder: bool, json_format: bool) -> String {
    let ext = if json_format { "json" } else { "txt" };
    let date: String = data.exported_at.chars().take(10).collect();
    let date = if date.is_empty() {
        "backup".to_string()
    } else {
        date
    };
    let stem = if single_folder {
        if let Some(folder) = data.folders.first() {
            let kind = if folder.kind == "wenku" {
                "文库"
            } else {
                "网络"
            };
            format!("{kind}-{}", folder.title)
        } else {
            "收藏夹备份".to_string()
        }
    } else {
        "收藏夹备份".to_string()
    };
    sanitize_filename(&format!("{stem}-{date}.{ext}"))
}

pub fn export(
    api: &crate::api::ApiClient,
    root: &Path,
    kind: Option<&str>,
    folder_id: Option<&str>,
    json_format: bool,
) -> Result<String, String> {
    let mut query = Vec::new();
    if let Some(t) = kind {
        query.push(format!("type={}", encode(t)));
    }
    if let Some(id) = folder_id {
        query.push(format!("favoredId={}", encode(id)));
    }
    let route = if query.is_empty() {
        "user/favored/export".to_string()
    } else {
        format!("user/favored/export?{}", query.join("&"))
    };
    let data: FavoredExport = api.get(&route)?;
    let content = if json_format {
        format_json(&api.base, &data)?
    } else {
        format_txt(&api.base, &data)
    };
    let filename = build_filename(&data, folder_id.is_some(), json_format);
    let path = root.join("exports").join(&filename);
    atomic_write(&path, content.as_bytes(), true).map_err(|e| e.to_string())?;
    Ok(filename)
}
