use std::time::Duration;

use catfish_proto::discord::{Event, NewThread, Opened, Posted, Reply};
use reqwest::{Response, StatusCode};

pub struct Client {
    http: reqwest::Client,
    url: String,
    token: String,
}

#[derive(Debug, thiserror::Error)]
pub enum ClientError {
    /// Trying again can help, for example while the server restarts.
    #[error("{0}")]
    Temporary(String),
    /// Trying again gives the same result, for example a bad token.
    #[error("{0}")]
    Fatal(String),
}

impl Client {
    pub fn new(url: String, token: String) -> anyhow::Result<Self> {
        let http = reqwest::Client::builder()
            .timeout(Duration::from_secs(10))
            .build()?;
        let url = url.trim_end_matches('/').to_owned();
        Ok(Self { http, url, token })
    }

    pub async fn events(&self, channel: u64, after: i64) -> Result<Vec<Event>, ClientError> {
        let url = format!("{}/v1/discord/channels/{channel}/events", self.url);
        let request = self.http.get(url).query(&[("after", after)]);
        let response = request.bearer_auth(&self.token).send().await;
        let response = check(response.map_err(temporary)?).await?;
        response.json().await.map_err(temporary)
    }

    /// Never retried here: after a timeout the message may be posted already.
    pub async fn reply(&self, channel: u64, reply: &Reply) -> Result<Posted, ClientError> {
        let url = format!("{}/v1/discord/channels/{channel}/messages", self.url);
        let request = self.http.post(url).json(reply);
        let response = request.bearer_auth(&self.token).send().await;
        let response = check(response.map_err(temporary)?).await?;
        response.json().await.map_err(temporary)
    }

    /// Safe to repeat: a message has at most one thread.
    pub async fn open_thread(
        &self,
        channel: u64,
        message: u64,
        thread: &NewThread,
    ) -> Result<Opened, ClientError> {
        let url = format!(
            "{}/v1/discord/channels/{channel}/messages/{message}/thread",
            self.url
        );
        let request = self.http.post(url).json(thread);
        let response = request.bearer_auth(&self.token).send().await;
        let response = check(response.map_err(temporary)?).await?;
        response.json().await.map_err(temporary)
    }
}

async fn check(response: Response) -> Result<Response, ClientError> {
    let status = response.status();
    if status.is_success() {
        return Ok(response);
    }
    let message = format!("{status}: {}", response.text().await.unwrap_or_default());
    if status.is_client_error() && status != StatusCode::TOO_MANY_REQUESTS {
        return Err(ClientError::Fatal(message));
    }
    Err(ClientError::Temporary(message))
}

fn temporary(error: reqwest::Error) -> ClientError {
    ClientError::Temporary(error.to_string())
}

#[cfg(test)]
mod tests {
    use serde_json::json;
    use wiremock::{
        Mock, MockServer, ResponseTemplate,
        matchers::{body_json, header, path},
    };

    use super::{Client, ClientError, Reply};

    async fn error_for(status: u16) -> ClientError {
        let server = MockServer::start().await;
        Mock::given(header("authorization", "Bearer secret"))
            .respond_with(ResponseTemplate::new(status))
            .expect(1)
            .mount(&server)
            .await;
        let client = Client::new(server.uri(), "secret".into()).unwrap();
        client.events(123, 0).await.unwrap_err()
    }

    #[tokio::test]
    async fn only_retries_what_can_recover() {
        for status in [429, 500, 502] {
            assert!(matches!(error_for(status).await, ClientError::Temporary(_)));
        }
        for status in [401, 404] {
            assert!(matches!(error_for(status).await, ClientError::Fatal(_)));
        }
    }

    #[tokio::test]
    async fn reply_names_the_thread() {
        let server = MockServer::start().await;
        let body = json!({ "thread": "456", "ping_role": "77", "text": "done" });
        Mock::given(path("/v1/discord/channels/123/messages"))
            .and(body_json(body))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "message": "9" })))
            .mount(&server)
            .await;
        let client = Client::new(server.uri(), "secret".into()).unwrap();
        let reply = Reply {
            thread: Some("456".into()),
            ping_role: Some("77".into()),
            text: "done".into(),
        };
        assert_eq!(client.reply(123, &reply).await.unwrap().message, "9");
    }
}
