use anyhow::Result;
use crate::config::TokenStore;

pub struct Client {
    pub http: reqwest::Client,
    pub tokens: Option<TokenStore>,
}

impl Client {
    pub async fn new() -> Result<Self> {
        todo!()
    }

    pub async fn new_unauthenticated() -> Result<Self> {
        todo!()
    }
}
