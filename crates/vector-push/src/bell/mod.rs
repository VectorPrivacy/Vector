//! Bells: push for a Community, where one request rings everyone it should.
//!
//! A phone registers once per line (a Community, or a Channel of its own keys) with its push
//! address and settings locked under a key only members derive. A sender's one request carries
//! that key, so the pusher opens the settings in memory, decides who rings with the app's own
//! [`rules`](crate::rules), and forgets both. What it stores names nobody and links nothing
//! between lines.
//!
//! An address commits to who may moderate it and to the one of them who may fill it, so a ban
//! or a demotion brings closed phones along without anyone new being able to.
//!
//! - [`keys`]: the primitives, and the one key an account registers with.
//! - [`wire`]: what travels, and how it is signed.
//! - [`member`]: what a phone, a sender and a moderator each build.
//! - `matcher`, `courier`, `disk`: the pusher's half (feature `server`).

pub mod keys;
pub mod member;
pub mod wire;

#[cfg(feature = "server")]
pub mod courier;
#[cfg(feature = "server")]
pub mod disk;
#[cfg(feature = "server")]
pub mod matcher;
#[cfg(feature = "server")]
mod opener;

#[cfg(all(test, feature = "server"))]
mod tests;

pub use keys::{Bell, Id, Line, Tag, K};
pub use wire::{Answer, Auth, Op, Refusal, Scope};
