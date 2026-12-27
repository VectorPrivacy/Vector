<div align="center">
 <i>It's Nativity Season</i>
 <br><br>
 <img src="https://github.com/user-attachments/assets/e65df4f1-36fb-422a-8500-aca2e8105e9e" alt="Vector Logo">
 <br><br>
 <p>v0.6 Beta Preview 21: the Linux AppImage fix, new themes, Forums in the Game Overlay, and a faster start.</p>
</div>

> [!IMPORTANT]
> **Linux AppImage won't open?** Download the Preview 21 AppImage from this page. The app can't update itself if it can't start.

## New:

- 🌗 **Themes:** six shades from light down to Pitch Black, your own composer colour, follow your device's light or dark mode, and sync your look to your other devices.
- 🎮 **Forums in the Game Overlay:** read, vote, comment and post without leaving your game, and start Threads there on desktop.
- 💾 **Videos:** copy or save them while they're still streaming.
- 📌 **Right where you left off:** Forum posts and Threads open at the first new reply.
- 📦 **Flatpak (Linux):** a new download for systems the AppImage can't run on, such as NixOS, musl distros and older releases. [Its limits](#flatpak-limits) are below.
- 🎨 **Text styling on Android:** select text and tap Style for bold, italics, colours, rainbow and gradients.
- 🕒 **Times:** they show in the message box the way they will look once sent.
- ⬇️ **Updates:** one card takes you from download to restart, with what's new inside it.

## Faster and lighter:

- 🚀 **Startup:** Vector opens sooner on phones and computers.
- 🖼 **Big photos:** they open with less memory and less work.
- ✨ **Smoother drawing:** cheaper shadows, gradients, wallpapers, spoilers, the emoji picker and the Game Overlay.
- 🔐 **Encryption:** it now uses the processor's own instructions on more devices.
- 🌍 **Translation:** High Quality uses much less memory on its first load on phones.

## Fixed:

- 🐧 **Linux AppImage:** it opens on current Arch, Fedora, openSUSE Tumbleweed, Ubuntu 26.04 and Debian 13 again, and no longer needs libfuse2. RHEL 9 and its rebuilds are supported too.
- ⌨️ **Android keyboard:** each field opens the right keyboard, a PIN goes straight to the numbers, and it stays up from one password box to the next and when you return to the app.
- 📨 **Communities:** a message you quit in the middle of sending is no longer lost: it shows as failed, so you can retry it.
- 👀 **Read marks:** Threads and Forum posts count as read only as far as you've actually seen.
- 🖼 **Hyprland:** GIFs no longer turn black, here and on other Linux desktops that draw window borders themselves.
- 📋 **Android copy and paste:** a file copied in Vector now pastes as the file, not as a line of text.
- 🔑 **Android sign-in:** the keyboard stays for the re-entered password, and a tap beside a box types into it.
- 📌 **Pins:** expanding a pinned photo or video shows the picture.
- 💬 **Chats:** a chat that failed to load no longer looks like a chat with no history.
- 📊 **Polls:** counts leave out people who have been banned.
- 🔤 **Urdu, Pashto, Sindhi and Sorani:** they draw in one matching font.
- 🔠 **Mac:** tone marks sit above capital letters instead of inside them.
- 🎬 **Linked videos:** one that can't be fetched now says why.
- 🧵 **Menus:** Threads use the same icon everywhere, and the chat list holds still as Archived Chats comes and goes.
- 🎮 **Game Overlay settings:** the Add Program row is lined up with the rest.

## Flatpak limits:

The Flatpak runs in a sandbox. The Game Overlay works over Steam games and added programs that run through X11/XWayland, after the permission shown in Settings > Game Overlay; native Wayland games aren't seen, and an added program can't be launched from Vector. It doesn't update itself (download the new file), and it keeps its own data, separate from an AppImage or package install. Start at sign-in is offered on GNOME and KDE, and files outside Downloads are reached through the system file picker.

## Requirements:

- Windows, macOS 12 or newer, Linux, or Android 8.0 or later (64-bit and 32-bit phones, Android Go included).
