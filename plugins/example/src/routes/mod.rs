//! Routes below `/api/example`.

use serde::{Deserialize, Serialize};
use service_api::{Error, service_api};
use vespera::Schema;
use vespera::axum::{Extension, Json};
use yeollin_plugin::{Authorize, CurrentUser, PluginError};

/// Whether `apis/api` can be used from here.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Schema)]
#[serde(rename_all = "camelCase")]
pub enum Connection {
    Working,
    Unreachable,
    WrongKey,
}

#[derive(Debug, Serialize, Schema)]
pub struct ServiceStatus {
    pub connection: Connection,
    /// Whether its database answers. Unknown without a connection.
    pub database: Option<bool>,
}

/// What `apis/api` answers at `/admin/status`.
#[derive(Deserialize)]
struct Answer {
    database: bool,
}

impl From<Result<Answer, Error>> for ServiceStatus {
    fn from(answer: Result<Answer, Error>) -> Self {
        let (connection, database) = match answer {
            Ok(answer) => (Connection::Working, Some(answer.database)),
            Err(Error::WrongKey) => (Connection::WrongKey, None),
            Err(error) => {
                tracing::warn!("{error}");
                (Connection::Unreachable, None)
            }
        };
        Self {
            connection,
            database,
        }
    }
}

/// How the service is doing
///
/// Signing in is not enough to be allowed to do something, so every handler asks.
#[vespera::route(get, tags = ["example"])]
pub async fn status(
    Extension(current): Extension<CurrentUser>,
) -> Result<Json<ServiceStatus>, PluginError> {
    current.require_staff()?;
    Ok(Json(service_api().get("/admin/status").await.into()))
}

#[cfg(test)]
mod tests {
    use rstest::rstest;
    use service_api::StatusCode;

    use super::{Answer, Connection, Error, ServiceStatus};

    #[rstest]
    #[case(Ok(Answer { database: true }), Connection::Working, Some(true))]
    #[case(Ok(Answer { database: false }), Connection::Working, Some(false))]
    #[case(Err(Error::WrongKey), Connection::WrongKey, None)]
    #[case(
        Err(Error::Refused(StatusCode::NOT_FOUND, String::new())),
        Connection::Unreachable,
        None
    )]
    fn every_answer_has_a_status(
        #[case] answer: Result<Answer, Error>,
        #[case] connection: Connection,
        #[case] database: Option<bool>,
    ) {
        let status = ServiceStatus::from(answer);
        assert_eq!((status.connection, status.database), (connection, database));
    }
}
