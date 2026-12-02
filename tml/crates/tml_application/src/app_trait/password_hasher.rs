#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("Password invalid")]
    PasswordInvalid,
    #[error("Internal error: {0:#}")]
    InternalError(#[from] anyhow::Error),
}

pub trait Trait: Send + Sync + Clone + 'static {
    /// Hash the input password, return PHC format string.
    fn hash_password(&self, password: &str) -> Result<String, Error>;

    /// verify the password, check if it matches the hash_string.
    fn verify_password(&self, password_input: &str, stored_hash_string: &str) -> Result<(), Error>;
}
