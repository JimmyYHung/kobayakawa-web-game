use crate::domain::player::PlayerController;
use crate::domain::room::{Room, RoomSettings, RoomStatus};
use crate::repositories::room_repository::RoomRepository;
use crate::services::game_service::GameService;
use crate::services::persistence::PersistenceService;
use crate::ws::hub::WsHub;
use argon2::password_hash::{rand_core::OsRng, SaltString};
use argon2::{Argon2, PasswordHash, PasswordHasher, PasswordVerifier};
use chrono::Utc;
use rand::Rng;
use thiserror::Error;
use uuid::Uuid;

#[derive(Debug, Error)]
pub enum RoomServiceError {
    #[error("Room not found")]
    NotFound,
    #[error("Room code already exists")]
    CodeExists,
    #[error("Room is full")]
    RoomFull,
    #[error("Invalid room code")]
    InvalidCode,
    #[error("Player not in room")]
    PlayerNotInRoom,
    #[error("Player already in room")]
    PlayerAlreadyInRoom,
    #[error("Not host")]
    NotHost,
    #[error("Game already in progress")]
    GameInProgress,
    #[error("Invalid player count: need 3-6 players")]
    InvalidPlayerCount,
    #[error("Repository error: {0}")]
    Repository(#[from] crate::repositories::room_repository::RoomRepositoryError),
    #[error("Persistence error: {0}")]
    Persistence(#[from] crate::services::persistence::PersistenceError),
    #[error("Internal error: {0}")]
    Internal(String),
}

#[derive(Clone)]
pub struct RoomService {
    pub repository: RoomRepository,
    pub persistence: PersistenceService,
    pub ws_hub: Option<WsHub>,
    pub game_service: Option<GameService>,
}

impl RoomService {
    pub fn new(repository: RoomRepository, persistence: PersistenceService) -> Self {
        Self {
            repository,
            persistence,
            ws_hub: None,
            game_service: None,
        }
    }

    pub fn with_ws_hub(mut self, hub: WsHub) -> Self {
        self.ws_hub = Some(hub);
        self
    }

    pub fn with_game_service(mut self, gs: GameService) -> Self {
        self.game_service = Some(gs);
        self
    }

    pub async fn create_room(
        &self,
        host_name: String,
        max_players: u8,
    ) -> Result<(Room, Uuid, String), RoomServiceError> {
        if !(3..=6).contains(&max_players) {
            return Err(RoomServiceError::InvalidPlayerCount);
        }

        let code = self.generate_unique_code().await?;
        let host_id = Uuid::new_v4();
        let room = Room::new(code.clone(), host_id, max_players);

        // Save room
        self.repository.create(&room).await?;

        // Create host player with token
        let token = self.generate_token();
        let token_hash = self.hash_token(&token)?;

        let player = crate::domain::player::Player::new(host_id, 1, host_name);
        self.persistence
            .create_player(
                host_id,
                room.id,
                1,
                player.name.clone(),
                token_hash,
                player.controller,
            )
            .await?;

        Ok((room, host_id, token))
    }

    /// Add an AI player to the room (fills a missing human player slot).
    pub async fn join_ai(
        &self,
        code: &str,
        strategy: u8,
    ) -> Result<(Room, Uuid, u8), RoomServiceError> {
        let room = self
            .repository
            .get_by_code(code)
            .await?
            .ok_or(RoomServiceError::NotFound)?;

        if room.status != RoomStatus::Waiting {
            return Err(RoomServiceError::GameInProgress);
        }

        let player_count = self.repository.count_players(room.id).await?;
        if room.is_full(player_count) {
            return Err(RoomServiceError::RoomFull);
        }

        let player_id = Uuid::new_v4();
        let seat = (player_count + 1) as u8;
        let name = format!("AI {}", seat);

        let mut player = crate::domain::player::Player::new(player_id, seat, name);
        player.controller = PlayerController::Ai { strategy };

        self.persistence
            .create_player(
                player_id,
                room.id,
                seat,
                player.name.clone(),
                String::new(),
                player.controller,
            )
            .await?;

        // AI players are auto-ready
        self.persistence
            .set_player_ready(player_id, true)
            .await
            .ok();

        // Broadcast player joined and room updated
        if let Some(hub) = &self.ws_hub {
            // Send PlayerJoined event
            hub.broadcast_to_room(
                room.id,
                crate::ws::message::ServerMessage::PlayerJoined {
                    player: serde_json::json!({
                        "id": player_id,
                        "seat": seat,
                        "name": player.name,
                        "controller": "ai",
                        "is_ready": true,
                    }),
                },
            )
            .await;

            // Send PlayerReady event for AI
            hub.broadcast_to_room(
                room.id,
                crate::ws::message::ServerMessage::PlayerReady {
                    player_id,
                    ready: true,
                },
            )
            .await;

            // Send updated room state
            let player_count = self.repository.count_players(room.id).await.unwrap_or(0);
            let players = self
                .persistence
                .get_players(room.id)
                .await
                .unwrap_or_default();
            let mut room_resp: crate::routes::rooms::RoomResponse = room.clone().into();
            room_resp.player_count = player_count;
            room_resp.players = players
                .into_iter()
                .map(crate::routes::rooms::PlayerResponse::from)
                .collect();
            let room_value = serde_json::to_value(&room_resp).unwrap_or_default();
            hub.broadcast_to_room(
                room.id,
                crate::ws::message::ServerMessage::RoomUpdated { room: room_value },
            )
            .await;
        }

        Ok((room, player_id, seat))
    }

    pub async fn join_room(
        &self,
        code: &str,
        player_name: String,
    ) -> Result<(Room, Uuid, u8, String), RoomServiceError> {
        let room = self
            .repository
            .get_by_code(code)
            .await?
            .ok_or(RoomServiceError::NotFound)?;

        if room.status != RoomStatus::Waiting {
            return Err(RoomServiceError::GameInProgress);
        }

        let player_count = self.repository.count_players(room.id).await?;
        if room.is_full(player_count) {
            return Err(RoomServiceError::RoomFull);
        }

        let player_id = Uuid::new_v4();
        let seat = (player_count + 1) as u8;
        let token = self.generate_token();
        let token_hash = self.hash_token(&token)?;

        let player = crate::domain::player::Player::new(player_id, seat, player_name);
        self.persistence
            .create_player(
                player_id,
                room.id,
                seat,
                player.name.clone(),
                token_hash,
                player.controller,
            )
            .await?;

        // Broadcast player joined event
        if let Some(hub) = &self.ws_hub {
            hub.broadcast_to_room(
                room.id,
                crate::ws::message::ServerMessage::PlayerJoined {
                    player: serde_json::json!({
                        "id": player_id,
                        "seat": seat,
                        "name": player.name,
                        "controller": "human",
                        "is_ready": false,
                    }),
                },
            )
            .await;
        }

        Ok((room, player_id, seat, token))
    }

    pub async fn leave_room(
        &self,
        room_id: Uuid,
        player_id: Uuid,
    ) -> Result<Option<Uuid>, RoomServiceError> {
        let room = self
            .repository
            .get(room_id)
            .await?
            .ok_or(RoomServiceError::NotFound)?;

        self.persistence.delete_player(player_id).await?;

        // Check if host left
        let new_host = if room.host_player_id == Some(player_id) {
            // Find next player by seat order
            let players = self.persistence.get_players(room_id).await?;
            players.into_iter().min_by_key(|p| p.seat).map(|p| p.id)
        } else {
            room.host_player_id
        };

        // Update room host if changed
        if new_host != room.host_player_id {
            let mut updated_room = room.clone();
            updated_room.host_player_id = new_host;
            updated_room.updated_at = Utc::now();
            self.repository.update(&updated_room).await?;
        }

        // If no players left, delete room
        let remaining = self.repository.count_players(room_id).await?;
        if remaining == 0 {
            self.repository.delete(room_id).await?;
        }

        Ok(new_host)
    }

    pub async fn set_ready(
        &self,
        room_id: Uuid,
        player_id: Uuid,
        ready: bool,
    ) -> Result<(), RoomServiceError> {
        self.repository
            .get(room_id)
            .await?
            .ok_or(RoomServiceError::NotFound)?;

        self.persistence.set_player_ready(player_id, ready).await?;

        // Broadcast player ready state to room
        if let Some(hub) = &self.ws_hub {
            hub.broadcast_to_room(
                room_id,
                crate::ws::message::ServerMessage::PlayerReady { player_id, ready },
            )
            .await;
        }

        Ok(())
    }

    pub async fn start_game(&self, room_id: Uuid, host_id: Uuid) -> Result<Uuid, RoomServiceError> {
        let room = self
            .repository
            .get(room_id)
            .await?
            .ok_or(RoomServiceError::NotFound)?;

        if room.host_player_id != Some(host_id) {
            return Err(RoomServiceError::NotHost);
        }

        let player_count = self.repository.count_players(room_id).await?;
        if !room.can_start(player_count) {
            return Err(RoomServiceError::InvalidPlayerCount);
        }

        // Check all players ready (host is implicitly ready)
        let players = self.persistence.get_players(room_id).await?;
        if !players
            .iter()
            .all(|p| p.is_ready || Some(p.id) == room.host_player_id)
        {
            return Err(RoomServiceError::InvalidPlayerCount); // Using as "not all ready"
        }

        // Update room status
        let mut updated_room = room.clone();
        updated_room.status = RoomStatus::InProgress;
        updated_room.updated_at = Utc::now();
        self.repository.update(&updated_room).await?;

        let game_id = if let Some(gs) = &self.game_service {
            gs.create_game(room_id)
                .await
                .map_err(|_| RoomServiceError::Internal("create game failed".to_string()))?
                .id
        } else {
            Uuid::new_v4()
        };

        // Broadcast game started to all players in the room
        if let Some(hub) = &self.ws_hub {
            hub.broadcast_to_room(
                room_id,
                crate::ws::message::ServerMessage::GameStarted { game_id },
            )
            .await;
        }

        Ok(game_id)
    }

    pub async fn get_room(&self, room_id: Uuid) -> Result<Option<Room>, RoomServiceError> {
        Ok(self.repository.get(room_id).await?)
    }

    pub async fn get_room_by_code(&self, code: &str) -> Result<Option<Room>, RoomServiceError> {
        Ok(self.repository.get_by_code(code).await?)
    }

    pub async fn update_settings(
        &self,
        room_id: Uuid,
        host_id: Uuid,
        settings: RoomSettings,
    ) -> Result<Room, RoomServiceError> {
        let mut room = self
            .repository
            .get(room_id)
            .await?
            .ok_or(RoomServiceError::NotFound)?;

        if room.host_player_id != Some(host_id) {
            return Err(RoomServiceError::NotHost);
        }

        room.settings = settings;
        room.updated_at = Utc::now();
        self.repository.update(&room).await?;

        Ok(room)
    }

    async fn generate_unique_code(&self) -> Result<String, RoomServiceError> {
        const CHARS: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789"; // No I, O, 0, 1
        const CODE_LEN: usize = 6;

        for _ in 0..100 {
            let code: String = (0..CODE_LEN)
                .map(|_| CHARS[rand::thread_rng().gen_range(0..CHARS.len())] as char)
                .collect();

            if self.repository.get_by_code(&code).await?.is_none() {
                return Ok(code);
            }
        }

        Err(RoomServiceError::Internal(
            "Failed to generate unique code".to_string(),
        ))
    }

    pub fn generate_token(&self) -> String {
        const TOKEN_LEN: usize = 32;
        (0..TOKEN_LEN)
            .map(|_| rand::thread_rng().gen_range(0..16) as u8)
            .map(|b| format!("{:02x}", b))
            .collect()
    }

    pub fn hash_token(&self, token: &str) -> Result<String, RoomServiceError> {
        let salt = SaltString::generate(&mut OsRng);
        let argon2 = Argon2::default();
        let hash = argon2
            .hash_password(token.as_bytes(), &salt)
            .map_err(|e| RoomServiceError::Internal(e.to_string()))?
            .to_string();
        Ok(hash)
    }

    pub fn verify_token(&self, token: &str, hash: &str) -> Result<bool, RoomServiceError> {
        let parsed_hash =
            PasswordHash::new(hash).map_err(|e| RoomServiceError::Internal(e.to_string()))?;
        let argon2 = Argon2::default();
        Ok(argon2
            .verify_password(token.as_bytes(), &parsed_hash)
            .is_ok())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::repositories::room_repository::RoomRepository;
    use crate::services::persistence::PersistenceService;
    use sqlx::SqlitePool;

    async fn setup_test_db() -> SqlitePool {
        let pool = SqlitePool::connect("sqlite::memory:").await.unwrap();
        sqlx::migrate!("./migrations").run(&pool).await.unwrap();
        pool
    }

    #[tokio::test]
    async fn test_create_room() {
        let pool = setup_test_db().await;
        let persistence = PersistenceService::new(pool);
        let repo = RoomRepository::new(persistence.clone());
        let service = RoomService::new(repo, persistence);

        let (room, host_id, token) = service.create_room("Host".to_string(), 4).await.unwrap();

        assert_eq!(room.max_players, 4);
        assert_eq!(room.host_player_id, Some(host_id));
        assert!(!token.is_empty());
    }

    #[tokio::test]
    async fn test_join_room() {
        let pool = setup_test_db().await;
        let persistence = PersistenceService::new(pool);
        let repo = RoomRepository::new(persistence.clone());
        let service = RoomService::new(repo, persistence);

        let (room, host_id, _) = service.create_room("Host".to_string(), 4).await.unwrap();
        let (joined_room, player_id, seat, token) = service
            .join_room(&room.code, "Player2".to_string())
            .await
            .unwrap();

        assert_eq!(joined_room.id, room.id);
        assert_eq!(seat, 2);
        assert_ne!(player_id, host_id);
        assert!(!token.is_empty());
    }

    #[tokio::test]
    async fn test_token_verification() {
        let pool = setup_test_db().await;
        let persistence = PersistenceService::new(pool);
        let repo = RoomRepository::new(persistence.clone());
        let service = RoomService::new(repo, persistence);

        let token = service.generate_token();
        let hash = service.hash_token(&token).unwrap();

        assert!(service.verify_token(&token, &hash).unwrap());
        assert!(!service.verify_token("wrong", &hash).unwrap());
    }
}
