//! Minimal `reqwest`-backed [`HttpClient`] for official GPUI 0.3.x.
//!
//! Downmark uses this to fetch remote (`http`/`https`) images referenced by
//! Markdown documents (for example, README badges).

use std::collections::HashMap;
use std::mem;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

use futures::{FutureExt as _, TryStreamExt as _};
use gpui_kit::http_client::{
    self, AsyncBody, HttpClient, RedirectPolicy, RequestTimeout, Url, http,
};
use reqwest::header::{HeaderMap, HeaderValue};
use reqwest::redirect;

static RUNTIME: OnceLock<tokio::runtime::Runtime> = OnceLock::new();

type ClientFactory = dyn Fn(redirect::Policy) -> reqwest::Result<reqwest::Client> + Send + Sync;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum RedirectPolicyKey {
    NoFollow,
    FollowLimit(u32),
    FollowAll,
}

/// Reqwest-based implementation of GPUI's [`HttpClient`] trait.
pub(crate) struct ReqwestClient {
    client: reqwest::Client,
    user_agent: Option<HeaderValue>,
    handle: tokio::runtime::Handle,
    rebuild: Arc<ClientFactory>,
    by_policy: Mutex<HashMap<RedirectPolicyKey, reqwest::Client>>,
}

impl std::fmt::Debug for ReqwestClient {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ReqwestClient")
            .field("user_agent", &self.user_agent)
            .finish_non_exhaustive()
    }
}

impl ReqwestClient {
    /// Builds a client that sends the given `User-Agent` header on every request.
    ///
    /// # Errors
    ///
    /// Returns an error if `agent` is not a valid HTTP header value or if the
    /// underlying TLS/HTTP client cannot be initialized.
    pub(crate) fn user_agent(agent: &str) -> anyhow::Result<Self> {
        let mut default_headers = HeaderMap::new();
        default_headers.insert(http::header::USER_AGENT, HeaderValue::from_str(agent)?);
        let user_agent = default_headers.get(http::header::USER_AGENT).cloned();

        let rebuild: Arc<ClientFactory> = Arc::new(move |policy| {
            reqwest::Client::builder()
                .use_rustls_tls()
                .connect_timeout(Duration::from_secs(10))
                .tcp_keepalive(Duration::from_secs(30))
                .pool_idle_timeout(Duration::from_secs(30))
                .http2_keep_alive_interval(Duration::from_secs(15))
                .http2_keep_alive_timeout(Duration::from_secs(10))
                .http2_keep_alive_while_idle(true)
                .default_headers(default_headers.clone())
                .redirect(policy)
                .build()
        });

        let client = rebuild(redirect::Policy::default())?;
        let handle = runtime_handle()?;

        Ok(Self {
            client,
            user_agent,
            handle,
            rebuild,
            by_policy: Mutex::new(HashMap::new()),
        })
    }

    fn client_for(&self, policy: Option<&RedirectPolicy>) -> reqwest::Result<reqwest::Client> {
        let Some(policy) = policy else {
            return Ok(self.client.clone());
        };
        let (key, redirect_policy) = match policy {
            RedirectPolicy::NoFollow => (RedirectPolicyKey::NoFollow, redirect::Policy::none()),
            RedirectPolicy::FollowLimit(limit) => (
                RedirectPolicyKey::FollowLimit(*limit),
                redirect::Policy::limited(usize::try_from(*limit).unwrap_or(usize::MAX)),
            ),
            RedirectPolicy::FollowAll => {
                (RedirectPolicyKey::FollowAll, redirect::Policy::limited(100))
            }
        };
        let mut clients = self
            .by_policy
            .lock()
            .expect("http client cache lock poisoned");
        if let Some(cached) = clients.get(&key) {
            return Ok(cached.clone());
        }
        let client = (self.rebuild)(redirect_policy)?;
        clients.insert(key, client.clone());
        Ok(client)
    }
}

fn runtime_handle() -> anyhow::Result<tokio::runtime::Handle> {
    if let Ok(handle) = tokio::runtime::Handle::try_current() {
        return Ok(handle);
    }
    if let Some(runtime) = RUNTIME.get() {
        return Ok(runtime.handle().clone());
    }
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .thread_name("downmark-http")
        .build()?;
    let handle = RUNTIME.get_or_init(|| runtime).handle().clone();
    Ok(handle)
}

impl HttpClient for ReqwestClient {
    fn proxy(&self) -> Option<&Url> {
        None
    }

    fn user_agent(&self) -> Option<&HeaderValue> {
        self.user_agent.as_ref()
    }

    fn send(
        &self,
        req: http::Request<AsyncBody>,
    ) -> futures::future::BoxFuture<'static, anyhow::Result<http_client::Response<AsyncBody>>> {
        let (parts, body) = req.into_parts();

        let client = match self.client_for(parts.extensions.get::<RedirectPolicy>()) {
            Ok(client) => client,
            Err(error) => return futures::future::ready(Err(error.into())).boxed(),
        };

        let mut request_builder = client
            .request(parts.method, parts.uri.to_string())
            .headers(parts.headers);
        if let Some(timeout) = parts.extensions.get::<RequestTimeout>() {
            request_builder = request_builder.timeout(timeout.0);
        }

        let handle = self.handle.clone();
        async move {
            let request_body = match body.0 {
                http_client::Inner::Empty => reqwest::Body::default(),
                http_client::Inner::Bytes(cursor) => reqwest::Body::from(cursor.into_inner()),
                http_client::Inner::AsyncReader(mut reader) => {
                    let mut buf = Vec::new();
                    futures::AsyncReadExt::read_to_end(&mut reader, &mut buf).await?;
                    reqwest::Body::from(buf)
                }
            };
            let request = request_builder.body(request_body);

            let join_handle = handle.spawn(async move { request.send().await });
            let abort_handle = join_handle.abort_handle();
            let _abort_on_drop = AbortOnDrop(abort_handle);

            let mut response = join_handle.await??;

            let headers = mem::take(response.headers_mut());
            let mut builder = http::Response::builder()
                .status(response.status().as_u16())
                .version(response.version());
            if let Some(dst_headers) = builder.headers_mut() {
                *dst_headers = headers;
            }

            let stream = response
                .bytes_stream()
                .map_err(futures::io::Error::other)
                .into_async_read();
            let response_body = AsyncBody::from_reader(stream);

            Ok(builder.body(response_body)?)
        }
        .boxed()
    }
}

struct AbortOnDrop(tokio::task::AbortHandle);

impl Drop for AbortOnDrop {
    fn drop(&mut self) {
        self.0.abort();
    }
}
