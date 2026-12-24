# Mini Apps (WebXDC) for Vector

Mini Apps are web apps shared and run inside Vector chats. They follow the [WebXDC specification](https://webxdc.org/), so WebXDC apps run in Vector as they are.

A Mini App is a `.xdc` file: a ZIP with `index.html` at its root, an optional `manifest.toml`, and any other assets. Share it in a DM or Community channel like any file; everyone with it open at the same time plays together.

## Where Mini Apps run

The same package runs, with every API below, in Vector on desktop (macOS, Windows, Linux), on
Android and in [Vector Web](https://web.vectorapp.io).

| | Desktop | Android | Vector Web |
| --- | --- | --- | --- |
| Window | Its own window, as many as you like | Full screen, one at a time; Back closes it | A movable window over the chat, as many as you like |
| `cross_origin_isolated` apps | Yes | Not yet | Desktop Chromium only |

## Creating a Mini App

### manifest.toml

```toml
name = "My Mini App"
id = "my-mini-app"
description = "A simple example Mini App"
version = "1.0.0"
icon = "icon.png"
source_code_url = "https://github.com/me/my-mini-app"
```

| Key | Meaning |
| --- | --- |
| `name` | App card and window title |
| `id` | Stable across versions; bots recognise your app by it |
| `description` | App card |
| `version` | Your app's version |
| `icon` | An image in the package, for the app card |
| `source_code_url` | Where people can read your code |
| `cross_origin_isolated` | `true` for `SharedArrayBuffer` and threaded WASM ([where it runs](#where-mini-apps-run)) |
| `secure_context` | `true` for APIs that need a secure context, such as WebGPU, on Windows too |

### A first app

A wave everyone with the app open sees, live:

```html
<!DOCTYPE html>
<html>
<head>
    <meta charset="utf-8">
    <meta name="viewport" content="width=device-width, initial-scale=1">
    <title>Wave</title>
    <script src="webxdc.js"></script>
</head>
<body>
    <button id="wave">👋 Wave</button>
    <ul id="log"></ul>
    <script>
        const enc = new TextEncoder();
        const dec = new TextDecoder();
        const channel = webxdc.joinRealtimeChannel();

        channel.setListener((bytes) => {
            const msg = JSON.parse(dec.decode(bytes));
            const li = document.createElement('li');
            li.textContent = `${msg.name} waved`;
            document.getElementById('log').append(li);
        });

        document.getElementById('wave').onclick = () => {
            channel.send(enc.encode(JSON.stringify({ t: 'wave', name: webxdc.selfName })));
        };
    </script>
</body>
</html>
```

## APIs

| API | Object | What it is |
| --- | --- | --- |
| [The webxdc API](#the-webxdc-api) | `window.webxdc` | The [WebXDC spec](https://webxdc.org/docs/spec/) |
| [Vector APIs](vector-api.md) | `window.vector` | Rich game status and Join from a profile |

## The webxdc API

Include `<script src="webxdc.js"></script>`; Vector serves it to every app.

### Properties

- `webxdc.selfAddr`: the current user's address (their npub)
- `webxdc.selfName`: the current user's display name

### `webxdc.joinRealtimeChannel()`

Joins the channel shared by everyone with this copy of the app open.

| Method | What it does |
| --- | --- |
| `channel.send(bytes)` | Send a `Uint8Array` (up to 128,000 bytes) to everyone else on the channel |
| `channel.setListener(fn)` | `fn(bytes)` runs for every message someone else sends |
| `channel.leave()` | Stop sending and receiving |

You don't receive your own messages back.

### `webxdc.sendUpdate` and `webxdc.setUpdateListener`

Stored state that reaches everyone in the chat, including people who open the app later.

- `webxdc.sendUpdateMaxSize`: the largest update guaranteed to send. Larger ones send if they fit one event.
- `webxdc.sendUpdateInterval`: 1000 ms.
- Played solo from the App Store, updates stay on the device.

The rest of the spec (`sendToChat`, `importFiles`, `isBroadcast`, and an update's `info`, `summary`, `document` and `notify`) works as written.

## Multiplayer

The realtime channel is live and unstored: messages reach only who has the app open now, and can be lost. Players on a channel can see each other's IP address; with Tor on, Vector asks first.

1. **Greet on arrival.** Send `hello` on start, and answer every `hello` with your state.
2. **Send whole state**, not changes, so a lost message heals with the next one.
3. **Tag your messages**: JSON with a type field (`{"t":"move", …}`).

The clicker example does all three. For per-device storage, each app has its own `localStorage` and `IndexedDB`.

## Bots

Bots join your app's channel to play, referee or host it. They're written with the [Vector SDK](../../crates/vector-sdk): see [Add a bot to your Mini App](../../crates/vector-sdk/guides/bot-for-your-mini-app.md). Give your app a manifest `id` and follow the habits above.

## Security

- **No network**: no HTTP, WebRTC or other connections of their own. The realtime channel is the only way out.
- **No geolocation.**
- **No camera or microphone** unless the user grants it.
- **Strict CSP**: nothing loads from outside the package.

## Building a .xdc File

```bash
cd my-app
zip -r ../my-app.xdc *
```

## Testing

Send the `.xdc` in a chat and open it. For multiplayer, open the same message from a second account on another device or in [Vector Web](https://web.vectorapp.io).

## Examples

`examples/build.sh` packs the local examples.

- [`examples/clicker`](examples/clicker): multiplayer clicker with a live scoreboard.
- [`examples/dice-race`](examples/dice-race): rich profile status and Join, with the [Vector APIs](vector-api.md).
- [`xdc_counter`](../../crates/vector-sdk/examples/xdc_counter) and [`xdc_tictactoe_2d`](../../crates/vector-sdk/examples/xdc_tictactoe_2d): apps served by a bot, with its code.
- [WebXDC apps](https://webxdc.org/apps/): the WebXDC app collection.
