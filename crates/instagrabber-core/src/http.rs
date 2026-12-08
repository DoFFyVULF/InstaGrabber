use std::sync::{Arc, RwLock};
use std::time::Duration;

use bytes::BytesMut;
use futures_util::StreamExt;
use reqwest::cookie::Jar;
use reqwest::header::{
    HeaderMap, HeaderValue, ACCEPT, ACCEPT_LANGUAGE, COOKIE, ORIGIN, REFERER, RETRY_AFTER,
};
use reqwest::{Client, RequestBuilder, Response, StatusCode};
use serde_json::Value;
use tokio::sync::{Mutex, OwnedSemaphorePermit, Semaphore};
use tokio::time::{sleep, Instant};
use tracing::debug;
use url::Url;

use crate::error::{CoreError, Result};
use crate::media_url::validate_media_url;
use crate::HttpConfig;

const INSTAGRAM_APP_ID: &str = "936619743392459";
const MAX_JSON_BYTES: usize = 16 * 1024 * 1024;
const MAX_HTML_BYTES: usize = 24 * 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RequestKind {
    Json,
    Html,
    Media,
}

impl RequestKind {
    fn is_media(self) -> bool {
        matches!(self, Self::Media)
    }
}

/// Response wrapper that keeps a download-concurrency permit alive while the
/// body is being streamed.
pub struct MediaResponse {
    pub response: Response,
    _permit: OwnedSemaphorePermit,
}

impl MediaResponse {
    pub fn content_type(&self) -> Option<String> {
        self.response
            .headers()
            .get(reqwest::header::CONTENT_TYPE)
            .and_then(|value| value.to_str().ok())
            .map(ToOwned::to_owned)
    }

    pub fn content_length(&self) -> Option<u64> {
        self.response.content_length()
    }
}

#[derive(Clone)]
pub struct HttpClient {
    inner: Arc<Inner>,
}

struct Inner {
    client: Client,
    config: HttpConfig,
    metadata: Limiter,
    media: Limiter,
    session: RwLock<Option<String>>,
    warmed: Mutex<bool>,
}

struct Limiter {
    semaphore: Arc<Semaphore>,
    last_request: Mutex<Option<Instant>>,
    min_interval: Duration,
}

impl Limiter {
    fn new(concurrency: usize, min_interval: Duration) -> Self {
        Self {
            semaphore: Arc::new(Semaphore::new(concurrency.max(1))),
            last_request: Mutex::new(None),
            min_interval,
        }
    }

    async fn acquire(&self) -> Result<OwnedSemaphorePermit> {
        let permit = self
            .semaphore
            .clone()
            .acquire_owned()
            .await
            .map_err(|_| CoreError::Cache("request limiter was closed".into()))?;

        let mut last_request = self.last_request.lock().await;
        if let Some(previous) = *last_request {
            let elapsed = previous.elapsed();
            if elapsed < self.min_interval {
                sleep(self.min_interval - elapsed).await;
            }
        }
        *last_request = Some(Instant::now());

        Ok(permit)
    }
}

impl HttpClient {
    pub fn new(config: HttpConfig, session_id: Option<String>) -> Result<Self> {
        let session = session_id
            .as_deref()
            .map(normalize_session_id)
            .transpose()?;
        let client = build_client(&config)?;

        Ok(Self {
            inner: Arc::new(Inner {
                client,
                metadata: Limiter::new(config.metadata_concurrency, config.metadata_min_interval),
                media: Limiter::new(config.download_concurrency, config.download_min_interval),
                config,
                session: RwLock::new(session),
                warmed: Mutex::new(false),
            }),
        })
    }

    pub fn config(&self) -> &HttpConfig {
        &self.inner.config
    }

    pub fn has_session(&self) -> bool {
        self.inner
            .session
            .read()
            .map(|session| session.is_some())
            .unwrap_or(false)
    }

    /// Replace the in-memory Instagram session cookie. The cookie is never
    /// written to disk by the core.
    pub fn set_session_id(&self, session_id: Option<String>) -> Result<()> {
        let session = session_id
            .as_deref()
            .map(normalize_session_id)
            .transpose()?;
        let mut guard = self
            .inner
            .session
            .write()
            .map_err(|_| CoreError::Cache("session lock was poisoned".into()))?;
        *guard = session;
        Ok(())
    }

    /// Prime Instagram's `csrftoken`/`mid` cookies. This is only used after an
    /// anonymous API request reported an auth error.
    pub async fn warm_up(&self) -> Result<()> {
        let mut warmed = self.inner.warmed.lock().await;
        if *warmed {
            return Ok(());
        }

        let url = Url::parse("https://www.instagram.com/")
            .map_err(|error| CoreError::Parse(error.to_string()))?;
        let request = self.build_request(&url, RequestKind::Html, None);
        let (response, _permit) = self.execute(request, RequestKind::Html).await?;
        let _ = response.bytes().await?;
        *warmed = true;
        debug!("instagram anonymous cookies primed");
        Ok(())
    }

    pub async fn get_json(&self, url: &str, referer: Option<&str>) -> Result<Value> {
        let url = Url::parse(url)
            .map_err(|error| CoreError::InvalidInput(format!("invalid URL ({error}): {url}")))?;
        let request = self.build_request(&url, RequestKind::Json, referer);
        let (response, _permit) = self.execute(request, RequestKind::Json).await?;
        let bytes = read_limited(response, MAX_JSON_BYTES).await?;
        serde_json::from_slice(&bytes).map_err(|error| {
            CoreError::Parse(format!(
                "Instagram returned invalid JSON ({error}) for {}",
                redact_url(&url)
            ))
        })
    }

    pub async fn get_text(&self, url: &str, referer: Option<&str>) -> Result<String> {
        let url = Url::parse(url)
            .map_err(|error| CoreError::InvalidInput(format!("invalid URL ({error}): {url}")))?;
        let request = self.build_request(&url, RequestKind::Html, referer);
        let (response, _permit) = self.execute(request, RequestKind::Html).await?;
        let bytes = read_limited(response, MAX_HTML_BYTES).await?;
        Ok(String::from_utf8_lossy(&bytes).into_owned())
    }

    /// Start a media request. The returned value owns a concurrency permit for
    /// as long as it is alive, which keeps batch downloads bounded.
    pub async fn get_media_response(
        &self,
        url: &str,
        referer: Option<&str>,
    ) -> Result<MediaResponse> {
        let url = validate_media_url(url)?;
        let referer = referer.unwrap_or("https://www.instagram.com/");
        let request = self.build_request(&url, RequestKind::Media, Some(referer));
        let (response, permit) = self.execute(request, RequestKind::Media).await?;
        Ok(MediaResponse {
            response,
            _permit: permit,
        })
    }

    fn build_request(&self, url: &Url, kind: RequestKind, referer: Option<&str>) -> RequestBuilder {
        let mut request = self.inner.client.get(url.clone());

        request = match kind {
            RequestKind::Json => request.header(ACCEPT, "application/json, text/plain, */*"),
            RequestKind::Html => request
                .header(
                    ACCEPT,
                    "text/html,application/xhtml+xml,application/xml;q=0.9,*/*;q=0.8",
                )
                .header("sec-fetch-mode", "navigate")
                .header("sec-fetch-dest", "document"),
            RequestKind::Media => request
                .header(
                    ACCEPT,
                    "image/avif,image/webp,image/apng,image/*,video/*,*/*;q=0.8",
                )
                .header("sec-fetch-mode", "no-cors")
                .header("sec-fetch-dest", "image"),
        };

        if let Some(referer) = referer {
            if let Ok(value) = HeaderValue::from_str(referer) {
                request = request.header(REFERER, value);
            }
        }

        if is_instagram_host(url) {
            if let Ok(session) = self.inner.session.read() {
                if let Some(session) = session.as_deref() {
                    if let Ok(value) = HeaderValue::from_str(&format!("sessionid={session}")) {
                        request = request.header(COOKIE, value);
                    }
                }
            }
        }

        request
    }

    async fn execute(
        &self,
        request: RequestBuilder,
        kind: RequestKind,
    ) -> Result<(Response, OwnedSemaphorePermit)> {
        let limiter = if kind.is_media() {
            &self.inner.media
        } else {
            &self.inner.metadata
        };
        let max_attempts = self.inner.config.max_retries.saturating_add(1);

        for attempt in 0..max_attempts {
            let permit = limiter.acquire().await?;
            let attempt_request = request.try_clone().ok_or_else(|| {
                CoreError::InvalidInput("request body could not be cloned for retry".into())
            })?;

            match attempt_request.send().await {
                Ok(response) => {
                    let status = response.status();
                    if status.is_success() {
                        return Ok((response, permit));
                    }

                    let retry_after = parse_retry_after(response.headers());
                    let body = response.text().await.unwrap_or_default();
                    let error = status_error(status, retry_after, &body);
                    drop(permit);

                    if error.retryable() && attempt + 1 < max_attempts {
                        let delay = backoff(attempt, error.retry_after());
                        debug!(
                            status = status.as_u16(),
                            attempt,
                            ?delay,
                            "retrying Instagram request"
                        );
                        sleep(delay).await;
                        continue;
                    }

                    return Err(error);
                }
                Err(error) => {
                    let error = CoreError::Network(error);
                    drop(permit);

                    if error.retryable() && attempt + 1 < max_attempts {
                        let delay = backoff(attempt, None);
                        debug!(
                            attempt,
                            ?delay,
                            "retrying Instagram request after network error"
                        );
                        sleep(delay).await;
                        continue;
                    }

                    return Err(error);
                }
            }
        }

        Err(CoreError::Parse(
            "request retry loop exhausted unexpectedly".into(),
        ))
    }
}

fn build_client(config: &HttpConfig) -> Result<Client> {
    let mut headers = HeaderMap::new();
    headers.insert(ACCEPT_LANGUAGE, HeaderValue::from_static("en-US,en;q=0.9"));
    headers.insert("x-ig-app-id", HeaderValue::from_static(INSTAGRAM_APP_ID));
    headers.insert("x-asbd-id", HeaderValue::from_static("129477"));
    headers.insert("x-ig-www-claim", HeaderValue::from_static("0"));
    headers.insert(
        ORIGIN,
        HeaderValue::from_static("https://www.instagram.com"),
    );
    headers.insert("sec-fetch-site", HeaderValue::from_static("same-origin"));

    let jar = Arc::new(Jar::default());
    Client::builder()
        .user_agent(&config.user_agent)
        .default_headers(headers)
        .cookie_provider(jar)
        .timeout(config.request_timeout)
        .connect_timeout(config.connect_timeout)
        .redirect(reqwest::redirect::Policy::limited(5))
        .pool_max_idle_per_host(8)
        .tcp_keepalive(Duration::from_secs(30))
        .https_only(true)
        .gzip(true)
        .brotli(true)
        .build()
        .map_err(CoreError::Network)
}

async fn read_limited(response: Response, limit: usize) -> Result<Vec<u8>> {
    if let Some(length) = response.content_length() {
        if length > limit as u64 {
            return Err(CoreError::Parse(format!(
                "Instagram response is too large ({length} bytes, limit {limit})"
            )));
        }
    }

    let mut stream = response.bytes_stream();
    let mut output = BytesMut::with_capacity(64 * 1024);
    while let Some(chunk) = stream.next().await {
        let chunk = chunk?;
        if output.len() + chunk.len() > limit {
            return Err(CoreError::Parse(format!(
                "Instagram response exceeded the {limit} byte limit"
            )));
        }
        output.extend_from_slice(&chunk);
    }
    Ok(output.to_vec())
}

fn status_error(status: StatusCode, retry_after: Option<Duration>, body: &str) -> CoreError {
    let lower = body.to_ascii_lowercase();
    if lower.contains("wait a few minutes")
        || lower.contains("rate limit")
        || lower.contains("try again later")
    {
        return CoreError::RateLimited { retry_after };
    }

    match status {
        StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => CoreError::AuthRequired,
        StatusCode::NOT_FOUND | StatusCode::GONE => CoreError::NotFound,
        StatusCode::TOO_MANY_REQUESTS => CoreError::RateLimited { retry_after },
        _ => CoreError::HttpStatus {
            status: status.as_u16(),
            message: truncate(body.trim(), 500),
        },
    }
}

fn parse_retry_after(headers: &HeaderMap) -> Option<Duration> {
    headers
        .get(RETRY_AFTER)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.trim().parse::<u64>().ok())
        .map(Duration::from_secs)
}

fn backoff(attempt: u32, retry_after: Option<Duration>) -> Duration {
    if let Some(retry_after) = retry_after {
        // Never wait indefinitely in a desktop UI; surface the rate limit if
        // Instagram asks for a very long pause.
        return retry_after.min(Duration::from_secs(15));
    }
    let millis = 350u64.saturating_mul(1u64 << attempt.min(4));
    Duration::from_millis(millis.min(5_000))
}

fn truncate(value: &str, max_chars: usize) -> String {
    let mut chars = value.chars();
    let truncated: String = chars.by_ref().take(max_chars).collect();
    if chars.next().is_some() {
        format!("{truncated}…")
    } else {
        truncated
    }
}

fn is_instagram_host(url: &Url) -> bool {
    url.host_str()
        .map(|host| {
            let host = host.to_ascii_lowercase();
            host == "instagram.com" || host.ends_with(".instagram.com")
        })
        .unwrap_or(false)
}

fn redact_url(url: &Url) -> String {
    format!(
        "{}://{}{}",
        url.scheme(),
        url.host_str().unwrap_or(""),
        url.path()
    )
}

/// Normalize a value pasted by the user. Accepts both a raw session id and
/// `sessionid=...`; rejects header injection attempts.
pub fn normalize_session_id(raw: &str) -> Result<String> {
    let value = raw.trim();
    let value = value.strip_prefix("sessionid=").unwrap_or(value);
    let value = value.trim().trim_matches('"');

    if value.len() < 8 {
        return Err(CoreError::InvalidInput(
            "session id is too short; paste the value of the sessionid cookie".into(),
        ));
    }
    if value.len() > 4096 {
        return Err(CoreError::InvalidInput("session id is too long".into()));
    }
    if !value.chars().all(|character| {
        character.is_ascii_alphanumeric() || matches!(character, '%' | ':' | '_' | '-' | '.')
    }) {
        return Err(CoreError::InvalidInput(
            "session id contains unsupported characters".into(),
        ));
    }

    Ok(value.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_session_ids() {
        assert_eq!(
            normalize_session_id("  sessionid=123456789%3Aabc  ").unwrap(),
            "123456789%3Aabc"
        );
        assert!(normalize_session_id("short").is_err());
        assert!(normalize_session_id("12345678\r\nX-Evil: 1").is_err());
    }

    #[test]
    fn backoff_is_bounded() {
        assert!(backoff(0, None) >= Duration::from_millis(350));
        assert!(backoff(10, None) <= Duration::from_secs(5));
        assert_eq!(
            backoff(0, Some(Duration::from_secs(120))),
            Duration::from_secs(15)
        );
    }
}
