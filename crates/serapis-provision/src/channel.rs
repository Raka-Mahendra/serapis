//! Image channel format: a JSON list of dated entries.
//!
//! The schema is in `docs/reference/images.md` §2. Only HTTPS URLs are accepted, and the entry
//! with the largest `datetime` is the candidate.

use serde::Deserialize;

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct Entry {
    pub datetime: i64,
    pub id: String,
    pub url: String,
    pub size: u64,
}

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct Channel {
    pub response: Vec<Entry>,
}

#[derive(Debug, thiserror::Error)]
pub enum ChannelError {
    #[error("invalid channel JSON: {0}")]
    Json(#[from] serde_json::Error),
    #[error("entry {id:?} uses a URL that is not HTTPS: {url:?}")]
    NotHttps { id: String, url: String },
    #[error("the channel has no entries")]
    Empty,
}

impl Channel {
    pub fn from_json(json: &str) -> Result<Self, ChannelError> {
        let channel: Channel = serde_json::from_str(json)?;
        channel.check()?;
        Ok(channel)
    }

    fn check(&self) -> Result<(), ChannelError> {
        if self.response.is_empty() {
            return Err(ChannelError::Empty);
        }
        for entry in &self.response {
            if !entry.url.to_ascii_lowercase().starts_with("https://") {
                return Err(ChannelError::NotHttps {
                    id: entry.id.clone(),
                    url: entry.url.clone(),
                });
            }
        }
        Ok(())
    }

    /// The entry with the largest `datetime`, or `None` for an empty channel.
    pub fn newest(&self) -> Option<&Entry> {
        self.response.iter().max_by_key(|entry| entry.datetime)
    }

    /// Download only when the channel is newer than what is stored.
    pub fn should_download(&self, current: Option<&Entry>) -> bool {
        match (self.newest(), current) {
            (None, _) => false,
            (Some(_), None) => true,
            (Some(newest), Some(current)) => newest.datetime > current.datetime,
        }
    }
}
