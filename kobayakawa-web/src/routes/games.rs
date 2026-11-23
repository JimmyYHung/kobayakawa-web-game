use crate::domain::action::Action;
use crate::domain::player::{BetDecision, PlayerController};
use crate::routes::error::{ApiError, ApiResult};
use crate::services::game_service::GameService;
use axum::{
    extract::{Path, State},
    Json,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

#[derive(Debug, Deserialize)]
pub struct ActionRequest {
    pub request_id: Uuid,
    pub action: Action,
}

#[derive(Debug, Deserialize)]
pub struct BetRequest {
    pub request_id: Uuid,
    pub decision: BetDecision,
}

#[derive(Debug, Deserialize)]
pub struct ControllerRequest {
    pub player_id: Uuid,
    pub controller: PlayerController,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct GameStateResponse {
    pub game_id: Uuid,
    pub room_id: Uuid,
    pub room_code: String,
    pub phase: String,
    pub flow_state: String,
    pub round: u8,
    pub deck_count: usize,
    pub discard_pile: Vec<u8>,
    pub kobayakawa: Option<u8>,
    pub pot: u8,
    pub round_bets: u8,
    pub current_actor: Option<Uuid>,
    pub current_bettor: Option<Uuid>,
    pub starting_player: Option<Uuid>,
    pub winner: Option<Uuid>,
    pub final_winner: Option<Uuid>,
    pub players: Vec<PlayerStateResponse>,
    pub is_my_turn: bool,
    pub can_bet: bool,
    pub bet_cost: u8,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct PlayerStateResponse {
    pub id: Uuid,
    pub seat: u8,
    pub name: String,
    pub connected: bool,
    pub coins: u8,
    pub hand: Option<u8>,
    pub pending_draw: Option<u8>,
    pub discarded: Vec<u8>,
    pub has_acted: bool,
    pub bet: Option<String>,
    pub rounds_won: u8,
    pub is_ready: bool,
    pub controller: String,
}

pub async fn process_action(
    State(game_service): State<GameService>,
    Path(game_id): Path<Uuid>,
    axum::Extension(player_id): axum::Extension<Uuid>,
    Json(req): Json<ActionRequest>,
) -> ApiResult<Json<Value>> {
    let events = game_service
        .process_action(game_id, player_id, req.action)
        .await?;

    Ok(Json(serde_json::json!({
        "ok": true,
        "data": {
            "events": events
        }
    })))
}

pub async fn process_bet(
    State(game_service): State<GameService>,
    Path(game_id): Path<Uuid>,
    axum::Extension(player_id): axum::Extension<Uuid>,
    Json(req): Json<BetRequest>,
) -> ApiResult<Json<Value>> {
    let events = game_service
        .process_bet(game_id, player_id, req.decision)
        .await?;

    Ok(Json(serde_json::json!({
        "ok": true,
        "data": {
            "events": events
        }
    })))
}

pub async fn set_player_controller(
    State(game_service): State<GameService>,
    Path(game_id): Path<Uuid>,
    Json(req): Json<ControllerRequest>,
) -> ApiResult<Json<Value>> {
    game_service
        .set_player_controller(game_id, req.player_id, req.controller)
        .await?;

    Ok(Json(serde_json::json!({
        "ok": true,
        "data": {
            "player_id": req.player_id,
            "controller": match req.controller {
                PlayerController::Human => "human",
                PlayerController::Ai { .. } => "ai",
            }
        }
    })))
}

pub async fn resolve_round(
    State(game_service): State<GameService>,
    Path(game_id): Path<Uuid>,
) -> ApiResult<Json<Value>> {
    let events = game_service.resolve_round(game_id).await?;

    Ok(Json(serde_json::json!({
        "ok": true,
        "data": {
            "events": events
        }
    })))
}

pub async fn continue_round(
    State(game_service): State<GameService>,
    Path(game_id): Path<Uuid>,
) -> ApiResult<Json<Value>> {
    let events = game_service.continue_round(game_id).await?;

    Ok(Json(serde_json::json!({
        "ok": true,
        "data": {
            "events": events
        }
    })))
}

pub async fn get_game_state(
    State(game_service): State<GameService>,
    Path(game_id): Path<Uuid>,
    axum::Extension(player_id): axum::Extension<Uuid>,
) -> ApiResult<Json<GameStateResponse>> {
    let visible_state = game_service
        .get_visible_state(game_id, player_id)
        .await?
        .ok_or_else(|| ApiError::NotFound("Game not found".to_string()))?;

    // Parse the visible state into our response type
    let response: GameStateResponse =
        serde_json::from_value(visible_state).map_err(|e| ApiError::Internal(e.to_string()))?;

    Ok(Json(response))
}

pub async fn get_game_events(
    State(game_service): State<GameService>,
    Path(game_id): Path<Uuid>,
    axum::Extension(player_id): axum::Extension<Uuid>,
) -> ApiResult<Json<Value>> {
    let events = game_service.get_events(game_id, player_id).await?;

    Ok(Json(serde_json::json!({
        "ok": true,
        "data": {
            "events": events
        }
    })))
}

pub async fn handle_action_timeout(
    State(game_service): State<GameService>,
    Path(game_id): Path<Uuid>,
    axum::Extension(player_id): axum::Extension<Uuid>,
) -> ApiResult<Json<Value>> {
    let events = game_service
        .handle_action_timeout(game_id, player_id)
        .await?;

    Ok(Json(serde_json::json!({
        "ok": true,
        "data": {
            "events": events
        }
    })))
}

pub async fn handle_bet_timeout(
    State(game_service): State<GameService>,
    Path(game_id): Path<Uuid>,
    axum::Extension(player_id): axum::Extension<Uuid>,
) -> ApiResult<Json<Value>> {
    let events = game_service.handle_bet_timeout(game_id, player_id).await?;

    Ok(Json(serde_json::json!({
        "ok": true,
        "data": {
            "events": events
        }
    })))
}
