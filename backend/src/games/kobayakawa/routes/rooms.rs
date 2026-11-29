use crate::domain::room::{Room, RoomSettings, RoomStatus};
use crate::routes::error::{ApiError, ApiResult};
use crate::services::room_service::RoomService;
use axum::{
    extract::{Path, State},
    Json,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

#[derive(Debug, Deserialize)]
pub struct CreateRoomRequest {
    pub host_name: String,
    #[serde(default = "default_max_players")]
    pub max_players: u8,
}

fn default_max_players() -> u8 {
    4
}

#[derive(Debug, Serialize)]
pub struct CreateRoomResponse {
    pub room: RoomResponse,
    pub player_id: Uuid,
    pub token: String,
}

#[derive(Debug, Deserialize)]
pub struct JoinRoomRequest {
    pub player_name: String,
}

#[derive(Debug, Deserialize)]
pub struct JoinAiRequest {
    /// AI strategy index (0 = random, 1 = heuristic).
    #[serde(default)]
    pub strategy: u8,
}

#[derive(Debug, Serialize)]
pub struct JoinRoomResponse {
    pub room: RoomResponse,
    pub player_id: Uuid,
    pub seat: u8,
    pub token: String,
}

#[derive(Debug, Serialize)]
pub struct JoinAiResponse {
    pub room: RoomResponse,
    pub player_id: Uuid,
    pub seat: u8,
}

#[derive(Debug, Serialize)]
pub struct PlayerResponse {
    pub id: Uuid,
    pub seat: u8,
    pub name: String,
    pub controller: String,
    pub is_ready: bool,
}

impl From<crate::services::persistence::PlayerInfo> for PlayerResponse {
    fn from(p: crate::services::persistence::PlayerInfo) -> Self {
        Self {
            id: p.id,
            seat: p.seat,
            name: p.name,
            controller: match p.controller {
                crate::domain::player::PlayerController::Human => "human".to_string(),
                crate::domain::player::PlayerController::Ai { .. } => "ai".to_string(),
            },
            is_ready: p.is_ready,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct RoomResponse {
    pub id: Uuid,
    pub code: String,
    pub host_player_id: Option<Uuid>,
    pub status: RoomStatus,
    pub max_players: u8,
    pub settings: RoomSettings,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
    pub player_count: usize,
    pub players: Vec<PlayerResponse>,
}

impl From<Room> for RoomResponse {
    fn from(room: Room) -> Self {
        Self {
            id: room.id,
            code: room.code,
            host_player_id: room.host_player_id,
            status: room.status,
            max_players: room.max_players,
            settings: room.settings,
            created_at: room.created_at,
            updated_at: room.updated_at,
            player_count: 0, // Will be filled by service
            players: vec![],
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct SetReadyRequest {
    pub ready: bool,
}

#[derive(Debug, Deserialize)]
pub struct UpdateSettingsRequest {
    pub settings: RoomSettings,
}

pub async fn create_room(
    State(room_service): State<RoomService>,
    Json(req): Json<CreateRoomRequest>,
) -> ApiResult<Json<CreateRoomResponse>> {
    let (room, player_id, token) = room_service
        .create_room(req.host_name, req.max_players)
        .await?;

    let player_count = room_service.repository.count_players(room.id).await?;
    let players = room_service
        .persistence
        .get_players(room.id)
        .await
        .unwrap_or_default();
    let mut room_resp: RoomResponse = room.into();
    room_resp.player_count = player_count;
    room_resp.players = players.into_iter().map(PlayerResponse::from).collect();

    Ok(Json(CreateRoomResponse {
        room: room_resp,
        player_id,
        token,
    }))
}

pub async fn get_room(
    State(room_service): State<RoomService>,
    Path(room_id): Path<Uuid>,
) -> ApiResult<Json<RoomResponse>> {
    let room = room_service
        .get_room(room_id)
        .await?
        .ok_or_else(|| ApiError::NotFound("Room not found".to_string()))?;

    let player_count = room_service.repository.count_players(room.id).await?;
    let players = room_service
        .persistence
        .get_players(room.id)
        .await
        .unwrap_or_default();
    let mut room_resp: RoomResponse = room.into();
    room_resp.player_count = player_count;
    room_resp.players = players.into_iter().map(PlayerResponse::from).collect();

    Ok(Json(room_resp))
}

pub async fn get_room_by_code(
    State(room_service): State<RoomService>,
    Path(code): Path<String>,
) -> ApiResult<Json<RoomResponse>> {
    let room = room_service
        .get_room_by_code(&code)
        .await?
        .ok_or_else(|| ApiError::NotFound("Room not found".to_string()))?;

    let player_count = room_service.repository.count_players(room.id).await?;
    let players = room_service
        .persistence
        .get_players(room.id)
        .await
        .unwrap_or_default();
    let mut room_resp: RoomResponse = room.into();
    room_resp.player_count = player_count;
    room_resp.players = players.into_iter().map(PlayerResponse::from).collect();

    Ok(Json(room_resp))
}

pub async fn join_room(
    State(room_service): State<RoomService>,
    Path(room_id): Path<Uuid>,
    Json(req): Json<JoinRoomRequest>,
) -> ApiResult<Json<JoinRoomResponse>> {
    let room = room_service
        .get_room(room_id)
        .await?
        .ok_or_else(|| ApiError::NotFound("Room not found".to_string()))?;

    let (room, player_id, seat, token) =
        room_service.join_room(&room.code, req.player_name).await?;

    let player_count = room_service.repository.count_players(room.id).await?;
    let players = room_service
        .persistence
        .get_players(room.id)
        .await
        .unwrap_or_default();
    let mut room_resp: RoomResponse = room.into();
    room_resp.player_count = player_count;
    room_resp.players = players.into_iter().map(PlayerResponse::from).collect();

    Ok(Json(JoinRoomResponse {
        room: room_resp,
        player_id,
        seat,
        token,
    }))
}

pub async fn leave_room(
    State(room_service): State<RoomService>,
    Path(room_id): Path<Uuid>,
    // Player ID would come from auth middleware
    // For now, we'll use a header or query param
    axum::Extension(player_id): axum::Extension<Uuid>,
) -> ApiResult<Json<Value>> {
    let new_host = room_service.leave_room(room_id, player_id).await?;

    Ok(Json(serde_json::json!({
        "new_host": new_host
    })))
}

pub async fn set_ready(
    State(room_service): State<RoomService>,
    Path(room_id): Path<Uuid>,
    axum::Extension(player_id): axum::Extension<Uuid>,
    Json(req): Json<SetReadyRequest>,
) -> ApiResult<Json<Value>> {
    room_service
        .set_ready(room_id, player_id, req.ready)
        .await?;

    Ok(Json(serde_json::json!({"ok": true})))
}

pub async fn start_game(
    State(room_service): State<RoomService>,
    Path(room_id): Path<Uuid>,
    axum::Extension(player_id): axum::Extension<Uuid>,
) -> ApiResult<Json<Value>> {
    let game_id = room_service.start_game(room_id, player_id).await?;

    Ok(Json(serde_json::json!({
        "game_id": game_id
    })))
}

pub async fn update_settings(
    State(room_service): State<RoomService>,
    Path(room_id): Path<Uuid>,
    axum::Extension(player_id): axum::Extension<Uuid>,
    Json(req): Json<UpdateSettingsRequest>,
) -> ApiResult<Json<RoomResponse>> {
    let room = room_service
        .update_settings(room_id, player_id, req.settings)
        .await?;
    let player_count = room_service.repository.count_players(room.id).await?;
    let players = room_service
        .persistence
        .get_players(room.id)
        .await
        .unwrap_or_default();
    let mut room_resp: RoomResponse = room.into();
    room_resp.player_count = player_count;
    room_resp.players = players.into_iter().map(PlayerResponse::from).collect();

    Ok(Json(room_resp))
}

pub async fn join_ai_by_code(
    State(room_service): State<RoomService>,
    Path(code): Path<String>,
    Json(req): Json<JoinAiRequest>,
) -> ApiResult<Json<JoinAiResponse>> {
    let (room, player_id, seat) = room_service.join_ai(&code, req.strategy).await?;

    let player_count = room_service.repository.count_players(room.id).await?;
    let players = room_service
        .persistence
        .get_players(room.id)
        .await
        .unwrap_or_default();
    let mut room_resp: RoomResponse = room.into();
    room_resp.player_count = player_count;
    room_resp.players = players.into_iter().map(PlayerResponse::from).collect();

    Ok(Json(JoinAiResponse {
        room: room_resp,
        player_id,
        seat,
    }))
}

pub async fn join_room_by_code(
    State(room_service): State<RoomService>,
    Path(code): Path<String>,
    Json(req): Json<JoinRoomRequest>,
) -> ApiResult<Json<JoinRoomResponse>> {
    let (room, player_id, seat, token) = room_service.join_room(&code, req.player_name).await?;

    let player_count = room_service.repository.count_players(room.id).await?;
    let players = room_service
        .persistence
        .get_players(room.id)
        .await
        .unwrap_or_default();
    let mut room_resp: RoomResponse = room.into();
    room_resp.player_count = player_count;
    room_resp.players = players.into_iter().map(PlayerResponse::from).collect();

    Ok(Json(JoinRoomResponse {
        room: room_resp,
        player_id,
        seat,
        token,
    }))
}
