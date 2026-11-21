use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde_json::json;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ApiError {
    #[error("Room not found")]
    NotFound(String),
    #[error("Room is full")]
    RoomFull,
    #[error("Player not in room")]
    PlayerNotInRoom,
    #[error("Not your turn")]
    NotYourTurn,
    #[error("Invalid phase: expected {expected:?}, got {actual:?}")]
    InvalidPhase { expected: String, actual: String },
    #[error("Invalid action: {0}")]
    InvalidAction(String),
    #[error("Insufficient coins: need {needed}, have {have}")]
    InsufficientCoins { needed: u8, have: u8 },
    #[error("Player already in room")]
    PlayerAlreadyInRoom,
    #[error("Not host")]
    NotHost,
    #[error("Game already in progress")]
    GameInProgress,
    #[error("Invalid player count")]
    InvalidPlayerCount,
    #[error("Validation error: {0}")]
    Validation(String),
    #[error("Unauthorized")]
    Unauthorized,
    #[error("Rate limited")]
    RateLimited,
    #[error("Duplicate request")]
    DuplicateRequest,
    #[error("Internal error: {0}")]
    Internal(String),
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, code, message) = match &self {
            ApiError::NotFound(_) => (StatusCode::NOT_FOUND, "NOT_FOUND", self.to_string()),
            ApiError::RoomFull => (StatusCode::CONFLICT, "ROOM_FULL", self.to_string()),
            ApiError::PlayerNotInRoom => (
                StatusCode::FORBIDDEN,
                "PLAYER_NOT_IN_ROOM",
                self.to_string(),
            ),
            ApiError::NotYourTurn => (StatusCode::CONFLICT, "NOT_YOUR_TURN", self.to_string()),
            ApiError::InvalidPhase { .. } => {
                (StatusCode::CONFLICT, "INVALID_PHASE", self.to_string())
            }
            ApiError::InvalidAction(_) => {
                (StatusCode::BAD_REQUEST, "INVALID_ACTION", self.to_string())
            }
            ApiError::InsufficientCoins { .. } => {
                (StatusCode::CONFLICT, "INSUFFICIENT_COINS", self.to_string())
            }
            ApiError::PlayerAlreadyInRoom => (
                StatusCode::CONFLICT,
                "PLAYER_ALREADY_IN_ROOM",
                self.to_string(),
            ),
            ApiError::NotHost => (StatusCode::FORBIDDEN, "NOT_HOST", self.to_string()),
            ApiError::GameInProgress => {
                (StatusCode::CONFLICT, "GAME_IN_PROGRESS", self.to_string())
            }
            ApiError::InvalidPlayerCount => (
                StatusCode::BAD_REQUEST,
                "INVALID_PLAYER_COUNT",
                self.to_string(),
            ),
            ApiError::Validation(_) => (
                StatusCode::BAD_REQUEST,
                "VALIDATION_ERROR",
                self.to_string(),
            ),
            ApiError::Unauthorized => (StatusCode::UNAUTHORIZED, "UNAUTHORIZED", self.to_string()),
            ApiError::RateLimited => (
                StatusCode::TOO_MANY_REQUESTS,
                "RATE_LIMITED",
                self.to_string(),
            ),
            ApiError::DuplicateRequest => {
                (StatusCode::CONFLICT, "DUPLICATE_REQUEST", self.to_string())
            }
            ApiError::Internal(_) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "INTERNAL_ERROR",
                self.to_string(),
            ),
        };

        let body = Json(json!({
            "ok": false,
            "error": {
                "code": code,
                "message": message,
                "details": {}
            }
        }));

        (status, body).into_response()
    }
}

pub type ApiResult<T> = Result<T, ApiError>;

impl From<crate::services::room_service::RoomServiceError> for ApiError {
    fn from(err: crate::services::room_service::RoomServiceError) -> Self {
        match err {
            crate::services::room_service::RoomServiceError::NotFound => {
                ApiError::NotFound("Room not found".to_string())
            }
            crate::services::room_service::RoomServiceError::CodeExists => {
                ApiError::Validation("Room code already exists".to_string())
            }
            crate::services::room_service::RoomServiceError::RoomFull => ApiError::RoomFull,
            crate::services::room_service::RoomServiceError::InvalidCode => {
                ApiError::NotFound("Invalid room code".to_string())
            }
            crate::services::room_service::RoomServiceError::PlayerNotInRoom => {
                ApiError::PlayerNotInRoom
            }
            crate::services::room_service::RoomServiceError::PlayerAlreadyInRoom => {
                ApiError::PlayerAlreadyInRoom
            }
            crate::services::room_service::RoomServiceError::NotHost => ApiError::NotHost,
            crate::services::room_service::RoomServiceError::GameInProgress => {
                ApiError::GameInProgress
            }
            crate::services::room_service::RoomServiceError::InvalidPlayerCount => {
                ApiError::InvalidPlayerCount
            }
            crate::services::room_service::RoomServiceError::Repository(e) => {
                ApiError::Internal(e.to_string())
            }
            crate::services::room_service::RoomServiceError::Persistence(e) => {
                ApiError::Internal(e.to_string())
            }
            crate::services::room_service::RoomServiceError::Internal(e) => ApiError::Internal(e),
        }
    }
}

impl From<crate::services::game_service::GameServiceError> for ApiError {
    fn from(err: crate::services::game_service::GameServiceError) -> Self {
        match err {
            crate::services::game_service::GameServiceError::NotFound => {
                ApiError::NotFound("Game not found".to_string())
            }
            crate::services::game_service::GameServiceError::RoomNotFound => {
                ApiError::NotFound("Room not found".to_string())
            }
            crate::services::game_service::GameServiceError::PlayerNotInGame => {
                ApiError::PlayerNotInRoom
            }
            crate::services::game_service::GameServiceError::NotYourTurn => ApiError::NotYourTurn,
            crate::services::game_service::GameServiceError::InvalidPhase { expected, actual } => {
                ApiError::InvalidPhase {
                    expected: format!("{:?}", expected),
                    actual: format!("{:?}", actual),
                }
            }
            crate::services::game_service::GameServiceError::AlreadyActed => {
                ApiError::InvalidAction("Already acted".to_string())
            }
            crate::services::game_service::GameServiceError::InsufficientCoins => {
                ApiError::InsufficientCoins { needed: 1, have: 0 }
            }
            crate::services::game_service::GameServiceError::PendingDrawNotResolved => {
                ApiError::InvalidAction("Pending draw not resolved".to_string())
            }
            crate::services::game_service::GameServiceError::Rules(e) => {
                ApiError::InvalidAction(e.to_string())
            }
            crate::services::game_service::GameServiceError::Repository(e) => {
                ApiError::Internal(e.to_string())
            }
            crate::services::game_service::GameServiceError::RoomRepository(e) => {
                ApiError::Internal(e.to_string())
            }
            crate::services::game_service::GameServiceError::Persistence(e) => {
                ApiError::Internal(e.to_string())
            }
            crate::services::game_service::GameServiceError::Internal(e) => ApiError::Internal(e),
        }
    }
}

impl From<crate::domain::rules::RulesError> for ApiError {
    fn from(err: crate::domain::rules::RulesError) -> Self {
        match err {
            crate::domain::rules::RulesError::InvalidPhase { expected, actual } => {
                ApiError::InvalidPhase {
                    expected: format!("{:?}", expected),
                    actual: format!("{:?}", actual),
                }
            }
            crate::domain::rules::RulesError::NotYourTurn {
                expected: _,
                actual: _,
            } => ApiError::NotYourTurn,
            crate::domain::rules::RulesError::AlreadyActed => {
                ApiError::InvalidAction("Already acted".to_string())
            }
            crate::domain::rules::RulesError::DeckEmpty => {
                ApiError::Internal("Deck empty".to_string())
            }
            crate::domain::rules::RulesError::InvalidAction(msg) => ApiError::InvalidAction(msg),
            crate::domain::rules::RulesError::InsufficientCoins { needed, have } => {
                ApiError::InsufficientCoins { needed, have }
            }
            crate::domain::rules::RulesError::PlayerNotFound => ApiError::PlayerNotInRoom,
            crate::domain::rules::RulesError::GameNotInProgress => ApiError::GameInProgress,
            crate::domain::rules::RulesError::InvalidBetDecision => {
                ApiError::InvalidAction("Invalid bet decision".to_string())
            }
            crate::domain::rules::RulesError::PendingDrawNotResolved => {
                ApiError::InvalidAction("Pending draw not resolved".to_string())
            }
            crate::domain::rules::RulesError::NoCardsForKobayakawa => {
                ApiError::Internal("No cards for kobayakawa".to_string())
            }
        }
    }
}

impl From<crate::services::persistence::PersistenceError> for ApiError {
    fn from(err: crate::services::persistence::PersistenceError) -> Self {
        ApiError::Internal(err.to_string())
    }
}

impl From<sqlx::Error> for ApiError {
    fn from(err: sqlx::Error) -> Self {
        ApiError::Internal(err.to_string())
    }
}

impl From<serde_json::Error> for ApiError {
    fn from(err: serde_json::Error) -> Self {
        ApiError::Internal(err.to_string())
    }
}

impl From<uuid::Error> for ApiError {
    fn from(err: uuid::Error) -> Self {
        ApiError::Internal(err.to_string())
    }
}

impl From<crate::repositories::room_repository::RoomRepositoryError> for ApiError {
    fn from(err: crate::repositories::room_repository::RoomRepositoryError) -> Self {
        match err {
            crate::repositories::room_repository::RoomRepositoryError::Database(e) => {
                ApiError::Internal(e.to_string())
            }
            crate::repositories::room_repository::RoomRepositoryError::Serialization(e) => {
                ApiError::Internal(e.to_string())
            }
            crate::repositories::room_repository::RoomRepositoryError::Persistence(e) => {
                ApiError::Internal(e.to_string())
            }
            crate::repositories::room_repository::RoomRepositoryError::NotFound => {
                ApiError::NotFound("Room not found".to_string())
            }
        }
    }
}

impl From<crate::repositories::game_repository::GameRepositoryError> for ApiError {
    fn from(err: crate::repositories::game_repository::GameRepositoryError) -> Self {
        match err {
            crate::repositories::game_repository::GameRepositoryError::Database(e) => {
                ApiError::Internal(e.to_string())
            }
            crate::repositories::game_repository::GameRepositoryError::Serialization(e) => {
                ApiError::Internal(e.to_string())
            }
            crate::repositories::game_repository::GameRepositoryError::Persistence(e) => {
                ApiError::Internal(e.to_string())
            }
            crate::repositories::game_repository::GameRepositoryError::NotFound => {
                ApiError::NotFound("Game not found".to_string())
            }
        }
    }
}
