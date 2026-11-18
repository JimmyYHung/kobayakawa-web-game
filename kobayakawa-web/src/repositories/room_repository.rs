use crate::domain::room::{Room, RoomStatus};
use crate::services::persistence::PersistenceService;
use thiserror::Error;
use uuid::Uuid;

#[derive(Debug, Error)]
pub enum RoomRepositoryError {
    #[error("Database error: {0}")]
    Database(#[from] sqlx::Error),
    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
    #[error("Persistence error: {0}")]
    Persistence(#[from] crate::services::persistence::PersistenceError),
    #[error("Room not found")]
    NotFound,
}

#[derive(Clone)]
pub struct RoomRepository {
    persistence: PersistenceService,
}

impl RoomRepository {
    pub fn new(persistence: PersistenceService) -> Self {
        Self { persistence }
    }

    pub async fn create(&self, room: &Room) -> Result<(), RoomRepositoryError> {
        self.persistence.create_room(room).await?;
        Ok(())
    }

    pub async fn get(&self, id: Uuid) -> Result<Option<Room>, RoomRepositoryError> {
        Ok(self.persistence.get_room(id).await?)
    }

    pub async fn get_by_code(&self, code: &str) -> Result<Option<Room>, RoomRepositoryError> {
        Ok(self.persistence.get_room_by_code(code).await?)
    }

    pub async fn update(&self, room: &Room) -> Result<(), RoomRepositoryError> {
        self.persistence.update_room(room).await?;
        Ok(())
    }

    pub async fn delete(&self, id: Uuid) -> Result<(), RoomRepositoryError> {
        self.persistence.delete_room(id).await?;
        Ok(())
    }

    pub async fn count_players(&self, room_id: Uuid) -> Result<usize, RoomRepositoryError> {
        Ok(self.persistence.count_players(room_id).await?)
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
    async fn test_room_repository() {
        let pool = setup_test_db().await;
        let persistence = PersistenceService::new(pool);
        let repo = RoomRepository::new(persistence);

        let room = crate::domain::room::Room::new("ABC123".to_string(), Uuid::new_v4(), 4);
        repo.create(&room).await.unwrap();

        let fetched = repo.get(room.id).await.unwrap().unwrap();
        assert_eq!(fetched.code, "ABC123");
    }
}