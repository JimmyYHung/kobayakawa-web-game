use crate::domain::game::Game;
use crate::services::persistence::PersistenceService;
use thiserror::Error;
use uuid::Uuid;

#[derive(Debug, Error)]
pub enum GameRepositoryError {
    #[error("Database error: {0}")]
    Database(#[from] sqlx::Error),
    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
    #[error("Persistence error: {0}")]
    Persistence(#[from] crate::services::persistence::PersistenceError),
    #[error("Game not found")]
    NotFound,
}

#[derive(Clone)]
pub struct GameRepository {
    persistence: PersistenceService,
}

impl GameRepository {
    pub fn new(persistence: PersistenceService) -> Self {
        Self { persistence }
    }

    pub async fn get(&self, id: Uuid) -> Result<Option<Game>, GameRepositoryError> {
        Ok(self.persistence.get_game(id).await?)
    }

    pub async fn get_by_room(&self, room_id: Uuid) -> Result<Option<Game>, GameRepositoryError> {
        Ok(self.persistence.get_game_by_room(room_id).await?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::services::persistence::PersistenceService;
    use sqlx::SqlitePool;

    async fn setup_test_db() -> SqlitePool {
        let pool = SqlitePool::connect("sqlite::memory:").await.unwrap();
        sqlx::migrate!("./migrations").run(&pool).await.unwrap();
        pool
    }

    #[tokio::test]
    async fn test_game_repository() {
        let pool = setup_test_db().await;
        let persistence = PersistenceService::new(pool);
        let repo = GameRepository::new(persistence);

        // Game would be created through persistence
    }
}
