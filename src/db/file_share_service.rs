use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sqlx::Error as SqlxError;
use uuid::Uuid;

use crate::db::{DBClient, FileRepository, SharedLinkRepository};

#[async_trait]
pub trait FileShareService {
    async fn share_encrypted_file(
        &self,
        user_id: Uuid,
        file_name: String,
        file_size: i64,
        recipient_user_id: Uuid,
        password: String,
        expiration_date: DateTime<Utc>,
        encrypted_aes_key: Vec<u8>,
        encrypted_file: Vec<u8>,
        iv: Vec<u8>,
    ) -> Result<Uuid, SqlxError>;
}

#[async_trait]
impl FileShareService for DBClient {
    async fn share_encrypted_file(
        &self,
        user_id: Uuid,
        file_name: String,
        file_size: i64,
        recipient_user_id: Uuid,
        password: String,
        expiration_date: DateTime<Utc>,
        encrypted_aes_key: Vec<u8>,
        encrypted_file: Vec<u8>,
        iv: Vec<u8>,
    ) -> Result<Uuid, SqlxError> {
        let file_id = self.save_encrypted_file(
            user_id,
            file_name,
            file_size,
            encrypted_aes_key,
            encrypted_file,
            iv,
        ).await?;

        let shared_link_id = self.create_shared_link(
            file_id,
            recipient_user_id,
            password,
            expiration_date,
        ).await?;

        Ok(shared_link_id)
    }
}
