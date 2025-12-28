use chrono;
use chrono::serde::ts_seconds_option;
use mongodb::{Client, Collection};
use nanoid::nanoid;
use serde::{Deserialize, Serialize};
use std::env;

pub const DB_NAME: &str = "flikdb";
pub const COLL_NAME: &str = "flicks";

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct FlickObject {
    pub flicks: Vec<Flick>,
    pub _id: Option<String>,
    pub title: Option<String>,
    #[serde(
        with = "ts_seconds_option",
        skip_serializing_if = "Option::is_none",
        default
    )]
    pub created_at: Option<chrono::DateTime<chrono::Utc>>,
    #[serde(
        with = "ts_seconds_option",
        skip_serializing_if = "Option::is_none",
        default
    )]
    pub expiry_at: Option<chrono::DateTime<chrono::Utc>>,
}

impl FlickObject {
    pub fn with_creation_time(mut self) -> Self {
        if self.created_at.is_none() {
            self.created_at = Some(chrono::Utc::now());
        }
        self
    }

    pub fn with_id(mut self) -> Self {
        if self._id.is_none() {
            self._id = Some(nanoid!(3));
        }
        self
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct Flick {
    pub content: String,
    pub title: Option<String>,
    pub language: Option<String>,
}

use std::sync::OnceLock;
static MONGO_CLIENT: OnceLock<Client> = OnceLock::new();

pub async fn get_mongo_client() -> Result<&'static Client, mongodb::error::Error> {
    if let Some(client) = MONGO_CLIENT.get() {
        return Ok(client);
    }

    let uri = env::var("MONGO_DB_URI").expect("MONGO_DB_URI environment variable not set!");

    let client = Client::with_uri_str(&uri).await?;

    Ok(MONGO_CLIENT.get_or_init(|| client))
}

pub fn get_flick_collection(client: &Client) -> Collection<FlickObject> {
    client.database(DB_NAME).collection(COLL_NAME)
}
