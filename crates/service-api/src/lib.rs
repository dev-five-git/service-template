//! How the plugins of the admin reach `apis/api`.
//!
//! The data of the service belongs to `apis/api`, with its rules. A plugin asks for it here
//! instead of opening the database itself:
//!
//! ```no_run
//! # #[derive(serde::Deserialize)] struct Order;
//! # #[derive(serde::Serialize)] struct Refund { reason: String }
//! # async fn example() -> Result<(), service_api::Error> {
//! use service_api::{Method, service_api};
//!
//! let orders: Vec<Order> = service_api().get("/admin/orders").await?;
//! let refund = Refund { reason: "broken".to_string() };
//! let order: Order = service_api().send(Method::POST, "/admin/orders/1/refund", &refund).await?;
//! # Ok(()) }
//! ```

use std::{env, fmt, sync::LazyLock, time::Duration};

use reqwest::{Client, RequestBuilder, redirect::Policy};
pub use reqwest::{Method, StatusCode};
use serde::{Serialize, de::DeserializeOwned};

/// Same as in apis/api.
const ADMIN_KEY_HEADER: &str = "x-admin-key";

#[derive(Debug)]
pub enum Error {
    /// No answer, or none that makes sense. The reason belongs in the log only.
    Unreachable(reqwest::Error),
    /// `ADMIN_API_KEY` is not the same on both sides, or missing in `apis/api`.
    WrongKey,
    /// What the API says about a request that it does not accept.
    Refused(StatusCode, String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unreachable(error) => write!(f, "the service API does not answer: {error}"),
            Self::WrongKey => write!(f, "the service API does not accept ADMIN_API_KEY"),
            Self::Refused(status, body) => write!(f, "the service API answers {status}: {body}"),
        }
    }
}

impl std::error::Error for Error {}

impl From<reqwest::Error> for Error {
    fn from(error: reqwest::Error) -> Self {
        Self::Unreachable(error)
    }
}

pub struct ServiceApi {
    address: String,
    client: Client,
    key: String,
}

/// The API at `API_URL`, with `ADMIN_API_KEY`.
pub fn service_api() -> &'static ServiceApi {
    static API: LazyLock<ServiceApi> = LazyLock::new(|| {
        let set = |name| env::var(name).ok().filter(|value| !value.is_empty());
        let for_development = |value: &str| match cfg!(debug_assertions) {
            true => value.to_string(),
            false => String::new(),
        };
        ServiceApi::new(
            set("API_URL").unwrap_or_else(|| for_development("http://localhost:8000")),
            set("ADMIN_API_KEY").unwrap_or_else(|| for_development("only-for-development")),
        )
    });
    &API
}

impl ServiceApi {
    pub fn new(address: impl Into<String>, key: impl Into<String>) -> Self {
        let client = Client::builder()
            .timeout(Duration::from_secs(10))
            // The key must not follow to another address.
            .redirect(Policy::none())
            .build()
            .expect("a client without special settings");
        Self {
            address: address.into().trim_end_matches('/').to_string(),
            client,
            key: key.into(),
        }
    }

    pub async fn get<T: DeserializeOwned>(&self, path: &str) -> Result<T, Error> {
        self.answer(self.request(Method::GET, path)).await
    }

    pub async fn send<T: DeserializeOwned>(
        &self,
        method: Method,
        path: &str,
        body: &(impl Serialize + ?Sized),
    ) -> Result<T, Error> {
        self.answer(self.request(method, path).json(body)).await
    }

    fn request(&self, method: Method, path: &str) -> RequestBuilder {
        let address = format!("{}{path}", self.address);
        let request = self.client.request(method, address);
        request.header(ADMIN_KEY_HEADER, &self.key)
    }

    async fn answer<T: DeserializeOwned>(&self, request: RequestBuilder) -> Result<T, Error> {
        let answer = request.send().await?;
        match answer.status() {
            StatusCode::UNAUTHORIZED => Err(Error::WrongKey),
            status if status.is_success() => Ok(answer.json().await?),
            status => Err(Error::Refused(status, answer.text().await?)),
        }
    }
}

#[cfg(test)]
mod tests {
    use rstest::rstest;
    use serde_json::{Value, json};
    use vespera::axum::{
        Json, Router,
        http::{HeaderMap, StatusCode},
        response::Redirect,
        routing::{get, post},
    };

    use super::{ADMIN_KEY_HEADER, Error, Method, ServiceApi};

    async fn served() -> String {
        let guarded = |headers: HeaderMap| async move {
            match headers
                .get(ADMIN_KEY_HEADER)
                .is_some_and(|key| key == "a-key")
            {
                true => Ok(Json(json!({ "orders": 3 }))),
                false => Err(StatusCode::UNAUTHORIZED),
            }
        };
        let router = Router::new()
            .route("/admin/orders", get(guarded))
            .route("/admin/echo", post(|body: Json<Value>| async { body }))
            .route(
                "/admin/taken",
                get(|| async { (StatusCode::CONFLICT, "taken") }),
            )
            .route(
                "/admin/moved",
                get(|| async { Redirect::temporary("/admin/orders") }),
            )
            .route("/admin/page", get(|| async { "<html>" }));
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = format!("http://{}/", listener.local_addr().unwrap());
        tokio::spawn(async move { vespera::axum::serve(listener, router).await });
        address
    }

    #[tokio::test]
    async fn answers_come_back() {
        let api = ServiceApi::new(served().await, "a-key");
        let orders: Value = api.get("/admin/orders").await.unwrap();
        assert_eq!(orders, json!({ "orders": 3 }));

        let sent = json!({ "reason": "broken" });
        let echo: Value = api.send(Method::POST, "/admin/echo", &sent).await.unwrap();
        assert_eq!(echo, sent);
    }

    #[rstest]
    #[case::the_key_differs("another", "/admin/orders", "does not accept ADMIN_API_KEY")]
    #[case::the_api_refuses("a-key", "/admin/taken", "409 Conflict: taken")]
    #[case::it_is_somewhere_else("a-key", "/admin/moved", "307")]
    #[case::it_is_no_json("a-key", "/admin/page", "does not answer")]
    #[tokio::test]
    async fn failures_have_a_reason(#[case] key: &str, #[case] path: &str, #[case] reason: &str) {
        let api = ServiceApi::new(served().await, key);
        let error = api.get::<Value>(path).await.unwrap_err().to_string();
        assert!(error.contains(reason), "{error}");
    }

    #[tokio::test]
    async fn an_api_that_is_down_is_unreachable() {
        let api = ServiceApi::new("http://127.0.0.1:1", "a-key");
        let error = api.get::<Value>("/admin/orders").await.unwrap_err();
        assert!(matches!(error, Error::Unreachable(_)), "{error}");
    }
}
