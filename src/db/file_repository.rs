use async_trait::async_trait;
use sqlx::Error as SqlxError;
use uuid::Uuid;

use crate::db::DBClient;
use crate::models::{File, ReceiveFileDetails, SentFileDetails};

#[async_trait]
pub trait FileRepository {
    async fn save_encrypted_file(
        &self,
        user_id: Uuid,
        file_name: String,
        file_size: i64,
        encrypted_aes_key: Vec<u8>,
        encrypted_file: Vec<u8>,
        iv: Vec<u8>,
    ) -> Result<Uuid, SqlxError>;

    async fn get_file(&self, file_id: Uuid) -> Result<Option<File>, SqlxError>;



    async fn get_sent_files(
        &self,
        user_id: Uuid,
        page: u32,
        limit: usize,
    ) -> Result<(Vec<SentFileDetails>, i64), SqlxError>;

    async fn get_receive_files(
        &self,
        user_id: Uuid,
        page: u32,
        limit: usize,
    ) -> Result<(Vec<ReceiveFileDetails>, i64), SqlxError>;
}

#[async_trait]
impl FileRepository for DBClient {
    async fn save_encrypted_file(
        &self,
        user_id: Uuid,
        file_name: String,
        file_size: i64,
        encrypted_aes_key: Vec<u8>,
        encrypted_file: Vec<u8>,
        iv: Vec<u8>,
    ) -> Result<Uuid, SqlxError> {
        let file_id: Uuid = sqlx::query_scalar!(
            r#"
            INSERT INTO files (user_id, file_name, file_size, encrypted_aes_key, encrypted_file, iv, created_at)
            VALUES ($1, $2, $3, $4, $5, $6, NOW())
            RETURNING id
            "#,
            user_id,
            file_name,
            file_size,
            encrypted_aes_key,
            encrypted_file,
            iv
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(file_id)
    }

    async fn get_file(&self, file_id: Uuid) -> Result<Option<File>, SqlxError> {
        let file = sqlx::query_as!(
            File,
            r#"
            SELECT id, user_id, file_name, file_size, encrypted_aes_key, encrypted_file, iv, created_at
            FROM files
            WHERE id = $1
            "#,
            file_id
        )
        .fetch_optional(&self.pool)
        .await?;

        Ok(file)
    }

    async fn get_sent_files(
        &self,
        user_id: Uuid,
        page: u32,
        limit: usize,
    ) -> Result<(Vec<SentFileDetails>, i64), SqlxError> {
        let offset = (page - 1) * limit as u32;

        let files = sqlx::query_as!(
            SentFileDetails,
            r#"
                SELECT
                    f.id AS file_id,
                    f.file_name,
                    u.email AS recipient_email,
                    sl.expiration_date,
                    sl.created_at
                FROM 
                    shared_links sl
                JOIN 
                    files f ON sl.file_id = f.id
                JOIN 
                    users u ON sl.recipient_user_id = u.id
                WHERE 
                    f.user_id = $1
                ORDER BY 
                    sl.created_at DESC 
                LIMIT $2 
                OFFSET $3
            "#,
            user_id,
            limit as i64,
            offset as i64,
        )
        .fetch_all(&self.pool)
        .await?;

        let count_row = sqlx::query_scalar!(
            r#"
                SELECT COUNT(*)
                FROM shared_links sl
                JOIN files f ON sl.file_id = f.id
                WHERE f.user_id = $1
            "#,
            user_id,
        )
        .fetch_one(&self.pool)
        .await?;

        let total_count = count_row.unwrap_or(0);

        Ok((files, total_count))
    }

    async fn get_receive_files(
        &self,
        user_id: Uuid,
        page: u32,
        limit: usize,
    ) -> Result<(Vec<ReceiveFileDetails>, i64), SqlxError> {
        let offset = (page - 1) * limit as u32;

        let files = sqlx::query_as!(
            ReceiveFileDetails,
            r#"
                SELECT
                    sl.id AS file_id,
                    f.file_name,
                    u.email AS sender_email,
                    sl.expiration_date,
                    sl.created_at
                FROM 
                    shared_links sl
                JOIN 
                    files f ON sl.file_id = f.id
                JOIN 
                    users u ON f.user_id = u.id
                WHERE 
                    sl.recipient_user_id = $1
                ORDER BY 
                    sl.created_at DESC 
                LIMIT $2 
                OFFSET $3
            "#,
            user_id,
            limit as i64,
            offset as i64,
        )
        .fetch_all(&self.pool)
        .await?;

        let count_row = sqlx::query_scalar!(
            r#"
                SELECT COUNT(*)
                FROM shared_links sl
                JOIN files f ON sl.file_id = f.id
                WHERE sl.recipient_user_id = $1
            "#,
            user_id,
        )
        .fetch_one(&self.pool)
        .await?;

        let total_count = count_row.unwrap_or(0);

        Ok((files, total_count))
    }
}