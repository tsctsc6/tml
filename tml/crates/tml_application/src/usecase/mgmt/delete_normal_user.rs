pub mod repository {
    #[derive(Debug, thiserror::Error)]
    pub enum Error {
        #[error("User not found")]
        UserNotFound,
        #[error("User is not a normal user")]
        UserNotNormalUser,
        #[error("Internal error: {0:#}")]
        InternalError(#[from] anyhow::Error),
    }

    #[async_trait::async_trait]
    pub trait Trait: Send + Sync + Clone + 'static {
        async fn delete_normal_user(&self, id: i64) -> Result<(), Error>;
    }
}

pub struct Request {
    pub id: i64,
}

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("Repository error: {0}")]
    RepositoryError(#[from] repository::Error),
}

pub async fn handle(request: Request, repository: &impl repository::Trait) -> Result<(), Error> {
    repository.delete_normal_user(request.id).await?;
    Ok(())
}
