mod commands;
mod data;
mod db;
mod events;

use anyhow::Context as _;
use serenity::all::{ClientBuilder, GatewayIntents};
use sqlx::sqlite::SqlitePoolOptions;

use crate::data::Data;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "pot=info,serenity=warn".into()),
        )
        .init();

    let token = std::env::var("DISCORD_TOKEN").context("DISCORD_TOKEN must be set")?;
    let database_url =
        std::env::var("DATABASE_URL").unwrap_or_else(|_| "sqlite:pot.db?mode=rwc".to_string());

    let pool = SqlitePoolOptions::new()
        .connect(&database_url)
        .await
        .context("failed to open SQLite database")?;
    sqlx::migrate!()
        .run(&pool)
        .await
        .context("failed to run database migrations")?;

    // GUILDS + GUILD_MESSAGES for events; MESSAGE_CONTENT (privileged) to read
    // the trap message text — must be enabled in the Discord Developer Portal.
    let intents =
        GatewayIntents::GUILDS | GatewayIntents::GUILD_MESSAGES | GatewayIntents::MESSAGE_CONTENT;

    let framework = poise::Framework::builder()
        .options(poise::FrameworkOptions {
            commands: commands::all(),
            event_handler: |ctx, event, framework, data| {
                Box::pin(events::handler(ctx, event, framework, data))
            },
            ..Default::default()
        })
        .setup(|ctx, _ready, framework| {
            Box::pin(async move {
                poise::builtins::register_globally(ctx, &framework.options().commands).await?;
                tracing::info!(
                    "registered {} command(s) globally",
                    framework.options().commands.len()
                );
                Ok(Data { pool })
            })
        })
        .build();

    let mut client = ClientBuilder::new(&token, intents)
        .framework(framework)
        .await
        .context("failed to build Discord client")?;

    tracing::info!("starting honeypot bot");
    client.start().await.context("client runtime error")?;
    Ok(())
}
