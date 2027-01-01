//! NIP-88 polls, as Concord carries them (Armada's CORD.md "Polls"): a kind-1068 rumor whose
//! content is the question and whose `option` tags are the choices, and kind-1018 votes that
//! `e`-reference it with one `response` tag per chosen option. Both ride a Channel's sealed
//! stream, so relays never see either.
//!
//! A Forum post can carry a poll too (a Vector extension): the kind-9 post itself has the poll's
//! tags, its title being the question, and votes name the post. Its text ends in a note for apps
//! that can't show the poll, which `poll_note` repeats so those that can leave it out.
//!
//! The tally matches Armada's: each voter's latest vote counts, undeclared options are dropped,
//! a vote timed after `endsAt` is ignored, and shares are per voter.

use serde::{Deserialize, Serialize};

pub const KIND_POLL: u16 = 1068;
pub const KIND_POLL_VOTE: u16 = 1018;

/// Choices a composer offers, and how long each may be.
pub const MAX_OPTIONS: usize = 8;
pub const MAX_LABEL_CHARS: usize = 100;
/// Votes are bitmasks over option indices, so a received poll keeps its first 32 options.
const MAX_HELD_OPTIONS: usize = 32;

const TAG_OPTION: &str = "option";
const TAG_POLLTYPE: &str = "polltype";
const TAG_ENDS_AT: &str = "endsAt";
const TAG_NOTE: &str = "poll_note";
const TAG_RESPONSE: &str = "response";
const MULTIPLE: &str = "multiplechoice";
const SINGLE: &str = "singlechoice";

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
pub struct PollOption {
    pub id: String,
    pub label: String,
}

/// One vote: `picks` has bit `i` set for `options[i]`.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct PollVote {
    pub id: String,
    /// The voter's npub.
    pub voter: String,
    pub picks: u32,
    /// Milliseconds.
    pub at: u64,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
pub struct Poll {
    pub multi: bool,
    /// Unix seconds after which votes stop counting.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ends_at: Option<u64>,
    pub options: Vec<PollOption>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub votes: Vec<PollVote>,
}

/// What a poll's votes add up to.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PollTally {
    /// Voters per option, in option order.
    pub counts: Vec<u32>,
    pub voters: u32,
    /// The viewer's own picks, when they voted.
    pub mine: Option<u32>,
}

impl PollTally {
    /// `option`'s share of the voters, 0..=100.
    pub fn percent(&self, option: usize) -> u32 {
        match self.voters {
            0 => 0,
            v => ((self.counts.get(option).copied().unwrap_or(0) as u64 * 100 + v as u64 / 2) / v as u64) as u32,
        }
    }
}

impl Poll {
    /// A poll from a rumor's or a stored row's tags, or None when it offers fewer than two options.
    pub fn from_tags<'a, I, T>(tags: I) -> Option<Poll>
    where
        I: IntoIterator<Item = &'a T>,
        T: AsRef<[String]> + ?Sized + 'a,
    {
        let mut poll = Poll::default();
        for tag in tags {
            let t = tag.as_ref();
            match (t.first().map(String::as_str), t.get(1), t.get(2)) {
                (Some(TAG_OPTION), Some(id), Some(label)) if !id.is_empty() && !label.trim().is_empty() => {
                    if poll.options.len() < MAX_HELD_OPTIONS && !poll.options.iter().any(|o| &o.id == id) {
                        poll.options.push(PollOption { id: id.clone(), label: label.trim().to_string() });
                    }
                }
                (Some(TAG_POLLTYPE), Some(kind), _) => poll.multi = kind == MULTIPLE,
                (Some(TAG_ENDS_AT), Some(secs), _) => poll.ends_at = secs.parse().ok(),
                _ => {}
            }
        }
        (poll.options.len() >= 2).then_some(poll)
    }

    /// The tags that describe a poll, the same on the wire and in storage.
    pub fn describe(&self) -> Vec<Vec<String>> {
        let mut tags: Vec<Vec<String>> =
            self.options.iter().map(|o| vec![TAG_OPTION.to_string(), o.id.clone(), o.label.clone()]).collect();
        tags.push(vec![TAG_POLLTYPE.to_string(), if self.multi { MULTIPLE } else { SINGLE }.to_string()]);
        if let Some(end) = self.ends_at {
            tags.push(vec![TAG_ENDS_AT.to_string(), end.to_string()]);
        }
        tags
    }

    /// A new poll's wire tags: its description plus the NIP-31 `alt` text.
    pub fn wire_tags(&self, question: &str) -> Vec<nostr_sdk::prelude::Tag> {
        self.describe()
            .into_iter()
            .chain(std::iter::once(vec!["alt".to_string(), format!("Poll: {question}")]))
            .filter_map(|t| nostr_sdk::prelude::Tag::parse(t).ok())
            .collect()
    }

    /// A Forum post's words and tags with this poll on it: `body`, then `note` for apps that show
    /// only the words.
    pub fn on_post(&self, body: &str, note: &str) -> (String, Vec<nostr_sdk::prelude::Tag>) {
        let content = if body.is_empty() { note.to_string() } else { format!("{body}\n\n{note}") };
        let tags = self
            .describe()
            .into_iter()
            .chain(std::iter::once(vec![TAG_NOTE.to_string(), note.to_string()]))
            .filter_map(|t| nostr_sdk::prelude::Tag::parse(t).ok())
            .collect();
        (content, tags)
    }

    /// A poll to send: trimmed labels, blank ones dropped, at most [`MAX_OPTIONS`], each with a
    /// fresh id. None when fewer than two remain.
    pub fn compose<S: AsRef<str>>(labels: &[S], multi: bool, ends_at: Option<u64>) -> Option<Poll> {
        let options: Vec<PollOption> = labels
            .iter()
            .map(|l| l.as_ref().trim())
            .filter(|l| !l.is_empty())
            .take(MAX_OPTIONS)
            .map(|l| PollOption { id: fresh_option_id(), label: l.chars().take(MAX_LABEL_CHARS).collect() })
            .collect();
        (options.len() >= 2).then_some(Poll { multi, ends_at, options, votes: Vec::new() })
    }

    /// The option ids named by `response` tags, as a bitmask; 0 when none is declared.
    pub fn picks_from_tags<'a, I, T>(&self, tags: I) -> u32
    where
        I: IntoIterator<Item = &'a T>,
        T: AsRef<[String]> + ?Sized + 'a,
    {
        tags.into_iter()
            .filter_map(|t| {
                let t = t.as_ref();
                (t.first().map(String::as_str) == Some(TAG_RESPONSE)).then(|| t.get(1)).flatten()
            })
            .filter_map(|id| self.options.iter().position(|o| &o.id == id))
            .fold(0, |mask, i| mask | (1 << i))
    }

    /// The `response` tags for `picks`.
    pub fn response_tags(&self, picks: u32) -> Vec<Vec<String>> {
        self.options
            .iter()
            .enumerate()
            .filter(|(i, _)| picks & (1 << i) != 0)
            .map(|(_, o)| vec![TAG_RESPONSE.to_string(), o.id.clone()])
            .collect()
    }

    /// Whether voting has closed at `now` (unix seconds).
    pub fn ended(&self, now: u64) -> bool {
        self.ends_at.is_some_and(|end| end < now)
    }

    /// Take a vote in; false when it is a repeat, empty, or cast after the poll closed.
    pub fn add_vote(&mut self, vote: PollVote) -> bool {
        if vote.picks == 0 || self.ends_at.is_some_and(|end| vote.at / 1000 > end) || self.votes.iter().any(|v| v.id == vote.id) {
            return false;
        }
        self.votes.push(vote);
        true
    }

    pub fn has_voted(&self, npub: &str) -> bool {
        self.votes.iter().any(|v| v.voter == npub)
    }

    /// Each voter's latest vote, in the order they first voted. Two at one instant: the lower id,
    /// so every device picks the same one whichever arrived first.
    pub fn ballots(&self) -> Vec<&PollVote> {
        let mut latest: Vec<&PollVote> = Vec::with_capacity(self.votes.len());
        for vote in &self.votes {
            match latest.iter_mut().find(|v| v.voter == vote.voter) {
                Some(held) if held.at > vote.at || (held.at == vote.at && held.id <= vote.id) => {}
                Some(held) => *held = vote,
                None => latest.push(vote),
            }
        }
        latest
    }

    /// Each voter's latest vote, added up. `me` is the viewer's npub.
    pub fn tally(&self, me: Option<&str>) -> PollTally {
        let latest = self.ballots();
        let mut counts = vec![0u32; self.options.len()];
        for vote in &latest {
            for (i, count) in counts.iter_mut().enumerate() {
                if vote.picks & (1 << i) != 0 {
                    *count += 1;
                }
            }
        }
        PollTally {
            counts,
            voters: latest.len() as u32,
            mine: me.and_then(|me| latest.iter().find(|v| v.voter == me)).map(|v| v.picks),
        }
    }
}

/// Six base-36 characters, as Armada mints them.
/// The poll a rumor of `kind` carries: a poll message's own, or a titled post's.
pub fn of_rumor<'a, I>(kind: u16, titled: bool, tags: I) -> Option<Poll>
where
    I: IntoIterator<Item = &'a [String]>,
{
    (kind == KIND_POLL || (titled && kind == crate::stored_event::event_kind::CHAT_MESSAGE)).then(|| Poll::from_tags(tags)).flatten()
}

/// A post's `content` without the note [`Poll::on_post`] ended it with.
pub fn without_note<'a, I, T>(content: &'a str, tags: I) -> &'a str
where
    I: IntoIterator<Item = &'a T>,
    T: AsRef<[String]> + ?Sized + 'a,
{
    tags.into_iter()
        .find_map(|t| {
            let t = t.as_ref();
            (t.first().map(String::as_str) == Some(TAG_NOTE)).then(|| t.get(1)).flatten().filter(|n| !n.is_empty())
        })
        .and_then(|note| content.strip_suffix(note.as_str()))
        .map_or(content, str::trim_end)
}

fn fresh_option_id() -> String {
    use rand::Rng;
    const ALPHABET: &[u8] = b"0123456789abcdefghijklmnopqrstuvwxyz";
    let mut rng = rand::thread_rng();
    (0..6).map(|_| ALPHABET[rng.gen_range(0..ALPHABET.len())] as char).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tags(raw: &[&[&str]]) -> Vec<Vec<String>> {
        raw.iter().map(|t| t.iter().map(|s| s.to_string()).collect()).collect()
    }

    fn lunch() -> Poll {
        Poll::from_tags(&tags(&[&["option", "a1", "Tacos"], &["option", "b2", "Sushi"], &["option", "c3", "Pizza"], &["polltype", "multiplechoice"], &["endsAt", "2000"]])).unwrap()
    }

    fn vote(id: &str, voter: &str, picks: u32, at: u64) -> PollVote {
        PollVote { id: id.into(), voter: voter.into(), picks, at }
    }

    #[test]
    fn armadas_poll_tags_parse() {
        let poll = lunch();
        assert!(poll.multi);
        assert_eq!(poll.ends_at, Some(2000));
        assert_eq!(poll.options.iter().map(|o| o.label.as_str()).collect::<Vec<_>>(), ["Tacos", "Sushi", "Pizza"]);
        assert_eq!(Poll::from_tags(&poll.describe()), Some(poll));
    }

    #[test]
    fn one_option_or_a_repeated_id_is_no_poll() {
        assert!(Poll::from_tags(&tags(&[&["option", "a", "Only"]])).is_none());
        assert!(Poll::from_tags(&tags(&[&["option", "a", "One"], &["option", "a", "Again"]])).is_none());
    }

    #[test]
    fn responses_keep_only_declared_options() {
        let poll = lunch();
        assert_eq!(poll.picks_from_tags(&tags(&[&["e", "x"], &["response", "b2"], &["response", "zz"], &["response", "c3"]])), 0b110);
        assert_eq!(poll.picks_from_tags(&tags(&[&["response", "zz"]])), 0);
        assert_eq!(poll.picks_from_tags(&poll.response_tags(0b101)), 0b101);
    }

    #[test]
    fn the_latest_vote_per_voter_counts() {
        let mut poll = lunch();
        assert!(poll.add_vote(vote("1", "alice", 0b001, 1_000_000)));
        assert!(poll.add_vote(vote("2", "bob", 0b011, 1_100_000)));
        assert!(poll.add_vote(vote("3", "alice", 0b100, 1_200_000)));
        assert!(!poll.add_vote(vote("3", "alice", 0b100, 1_200_000)), "a repeat");
        assert!(!poll.add_vote(vote("4", "carol", 0b001, 2_001_000)), "after endsAt");
        assert!(!poll.add_vote(vote("5", "dave", 0, 1_000_000)), "nothing picked");
        let tally = poll.tally(Some("alice"));
        assert_eq!(tally.counts, vec![1, 1, 1]);
        assert_eq!(tally.voters, 2);
        assert_eq!(tally.mine, Some(0b100));
        assert_eq!(tally.percent(0), 50);
        assert_eq!(poll.tally(Some("erin")).mine, None);
    }

    #[test]
    fn two_votes_at_one_instant_settle_the_same_in_either_order() {
        for (first, second) in [(("a", 0b001), ("b", 0b010)), (("b", 0b010), ("a", 0b001))] {
            let mut poll = lunch();
            assert!(poll.add_vote(vote(first.0, "alice", first.1, 1_000_000)));
            assert!(poll.add_vote(vote(second.0, "alice", second.1, 1_000_000)));
            assert_eq!(poll.tally(None).counts, vec![1, 0, 0]);
        }
    }

    #[test]
    fn compose_trims_caps_and_mints_ids() {
        let long = "x".repeat(150);
        let labels = [" Yes ", "", "No", long.as_str(), "4", "5", "6", "7", "8", "9"];
        let poll = Poll::compose(&labels, false, None).unwrap();
        assert_eq!(poll.options.len(), MAX_OPTIONS);
        assert_eq!(poll.options[0].label, "Yes");
        assert_eq!(poll.options[2].label.chars().count(), MAX_LABEL_CHARS);
        assert!(poll.options.iter().all(|o| o.id.len() == 6));
        assert!(Poll::compose(&["Only", "  "], false, None).is_none());
        let wire = poll.wire_tags("Lunch?");
        assert!(wire.iter().any(|t| t.as_slice() == ["polltype", "singlechoice"]));
        assert!(wire.iter().any(|t| t.as_slice() == ["alt", "Poll: Lunch?"]));
    }

    #[test]
    fn a_note_leaves_only_when_the_text_ends_in_it() {
        let poll = lunch();
        for body in ["", "Pick one", "Two\n\nlines"] {
            let (content, tags) = poll.on_post(body, "Vote in Vector");
            assert!(content.ends_with("Vote in Vector"));
            assert_eq!(without_note(&content, tags.iter().map(|t| t.as_slice())), body);
        }
        let tags = [vec![TAG_NOTE.to_string(), "Vote in Vector".to_string()]];
        assert_eq!(without_note("Vote in Vector, or not", &tags), "Vote in Vector, or not");
        assert_eq!(without_note("Vote", &[vec![TAG_NOTE.to_string(), String::new()]]), "Vote");
    }
}
