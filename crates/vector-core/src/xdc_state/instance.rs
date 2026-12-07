//! One instance's log as this account sees it: where it lives, who may write it, and the pull
//! and push that keep the local store in step with relays.

use std::collections::HashSet;

use nostr_sdk::prelude::PublicKey;

use super::keys;
use super::sync::{self, Fetched};
use super::{topic_bytes, EntryBody, Update};
use crate::community::roles::{CommunityRoles, Permissions};
use crate::community::transport::Transport;
use crate::community::v2::community::CommunityV2;
use crate::community::v2::derive::GroupKey;
use crate::community::ChannelId;
use crate::db::xdc_state::{self as store, Incoming, Stored};

/// Who an update is accepted from (CORD-XDC §4, §6).
#[derive(Clone)]
pub enum Judge {
    /// A DM or group: every participant writes.
    Anyone,
    Channel { owner: String, channel: String, private: bool, banned: HashSet<String>, roster: Box<CommunityRoles> },
}

impl Judge {
    pub fn may_write(&self, author_hex: &str) -> bool {
        match self {
            Judge::Anyone => true,
            Judge::Channel { owner, channel, private, banned, roster } => {
                if banned.contains(author_hex) {
                    return false;
                }
                roster.everyone.is_none()
                    || roster.channel_permissions(Some(owner), author_hex, channel, *private).contains(Permissions::ADD_REACTIONS)
            }
        }
    }
}

/// An instance's log: every plane this device can read, the one it writes, and its relays.
#[derive(Clone)]
pub struct Log {
    pub topic: String,
    /// Newest first; the first is where new entries go.
    pub planes: Vec<GroupKey>,
    pub relays: Vec<String>,
    pub judge: Judge,
}

impl Log {
    /// A Channel instance, read under every epoch root this device can derive.
    pub fn channel(community: &CommunityV2, channel: &ChannelId, topic: &str) -> Result<Log, String> {
        let t = topic_bytes(topic).ok_or("not a Mini App topic")?;
        let roots = keys::channel_roots(community, channel)?;
        let mut planes: Vec<GroupKey> = Vec::with_capacity(roots.all.len());
        let current = derive_current(&roots, &t);
        planes.push(current.clone());
        planes.extend(keys::log_planes(&roots.all, &t).into_iter().map(|(_, g)| g).filter(|g| g.pk() != current.pk()));
        let cid = crate::simd::hex::bytes_to_hex_32(&community.id().0);
        let ch = community.channel(channel).ok_or("no such channel in this community")?;
        let judge = Judge::Channel {
            owner: community.owner()?.to_hex(),
            channel: crate::simd::hex::bytes_to_hex_32(&channel.0),
            private: ch.private,
            banned: crate::db::community::get_community_banlist(&cid).unwrap_or_default().into_iter().collect(),
            roster: Box::new(crate::db::community::get_community_roles(&cid)?),
        };
        Ok(Log { topic: topic.to_string(), planes, relays: community.relays.clone(), judge })
    }

    /// A DM or group instance: one plane from the app file's key, on every participant's inbox.
    pub fn dm(file_key_hex: &str, topic: &str, relays: Vec<String>) -> Result<Log, String> {
        let t = topic_bytes(topic).ok_or("not a Mini App topic")?;
        let plane = keys::dm_log_plane(file_key_hex, &t).ok_or("this Mini App has no file key")?;
        let mut relays = relays;
        relays.sort();
        relays.dedup();
        Ok(Log { topic: topic.to_string(), planes: vec![plane], relays, judge: Judge::Anyone })
    }

    /// Fetch what relays hold beyond the local store, keep what the judge accepts, and return the
    /// newly stored updates in serial order.
    pub async fn pull<T: Transport + ?Sized>(&self, t: &T) -> Result<Vec<Stored>, String> {
        let first = !store::has_any(&self.topic)?;
        let held = store::held_wraps(&self.topic)?;
        let mut read = sync::read(t, &self.relays, &self.planes, &held).await?;
        let mut opened_blobs: HashSet<String> = HashSet::new();
        for b in std::mem::take(&mut read.blobs) {
            if !self.judge.may_write(&b.author.to_hex()) {
                continue;
            }
            match super::blobs::download(&b.blobs, b.size).await {
                Ok(updates) => {
                    read.updates.extend(updates.into_iter().map(|update| Fetched { update, author: b.author, wrap_id: b.wrap_id.clone(), wrap_at: b.wrap_at }));
                    opened_blobs.insert(b.wrap_id.clone());
                }
                Err(crate::error::DownloadError::Unusable(_)) => {
                    opened_blobs.insert(b.wrap_id.clone());
                }
                Err(_) => read.blobs.push(b),
            }
        }
        let mut fresh = self.accepted(read.updates);
        if first {
            sync::order_first_read(&mut fresh);
        }
        let authors: Vec<String> = fresh.iter().map(|f| f.author.to_hex()).collect();
        let incoming: Vec<Incoming> = fresh
            .iter()
            .zip(&authors)
            .map(|(f, a)| Incoming { update: &f.update, author: a, wrap: Some((f.wrap_id.as_str(), f.wrap_at)) })
            .collect();
        let stored = store::store(&self.topic, &incoming)?;
        // A blob entry left unread (unreachable now) stays unseen, so the next pull offers it again.
        let pending: HashSet<&str> = read.blobs.iter().map(|b| b.wrap_id.as_str()).collect();
        let seen: Vec<(String, u64)> = read.seen.into_iter().filter(|(id, _)| !pending.contains(id.as_str())).collect();
        store::note_seen(&self.topic, &seen)?;
        Ok(stored)
    }

    fn accepted(&self, updates: Vec<Fetched>) -> Vec<Fetched> {
        updates.into_iter().filter(|f| self.judge.may_write(&f.author.to_hex())).collect()
    }

    /// Publish everything unsent as one entry on the newest plane. Returns how many went.
    pub async fn push<T: Transport + ?Sized, S: crate::signer::VectorSigner + Clone>(
        &self,
        t: &T,
        signer: &S,
        me: PublicKey,
        at_ms: u64,
        expires: Option<u64>,
    ) -> Result<usize, String> {
        let unsent: Vec<Update> = store::unsent(&self.topic)?.into_iter().map(|s| s.update).collect();
        if unsent.is_empty() {
            return Ok(0);
        }
        let plane = self.planes.first().ok_or("no plane to write")?;
        let mut sent = 0;
        for batch in inline_batches(unsent) {
            let body = if sync::fits_inline(&batch) {
                EntryBody::Inline(batch.clone())
            } else {
                super::blobs::upload(signer.clone(), crate::state::get_blossom_servers(), &batch).await?
            };
            let (wrap, at) = sync::publish(t, &self.relays, signer, me, plane, &body, at_ms, expires).await?;
            let uids: Vec<String> = batch.iter().map(|u| u.uid.clone()).collect();
            store::mark_sent(&self.topic, &uids, &wrap, at)?;
            sent += uids.len();
        }
        Ok(sent)
    }
}

fn derive_current(roots: &keys::ChannelRoots, topic: &[u8; 32]) -> GroupKey {
    crate::community::v2::derive::xdc_state_group_key(&roots.current.root, topic)
}

/// Split updates, in order, into runs that each fit one inline entry; an update too large on its
/// own stands alone.
pub fn inline_batches(updates: Vec<Update>) -> Vec<Vec<Update>> {
    let mut out: Vec<Vec<Update>> = Vec::new();
    let mut cur: Vec<Update> = Vec::new();
    for u in updates {
        cur.push(u);
        if !sync::fits_inline(&cur) && cur.len() > 1 {
            let last = cur.pop().expect("just pushed");
            out.push(std::mem::take(&mut cur));
            cur.push(last);
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

/// Record an update this account just made: stored and handed to the app at once, sent later.
pub fn write_local(topic: &str, me_hex: &str, update: &Update) -> Result<Option<Stored>, String> {
    Ok(store::store(topic, &[Incoming { update, author: me_hex, wrap: None }])?.into_iter().next())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn up(uid: &str, size: usize) -> Update {
        Update {
            uid: uid.into(),
            ms: 1,
            payload: serde_json::Value::String("x".repeat(size)),
            info: None,
            href: None,
            document: None,
            summary: None,
            notify: None,
        }
    }

    #[test]
    fn batches_keep_order_and_fit_inline() {
        let v = vec![up("a", 20_000), up("b", 20_000), up("c", 20_000), up("d", 10)];
        let b = inline_batches(v);
        let uids: Vec<Vec<&str>> = b.iter().map(|b| b.iter().map(|u| u.uid.as_str()).collect()).collect();
        assert_eq!(uids, vec![vec!["a", "b"], vec!["c", "d"]]);
        assert!(b.iter().all(|b| sync::fits_inline(b)));
    }

    #[test]
    fn an_oversized_update_stands_alone() {
        let b = inline_batches(vec![up("a", 10), up("big", 60_000), up("c", 10)]);
        let uids: Vec<Vec<&str>> = b.iter().map(|b| b.iter().map(|u| u.uid.as_str()).collect()).collect();
        assert_eq!(uids, vec![vec!["a"], vec!["big"], vec!["c"]]);
    }
}
