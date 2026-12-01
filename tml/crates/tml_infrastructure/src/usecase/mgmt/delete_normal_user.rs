use crate::entity::auth::role;
use crate::entity::auth::user;
use crate::entity::auth::user_role;
use anyhow::Context as _;
use sea_orm::EntityTrait;
use tml_application::usecase::mgmt::delete_normal_user;

#[derive(Clone)]
pub struct Repository {
    db: sea_orm::DatabaseConnection,
}

impl Repository {
    pub fn new(db: sea_orm::DatabaseConnection) -> Self {
        Repository { db }
    }
}

#[async_trait::async_trait]
impl delete_normal_user::repository::Trait for Repository {
    async fn delete_normal_user(
        &self,
        id: i64,
    ) -> Result<(), delete_normal_user::repository::Error> {
        let normal_user_role = role::Entity::find_by_name("normal-user")
            .one(&self.db)
            .await
            .context("Query normal_user_role failed")?
            .context("Role \"normal-user\" not found")?;

        let _ = user_role::Entity::find_by_id((id, normal_user_role.id))
            .one(&self.db)
            .await
            .context("Query user_role failed")?
            .ok_or(delete_normal_user::repository::Error::UserNotNormalUser)?;

        let result = user::Entity::delete_by_id(id)
            .exec(&self.db)
            .await
            .context("Delete user failed")?;

        if result.rows_affected == 0 {
            return Err(delete_normal_user::repository::Error::UserNotFound);
        }
        Ok(())
    }
}
