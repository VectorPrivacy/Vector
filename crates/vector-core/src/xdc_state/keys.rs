//! Which log planes an instance's state lives on, from the keys this device holds.

use crate::community::v2::community::CommunityV2;
use crate::community::v2::derive::{self, GroupKey};
use crate::community::{ChannelId, Epoch};

/// One epoch's app-state root, newest last when sorted.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Root {
    pub epoch: u64,
    pub root: [u8; 32],
}

/// The roots a Channel's state can be read under, and the one new updates go to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChannelRoots {
    pub current: Root,
    /// Every root held, `current` included, by epoch then bytes; no duplicates.
    pub all: Vec<Root>,
}

impl ChannelRoots {
    /// Fold in more roots.
    pub fn absorb(&mut self, more: impl IntoIterator<Item = Root>) {
        self.all.extend(more);
        self.all.sort();
        self.all.dedup_by(|a, b| a.root == b.root);
    }
}

fn conv_bytes(group: &GroupKey) -> [u8; 32] {
    let mut out = [0u8; 32];
    out.copy_from_slice(group.conv_key().as_bytes());
    out
}

/// The root of a chat plane, given its group key.
pub fn root_of(group: &GroupKey, channel: &ChannelId, epoch: Epoch) -> [u8; 32] {
    derive::xdc_root(&conv_bytes(group), channel, epoch)
}

/// Every root this device derives for `channel`: the current epoch's, every past epoch it holds,
/// every history view it was given (CORD-03 §5) and every epoch the Channel publishes (§2).
pub fn channel_roots(community: &CommunityV2, channel: &ChannelId) -> Result<ChannelRoots, String> {
    let ch = community.channel(channel).ok_or("no such channel in this community")?;
    if ch.private && ch.key.is_none() {
        return Err("this private channel has no key yet".into());
    }
    let (secret, epoch) = community.channel_secret(ch);
    let current = Root { epoch: epoch.0, root: root_of(&derive::channel_group_key(&secret, channel, epoch), channel, epoch) };
    let mut out = ChannelRoots { current, all: vec![current] };
    let cid = crate::simd::hex::bytes_to_hex_32(&community.id().0);
    let ch_hex = crate::simd::hex::bytes_to_hex_32(&channel.0);
    let scope = if ch.private { ch_hex.clone() } else { crate::community::SERVER_ROOT_SCOPE_HEX.to_string() };
    let mut past = Vec::new();
    for (e, secret) in crate::db::community::held_epoch_keys(&cid, &scope).unwrap_or_default() {
        past.push(Root { epoch: e.0, root: root_of(&derive::channel_group_key(&secret, channel, e), channel, e) });
    }
    for (e, view) in crate::db::community::history_views(&cid, &ch_hex).unwrap_or_default() {
        past.push(Root { epoch: e.0, root: derive::xdc_root(&view.conv_key, channel, e) });
    }
    for (e, group) in ch.published_history() {
        past.push(Root { epoch: e.0, root: root_of(&group, channel, e) });
    }
    out.absorb(past);
    Ok(out)
}

/// The log addresses, under the epoch whose chat plane is `group`, of every instance this device
/// knows in `channel`.
pub fn instance_log_pks(group: &GroupKey, channel: &ChannelId, epoch: Epoch) -> Vec<String> {
    let root = root_of(group, channel, epoch);
    let chat = crate::simd::hex::bytes_to_hex_32(&channel.0);
    crate::db::xdc_state::topics_in_chat(&chat)
        .unwrap_or_default()
        .iter()
        .filter_map(|t| super::topic_bytes(t))
        .map(|t| derive::xdc_state_group_key(&root, &t).pk_hex())
        .collect()
}

/// Every log plane this device can read of every instance it knows in `channel`.
pub fn channel_log_planes(community: &CommunityV2, channel: &ChannelId) -> Vec<GroupKey> {
    let topics = crate::db::xdc_state::topics_in_chat(&crate::simd::hex::bytes_to_hex_32(&channel.0)).unwrap_or_default();
    if topics.is_empty() {
        return Vec::new();
    }
    let Ok(roots) = channel_roots(community, channel) else { return Vec::new() };
    let mut out = Vec::new();
    for topic in &topics {
        let Some(t) = super::topic_bytes(topic) else { continue };
        out.extend(super::instance::public_secret(topic).map(|p| super::invite::public_plane(&p, &t)));
        out.extend(log_planes(&roots.all, &t).into_iter().map(|(_, g)| g));
    }
    out
}

/// The log plane of instance `topic` under each root, newest first.
pub fn log_planes(roots: &[Root], topic: &[u8; 32]) -> Vec<(Root, GroupKey)> {
    let mut out: Vec<(Root, GroupKey)> = roots.iter().map(|r| (*r, derive::xdc_state_group_key(&r.root, topic))).collect();
    out.sort_by(|a, b| b.0.cmp(&a.0));
    out
}

/// A DM instance's single log plane, from the app file's own encryption key: only the two
/// parties hold it, and the topic keeps two sends of one file apart.
pub fn dm_log_plane(file_key_hex: &str, topic: &[u8; 32]) -> Option<GroupKey> {
    let key: [u8; 32] = crate::simd::hex::hex_string_to_bytes_checked(file_key_hex)?.try_into().ok()?;
    Some(derive::xdc_state_group_key(&key, topic))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_root_opens_state_and_never_the_chat_plane() {
        let ch = ChannelId([7; 32]);
        let chat = derive::channel_group_key(&[1; 32], &ch, Epoch(3));
        let root = root_of(&chat, &ch, Epoch(3));
        let log = derive::xdc_state_group_key(&root, &[9; 32]);
        assert_ne!(log.pk(), chat.pk());
        assert_ne!(root, conv_bytes(&chat));
        assert_eq!(root, root_of(&derive::channel_group_key(&[1; 32], &ch, Epoch(3)), &ch, Epoch(3)), "deterministic");
        assert_ne!(root, root_of(&derive::channel_group_key(&[1; 32], &ch, Epoch(4)), &ch, Epoch(4)), "per epoch");
    }

    #[test]
    fn each_instance_and_each_root_gets_its_own_plane() {
        let a = derive::xdc_state_group_key(&[1; 32], &[1; 32]);
        let b = derive::xdc_state_group_key(&[1; 32], &[2; 32]);
        let c = derive::xdc_state_group_key(&[2; 32], &[1; 32]);
        assert_ne!(a.pk(), b.pk());
        assert_ne!(a.pk(), c.pk());
    }

    #[test]
    fn a_dm_plane_needs_the_whole_file_key() {
        let key = "11".repeat(32);
        let a = dm_log_plane(&key, &[1; 32]).unwrap();
        assert_eq!(a.pk(), derive::xdc_state_group_key(&[0x11; 32], &[1; 32]).pk());
        assert_ne!(a.pk(), dm_log_plane(&key, &[2; 32]).unwrap().pk());
        assert!(dm_log_plane("11", &[1; 32]).is_none());
        assert!(dm_log_plane("", &[1; 32]).is_none());
    }

    #[test]
    fn absorbing_roots_dedups_and_orders_them() {
        let r = |e, b| Root { epoch: e, root: [b; 32] };
        let mut roots = ChannelRoots { current: r(3, 3), all: vec![r(3, 3)] };
        roots.absorb([r(1, 1), r(2, 2), r(1, 1), r(3, 3)]);
        assert_eq!(roots.all, vec![r(1, 1), r(2, 2), r(3, 3)]);
    }
}
