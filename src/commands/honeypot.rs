//! The `/honeypot` configuration command tree.
//!
//! All subcommands are guild-only and gated behind the **Manage Server**
//! permission, so only server managers can arm or disarm the trap. Replies are
//! ephemeral to keep configuration noise out of channels.

use serenity::all::GuildChannel;

use crate::data::{Context, Error};
use crate::db;

/// Reply privately to the invoking user only.
async fn reply(ctx: Context<'_>, msg: impl Into<String>) -> Result<(), Error> {
    ctx.send(poise::CreateReply::default().content(msg).ephemeral(true))
        .await?;
    Ok(())
}

/// `i64` form of the current guild id. Safe to unwrap: every subcommand is `guild_only`.
fn guild_id(ctx: Context<'_>) -> i64 {
    ctx.guild_id().expect("guild_only command").get() as i64
}

/// Configure the honeypot for this server.
#[poise::command(
    slash_command,
    guild_only,
    subcommands("set_channel", "set_log", "enable", "disable", "status"),
    subcommand_required,
    required_permissions = "MANAGE_GUILD",
    default_member_permissions = "MANAGE_GUILD"
)]
pub async fn honeypot(_ctx: Context<'_>) -> Result<(), Error> {
    Ok(())
}

/// Set the trap channel. Anyone (non-staff) who posts here gets kicked.
#[poise::command(slash_command, rename = "set-channel")]
pub async fn set_channel(
    ctx: Context<'_>,
    #[description = "The channel to use as the honeypot trap"] channel: GuildChannel,
) -> Result<(), Error> {
    db::set_honeypot_channel(&ctx.data().pool, guild_id(ctx), channel.id.get() as i64).await?;
    reply(
        ctx,
        format!(
            "Honeypot channel set to <#{}>. Run `/honeypot enable` to arm it.",
            channel.id
        ),
    )
    .await
}

/// Set the channel where kick reports are posted.
#[poise::command(slash_command, rename = "set-log")]
pub async fn set_log(
    ctx: Context<'_>,
    #[description = "The channel to post mod-log reports to"] channel: GuildChannel,
) -> Result<(), Error> {
    db::set_log_channel(&ctx.data().pool, guild_id(ctx), channel.id.get() as i64).await?;
    reply(ctx, format!("Mod-log channel set to <#{}>.", channel.id)).await
}

/// Arm the honeypot. Refuses if no trap channel has been set.
#[poise::command(slash_command)]
pub async fn enable(ctx: Context<'_>) -> Result<(), Error> {
    let gid = guild_id(ctx);
    let cfg = db::get_config(&ctx.data().pool, gid).await?;
    if cfg.and_then(|c| c.honeypot_channel_id).is_none() {
        return reply(
            ctx,
            "Set a trap channel first with `/honeypot set-channel`.",
        )
        .await;
    }
    db::set_enabled(&ctx.data().pool, gid, true).await?;
    reply(ctx, "✅ Honeypot enforcement **enabled**.").await
}

/// Disarm the honeypot without losing its configuration.
#[poise::command(slash_command)]
pub async fn disable(ctx: Context<'_>) -> Result<(), Error> {
    db::set_enabled(&ctx.data().pool, guild_id(ctx), false).await?;
    reply(ctx, "🛑 Honeypot enforcement **disabled**.").await
}

/// Show the current honeypot configuration for this server.
#[poise::command(slash_command)]
pub async fn status(ctx: Context<'_>) -> Result<(), Error> {
    let cfg = db::get_config(&ctx.data().pool, guild_id(ctx)).await?;
    let Some(cfg) = cfg else {
        return reply(ctx, "Honeypot is not configured for this server yet.").await;
    };

    let fmt = |id: Option<i64>| match id {
        Some(id) => format!("<#{}>", id as u64),
        None => "*not set*".to_string(),
    };
    let state = if cfg.is_armed() {
        "🟢 armed"
    } else if cfg.enabled {
        "🟡 enabled but no trap channel set"
    } else {
        "⚪ disarmed"
    };

    reply(
        ctx,
        format!(
            "**Honeypot status:** {state}\n• Trap channel: {}\n• Mod-log channel: {}",
            fmt(cfg.honeypot_channel_id),
            fmt(cfg.log_channel_id),
        ),
    )
    .await
}
