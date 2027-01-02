//! One instance's log as this account sees it: where it lives, who may write it, and the pull
//! and push that keep the local store in step with relays.

use std::collections::HashSet;

use nostr_sdk::prelude::PublicKey;

use super::keys;
use super::sync::{self, Fetched};
use super::{entry_fits, topic_bytes, Update};
use crate::community::roles::{CommunityRoles, Permissions};
use crate::community::transport::Transport;
use crate::community::v2::community::CommunityV2;
use crate::community::v2::derive::GroupKey;
use crate::community::ChannelId;
use crate::db::xdc_state::{self as store, Incoming, Stored, StoredControl};
use super::invite::{Control, Invite};

/// Who an update is accepted from (CORD-XDC §4, §6).
#[derive(Clone)]
pub enum Judge {
    /// A DM or group: every participant writes.
    Anyone,
    /// A solo app's log: this account alone.
    Only(String),
    Channel {
        owner: String,
        channel: String,
        private: bool,
        banned: HashSet<String>,
        roster: Box<CommunityRoles>,
        /// A member opened the instance to guests ([`super::invite`]).
        guests_open: bool,
    },
}

impl Judge {
    pub fn may_write(&self, author_hex: &str) -> bool {
        match self {
            Judge::Anyone => true,
            Judge::Only(me) => me == author_hex,
            Judge::Channel { owner, channel, private, banned, roster, guests_open } => {
                if banned.contains(author_hex) {
                    return false;
                }
                roster.everyone.is_none()
                    || roster.channel_permissions(Some(owner), author_hex, channel, *private).contains(Permissions::ADD_REACTIONS)
                    // A guest holds no Role here; a member whose Roles refuse stays refused.
                    || (*guests_open && roster.roles_of(author_hex).next().is_none())
            }
        }
    }

    /// Whether `author_hex` may write a control entry: seats and ads from anyone who may write,
    /// opening, rekeying and publicising only from a member with write rights.
    pub fn may_control(&self, author_hex: &str, control: &Control) -> bool {
        match self {
            Judge::Channel { guests_open: true, .. } if control.needs_writer() => self.with_guests(false).may_write(author_hex),
            _ => self.may_write(author_hex),
        }
    }

    fn with_guests(&self, open: bool) -> Judge {
        let mut out = self.clone();
        if let Judge::Channel { guests_open, .. } = &mut out {
            *guests_open = open;
        }
        out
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
    /// The Channel epoch new entries go under; `None` off a Channel or once Public.
    pub epoch: Option<u64>,
}

impl Log {
    /// A Channel instance, read under every epoch root this device can derive.
    pub fn channel(community: &CommunityV2, channel: &ChannelId, topic: &str) -> Result<Log, String> {
        let t = topic_bytes(topic).ok_or("not a Mini App topic")?;
        let roots = keys::channel_roots(community, channel)?;
        let mut planes: Vec<GroupKey> = Vec::with_capacity(roots.all.len() + 1);
        let public = public_secret(topic);
        if let Some(p) = &public {
            planes.push(super::invite::public_plane(p, &t));
        }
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
            guests_open: public.is_some() || !store::controls(topic, "open")?.is_empty(),
        };
        let epoch = public.is_none().then_some(roots.current.epoch);
        Ok(Log { topic: topic.to_string(), planes, relays: community.relays.clone(), judge, epoch })
    }

    /// A game joined from an invite: the planes it carried (and any rekeyed since), on its relays.
    pub fn guest(invite: &Invite) -> Result<Log, String> {
        topic_bytes(&invite.topic).ok_or("not a Mini App topic")?;
        let planes = invite.plane_keys();
        if planes.is_empty() {
            return Err("this invite opens no log".into());
        }
        Ok(Log { topic: invite.topic.clone(), planes, relays: invite.relays.clone(), judge: Judge::Anyone, epoch: None })
    }

    /// A DM or group instance: one plane from the app file's key, on every participant's inbox.
    pub fn dm(file_key_hex: &str, topic: &str, relays: Vec<String>) -> Result<Log, String> {
        let t = topic_bytes(topic).ok_or("not a Mini App topic")?;
        let plane = keys::dm_log_plane(file_key_hex, &t).ok_or("this Mini App has no file key")?;
        let mut relays = relays;
        relays.sort();
        relays.dedup();
        let mut planes = vec![plane];
        if let Some(p) = public_secret(topic) {
            planes.insert(0, super::invite::public_plane(&p, &t));
        }
        Ok(Log { topic: topic.to_string(), planes, relays, judge: Judge::Anyone, epoch: None })
    }

    /// Fetch what relays hold beyond the local store, keep what the judge accepts, and return the
    /// newly stored updates in serial order.
    pub async fn pull<T: Transport + ?Sized>(&self, t: &T) -> Result<Vec<Stored>, String> {
        Ok(self.pull_all(t).await?.0)
    }

    /// [`Self::pull`], with the control entries it newly read.
    pub async fn pull_all<T: Transport + ?Sized>(&self, t: &T) -> Result<(Vec<Stored>, Vec<StoredControl>), String> {
        let first = !store::has_any(&self.topic)?;
        let held = store::held_wraps(&self.topic)?;
        let read = sync::read(t, &self.relays, &self.planes, &held).await?;
        // An opening in this read admits the guest entries that ride with it.
        let opens = read.controls.iter().any(|(_, c)| matches!(c.control, Control::Open { .. } | Control::Public { .. }) && self.judge.may_control(&c.author, &c.control));
        let judge = if opens { self.judge.with_guests(true) } else { self.judge.clone() };
        let controls: Vec<_> = read.controls.into_iter().filter(|(_, c)| judge.may_control(&c.author, &c.control)).collect();
        store::store_controls(&self.topic, &controls)?;
        let mut fresh = self.accepted(&judge, read.updates)?;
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
        store::note_seen(&self.topic, &read.seen)?;
        Ok((stored, controls.into_iter().map(|(_, c)| c).collect()))
    }

    /// What the judge lets in. A seated guest's entry also has to fall inside the session's life:
    /// something played or invited within a day before it, by this device's copy of the log.
    fn accepted(&self, judge: &Judge, mut updates: Vec<Fetched>) -> Result<Vec<Fetched>, String> {
        let seated = super::invite::seated(&self.topic);
        updates.sort_by_key(|f| f.update.ms);
        let mut out = Vec::with_capacity(updates.len());
        let mut newest: Option<u64> = None;
        for f in updates {
            let author = f.author.to_hex();
            if !judge.may_write(&author) {
                continue;
            }
            if seated.contains(&author) {
                let stored = store::latest_activity_ms(&self.topic, f.update.ms)?;
                if !super::invite::within_idle(stored.max(newest), f.update.ms) {
                    continue;
                }
            }
            newest = newest.max(Some(f.update.ms));
            out.push(f);
        }
        Ok(out)
    }

    /// Publish a control entry on `plane` (the write plane when `None`) and keep it here.
    pub async fn post_control<T: Transport + ?Sized, S: crate::signer::VectorSigner + Clone>(
        &self,
        t: &T,
        signer: &S,
        me: PublicKey,
        control: Control,
        plane: Option<&GroupKey>,
        expires: Option<u64>,
    ) -> Result<(), String> {
        let plane = plane.or(self.planes.first()).ok_or("no plane to write")?;
        let at_ms = crate::clock::now_ms();
        let content = serde_json::to_string(&control).map_err(|e| e.to_string())?;
        let (wrap, _) = sync::publish_rumor(t, &self.relays, signer, me, plane, super::kind::CONTROL, &content, at_ms, expires).await?;
        let stored = StoredControl { author: me.to_hex(), plane: plane.pk_hex(), at_ms: at_ms / 1000 * 1000, control };
        store::store_controls(&self.topic, &[(wrap, stored)])
    }

    /// Carry seated guests onto this epoch's plane: one rekey per old plane they sit on, the
    /// new secret sealed to each. Skipped once any member posted one for this epoch.
    pub async fn rekey_guests<T: Transport + ?Sized, S: crate::signer::VectorSigner + Clone>(
        &self,
        t: &T,
        signer: &S,
        me: PublicKey,
        expires: Option<u64>,
    ) -> Result<usize, String> {
        let (Some(epoch), Judge::Channel { guests_open: true, banned, .. }) = (self.epoch, &self.judge) else { return Ok(0) };
        let Some(current) = self.planes.first() else { return Ok(0) };
        let rekeys = store::controls(&self.topic, "rekey")?;
        if rekeys.iter().any(|c| matches!(c.control, Control::Rekey { epoch: e, .. } if e == epoch)) {
            return Ok(0);
        }
        let now = crate::clock::now_ms();
        if !super::invite::within_idle(store::latest_activity_ms(&self.topic, now)?, now) {
            return Ok(0);
        }
        // Each guest's newest seat says which plane they read.
        let mut on: std::collections::HashMap<String, String> = std::collections::HashMap::new();
        for c in store::controls(&self.topic, "seat")? {
            if !banned.contains(&c.author) && c.author != me.to_hex() {
                on.insert(c.author, c.plane);
            }
        }
        let current_pk = current.pk_hex();
        on.retain(|_, plane| *plane != current_pk);
        let secret = super::invite::plane_hex(current);
        let mut posted = 0;
        for old in self.planes.iter().skip(1) {
            let old_pk = old.pk_hex();
            let mut keys = Vec::new();
            for (guest, _) in on.iter().filter(|(_, p)| **p == old_pk) {
                let Ok(pk) = PublicKey::from_hex(guest) else { continue };
                let k = nostr_sdk::prelude::AsyncNip44::nip44_encrypt_async(signer, &pk, &secret).await.map_err(|e| e.to_string())?;
                keys.push(super::invite::SealedKey { p: guest.clone(), k });
            }
            if keys.is_empty() {
                continue;
            }
            self.post_control(t, signer, me, Control::Rekey { epoch, keys }, Some(old), expires).await?;
            posted += 1;
        }
        Ok(posted)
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
        for batch in batches(unsent) {
            let (wrap, at) = sync::publish(t, &self.relays, signer, me, plane, &batch, at_ms, expires).await?;
            let uids: Vec<String> = batch.iter().map(|u| u.uid.clone()).collect();
            store::mark_sent(&self.topic, &uids, &wrap, at)?;
            sent += uids.len();
        }
        Ok(sent)
    }
}

/// The secret a member's `public` entry made the session's, if any.
pub(crate) fn public_secret(topic: &str) -> Option<[u8; 32]> {
    store::controls(topic, "public").ok()?.into_iter().find_map(|c| match c.control {
        Control::Public { secret } => crate::simd::hex::hex_string_to_bytes_checked(&secret)?.try_into().ok(),
        _ => None,
    })
}

fn derive_current(roots: &keys::ChannelRoots, topic: &[u8; 32]) -> GroupKey {
    crate::community::v2::derive::xdc_state_group_key(&roots.current.root, topic)
}

/// Split updates, in order, into runs that each fit one entry; every update fits alone, as
/// `sendUpdate` refuses any that doesn't.
pub fn batches(updates: Vec<Update>) -> Vec<Vec<Update>> {
    let mut out: Vec<Vec<Update>> = Vec::new();
    let mut cur: Vec<Update> = Vec::new();
    for u in updates {
        cur.push(u);
        if !entry_fits(&cur) && cur.len() > 1 {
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
    fn batches_keep_order_and_each_fits_one_entry() {
        let v = vec![up("a", 12_000), up("b", 12_000), up("c", 12_000), up("d", 10)];
        let b = batches(v);
        let uids: Vec<Vec<&str>> = b.iter().map(|b| b.iter().map(|u| u.uid.as_str()).collect()).collect();
        assert_eq!(uids, vec![vec!["a", "b"], vec!["c", "d"]]);
        assert!(b.iter().all(|b| entry_fits(b)));
    }
}
