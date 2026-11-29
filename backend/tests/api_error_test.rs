use axum::{body::Body, http::StatusCode, response::IntoResponse};
use kobayakawa_web::routes::error::ApiError;
use serde_json::json;
use tokio_test::block_on;

fn error_status_and_code(err: ApiError) -> (StatusCode, String, serde_json::Value) {
    let response = err.into_response();
    let (parts, body) = response.into_parts();
    let body_bytes = block_on(axum::body::to_bytes(body, usize::MAX)).unwrap();
    let value: serde_json::Value = serde_json::from_slice(&body_bytes).unwrap();
    (
        parts.status,
        value["error"]["code"].as_str().unwrap().to_string(),
        value,
    )
}

#[test]
fn test_not_found_status_and_code() {
    let err = ApiError::NotFound("Room not found".to_string());
    let (status, code, body) = error_status_and_code(err);
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(code, "NOT_FOUND");
    assert_eq!(body["ok"], false);
}

#[test]
fn test_room_full_status_and_code() {
    let err = ApiError::RoomFull;
    let (status, code, _) = error_status_and_code(err);
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(code, "ROOM_FULL");
}

#[test]
fn test_player_not_in_room_status_and_code() {
    let err = ApiError::PlayerNotInRoom;
    let (status, code, _) = error_status_and_code(err);
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(code, "PLAYER_NOT_IN_ROOM");
}

#[test]
fn test_not_your_turn_status_and_code() {
    let err = ApiError::NotYourTurn;
    let (status, code, _) = error_status_and_code(err);
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(code, "NOT_YOUR_TURN");
}

#[test]
fn test_invalid_phase_status_and_code() {
    let err = ApiError::InvalidPhase {
        expected: "Action".to_string(),
        actual: "Betting".to_string(),
    };
    let (status, code, _) = error_status_and_code(err);
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(code, "INVALID_PHASE");
}

#[test]
fn test_invalid_action_status_and_code() {
    let err = ApiError::InvalidAction("Already acted".to_string());
    let (status, code, _) = error_status_and_code(err);
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(code, "INVALID_ACTION");
}

#[test]
fn test_insufficient_coins_status_and_code() {
    let err = ApiError::InsufficientCoins { needed: 2, have: 1 };
    let (status, code, body) = error_status_and_code(err);
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(code, "INSUFFICIENT_COINS");
    assert!(body["error"]["message"]
        .as_str()
        .unwrap()
        .contains("need 2"));
    assert!(body["error"]["message"]
        .as_str()
        .unwrap()
        .contains("have 1"));
}

#[test]
fn test_player_already_in_room_status_and_code() {
    let err = ApiError::PlayerAlreadyInRoom;
    let (status, code, _) = error_status_and_code(err);
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(code, "PLAYER_ALREADY_IN_ROOM");
}

#[test]
fn test_not_host_status_and_code() {
    let err = ApiError::NotHost;
    let (status, code, _) = error_status_and_code(err);
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(code, "NOT_HOST");
}

#[test]
fn test_game_in_progress_status_and_code() {
    let err = ApiError::GameInProgress;
    let (status, code, _) = error_status_and_code(err);
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(code, "GAME_IN_PROGRESS");
}

#[test]
fn test_invalid_player_count_status_and_code() {
    let err = ApiError::InvalidPlayerCount;
    let (status, code, _) = error_status_and_code(err);
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(code, "INVALID_PLAYER_COUNT");
}

#[test]
fn test_validation_status_and_code() {
    let err = ApiError::Validation("Room code already exists".to_string());
    let (status, code, _) = error_status_and_code(err);
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(code, "VALIDATION_ERROR");
}

#[test]
fn test_unauthorized_status_and_code() {
    let err = ApiError::Unauthorized;
    let (status, code, _) = error_status_and_code(err);
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(code, "UNAUTHORIZED");
}

#[test]
fn test_rate_limited_status_and_code() {
    let err = ApiError::RateLimited;
    let (status, code, _) = error_status_and_code(err);
    assert_eq!(status, StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(code, "RATE_LIMITED");
}

#[test]
fn test_duplicate_request_status_and_code() {
    let err = ApiError::DuplicateRequest;
    let (status, code, _) = error_status_and_code(err);
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(code, "DUPLICATE_REQUEST");
}

#[test]
fn test_internal_status_and_code() {
    let err = ApiError::Internal("boom".to_string());
    let (status, code, _) = error_status_and_code(err);
    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(code, "INTERNAL_ERROR");
}

#[test]
fn test_error_body_shape() {
    let err = ApiError::NotFound("missing".to_string());
    let (_, _, body) = error_status_and_code(err);
    assert_eq!(body["ok"], false);
    assert_eq!(body["error"]["code"], "NOT_FOUND");
    assert_eq!(body["error"]["message"], "Room not found");
    assert_eq!(body["error"]["details"], json!({}));
}
