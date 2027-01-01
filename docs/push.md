# Push notifications

How a closed phone or browser rings. Code: `crates/vector-push` (what travels),
`crates/vector-pusher` (the server), `vector_core::push` (DMs) and `vector_core::community::bells`
(Communities). The pusher reads neither messages nor names.

## Direct messages

A device hands each contact a ticket: its push address sealed to the pusher, and a key to encrypt a
notice with. A contact's app wakes it by sending both in one event. The pusher keeps nothing but
which tickets are on hold.

## Communities

Nobody can hold a ticket for each of 5,000 members, so here phones register with the pusher and it
decides who rings. A message costs its sender one 8.7 KB request, whatever the Community's size.

**Lines.** A Community, each private Channel and each restricted Channel's posts is a line, read
with keys derived from the secret its readers share. A line's *address* is
`H(register key, ring key, H(mover, moderators by rank), @everyone key)`.

**Registering.** A phone sends its settings and push address sealed under the line's `lock` key,
signed by the line's register key (which proves it is a member) and by its account's *bell key*,
blinded per line. The npub signs its bell key once, in an event that is never published.

**Ringing.** The request carries the `lock` key, so the pusher can open registrations while it
handles the message; whom the message names, as hashes only the line's readers can make; and the
words, sealed under a key it never gets. Settings are judged by `vector_push::rules`, the same code
the open app uses. Its author's bell key signs the words, and the phone checks that before it shows
a name.

**Moderating.** A ban or a new moderator changes the address. The one moderator an address names
links it to the one before, so closed phones come along; where the secret changed too, the new body
key is wrapped to each phone that stays. Bans count while the moderator who made them is listed.
A ban in a public Community changes no key, so somebody banned can still ring there with an app
that ignores it. Every phone checks for itself before it shows a push: an author who is banned,
timed out or blocked, or a Channel it can't see, stays silent (a browser, which must show something,
says only "New message").
Demoting somebody undoes their links, and the next moderator makes them again.

**Who moderates** is one Control Plane entry, a Vector extension:

| | |
| --- | --- |
| `vsk` | `19` |
| `eid` | `HKDF(community_id, "vector/bells", community_id)` |
| Written by | anyone with Ban Members or Manage Channels |
| Content | `{"v":1,"b":<base64url postcard>}`: each moderator's card (npub, bell key, signature), who is listed by rank, who fills each line, the @everyone key (open, or wrapped to its holders) with its maker's signature, and up to 3 earlier authorities for 14 days |

Clients that don't know it carry it like any other entry. A Community whose moderators all run such
clients has an unset authority: phones register and ring, and lapse at the next ban until reopened.

**In use.** While Vector is in use at a computer, it asks the pusher every 8 minutes to hold the
account's phones to mentions. Only accounts that have a phone registered send it.

**Bursts.** Each phone takes a burst of ordinary pushes, then a few a minute that say how many more
they stand for. Mentions have a line of their own and never wait behind them.

## What the pusher could learn

| | |
| --- | --- |
| Running as written | Nothing it keeps: settings and push addresses are open only while a message is handled. What it keeps to save signing, a phone's header for its push service, is sealed under that phone's own key |
| Its disk, stolen | Without the key file, nothing. With it, how many phones, moderators and bans each unnamed line has, and registration times close enough to suggest which are one phone's |
| Disk, key file and a member's keys | Which npub in that member's Communities has which push address |
| Hacked and logging, or a curious operator | Which anonymous phones ring together, and the same phone across Communities; with a member's keys, the row above |

Whoever floods it with made-up Communities pushes out their own first: it keeps to a memory budget,
drops from what came in the last day or the newer half of all there is, whichever reaches further back
(most plentiful kind first, then by lot), and serves whoever has asked least.

## Known limits

- A sender's app remembers for 10 minutes that nobody on a line wants every message, so somebody
  who just chose All Messages may miss ordinary ones that long. Mentions always go.
- A public Channel made private rings a closed phone again only once Vector has been opened.
- `@here` doesn't ring closed phones.
- Pushes being held back for pacing are only in memory, so a restart of the pusher drops them.
- Apple, Google, Mozilla and Windows have room of their own on the way out, and so does any other
  push service once it has taken 200 pushes. A smaller one shares with whatever strangers make up,
  so a flood of those slows it down.
- A moderator can unsettle a Community's push until somebody above them takes the Role away.

The pusher never sees a message, a sender's npub, a Community's name or id, or who asked.
