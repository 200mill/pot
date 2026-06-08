-- Per-guild honeypot configuration.
-- A guild is "armed" only when enabled = 1 AND honeypot_channel_id IS NOT NULL.
CREATE TABLE IF NOT EXISTS guild_config (
    guild_id            INTEGER PRIMARY KEY,
    honeypot_channel_id INTEGER,
    log_channel_id      INTEGER,
    enabled             INTEGER NOT NULL DEFAULT 0
);
