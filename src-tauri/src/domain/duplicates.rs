use caseless::Caseless;
use serde::Serialize;
use unicode_normalization::UnicodeNormalization;

use super::scanner::{serialize_size, serialize_total};

#[derive(Clone, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AudioMetadata {
    pub title: Option<String>,
    pub artist: Option<String>,
    pub duration_ms: Option<u64>,
    pub bitrate_kbps: Option<u32>,
    pub sample_rate_hz: Option<u32>,
    pub channels: Option<u8>,
}

impl AudioMetadata {
    pub fn matching_key(&self) -> Option<(String, String)> {
        Some((
            normalized(self.artist.as_deref()?)?,
            normalized(self.title.as_deref()?)?,
        ))
    }
}

fn normalized(text: &str) -> Option<String> {
    let folded: String = text.nfd().default_case_fold().nfc().collect();
    let words = folded.split_whitespace().collect::<Vec<_>>().join(" ");
    (!words.is_empty()).then_some(words)
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchFile {
    pub id: u32,
    pub path: String,
    pub copyable: bool,
    #[serde(serialize_with = "serialize_size")]
    pub size_bytes: u64,
    pub hardlinked: bool,
    pub metadata: AudioMetadata,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExactGroup {
    pub files: Vec<MatchFile>,
    #[serde(serialize_with = "serialize_total")]
    pub recoverable_bytes: Option<u64>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MetadataGroup {
    pub files: Vec<MatchFile>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DuplicateReport {
    pub separator: char,
    pub root_copyable: bool,
    pub indexed: usize,
    pub analyzed: usize,
    pub omitted: u64,
    pub aliases: usize,
    pub hashed: usize,
    pub exact: Vec<ExactGroup>,
    pub possible: Vec<MetadataGroup>,
    #[serde(serialize_with = "serialize_total")]
    pub recoverable_bytes: Option<u64>,
}

pub fn minimum_recoverable_bytes(values: impl IntoIterator<Item = Option<u64>>) -> Option<u64> {
    let mut keep = 0_u64;
    let mut surplus = 0_u64;
    for bytes in values {
        let bytes = bytes?;
        surplus = surplus.saturating_add(bytes.min(keep));
        keep = keep.max(bytes);
    }
    Some(surplus)
}
