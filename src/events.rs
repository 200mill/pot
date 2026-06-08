//! Gateway event handling — the actual honeypot enforcement.

use serenity::all::{ChannelId, Context, CreateEmbed, CreateMessage, FullEvent};

use crate::data::{Data, Error};
use crate::db;

/// Permissions that mark a member as staff and therefore exempt from the trap.
fn is_staff(perms: serenity::all::Permissions) -> bool {
    perms.administrator() || perms.kick_members() || perms.manage_messages()
}

/// Poise dispatches every gateway event here.
pub async fn handler(
    ctx: &Context,
    event: &FullEvent,
    _framework: poise::FrameworkContext<'_, Data, Error>,
    data: &Data,
) -> Result<(), Error> {
    if let FullEvent::Message { new_message } = event {
        on_message(ctx, new_message, data).await?;
    }
    Ok(())
}

async fn on_message(
    ctx: &Context,
    msg: &serenity::all::Message,
    data: &Data,
) -> Result<(), Error> {
    // Ignore bots, webhooks, and DMs.
    if msg.author.bot || msg.webhook_id.is_some() {
        return Ok(());
    }
    let Some(guild_id) = msg.guild_id else {
        return Ok(());
    };

    // Only act for armed guilds, and only in the configured trap channel.
    let Some(cfg) = db::get_config(&data.pool, guild_id.get() as i64).await? else {
        return Ok(());
    };
    if !cfg.is_armed() || cfg.honeypot_channel_id != Some(msg.channel_id.get() as i64) {
        return Ok(());
    }

    // Fetch the member so we can compute their effective permissions.
    let member = match guild_id.member(ctx, msg.author.id).await {
        Ok(member) => member,
        Err(err) => {
            tracing::warn!(%guild_id, user = %msg.author.id, %err, "could not fetch honeypot member; skipping");
            return Ok(());
        }
    };

    // Exempt staff (admins/mods who might legitimately test the channel).
    // Permission computation borrows the cached guild; keep it out of any await.
    let exempt = match ctx.cache.guild(guild_id) {
        Some(guild) => is_staff(guild.member_permissions(&member)),
        None => false,
    };
    if exempt {
        tracing::debug!(user = %msg.author.id, "honeypot: skipping exempt staff member");
        return Ok(());
    }

    tracing::info!(%guild_id, user = %msg.author.id, "honeypot triggered; deleting message and kicking");

    // Delete the bait message first (best-effort).
    if let Err(err) = msg.delete(ctx).await {
        tracing::warn!(%err, "honeypot: failed to delete triggering message");
    }

    // Kick the offender.
    let kicked = guild_id
        .kick_with_reason(ctx, msg.author.id, "Posted in honeypot channel")
        .await;
    if let Err(err) = &kicked {
        tracing::warn!(%err, "honeypot: failed to kick member (check bot permissions/role hierarchy)");
    }

    // Report to the mod-log channel, if configured.
    if let Some(log_id) = cfg.log_channel_id {
        let log_channel = ChannelId::new(log_id as u64);
        let outcome = if kicked.is_ok() {
            "Kicked"
        } else {
            "Kick FAILED (check bot permissions)"
        };
        let content = if msg.content.is_empty() {
            "*no text content*".to_string()
        } else {
            msg.content.chars().take(1000).collect()
        };

        let embed = CreateEmbed::new()
            .title("🍯 Honeypot triggered")
            .color(0xE74C3C)
            .field(
                "User",
                format!("{} (`{}`)", msg.author.tag(), msg.author.id),
                false,
            )
            .field(
                "Account created",
                format!("<t:{}:R>", msg.author.id.created_at().unix_timestamp()),
                true,
            )
            .field("Action", outcome, true)
            .field("Message", content, false)
            .timestamp(msg.timestamp);

        if let Err(err) = log_channel
            .send_message(ctx, CreateMessage::new().embed(embed))
            .await
        {
            tracing::warn!(%err, "honeypot: failed to post mod-log report");
        }
    }

    Ok(())
}
