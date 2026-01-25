use sqlx::{Pool, Postgres};

mod user_repository;
mod file_repository;
mod shared_link_repository;
mod file_share_service;

// Re-export all traits
// Re-export all traits
pub use user_repository::UserRepository;
pub use file_repository::FileRepository;
pub use shared_link_repository::SharedLinkRepository;
pub use file_share_service::FileShareService;

#[derive(Debug, Clone)]
pub struct DBClient {
    pool: Pool<Postgres>,
}

impl DBClient {
    pub fn new(pool: Pool<Postgres>) -> Self {
        DBClient { pool }
    }
}