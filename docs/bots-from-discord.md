# Porting a Discord bot to Vector

Vector bots get Discord's message components, interactions, slash commands, context menu
commands, modals and Activities, in Discord's shapes and limits. A bot written against
discord.py or discord.js ports by renaming calls, not by redesigning it. This guide maps one
onto the other and lists the few places Vector differs, all of them for privacy.

The SDK is Rust (`vector_sdk`). The community's vector-py wraps it with a discord.py-style API,
so the same mapping holds there.

Two examples cover most of what follows:
[`buttons_bot`](../crates/vector-sdk/examples/buttons_bot.rs) (a poll, a menu, a static form
with a file upload, autocomplete, a message command, an Activity) and
[`discord_patterns_bot`](../crates/vector-sdk/examples/discord_patterns_bot.rs) (a settings
form, a confirm dialog, a paged list and a role picker).

## Bring your payloads as they are

Discord's JSON works unchanged. A message payload you already build, or one copied from a
Discord bot, becomes Vector components in one call, and goes back the same way:

```rust
use vector_sdk::ui::{Components, Modal};
use vector_sdk::PostOptions;

let payload = serde_json::json!({
    "embeds": [{ "title": "Deploy?", "color": 5793266 }],
    "components": [{ "type": 1, "components": [
        { "type": 2, "style": 3, "label": "Ship it", "custom_id": "deploy:yes" },
        { "type": 2, "style": 4, "label": "Cancel", "custom_id": "deploy:no" }
    ]}]
});
let ui = Components::from_discord_json(&payload)?;
channel.post("", PostOptions::default().ui(ui)).await?;

let form = Modal::from_discord_json(&modal_json)?;   // `to_discord_json()` goes back
```

Set `flags: 32768` (`IS_COMPONENTS_V2`) for a Components V2 layout, as on Discord. On the
wire Vector sends a compact binary form, about a third the size of the JSON.

## The map

### Connecting and receiving

| Discord | Vector |
| --- | --- |
| `discord.Client(intents=…)`, a bot token | `VectorBot::builder().nsec(nsec).build().await?`: the bot is a Nostr key, no token or application id |
| `on_ready` | `BotEvent::Ready { .. }` |
| `on_message(message)` | `BotEvent::Message(msg)`; `msg.text()`, `msg.author()`, `msg.channel()` |
| `on_interaction(interaction)` | `BotEvent::Interaction(ix)` |
| `on_reaction_add`, `on_message_edit`, `on_message_delete` | `BotEvent::Reaction`, `BotEvent::Edit`, `BotEvent::Delete` |
| `on_member_join` / `on_member_remove` | `BotEvent::MemberJoin` / `BotEvent::MemberLeave` |
| `client.run(token)` | `bot.run(\|bot, event\| async move { .. }).await` |

### Sending

| Discord | Vector |
| --- | --- |
| `channel.send(content, embed=…, view=…)` | `channel.post(text, PostOptions::default().embed(e).row([..]))` |
| `message.reply(…)` | `msg.reply(text)`, or `PostOptions::default().reply_to(id)` |
| `message.edit(content=…, view=…)` | `channel.update(id, text, Some(&ui))`: in place, no "(edited)" mark |
| `View(timeout=None)` with persistent `custom_id`s | Every component is persistent: its `custom_id` routes the click, whenever it comes |
| `flags=IS_COMPONENTS_V2` | `Components::new().push(component)` |

### Building components

| Discord | Vector (`vector_sdk::ui`) |
| --- | --- |
| `Embed(title=…, description=…, color=…)` | `Embed::new().title(..).description(..).color(0x5865F2)` |
| `.add_field`, `.set_footer`, `.set_author`, `.set_image`, `.set_thumbnail`, `timestamp` | `.field(name, value, inline)`, `.footer(..)`, `.author(..)`, `.image(url)`, `.thumbnail(url)`, `.timestamp(ms)` |
| Action row | `Component::row([..])` or `Components::new().row([..])` |
| Button, styles Primary, Secondary, Success, Danger | `Button::primary(id, label)`, `::secondary`, `::success`, `::danger` |
| Link button | `Button::link(url, label)` |
| `emoji=`, `disabled=` | `.emoji(Emoji::unicode("🎉"))`, `.disabled(true)` |
| String select | `StringSelect::new(id).option(label, value).range(min, max).placeholder(..)` |
| User, Role, Mentionable, Channel selects | `EntitySelect::users(id)`, `::roles`, `::mentionables`, `::channels` |
| Section, Text Display, Thumbnail | `Component::section([texts], accessory)`, `Component::text(md)`, `Component::thumbnail(url)` |
| Media Gallery, Separator, Container | `Component::gallery(urls)`, `Component::separator(divider, spacing)`, `Component::container([..], accent)` |
| Thumbnail `size` | `Component::thumbnail_sized(url, ThumbnailSize::Small)` |
| Overflow menu (needs Components V2) | `Component::overflow([MenuGroup::new([MenuItem::new(id, label), MenuItem::danger(id, label), MenuItem::link(url, label)])])`; a click arrives like a button's |
| Collapsible | `Component::collapsible([CollapsibleItem::new(label, [..]).description(..).expanded(true)])` |

A user select answers with hex public keys, a role select with Role ids, a channel select with
Channel ids, in `ix.values()`.

### Modals

| Discord | Vector |
| --- | --- |
| `Modal(title=…, custom_id=…)` | `Modal::new(custom_id, title)` |
| Label + Text Input (short, paragraph) | `.input(label, TextInput::short(id))`, `TextInput::paragraph(id)`; `.length(min, max)`, `.value(prefill)`, `.optional()` |
| Label + String Select | `.input(label, StringSelect::new(id)..)` |
| Radio Group | `.input(label, Component::radio(id, [ChoiceOption::new(label, value)], required))` |
| Checkbox Group | `.input(label, Component::checkboxes(id, options, min, max))` |
| Checkbox | `.input(label, Component::checkbox(id, default))` |
| File Upload | `.input(label, Component::file_upload(id, min, max, &[".pdf", "image/*"]))` |
| Color Picker | `.input(label, Component::color_picker(id, Some(0x5865F2), required))`; read with `ix.color(id)` |
| Text Display in a modal | `.text(markdown)` |
| Submitted values | `ix.text(id)`, `ix.picked(id)`, `ix.checked(id)`, `ix.files(id)` |

Prefill a choice with `ChoiceOption::new(..).selected(true)`. Files arrive as `FileRef`s; fetch
one with `bot.download_file(&file)`.

### Answering an interaction

| Discord response type | Vector |
| --- | --- |
| `CHANNEL_MESSAGE_WITH_SOURCE` (4) | `ix.reply(text, opts)`: a public message, as a reply to the component's message |
| the same with `EPHEMERAL` | `ix.ephemeral(text, Some(ui))`: only the member sees it |
| `DEFERRED_CHANNEL_MESSAGE_WITH_SOURCE` (5) | `ix.defer()` on a command |
| `DEFERRED_UPDATE_MESSAGE` (6) | `ix.defer()` on a component |
| `UPDATE_MESSAGE` (7) | `ix.update(text, Some(ui))`; on an ephemeral message, only the member sees the change |
| `APPLICATION_COMMAND_AUTOCOMPLETE_RESULT` (8) | `ix.autocomplete([(name, value)])`, or `.autocomplete(arg, ..)` on the command |
| `MODAL` (9) | `ix.modal(form)` |
| `LAUNCH_ACTIVITY` (12) | `ix.launch_activity()` |
| an error reply | `ix.fail(Some("why"))`: the click fails, and the member sees why |
| `interaction.followup.send(.., ephemeral=True)` | `ix.follow_up(text, ui)`: another message only the member sees |
| a public follow-up | `channel.post(text, opts)` |

What the interaction carries: `ix.custom_id()`, `ix.values()`, `ix.user()` (npub),
`ix.message()` (the message, as it is now), `ix.channel()`, `ix.community_id()`,
`ix.kind()`.

Unanswered for 2 seconds, an interaction is deferred for you; dropped without an answer, it
fails at once instead of leaving the member waiting.

### Commands

| Discord | Vector |
| --- | --- |
| `@app_commands.command` / `SlashCommandBuilder` | `bot.command(name, description).run(\|ctx\| ..)` |
| Options: string, integer, number, boolean, user | `.string(..)`, `.int(..)`, `.number(..)`, `.flag(..)`, `.user(..)`; read with `ctx.str/int/number/flag(name)` |
| Option choices | `.choice(name, description, ["a", "b"], required)` |
| `autocomplete=True` | `.autocomplete(arg, \|ctx\| async move { vec![(name, value)] })`; `ctx.typed`, `ctx.str(other_arg)` |
| `ephemeral=True` on every reply | `.ephemeral()` on the command: nobody else sees it run or its answer |
| Subcommands and subcommand groups | `bot.command("mod ban", ..)`, `bot.command("mod roles add", ..)`; describe the parents with `bot.command_group(path, description, permissions)` |
| Attachment option | `.attachment(name, description, required)`, narrowed with `.file_types(name, &[".txt", "image/*"])`; read with `ctx.attachment(name)` |
| `default_member_permissions` | `.default_member_permissions(Permissions::BAN)`, or the third argument of `command_group` for everything under it |
| Context menu, User | `bot.user_command(name, \|ix\| ..)`; `ix.target_user()` |
| Context menu, Message | `bot.message_command(name, \|ix\| ..)`; `ix.message()` |
| A button that opens a modal | `ix.modal(form)`, or `bot.static_modal(button_id, form)` to open it with no round trip |
| Activity (Embedded App) | `bot.activity("https://…/game.xdc")` + `ix.launch_activity()` |

In a private command, `ctx.interaction()` is the interaction: answer it with components or a
form. A public command arrives as the message `/name args` in the chat, so any client can run
it; `ctx.reply(..)` answers either kind. On a private run you can call it again: each further
reply reaches the member as a follow-up.

A command with subcommands only holds them, so it takes no options and no handler of its own.
Attaching a file turns the command private, since the file is for your bot alone: fetch it with
`bot.download_file(file)`.

Permissions are Vector's own [`Permissions`](../crates/vector-core/src/community/roles.rs) bits
(`vector_sdk::vector_core::community::roles::Permissions`). Vector hides a command from members
who lack them, and the SDK refuses them if they type it anyway. A member needs every bit asked
along the path. A DM asks for none, and there's no per-server override as on Discord.

## Four patterns, side by side

### A confirm dialog

```python
# discord.py
class Confirm(discord.ui.View):
    @discord.ui.button(label="Wipe them", style=discord.ButtonStyle.danger)
    async def yes(self, interaction, button):
        wipe(interaction.user.id)
        await interaction.response.edit_message(content="Forgotten.", view=None)

@tree.command()
async def forget(interaction):
    await interaction.response.send_message("Wipe your settings?", view=Confirm(), ephemeral=True)
```

```rust
// Vector
bot.command("forget", "Wipe your settings").ephemeral().run(|ctx| async move {
    let ask = Components::new().row([Button::danger("forget:yes", "Wipe them").into()]);
    if let Some(ix) = ctx.interaction() {
        let _ = ix.ephemeral("Wipe your settings?", Some(ask)).await;
    }
});
// in bot.run, on BotEvent::Interaction(ix):
"forget:yes" => { wipe(&ix.user()); ix.update("Forgotten.", None).await }
```

### A paged list

Put the page in the `custom_id` (`list:3`) and the bot keeps no state: a page still turns
after a restart.

```rust
"list:0" | "list:1" | .. => ix.update("", Some(page(n))).await
```

See `page()` in `discord_patterns_bot`: an embed with the page's lines and Back / Next buttons,
disabled at either end.

### A role picker

```rust
let mut menu = StringSelect::new("roles:pick").range(0, roles.len() as u8);
for r in &roles {
    menu = menu.push(SelectOption::new(r.name.clone(), r.role_id.clone()).selected(held(r)));
}
ix.ephemeral("Pick the Roles you want:", Some(Components::new().row([menu.into()]))).await?;
// on "roles:pick": add what was picked, remove what wasn't
let member = bot.community(ix.community_id().unwrap()).member(ix.user());
member.add_role(&role).await?;
```

The bot needs Manage Roles and a rank above each Role, as on Discord.

### A settings form

```rust
Modal::new("settings:form", "Settings")
    .input("Theme", Component::radio("theme", [ChoiceOption::new("Dark", "dark"), ChoiceOption::new("Light", "light")], true))
    .input("Ping me for", Component::checkboxes("pings", options, 0, 3))
    .input("Show tips", Component::checkbox("tips", true))
    .input("What should I call you?", TextInput::short("nickname").optional())
// on "settings:form":
let theme = ix.picked("theme"); let pings = ix.picked("pings");
let tips = ix.checked("tips"); let nickname = ix.text("nickname");
```

## Where Vector differs

Everything here follows from one rule: nothing about a member's clicks leaves the member and
the bot.

- **No gateway, token or webhook.** The bot is a key. An interaction reaches it encrypted,
  addressed to it alone, and is never stored on a relay. There is no interaction token: answer
  through `ix`.
- **No Premium buttons.**
- **Follow-ups are private.** Discord's follow-up webhook has no twin, so post public ones with
  `channel.post`. For slow work, `ix.defer()` first: the member then waits up to 15 minutes.
  After a reply, an update or a private answer, Vector keeps listening for `ix.follow_up` for up
  to 15 minutes, on the member's 8 newest interactions. A form or an Activity launch takes none.
- **An offline bot misses the click.** Nothing is queued for later. The member sees the click
  fail. A form registered with `bot.static_modal` still opens, since it lives in the manifest;
  its answers need the bot back.
- **Ephemeral means ephemeral.** An ephemeral answer is never stored, by anyone. It goes when
  the member closes the chat. The bot remembers its ephemeral messages and forms for 15
  minutes, so clicks on them still check out.
- **Edits are silent and leave no history.** `ix.update` and `channel.update` replace the
  message with no "(edited)" mark, and only the newest version is kept.
- **Images don't reveal the member.** An embed's or component's images load through the
  member's media proxy when they use one, and otherwise wait for a tap.
- **No fallback text.** A client that doesn't draw components shows the message text alone. If
  a message must read there, say it in the text too.
- **Checks are done for you.** Before your handler runs, the SDK checks that the component
  exists and is enabled, that the values are ones it offers, that a form's answers fit the
  form, that the member isn't banned, that the click isn't a replay and is under 5 minutes old,
  and that the member is under 5 interactions per 5 seconds (20 suggestions per 5 seconds).
- **Files in forms stay private.** The member's client encrypts each file and uploads it to
  their own Blossom servers; only your bot gets the key. Up to 10 files, 25 MB each.
- **Command scope.** There are no guild and global commands: a bot has one manifest, wherever
  it's used. Context menu commands take no `default_member_permissions` in the SDK; check in the
  handler with `bot.community(id).member(npub).permissions()`.

## Limits

The same as Discord's: 5 rows of up to 5 buttons, 25 select options, a 100-character
`custom_id`, 80-character button labels, 10 embeds of up to 6,000 characters, 25 embed fields,
40 components in a Components V2 layout with 4,000 characters of text, 5 top-level modal
components. A manifest takes up to 64 commands of up to 8 arguments, 25 subcommands or groups
under a command, 25 static forms, 15 user and 15 message commands, and one Activity.
