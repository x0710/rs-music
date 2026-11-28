use serde::{Deserialize, Serialize};

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct SavedSource {
    pub name: String,
    pub script: bool,
    pub contents: String,
    pub platform: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub import_url: Option<String>,
}

impl SavedSource {
    /// 对原始文档内容计算 SHA-256。移动文档在列表中的位置不会改变队列引用和成功次数的键。
    pub fn fingerprint(&self) -> String {
        use sha2::{Digest, Sha256};
        format!("{:x}", Sha256::digest(self.contents.as_bytes()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn old_saved_sources_without_an_import_url_remain_compatible() {
        let source: SavedSource = serde_json::from_str(
            r#"{"name":"Example","script":true,"contents":"source","platform":null}"#,
        )
        .unwrap();
        assert_eq!(source.import_url, None);
    }

    #[test]
    fn import_url_round_trips_when_present() {
        let source = SavedSource {
            name: "Example".into(),
            script: true,
            contents: "source".into(),
            platform: None,
            import_url: Some("https://example.org/source.js".into()),
        };
        let saved = serde_json::to_string(&source).unwrap();
        assert_eq!(
            serde_json::from_str::<SavedSource>(&saved)
                .unwrap()
                .import_url
                .as_deref(),
            Some("https://example.org/source.js")
        );
    }
}

#[derive(Clone, Default, PartialEq, Serialize, Deserialize)]
/// 保存当前选择。`source` 与 `catalog` 均为同一快照中音源列表的下标，删除音源时需同步调整。
pub struct SourceSelection {
    pub source: Option<usize>,
    pub catalog: Option<usize>,
    pub platform: String,
    pub quality: String,
}
