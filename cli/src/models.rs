use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct Flick {
    pub title: String,
    pub content: String,
    pub language: String,
}
