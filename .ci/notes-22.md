<div align="center">
 <i>It's Nativity Season</i>
 <br><br>
 <img src="https://github.com/user-attachments/assets/e65df4f1-36fb-422a-8500-aca2e8105e9e" alt="Vector Logo">
 <br><br>
 <p>v0.6 Beta Preview 22: controller support, graphics-card video in calls, sturdier signer logins, and faster PIN unlock.</p>
</div>

> [!IMPORTANT]
> **Community owners:** turning off View Channel for @everyone now makes that channel private. Channels already set up this way are converted when you or a channel manager next syncs. A role (Admins included) keeps access only if View Channel is allowed on the category or channel itself.

## New:

- 🎮 **Controllers:** browse Vector with a gamepad, bind its buttons to actions (with a 3D controller that moves with yours) and open the Game Overlay from it.
- 🎥 **Video on your graphics hardware:** calls, Voice Channel video, screen shares and Linux overlay recordings now use it for less processor use, falling back to software when they need to.
- ⌨️ **Typing and recording:** see when someone is recording a voice message or uploading, or write your own indicator. Each has its own switch, and Status and Activity Indicators now have separate Settings sections.
- 📱 **On their phone:** people only on a phone wear a phone instead of the status dot.
- 🖼 **Channel descriptions:** click one to read it all, links included.
- 📌 **Phones:** open a channel's pins, and hold a message in the Game Overlay for its actions.
- 🔎 **Search:** pictures and videos preview in results from chats you haven't opened.
- ✍️ **Composer settings:** try your changes in a real message box right there.
- 😀 **Emoji:** the newest set, Emoji 18, shows properly.
- 🎚 **Stream quality:** one sheet for Voice Channels and 1:1 calls sets how your screen and camera are sent, with Sharp text or Smooth motion for screens, and remembers your choice. It replaces the frame rate dropdown, and screen shares through a relay are held at 1.5 Mbps to keep voices clear.

## Faster and lighter:

- 🔓 **PIN unlock:** about 1.4 to 1.9 times faster to derive your key on desktop, with the same security settings.
- 📱 **Android:** 120 Hz screens are used, a slow frame no longer drops the next one, and the first GIF no longer freezes the chat.
- 😀 **Emoji picker:** it opens more smoothly.
- ✂️ **GIF and APNG cropping:** several times faster, with better colour.
- 🎵 **Music tags and 3D models:** read by smaller, faster code of our own.
- 🔇 **Silent calls:** they upload far less.

## Fixed:

- 🔑 **Signer logins** (remote signer, Android signer app, browser extension): they cope with slow or absent signers, keep messages they couldn't open and try again, stop asking for things you didn't start, and take one "no" for an answer.
- 🖥 **Screen sharing:** a busy screen now reaches the viewer and stays there.
- 🎮 **Game Overlay:** a shared screen is no longer oversized.
- ⌨️ **Channel settings:** Esc closes the menu.
- 🕒 **Clock:** times follow your system's 12 or 24-hour setting.
- 🎥 **Calls with Vector hidden:** video now starts, and the camera no longer stays on after the call.
- 📱 **Touch:** Hold to log out and picture cropping respond to fingers, an extra tap after your PIN no longer opens the website, and a long npub fits the unlock screen.
- 🔠 **Android keyboard:** message and name boxes capitalise sentences, suggest and autocorrect again.
- 📎 **Dropped files:** Vector comes to the front, so Enter sends them instead of opening them.
- 🌗 **Themes:** colours are easier to read in every shade, especially Light.
- ✅ **Mark All as Read:** it covers Community channels too.
- 🎲 **Game invites:** ones that have sat idle for a day leave the chat.
- 🏘 **Communities:** you're not dropped into a channel you can't see, an empty channel list says why, and short channels load older messages.
- 🖼 **Images:** select text with a shorter hold, pan with a drag, and the cursor shows which you'll get.
- ⚫ **Animations and video:** no more stale border around them.
- 📱 **Phones:** long names stay clear of header buttons, and holding Backspace keeps deleting.
- 🎮 **Steam Deck Game Mode:** the interface is a sensible size.
- ⬇️ **Updates:** the banner responds to clicks.
- 🌍 **Languages:** every pack is up to date, and Kazakh and Mongolian are recognised.

## Flatpak limits:

The Flatpak runs in a sandbox. The Game Overlay works over Steam games and added programs that run through X11/XWayland, after the permission shown in Settings > Game Overlay; native Wayland games aren't seen, and an added program can't be launched from Vector. It doesn't update itself (download the new file), and it keeps its own data, separate from an AppImage or package install. Start at sign-in is offered on GNOME and KDE, and files outside Downloads are reached through the system file picker.

## Requirements:

- Windows, macOS 12 or newer, Linux, or Android 8.0 or later (64-bit and 32-bit phones, Android Go included).
