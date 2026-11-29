use crate::domain::event::GameEvent;
use crate::domain::game::Game;
use crate::domain::player::PlayerController;
use crate::domain::room::{Room, RoomSettings, RoomStatus};
use chrono::{DateTime, Utc};
use sqlx::{Row, SqlitePool};
use std::sync::Arc;
use thiserror::Error;
use uuid::Uuid;

#[derive(Debug, Error)]
pub enum PersistenceError {
    #[error("Database error: {0}")]
    Database(#[from] sqlx::Error),
    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
    #[error("Not found")]
    NotFound,
    #[error("Migration error: {0}")]
    Migration(#[from] sqlx::migrate::MigrateError),
}

#[derive(Clone)]
pub struct PersistenceService {
    pool: Arc<SqlitePool>,
}

impl PersistenceService {
    pub fn new(pool: SqlitePool) -> Self {
        Self {
            pool: Arc::new(pool),
        }
    }

    pub async fn migrate(&self) -> Result<(), PersistenceError> {
        sqlx::migrate!("./migrations")
            .run(self.pool.as_ref())
            .await?;
        Ok(())
    }

    // Room operations
    pub async fn create_room(&self, room: &Room) -> Result<(), PersistenceError> {
        let settings_json = serde_json::to_string(&room.settings)?;
        sqlx::query(
            r#"
            INSERT INTO rooms (id, code, host_player_id, status, max_players, settings_json, created_at, updated_at)
            VALUES (?, ?, ?, ?, ?, ?, ?, ?)
            "#,
        )
        .bind(room.id.to_string())
        .bind(&room.code)
        .bind(room.host_player_id.map(|id| id.to_string()))
        .bind(format!("{:?}", room.status).to_lowercase())
        .bind(room.max_players as i64)
        .bind(&settings_json)
        .bind(room.created_at.to_rfc3339())
        .bind(room.updated_at.to_rfc3339())
        .execute(self.pool.as_ref())
        .await?;
        Ok(())
    }

    pub async fn get_room(&self, id: Uuid) -> Result<Option<Room>, PersistenceError> {
        let row = sqlx::query(
            "SELECT id, code, host_player_id, status, max_players, settings_json, created_at, updated_at FROM rooms WHERE id = ?"
        )
        .bind(id.to_string())
        .fetch_optional(self.pool.as_ref())
        .await?;

        if let Some(row) = row {
            Ok(Some(self.row_to_room(row)?))
        } else {
            Ok(None)
        }
    }

    pub async fn get_room_by_code(&self, code: &str) -> Result<Option<Room>, PersistenceError> {
        let row = sqlx::query(
            "SELECT id, code, host_player_id, status, max_players, settings_json, created_at, updated_at FROM rooms WHERE code = ?"
        )
        .bind(code)
        .fetch_optional(self.pool.as_ref())
        .await?;

        if let Some(row) = row {
            Ok(Some(self.row_to_room(row)?))
        } else {
            Ok(None)
        }
    }

    pub async fn update_room(&self, room: &Room) -> Result<(), PersistenceError> {
        let settings_json = serde_json::to_string(&room.settings)?;
        sqlx::query(
            r#"
            UPDATE rooms SET host_player_id = ?, status = ?, max_players = ?, settings_json = ?, updated_at = ?
            WHERE id = ?
            "#,
        )
        .bind(room.host_player_id.map(|id| id.to_string()))
        .bind(format!("{:?}", room.status).to_lowercase())
        .bind(room.max_players as i64)
        .bind(&settings_json)
        .bind(room.updated_at.to_rfc3339())
        .bind(room.id.to_string())
        .execute(self.pool.as_ref())
        .await?;
        Ok(())
    }

    pub async fn delete_room(&self, id: Uuid) -> Result<(), PersistenceError> {
        sqlx::query("DELETE FROM rooms WHERE id = ?")
            .bind(id.to_string())
            .execute(self.pool.as_ref())
            .await?;
        Ok(())
    }

    pub async fn count_players(&self, room_id: Uuid) -> Result<usize, PersistenceError> {
        let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM players WHERE room_id = ?")
            .bind(room_id.to_string())
            .fetch_one(self.pool.as_ref())
            .await?;
        Ok(count as usize)
    }

    fn row_to_room(&self, row: sqlx::sqlite::SqliteRow) -> Result<Room, PersistenceError> {
        let status_str: String = row.get("status");
        let status = match status_str.as_str() {
            "waiting" => RoomStatus::Waiting,
            "inprogress" => RoomStatus::InProgress,
            "finished" => RoomStatus::Finished,
            _ => RoomStatus::Waiting,
        };

        let settings_json: String = row.get("settings_json");
        let settings: RoomSettings = serde_json::from_str(&settings_json)?;

        Ok(Room {
            id: Uuid::parse_str(&row.get::<String, _>("id")).unwrap(),
            code: row.get("code"),
            host_player_id: row
                .get::<Option<String>, _>("host_player_id")
                .map(|s| Uuid::parse_str(&s).unwrap()),
            status,
            max_players: row.get::<i64, _>("max_players") as u8,
            settings,
            created_at: DateTime::parse_from_rfc3339(&row.get::<String, _>("created_at"))
                .unwrap()
                .with_timezone(&Utc),
            updated_at: DateTime::parse_from_rfc3339(&row.get::<String, _>("updated_at"))
                .unwrap()
                .with_timezone(&Utc),
        })
    }

    // Player operations
    pub async fn create_player(
        &self,
        player_id: Uuid,
        room_id: Uuid,
        seat: u8,
        name: String,
        token_hash: String,
        controller: PlayerController,
    ) -> Result<(), PersistenceError> {
        let now = Utc::now();
        sqlx::query(
            r#"
            INSERT INTO players (id, room_id, seat, name, token_hash, controller, connected, joined_at, last_seen_at)
            VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)
            "#,
        )
        .bind(player_id.to_string())
        .bind(room_id.to_string())
        .bind(seat as i64)
        .bind(&name)
        .bind(&token_hash)
        .bind(match controller {
            PlayerController::Human => "human",
            PlayerController::Ai { .. } => "ai",
        })
        .bind(true)
        .bind(now.to_rfc3339())
        .bind(now.to_rfc3339())
        .execute(self.pool.as_ref())
        .await?;
        Ok(())
    }

    pub async fn get_players(&self, room_id: Uuid) -> Result<Vec<PlayerInfo>, PersistenceError> {
        let rows = sqlx::query(
            "SELECT id, room_id, seat, name, token_hash, controller, connected, joined_at, last_seen_at, is_ready FROM players WHERE room_id = ? ORDER BY seat"
        )
        .bind(room_id.to_string())
        .fetch_all(self.pool.as_ref())
        .await?;

        let players = rows
            .into_iter()
            .map(|row| PlayerInfo {
                id: Uuid::parse_str(&row.get::<String, _>("id")).unwrap(),
                room_id: Uuid::parse_str(&row.get::<String, _>("room_id")).unwrap(),
                seat: row.get::<i64, _>("seat") as u8,
                name: row.get("name"),
                token_hash: row.get("token_hash"),
                controller: match row.get::<Option<String>, _>("controller").as_deref() {
                    Some("ai") => PlayerController::Ai { strategy: 0 },
                    _ => PlayerController::Human,
                },
                connected: row.get("connected"),
                joined_at: DateTime::parse_from_rfc3339(&row.get::<String, _>("joined_at"))
                    .unwrap()
                    .with_timezone(&Utc),
                last_seen_at: DateTime::parse_from_rfc3339(&row.get::<String, _>("last_seen_at"))
                    .unwrap()
                    .with_timezone(&Utc),
                is_ready: row.get("is_ready"),
            })
            .collect();

        Ok(players)
    }

    pub async fn get_player(
        &self,
        player_id: Uuid,
    ) -> Result<Option<PlayerInfo>, PersistenceError> {
        let row = sqlx::query(
            "SELECT id, room_id, seat, name, token_hash, controller, connected, joined_at, last_seen_at, is_ready FROM players WHERE id = ?"
        )
        .bind(player_id.to_string())
        .fetch_optional(self.pool.as_ref())
        .await?;

        if let Some(row) = row {
            Ok(Some(PlayerInfo {
                id: Uuid::parse_str(&row.get::<String, _>("id")).unwrap(),
                room_id: Uuid::parse_str(&row.get::<String, _>("room_id")).unwrap(),
                seat: row.get::<i64, _>("seat") as u8,
                name: row.get("name"),
                token_hash: row.get("token_hash"),
                controller: match row.get::<Option<String>, _>("controller").as_deref() {
                    Some("ai") => PlayerController::Ai { strategy: 0 },
                    _ => PlayerController::Human,
                },
                connected: row.get("connected"),
                joined_at: DateTime::parse_from_rfc3339(&row.get::<String, _>("joined_at"))
                    .unwrap()
                    .with_timezone(&Utc),
                last_seen_at: DateTime::parse_from_rfc3339(&row.get::<String, _>("last_seen_at"))
                    .unwrap()
                    .with_timezone(&Utc),
                is_ready: row.get("is_ready"),
            }))
        } else {
            Ok(None)
        }
    }

    pub async fn update_player_connection(
        &self,
        player_id: Uuid,
        connected: bool,
    ) -> Result<(), PersistenceError> {
        let now = Utc::now();
        sqlx::query("UPDATE players SET connected = ?, last_seen_at = ? WHERE id = ?")
            .bind(connected)
            .bind(now.to_rfc3339())
            .bind(player_id.to_string())
            .execute(self.pool.as_ref())
            .await?;
        Ok(())
    }

    pub async fn set_player_ready(
        &self,
        player_id: Uuid,
        ready: bool,
    ) -> Result<(), PersistenceError> {
        sqlx::query("UPDATE players SET is_ready = ? WHERE id = ?")
            .bind(ready)
            .bind(player_id.to_string())
            .execute(self.pool.as_ref())
            .await?;
        Ok(())
    }

    pub async fn delete_player(&self, player_id: Uuid) -> Result<(), PersistenceError> {
        sqlx::query("DELETE FROM players WHERE id = ?")
            .bind(player_id.to_string())
            .execute(self.pool.as_ref())
            .await?;
        Ok(())
    }

    // Game operations
    pub async fn save_game(&self, game: &Game) -> Result<(), PersistenceError> {
        let state_json = serde_json::to_string(game)?;
        let now = Utc::now();

        sqlx::query(
            r#"
            INSERT INTO games (id, room_id, status, round, phase, state_json, created_at, updated_at)
            VALUES (?, ?, ?, ?, ?, ?, ?, ?)
            ON CONFLICT(id) DO UPDATE SET
                room_id = excluded.room_id,
                status = excluded.status,
                round = excluded.round,
                phase = excluded.phase,
                state_json = excluded.state_json,
                updated_at = excluded.updated_at
            "#,
        )
        .bind(game.id.to_string())
        .bind(game.room_id.to_string())
        .bind(format!("{:?}", game.phase).to_lowercase())
        .bind(game.round as i64)
        .bind(format!("{:?}", game.phase).to_lowercase())
        .bind(&state_json)
        .bind(game.created_at.to_rfc3339())
        .bind(now.to_rfc3339())
        .execute(self.pool.as_ref())
        .await?;
        Ok(())
    }

    pub async fn get_game(&self, id: Uuid) -> Result<Option<Game>, PersistenceError> {
        let row = sqlx::query(
            "SELECT id, room_id, status, round, phase, state_json, created_at, updated_at FROM games WHERE id = ?"
        )
        .bind(id.to_string())
        .fetch_optional(self.pool.as_ref())
        .await?;

        if let Some(row) = row {
            let state_json: String = row.get("state_json");
            let game: Game = serde_json::from_str(&state_json)?;
            Ok(Some(game))
        } else {
            Ok(None)
        }
    }

    pub async fn get_game_by_room(&self, room_id: Uuid) -> Result<Option<Game>, PersistenceError> {
        let row = sqlx::query(
            "SELECT id, room_id, status, round, phase, state_json, created_at, updated_at FROM games WHERE room_id = ? ORDER BY created_at DESC LIMIT 1"
        )
        .bind(room_id.to_string())
        .fetch_optional(self.pool.as_ref())
        .await?;

        if let Some(row) = row {
            let state_json: String = row.get("state_json");
            let game: Game = serde_json::from_str(&state_json)?;
            Ok(Some(game))
        } else {
            Ok(None)
        }
    }

    // Event operations
    pub async fn save_event(&self, event: &GameEvent) -> Result<(), PersistenceError> {
        let payload_json = serde_json::to_string(&event.payload)?;
        sqlx::query(
            r#"
            INSERT INTO game_events (id, game_id, round, phase, event_type, payload_json, created_at)
            VALUES (?, ?, ?, ?, ?, ?, ?)
            "#,
        )
        .bind(event.id.to_string())
        .bind(event.game_id.to_string())
        .bind(event.round as i64)
        .bind(format!("{:?}", event.phase).to_lowercase())
        .bind(&event.event_type)
        .bind(&payload_json)
        .bind(event.created_at.to_rfc3339())
        .execute(self.pool.as_ref())
        .await?;
        Ok(())
    }

    pub async fn get_events(&self, game_id: Uuid) -> Result<Vec<GameEvent>, PersistenceError> {
        let rows = sqlx::query(
            "SELECT id, game_id, round, phase, event_type, payload_json, created_at FROM game_events WHERE game_id = ? ORDER BY created_at"
        )
        .bind(game_id.to_string())
        .fetch_all(self.pool.as_ref())
        .await?;

        let events = rows
            .into_iter()
            .map(|row| {
                let payload_json: String = row.get("payload_json");
                GameEvent {
                    id: Uuid::parse_str(&row.get::<String, _>("id")).unwrap(),
                    game_id: Uuid::parse_str(&row.get::<String, _>("game_id")).unwrap(),
                    round: row.get::<i64, _>("round") as u8,
                    phase: match row.get::<String, _>("phase").as_str() {
                        "lobby" => crate::domain::phase::Phase::Lobby,
                        "setup" => crate::domain::phase::Phase::Setup,
                        "action" => crate::domain::phase::Phase::Action,
                        "betting" => crate::domain::phase::Phase::Betting,
                        "reveal" => crate::domain::phase::Phase::Reveal,
                        "resolution" => crate::domain::phase::Phase::Resolution,
                        "roundend" => crate::domain::phase::Phase::RoundEnd,
                        "finished" => crate::domain::phase::Phase::Finished,
                        _ => crate::domain::phase::Phase::Lobby,
                    },
                    event_type: row.get("event_type"),
                    payload: serde_json::from_str(&payload_json).unwrap(),
                    created_at: DateTime::parse_from_rfc3339(&row.get::<String, _>("created_at"))
                        .unwrap()
                        .with_timezone(&Utc),
                }
            })
            .collect();

        Ok(events)
    }
}

#[derive(Debug, Clone)]
pub struct PlayerInfo {
    pub id: Uuid,
    pub room_id: Uuid,
    pub seat: u8,
    pub name: String,
    pub token_hash: String,
    pub controller: PlayerController,
    pub connected: bool,
    pub joined_at: DateTime<Utc>,
    pub last_seen_at: DateTime<Utc>,
    pub is_ready: bool,
}

#[cfg(test)]
mod tests {
    use super::*;
    use sqlx::SqlitePool;

    async fn setup_test_db() -> SqlitePool {
        let pool = SqlitePool::connect("sqlite::memory:").await.unwrap();
        sqlx::migrate!("./migrations").run(&pool).await.unwrap();
        // 確保 controller 欄位存在（sqlx::migrate! 編譯期巨集若未掃描到新
        //  migration 檔案，此處備援，避免 ColumnNotFound）。
        let _ =
            sqlx::query("ALTER TABLE players ADD COLUMN controller TEXT NOT NULL DEFAULT 'human'")
                .execute(&pool)
                .await;
        pool
    }

    #[tokio::test]
    async fn test_room_crud() {
        let pool = setup_test_db().await;
        let persistence = PersistenceService::new(pool);

        let room = crate::domain::room::Room::new("ABC123".to_string(), Uuid::new_v4(), 4);
        persistence.create_room(&room).await.unwrap();

        let fetched = persistence.get_room(room.id).await.unwrap().unwrap();
        assert_eq!(fetched.code, "ABC123");
        assert_eq!(fetched.max_players, 4);
    }

    #[tokio::test]
    async fn test_player_crud() {
        let pool = setup_test_db().await;
        let persistence = PersistenceService::new(pool);

        let room = crate::domain::room::Room::new("ABC123".to_string(), Uuid::new_v4(), 4);
        persistence.create_room(&room).await.unwrap();

        let room_id = room.id;
        let player_id = Uuid::new_v4();

        persistence
            .create_player(
                player_id,
                room_id,
                1,
                "Test".to_string(),
                "hash".to_string(),
                PlayerController::Human,
            )
            .await
            .unwrap();

        let players = persistence.get_players(room_id).await.unwrap();
        assert_eq!(players.len(), 1);
        assert_eq!(players[0].name, "Test");
        assert_eq!(players[0].seat, 1);
    }

    #[tokio::test]
    async fn test_game_save_load() {
        let pool = setup_test_db().await;
        let persistence = PersistenceService::new(pool);

        let room = crate::domain::room::Room::new("ABC123".to_string(), Uuid::new_v4(), 4);
        persistence.create_room(&room).await.unwrap();

        let room_id = room.id;
        let players = vec![
            crate::domain::player::Player::new(Uuid::new_v4(), 1, "A".to_string()),
            crate::domain::player::Player::new(Uuid::new_v4(), 2, "B".to_string()),
            crate::domain::player::Player::new(Uuid::new_v4(), 3, "C".to_string()),
        ];
        let game = crate::domain::game::Game::new(room_id, players);

        persistence.save_game(&game).await.unwrap();

        let loaded = persistence.get_game(game.id).await.unwrap().unwrap();
        assert_eq!(loaded.id, game.id);
        assert_eq!(loaded.room_id, game.room_id);
        assert_eq!(loaded.players.len(), 3);
    }

    #[tokio::test]
    async fn test_get_room_not_found() {
        let pool = setup_test_db().await;
        let persistence = PersistenceService::new(pool);

        let missing = Uuid::new_v4();
        let result = persistence.get_room(missing).await.unwrap();
        assert!(result.is_none());
    }

    #[tokio::test]
    async fn test_get_player_not_found() {
        let pool = setup_test_db().await;
        let persistence = PersistenceService::new(pool);

        let result = persistence.get_player(Uuid::new_v4()).await.unwrap();
        assert!(result.is_none());
    }

    #[tokio::test]
    async fn test_get_game_not_found() {
        let pool = setup_test_db().await;
        let persistence = PersistenceService::new(pool);

        let result = persistence.get_game(Uuid::new_v4()).await.unwrap();
        assert!(result.is_none());
    }

    #[tokio::test]
    async fn test_set_player_ready_and_delete_player() {
        let pool = setup_test_db().await;
        let persistence = PersistenceService::new(pool);

        let room = crate::domain::room::Room::new("ABC123".to_string(), Uuid::new_v4(), 4);
        persistence.create_room(&room).await.unwrap();

        let room_id = room.id;
        let player_id = Uuid::new_v4();
        persistence
            .create_player(
                player_id,
                room_id,
                1,
                "Test".to_string(),
                "hash".to_string(),
                PlayerController::Human,
            )
            .await
            .unwrap();

        // 設定 ready 為 true
        persistence.set_player_ready(player_id, true).await.unwrap();
        let player = persistence.get_player(player_id).await.unwrap().unwrap();
        assert!(player.is_ready);

        // 設定 ready 為 false
        persistence
            .set_player_ready(player_id, false)
            .await
            .unwrap();
        let player = persistence.get_player(player_id).await.unwrap().unwrap();
        assert!(!player.is_ready);

        // 刪除玩家
        persistence.delete_player(player_id).await.unwrap();
        let players = persistence.get_players(room_id).await.unwrap();
        assert!(players.is_empty());

        // 刪除不存在的玩家不應 panic
        persistence.delete_player(Uuid::new_v4()).await.unwrap();
    }

    #[tokio::test]
    async fn test_save_game_upsert_conflict() {
        let pool = setup_test_db().await;
        let persistence = PersistenceService::new(pool);

        let room = crate::domain::room::Room::new("ABC123".to_string(), Uuid::new_v4(), 4);
        persistence.create_room(&room).await.unwrap();

        let room_id = room.id;
        let players = vec![crate::domain::player::Player::new(
            Uuid::new_v4(),
            1,
            "A".to_string(),
        )];
        let mut game = crate::domain::game::Game::new(room_id, players);

        persistence.save_game(&game).await.unwrap();

        // 修改並再次 save，應觸發 ON CONFLICT 更新而不報錯
        game.pot = 42;
        persistence.save_game(&game).await.unwrap();

        let loaded = persistence.get_game(game.id).await.unwrap().unwrap();
        assert_eq!(loaded.pot, 42);
    }
}
