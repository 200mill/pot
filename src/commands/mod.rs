//! Slash-command definitions and the registry handed to poise.

use crate::data::{Data, Error};

pub mod honeypot;

/// Every command registered with the framework.
pub fn all() -> Vec<poise::Command<Data, Error>> {
    vec![honeypot::honeypot()]
}
