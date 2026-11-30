use crate::entity::auth::user;
use anyhow::Context as _;
use moka::future::Cache;
use sea_orm::{ActiveModelTrait, ActiveValue::Set};
use tml_application::console_usecase::reset_password;

#[derive(Clone)]
pub struct Repository {
    db: sea_orm::DatabaseConnection,
    cache: Cache<i64, Option<uuid::Uuid>>,
}

impl Repository {
    pub fn new(db: sea_orm::DatabaseConnection, cache: Cache<i64, Option<uuid::Uuid>>) -> Self {
        Repository { db, cache }
    }
}

#[async_trait::async_trait]
impl reset_password::repository::Trait for Repository {
    async fn set_password_hash(
        &self,
        username: &str,
        password_hash: &str,
    ) -> Result<(), reset_password::repository::Error> {
        let user = user::Entity::find_by_username(username)
            .one(&self.db)
            .await
            .context("Query user failed")?
            .context(format!("user \"{}\" not found", username))?;
        let mut user: user::ActiveModel = user.into();
        user.password_hash = Set(password_hash.to_string());
        user.security_stamp = Set(uuid::Uuid::new_v4());
        let user = user.update(&self.db).await.context("Update user failed")?;
        self.cache.invalidate(&user.id).await;
        Ok(())
    }
}
