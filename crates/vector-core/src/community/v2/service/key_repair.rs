//! Putting a Private Channel back on the key everyone else reads it with.
//!
//! The rekey walk only goes forward from what a device holds, so one that took a key nobody else
//! kept (two rotations minted the same epoch), or whose cursor passed the epoch that names it,
//! never comes back by walking. The Channel's sealed metadata (CORD-03 §2) settles it: its head
//! is the same for every reader, and only the key of the epoch it names opens it.

use super::*;
use sha2::Digest;

/// How long a Channel whose key was found nowhere waits before it is looked for again.
const RETRY_MS: u64 = 10 * 60 * 1000;

/// How many epochs back a repaired Channel's earlier keys are looked for.
const PAST_EPOCHS: usize = 32;

/// The seal this device can't open with what it holds for the Channel: it has no key of that
/// epoch, or not the one the Channel is read with.
fn unopened(community: &CommunityV2, ch: &ChannelV2) -> Option<control::SealedChannelMeta> {
    let s = ch.sealed.as_ref().filter(|_| ch.private)?;
    let seal = control::parse_sealed_channel_meta(&s.raw).filter(|p| !p.deleted)?;
    let opens = channel_conv_key_at(community, ch, seal.epoch).is_some_and(|conv| control::seal_takes_key(&seal, &conv));
    (!opens).then_some(seal)
}

/// Whether the key this device holds for `ch` may be handed to its account's other devices: not
/// while the Channel's seal says another key is the one in use.
pub(super) fn vouched(community: &CommunityV2, ch: &ChannelV2) -> bool {
    unopened(community, ch).is_none()
}

pub(super) fn key_opens(seal: &control::SealedChannelMeta, ch: &ChannelId, key: &[u8; 32]) -> bool {
    let conv: Option<[u8; 32]> = channel_group_key(key, ch, Epoch(seal.epoch)).conv_key().as_bytes().try_into().ok();
    conv.is_some_and(|conv| control::seal_takes_key(seal, &conv))
}

/// Seat `key` if it is the one `ch`'s unopened seal takes, whatever the Channel holds now.
/// Returns whether it was.
pub(super) fn seat_proven_key(community: &CommunityV2, ch: &ChannelV2, epoch: u64, key: &[u8; 32]) -> Result<bool, String> {
    let Some(seal) = unopened(community, ch).filter(|s| s.epoch == epoch && key_opens(s, &ch.id, key)) else { return Ok(false) };
    let (cid_hex, chan) = (community.id().to_hex(), crate::simd::hex::bytes_to_hex_32(&ch.id.0));
    // Ahead of the seal with nothing held at its epoch, this device came in later than it: the
    // key only reads the past. Holding another key there, everything after it is a branch.
    let ahead = ch.key.is_some() && ch.epoch.0 > seal.epoch;
    if ahead && crate::db::community::held_epoch_key(&cid_hex, &chan, seal.epoch)?.is_none() {
        crate::history_gaps::reread(&chan);
        crate::db::community::store_epoch_key(&cid_hex, &chan, seal.epoch, key)?;
    } else {
        crate::db::community::reseat_channel_key(&cid_hex, &chan, seal.epoch, key)?;
    }
    Ok(true)
}

struct Unread;
/// Per community, the Channels given a key outside the rekey walk, their history still to read.
type UnreadMap = std::sync::Mutex<std::collections::HashMap<[u8; 32], std::collections::BTreeSet<[u8; 32]>>>;

/// Leave `ch`'s history for the next follow pass to read under the key it was just given.
pub(super) fn owe_read(community: &CommunityV2, ch: &ChannelId) {
    crate::db::current_session().scoped::<Unread, UnreadMap>().lock().unwrap_or_else(|e| e.into_inner()).entry(community.id().0).or_default().insert(ch.0);
}

struct Looked;
/// When each Channel's unopened seal was last looked up everywhere without finding its key.
type LookedMap = std::sync::Mutex<std::collections::HashMap<([u8; 32], [u8; 32]), u64>>;

/// A rotation's key for this member, with what it commits to as its predecessor.
struct Minted {
    key: [u8; 32],
    prev_commit: [u8; 32],
}

/// Whom a Channel's keys are taken from, by the stored Roster.
struct Trust {
    cid_hex: String,
    owner_hex: String,
    me: PublicKey,
    roster: crate::community::roles::CommunityRoles,
    banned: std::collections::BTreeSet<String>,
}

impl Trust {
    fn of(community: &CommunityV2) -> Result<Trust, String> {
        let cid_hex = community.id().to_hex();
        Ok(Trust {
            owner_hex: community.owner()?.to_hex(),
            me: me_pk()?,
            roster: crate::db::community::get_community_roles(&cid_hex)?,
            banned: crate::db::community::get_community_banlist(&cid_hex).unwrap_or_default().into_iter().collect(),
            cid_hex,
        })
    }

    fn lets_in(&self, member: &str, chan: &str) -> bool {
        member == self.owner_hex || (!self.banned.contains(member) && self.roster.is_entitled(Some(&self.owner_hex), member, chan, &[], &[]))
    }

    fn rotates(&self, r: &rekey::Rotation) -> bool {
        let rotator = r.rotator.to_hex();
        rotates_channels(&self.roster, &self.owner_hex, self.banned.iter(), &rotator) && citation_is_synced(&self.cid_hex, &self.owner_hex, &rotator, r.citation.as_ref())
    }

    fn delivers(&self, deliverer: &PublicKey, chan: &str) -> bool {
        use crate::community::roles::Permissions;
        let h = deliverer.to_hex();
        self.lets_in(&h, chan) || (!self.banned.contains(&h) && self.roster.is_authorized(&h, Some(&self.owner_hex), Permissions::MANAGE_CHANNELS))
    }
}

/// Every key a rotation to `epoch` holds for this member, whichever root it is addressed under
/// and however many were minted. Incomplete rotations count: the caller proves the key.
async fn minted_for_me<T: Transport + ?Sized>(transport: &T, community: &CommunityV2, trust: &Trust, channel: &ChannelId, epoch: Epoch) -> Result<Vec<Minted>, String> {
    let signer = crate::signer::active_signer()?;
    let scope = RekeyScope::Channel(*channel);
    let groups: Vec<GroupKey> = channel_rekey_addressing_roots(community.community_root, &trust.cid_hex).iter().map(|root| channel_rekey_group_key(root, channel, epoch)).collect();
    let mut out = Vec::new();
    for chunks in in_one_wave(groups.iter().map(|g| fetch_rekey_chunks(transport, community, g)).collect()).await {
        for r in rekey::collect_rotations(&chunks?).iter().filter(|r| r.new_epoch == epoch && r.scope.id32() == scope.id32() && trust.rotates(r)) {
            for blob in rekey::find_my_blobs(&r.blobs, &r.rotator.to_bytes(), &trust.me.to_bytes(), scope, epoch) {
                match rekey::open_blob(&signer, &r.rotator, scope, epoch, blob).await {
                    Ok(key) => out.push(Minted { key, prev_commit: r.prev_commit }),
                    Err(e @ rekey::RekeyError::Unanswered(_)) => return Err(e.to_string()),
                    Err(_) => {}
                }
            }
        }
    }
    Ok(out)
}

/// Whether a whole rotation from the key `ch` holds to `epoch` already waits on the relays for
/// this member to walk onto.
pub(super) async fn rotation_waits<T: Transport + ?Sized>(transport: &T, community: &CommunityV2, ch: &ChannelV2, key: &[u8; 32], epoch: Epoch) -> Result<bool, String> {
    let trust = Trust::of(community)?;
    let scope = RekeyScope::Channel(ch.id);
    let group = channel_rekey_group_key(&community.community_root, &ch.id, epoch);
    let chunks = fetch_rekey_chunks(transport, community, &group).await?;
    Ok(rekey::collect_rotations(&chunks).iter().any(|r| {
        r.new_epoch == epoch
            && r.scope.id32() == scope.id32()
            && r.is_complete()
            && r.continuity(ch.epoch, key) == Continuity::Extends
            && trust.rotates(r)
            && rekey::find_my_blob(&r.blobs, &r.rotator.to_bytes(), &trust.me.to_bytes(), scope, epoch).is_some()
    }))
}

/// The keys delivered to this member for `epoch` on the Channel's access plane.
async fn delivered_to_me<T: Transport + ?Sized>(transport: &T, community: &CommunityV2, trust: &Trust, channel: &ChannelId, epoch: Epoch) -> Result<Vec<[u8; 32]>, String> {
    let signer = crate::signer::active_signer()?;
    let scope = RekeyScope::Channel(*channel);
    let chan = crate::simd::hex::bytes_to_hex_32(&channel.0);
    let mut out = Vec::new();
    for d in fetch_access_deliveries(transport, community, channel).await?.iter().filter(|d| d.epoch == epoch && trust.delivers(&d.deliverer, &chan)) {
        for blob in rekey::find_my_blobs(&d.blobs, &d.deliverer.to_bytes(), &trust.me.to_bytes(), scope, epoch) {
            match rekey::open_blob(&signer, &d.deliverer, scope, epoch, blob).await {
                Ok(key) => out.push(key),
                Err(e @ rekey::RekeyError::Unanswered(_)) => return Err(e.to_string()),
                Err(_) => {}
            }
        }
    }
    Ok(out)
}

/// Archive the keys before `epoch` that lead to it: each rotation commits to the key it replaced,
/// so a key is taken only when the one after it names it.
async fn recover_past<T: Transport + ?Sized>(transport: &T, community: &CommunityV2, trust: &Trust, channel: &ChannelId, epoch: u64, key: [u8; 32], mut minted: Vec<Minted>) -> Result<(), String> {
    let chan = crate::simd::hex::bytes_to_hex_32(&channel.0);
    let (mut at, mut key) = (epoch, key);
    for _ in 0..PAST_EPOCHS {
        let Some(prev) = at.checked_sub(1).filter(|p| *p > 0) else { break };
        let commits: Vec<[u8; 32]> = minted.iter().filter(|m| m.key == key).map(|m| m.prev_commit).collect();
        let named = |k: &[u8; 32]| commits.contains(&super::super::derive::epoch_key_commitment(Epoch(prev), k));
        if commits.is_empty() {
            break;
        }
        let held = crate::db::community::held_epoch_key(&trust.cid_hex, &chan, prev)?;
        if held.as_ref().is_some_and(named) {
            break;
        }
        minted = minted_for_me(transport, community, trust, channel, Epoch(prev)).await?;
        let Some(found) = minted.iter().map(|m| m.key).find(|k| named(k)) else { break };
        // A catch-up may have run since the Channel took its key, without this one.
        crate::history_gaps::reread(&chan);
        crate::db::community::store_epoch_key(&trust.cid_hex, &chan, prev, &found)?;
        (at, key) = (prev, found);
    }
    Ok(())
}

/// For every Private Channel that lets this member in and whose sealed metadata it can't open,
/// find the key that does, among the rotations to that epoch and the access plane's deliveries,
/// and seat it in place of whatever is held. Publishes nothing. Returns the Channels repaired.
/// Runs under the community's follow lock, after a pass's walk had its chance.
pub(crate) async fn repair_channel_keys<T: Transport + ?Sized>(transport: &T, community: &CommunityV2) -> Result<Vec<ChannelId>, String> {
    let lost: Vec<(&ChannelV2, control::SealedChannelMeta)> = community.channels.iter().filter_map(|ch| unopened(community, ch).map(|s| (ch, s))).collect();
    if lost.is_empty() {
        return Ok(Vec::new());
    }
    let trust = Trust::of(community)?;
    let me_hex = trust.me.to_hex();
    let looked = crate::db::current_session().scoped::<Looked, LookedMap>();
    let mut repaired = Vec::new();
    for (ch, seal) in lost {
        let chan = crate::simd::hex::bytes_to_hex_32(&ch.id.0);
        let mark = (ch.id.0, sha2::Sha256::digest(ch.sealed.as_ref().map(|s| s.raw.as_bytes()).unwrap_or_default()).into());
        let recent = looked.lock().unwrap_or_else(|e| e.into_inner()).get(&mark).is_some_and(|t| now_ms() < t.saturating_add(RETRY_MS));
        if recent || !trust.lets_in(&me_hex, &chan) {
            continue;
        }
        let minted = minted_for_me(transport, community, &trust, &ch.id, Epoch(seal.epoch)).await?;
        let mut found = minted.iter().map(|m| m.key).find(|k| key_opens(&seal, &ch.id, k));
        if found.is_none() {
            found = delivered_to_me(transport, community, &trust, &ch.id, Epoch(seal.epoch)).await?.into_iter().find(|k| key_opens(&seal, &ch.id, k));
        }
        let Some(key) = found else {
            crate::log_warn!("[v2:keys {}] channel {} is sealed under epoch {} with a key this device can't find (holds epoch {}, key: {})", &trust.cid_hex[..8], &chan[..8], seal.epoch, ch.epoch.0, ch.key.is_some());
            looked.lock().unwrap_or_else(|e| e.into_inner()).insert(mark, now_ms());
            continue;
        };
        if seat_proven_key(community, ch, seal.epoch, &key)? {
            let mints: std::collections::BTreeSet<&[u8; 32]> = minted.iter().map(|m| &m.key).collect();
            // A warning: info lines are compiled out of release builds.
            crate::log_warn!("[v2:keys {}] channel {} put back on the key its details are sealed with: epoch {} (held epoch {}, key: {}; {} key(s) minted for that epoch)",
                &trust.cid_hex[..8], &chan[..8], seal.epoch, ch.epoch.0, ch.key.is_some(), mints.len()
            );
            repaired.push(ch.id);
            owe_read(community, &ch.id);
            if let Err(e) = recover_past(transport, community, &trust, &ch.id, seal.epoch, key, minted).await {
                crate::log_warn!("[v2:keys {}] reading channel {}'s earlier keys failed: {e}", &trust.cid_hex[..8], &chan[..8]);
            }
        }
    }
    if !repaired.is_empty() {
        if let Some(mut now) = crate::db::community::load_community_v2(community.id())? {
            if unseal_held(&mut now) {
                crate::db::community::save_community_v2(&now)?;
            }
        }
    }
    Ok(repaired)
}

/// [`repair_channel_keys`], then every Channel given a key outside the walk since the last pass,
/// a listed one's earlier keys looked for too: the Channels whose history is now to be read.
pub(crate) async fn channels_to_read<T: Transport + ?Sized>(transport: &T, community: &CommunityV2) -> Result<Vec<ChannelId>, String> {
    let repaired = repair_channel_keys(transport, community).await?;
    let owed = crate::db::current_session().scoped::<Unread, UnreadMap>().lock().unwrap_or_else(|e| e.into_inner()).remove(&community.id().0).unwrap_or_default();
    let owed: Vec<ChannelId> = owed.into_iter().map(ChannelId).collect();
    for ch in owed.iter().filter(|ch| !repaired.contains(ch)).filter_map(|ch| community.channel(ch)) {
        let Some(key) = ch.key else { continue };
        let past = async {
            let trust = Trust::of(community)?;
            let minted = minted_for_me(transport, community, &trust, &ch.id, ch.epoch).await?;
            recover_past(transport, community, &trust, &ch.id, ch.epoch.0, key, minted).await
        };
        if let Err(e) = past.await {
            crate::log_warn!("[v2:keys] reading a listed channel's earlier keys failed: {e}");
        }
    }
    Ok(owed)
}
