//! Per-guild configuration storage backed by SQLite.
//!
//! Discord snowflake IDs are `u64`; SQLite columns are signed `INTEGER` (`i64`).
//! We round-trip them with a lossless bit-cast (`as i64` / `as u64`) at the
//! database boundary so the value is preserved even for IDs above `i64::MAX`.

use sqlx::SqlitePool;

/// A guild's honeypot configuration row.
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct GuildConfig {
    pub honeypot_channel_id: Option<i64>,
    pub log_channel_id: Option<i64>,
    pub enabled: bool,
}

impl GuildConfig {
    /// The guild is actively enforcing only when enabled *and* a trap channel is set.
    pub fn is_armed(&self) -> bool {
        self.enabled && self.honeypot_channel_id.is_some()
    }
}

/// Fetch a guild's config, if any row exists yet.
pub async fn get_config(pool: &SqlitePool, guild_id: i64) -> sqlx::Result<Option<GuildConfig>> {
    sqlx::query_as::<_, GuildConfig>(
        "SELECT honeypot_channel_id, log_channel_id, enabled \
         FROM guild_config WHERE guild_id = ?",
    )
    .bind(guild_id)
    .fetch_optional(pool)
    .await
}

/// Set (or replace) the honeypot trap channel for a guild.
pub async fn set_honeypot_channel(
    pool: &SqlitePool,
    guild_id: i64,
    channel_id: i64,
) -> sqlx::Result<()> {
    sqlx::query(
        "INSERT INTO guild_config (guild_id, honeypot_channel_id) VALUES (?, ?) \
         ON CONFLICT(guild_id) DO UPDATE SET honeypot_channel_id = excluded.honeypot_channel_id",
    )
    .bind(guild_id)
    .bind(channel_id)
    .execute(pool)
    .await?;
    Ok(())
}

/// Set (or replace) the mod-log channel for a guild.
pub async fn set_log_channel(pool: &SqlitePool, guild_id: i64, channel_id: i64) -> sqlx::Result<()> {
    sqlx::query(
        "INSERT INTO guild_config (guild_id, log_channel_id) VALUES (?, ?) \
         ON CONFLICT(guild_id) DO UPDATE SET log_channel_id = excluded.log_channel_id",
    )
    .bind(guild_id)
    .bind(channel_id)
    .execute(pool)
    .await?;
    Ok(())
}

/// Flip the master enforcement switch for a guild.
pub async fn set_enabled(pool: &SqlitePool, guild_id: i64, enabled: bool) -> sqlx::Result<()> {
    sqlx::query(
        "INSERT INTO guild_config (guild_id, enabled) VALUES (?, ?) \
         ON CONFLICT(guild_id) DO UPDATE SET enabled = excluded.enabled",
    )
    .bind(guild_id)
    .bind(enabled)
    .execute(pool)
    .await?;
    Ok(())
}
