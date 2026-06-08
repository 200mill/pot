//! Shared framework state and the poise type aliases used throughout the crate.

use sqlx::SqlitePool;

/// State shared across every command and event handler.
pub struct Data {
    pub pool: SqlitePool,
}

/// Error type used by all command handlers.
pub type Error = Box<dyn std::error::Error + Send + Sync>;

/// Convenient poise context alias bound to our [`Data`] and [`Error`].
pub type Context<'a> = poise::Context<'a, Data, Error>;
