# pot — Discord honeypot bot

A small Rust moderation bot. Each server designates a **honeypot channel**: a
visible "do not post here" channel that legitimate members ignore but spam bots
and raiders post in. When a non-staff member posts there, the bot **deletes the
message, kicks the user, and logs the event** to a mod-log channel.

Multi-server: any guild can add the bot and configure it with slash commands.
Configuration is stored per-guild in SQLite and survives restarts.

## Slash commands

All require the **Manage Server** permission and only work inside a guild.

| Command                       | Effect                                              |
| ----------------------------- | --------------------------------------------------- |
| `/honeypot set-channel <#ch>` | Set the trap channel.                               |
| `/honeypot set-log <#ch>`     | Set the channel for kick reports.                   |
| `/honeypot enable`            | Arm enforcement (requires a trap channel first).    |
| `/honeypot disable`           | Disarm without losing configuration.                |
| `/honeypot status`            | Show current configuration and armed/disarmed state.|

Staff (members with Administrator, Kick Members, or Manage Messages) are exempt,
so mods can test the channel without being kicked.

## Discord setup

1. Create an application + bot at <https://discord.com/developers/applications>.
2. Under **Bot**, enable the **Message Content Intent** (privileged) — the bot
   needs it to read the trap message.
3. Invite the bot with the `bot` and `applications.commands` scopes and the
   **Kick Members** permission. The bot's role must sit **above** the members it
   should be able to kick.
4. Copy the bot token into `.env` (see `.env.example`).

> Slash commands are registered **globally** and can take up to ~1 hour to
> appear the first time. For instant iteration during development, switch
> `register_globally` to `register_in_guild` in `src/main.rs`.

## Run locally

```sh
cp .env.example .env   # then fill in DISCORD_TOKEN
cargo run
```

The SQLite database (`pot.db`) and schema are created automatically on first run.

## Run with podman

```sh
podman build -t pot -f Containerfile .
podman run -d --name pot \
  -e DISCORD_TOKEN=your-token-here \
  -v pot-data:/data \
  pot
```

The `/data` volume persists per-guild configuration across container restarts.
