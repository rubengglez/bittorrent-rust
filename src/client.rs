use anyhow::Context;

pub struct Client {
    client: reqwest::Client,
}

impl Client {
    pub fn new() -> Self {
        let client = reqwest::Client::builder()
            .user_agent("Codecrafters-test")
            .build()
            .expect("failed to build HTTP client");
        Self { client }
    }

    /// GET `url` exactly as given. The caller is responsible for building the
    /// full URL, including any percent-encoded query string.
    pub async fn get(&self, url: &str) -> anyhow::Result<Vec<u8>> {
        let response = self
            .client
            .get(url)
            .send()
            .await
            .with_context(|| format!("failed to send GET request to {}", url))?;
        let status = response.status();
        if !status.is_success() {
            anyhow::bail!("GET request to {} failed with status {}", url, status);
        }
        let bytes = response
            .bytes()
            .await
            .with_context(|| format!("failed to read response body from {}", url))?;
        Ok(bytes.to_vec())
    }
}
