# Running Vector with Firejail

[Firejail](https://github.com/netblue30/firejail) runs Vector in a sandbox that can see only Vector's
own folders. If something ever went wrong inside Vector or one of its Mini Apps, your SSH keys, browser
data and documents would be out of reach.

This guide is for Vector 0.6 and newer. For routing through Tor or I2P, use Vector's own
[Network setting](#tor-i2p-and-proxychains), not proxychains.

## What you need

| | |
|---|---|
| Vector | the official `.deb` or `.rpm` from [Releases](https://github.com/VectorPrivacy/Vector/releases) (AppImage: see [below](#appimage)) |
| Firejail | `sudo apt install firejail`, `sudo pacman -S firejail` or `sudo dnf install firejail` |
| `xdg-dbus-proxy` | **0.1.6 or newer**: check with `xdg-dbus-proxy --version` |

The `xdg-dbus-proxy` version matters. Debian 13 ships 0.1.6, which works. Ubuntu 24.04 ships 0.1.5,
which breaks Vector's connection to the desktop: no file dialogs and no keyring. Update it before using
this profile there.

## Set it up

Save [`vector.profile`](vector.profile) as `~/.config/firejail/vector.profile`, then:

```bash
mkdir -p ~/.config/firejail
cp vector.profile ~/.config/firejail/
firejail --profile=~/.config/firejail/vector.profile Vector
```

Quit any Vector that is already running first (check the tray). Otherwise the new launch only hands over
to the running one, which is not sandboxed.

For a menu entry, create `~/.local/share/applications/vector-firejail.desktop`:

```ini
[Desktop Entry]
Type=Application
Name=Vector (Firejail)
Exec=firejail --profile=${HOME}/.config/firejail/vector.profile Vector %u
Icon=Vector
Categories=Network;InstantMessaging;
Terminal=false
```

## What Vector can reach

| Path | Access | Holds |
|---|---|---|
| `~/.local/share/io.vectorapp` | read and write | accounts, database, caches, Mini App saves, AI models, Tor state |
| `~/.cache/io.vectorapp` | read and write | small caches |
| `~/Downloads/vector` | read and write | downloaded files |
| `~/.config/user-dirs.dirs`, `~/.Xauthority`, `~/.config/fontconfig`, `~/.local/share/fonts`, `~/.proxychains` | read only | finding Downloads, your display, your fonts |

The rest of your home folder looks empty from inside. The writable folders cannot run programs, system
folders are read only, and USB drives and other mounts are hidden.

If your Downloads folder has another name (`~/Téléchargements`, say), change the three
`Downloads/vector` paths in the profile.

## What behaves differently

- **Sending files:** copy them into `~/Downloads/vector` first. The file dialog runs outside the sandbox
  and will show your whole home folder, but Vector cannot read what you pick elsewhere ("Nothing to
  zip"). To allow a folder, add for example:
  ```
  whitelist ${HOME}/Pictures
  read-only ${HOME}/Pictures
  ```
- **Updates:** install new versions with your package manager, outside the sandbox.
- **Camera:** blocked. Remove `novideo` from the profile to use it in video calls.
- **Not available:** the tray icon, the game overlay over other programs and its shortcuts, and
  start at login.

## The keyring

An account with no PIN or password keeps its key in your login keyring (GNOME Keyring, KWallet,
KeePassXC), so the profile lets Vector talk to it. That also lets the sandbox read your other unlocked
keyring items.

For a tighter sandbox, give **every** account a PIN or password (Settings, then Security), then delete
this line from the profile:

```
dbus-user.talk org.freedesktop.secrets
```

An account still using the keyring will say "Can't Open This Account" without that line. Nothing is
lost: put the line back and it opens.

## Tor, I2P and proxychains

Choose **Tor** or **I2P** under **Network** on the login screen, or in Vector's settings. Tor is built
in, and while it is selected Vector's messages and downloads go through it or not at all. Calls and
multiplayer Mini Apps cannot use Tor: they connect directly only if you accept the prompt asking you to.

On a fresh install, before you have picked a network:

- Versions up to and including 0.6.0-21 check GitHub for updates directly. Later versions wait until
  you have an account.
- If your system is set to a language other than English that Vector is translated into, it downloads
  that translation from GitHub directly.

Do not use proxychains. With `proxy_dns` on, Vector cannot connect at all. With it off, your DNS
lookups go outside the proxy, and so can anything that is not TCP, such as calls.

## AppImage

Keep the AppImage in a folder of its own, here `~/Apps`:

```bash
firejail --ignore=private-bin --whitelist=~/Apps --read-only=~/Apps \
  --profile=~/.config/firejail/vector.profile --appimage ~/Apps/Vector_*.AppImage
```

## Troubleshooting

| You see | Why |
|---|---|
| "Invalid message header read" in the terminal, no file dialog | `xdg-dbus-proxy` is older than 0.1.6 |
| "Can't Open This Account" | the keyring is locked, or the `secrets` line was removed |
| "Nothing to zip" when attaching | the file is outside the sandbox: copy it to `~/Downloads/vector` |
| "Illegal instruction" | usually the processor, not Firejail: x86-64 builds expect AVX2. Check that Vector starts without Firejail |
| no sound | check `/etc/alsa` and `/etc/pulse` are still in the profile's `private-etc` line |

To see what the sandbox is doing:

```bash
firejail --list
firejail --debug --profile=~/.config/firejail/vector.profile Vector 2>&1 | tee firejail-debug.log
```

---

*Last tested December 2026 with Vector 0.6.0-20, Firejail 0.9.72 and `xdg-dbus-proxy` 0.1.6: the `.deb`
and AppImage on Ubuntu 24.04 (x86-64, X11), and Tor on Ubuntu 25.10 (ARM64, Wayland under Sway). GNOME,
KDE and Debian itself were not tested.*
