use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sqlx::Error as SqlxError;
use uuid::Uuid;

use crate::db::DBClient;
use crate::models::SharedLink;

#[async_trait]
pub trait SharedLinkRepository {
    async fn create_shared_link(
        &self,
        file_id: Uuid,
        recipient_user_id: Uuid,
        password: String,
        expiration_date: DateTime<Utc>,
    ) -> Result<Uuid, SqlxError>;

    async fn get_shared(
        &self,
        shared_id: Uuid,
        user_id: Uuid,
    ) -> Result<Option<SharedLink>, SqlxError>;

    async fn get_expired_shared_links(&self) -> Result<Vec<Uuid>, SqlxError>;

    async fn delete_shared_links(&self, shared_link_ids: &[Uuid]) -> Result<(), SqlxError>;

    async fn delete_expired_files(&self) -> Result<(), SqlxError>;
}

#[async_trait]
impl SharedLinkRepository for DBClient {
    async fn create_shared_link(
        &self,
        file_id: Uuid,
        recipient_user_id: Uuid,
        password: String,
        expiration_date: DateTime<Utc>,
    ) -> Result<Uuid, SqlxError> {
        let shared_link_id = sqlx::query_scalar!(
            r#"
            INSERT INTO shared_links (file_id, recipient_user_id, password, expiration_date, created_at)
            VALUES ($1, $2, $3, $4, NOW())
            RETURNING id
            "#,
            file_id,
            recipient_user_id,
            password,
            expiration_date
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(shared_link_id)
    }

    async fn get_shared(
        &self,
        shared_id: Uuid,
        user_id: Uuid,
    ) -> Result<Option<SharedLink>, SqlxError> {
        let shared_link = sqlx::query_as!(
            SharedLink,
            r#"
            SELECT id, file_id, recipient_user_id, password, expiration_date, created_at
            FROM shared_links
            WHERE id = $1
            AND recipient_user_id = $2
            AND expiration_date > NOW()
            "#,
            shared_id,
            user_id,
        )
        .fetch_optional(&self.pool)
        .await?;

        Ok(shared_link)
    }

    async fn get_expired_shared_links(&self) -> Result<Vec<Uuid>, SqlxError> {
        let expired_shared_links: Vec<Uuid> = sqlx::query_scalar!(
            r#"
            SELECT id
            FROM shared_links
            WHERE expiration_date < NOW()
            "#,
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(expired_shared_links)
    }

    async fn delete_shared_links(&self, shared_link_ids: &[Uuid]) -> Result<(), SqlxError> {
        sqlx::query!(
            r#"
            DELETE FROM shared_links
            WHERE id = ANY($1)
            "#,
            shared_link_ids
        )
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    async fn delete_expired_files(&self) -> Result<(), SqlxError> {
        let expired_shared_links = self.get_expired_shared_links().await?;

        if expired_shared_links.is_empty() {
            println!("No expired files or shared links to delete.");
            return Ok(());
        }

        // Get file IDs using the original subquery approach
        let expired_file_ids: Vec<Uuid> = sqlx::query_scalar!(
            r#"
            SELECT f.id
            FROM files f
            WHERE f.id IN (
                SELECT sl.file_id
                FROM shared_links sl
                WHERE sl.expiration_date < NOW()
            )
            "#,
        )
        .fetch_all(&self.pool)
        .await?;

        self.delete_shared_links(&expired_shared_links).await?;

        // Delete the expired files
        sqlx::query!(
            r#"
            DELETE FROM files
            WHERE id = ANY($1)
            "#,
            &expired_file_ids[..]
        )
        .execute(&self.pool)
        .await?;

        println!("Successfully deleted expired files and their shared links.");

        Ok(())
    }
}