# Firejail profile for Vector (the native client, 0.6 and newer)
# https://github.com/VectorPrivacy/Vector/blob/master/docs/security/firejail-proxychains.md
#
# Usage, with the official .deb or .rpm installed:
#   firejail --profile=~/.config/firejail/vector.profile Vector
#
# The D-Bus filter needs xdg-dbus-proxy 0.1.6 or newer: see the guide.

# ~/.local/share/io.vectorapp   accounts, database, caches, AI models
mkdir ${HOME}/.local/share/io.vectorapp
noblacklist ${HOME}/.local/share/io.vectorapp
whitelist ${HOME}/.local/share/io.vectorapp
noexec ${HOME}/.local/share/io.vectorapp

mkdir ${HOME}/.cache/io.vectorapp
noblacklist ${HOME}/.cache/io.vectorapp
whitelist ${HOME}/.cache/io.vectorapp
noexec ${HOME}/.cache/io.vectorapp

# Downloaded files, and the place to put files you want to send.
mkdir ${HOME}/Downloads/vector
noblacklist ${HOME}/Downloads/vector
whitelist ${HOME}/Downloads/vector
noexec ${HOME}/Downloads/vector

# Read-only: where Downloads is, the X11 cookie, your fonts, the proxychains config.
whitelist ${HOME}/.config/user-dirs.dirs
read-only ${HOME}/.config/user-dirs.dirs
whitelist ${HOME}/.Xauthority
read-only ${HOME}/.Xauthority
whitelist ${HOME}/.config/fontconfig
read-only ${HOME}/.config/fontconfig
whitelist ${HOME}/.local/share/fonts
read-only ${HOME}/.local/share/fonts
noblacklist ${HOME}/.proxychains
whitelist ${HOME}/.proxychains
read-only ${HOME}/.proxychains

include disable-common.inc
include disable-programs.inc

blacklist /etc/shadow
blacklist /etc/gshadow

# Hardening
caps.drop all
netfilter
nodvd
nogroups
nonewprivs
noroot
notv
nou2f
# Blocks cameras: remove to use yours in video calls.
novideo
protocol unix,inet,inet6
seccomp
seccomp.block-secondary
disable-mnt
private-tmp
# Only Vector itself. Remove for the AppImage, which starts through shell scripts.
private-bin Vector
private-etc alsa,alternatives,asound.conf,ca-certificates,crypto-policies,drirc,fonts,gai.conf,glvnd,group,gtk-3.0,host.conf,hosts,ld.so.cache,ld.so.conf,ld.so.conf.d,localtime,mime.types,nsswitch.conf,nvidia,os-release,passwd,pipewire,pki,pulse,resolv.conf,services,ssl,vulkan,X11

read-only /usr
read-only /opt
read-only /boot
read-only /var

rlimit-nofile 4096

machine-id
hostname vector-sandbox

rmenv SSH_AUTH_SOCK
rmenv SSH_AGENT_PID
rmenv GPG_AGENT_INFO
rmenv GNOME_KEYRING_CONTROL

# Built-in Tor refuses to start otherwise: inside the sandbox /home looks like it belongs to
# "nobody", which fails its ownership check. Vector keeps its own folder private either way.
env ARTI_FS_DISABLE_PERMISSION_CHECKS=true

# D-Bus: only the services Vector calls.
dbus-system none
dbus-user filter
dbus-user.own io.vectorapp.SingleInstance
# File dialogs, opening links in your browser, screen sharing.
dbus-user.talk org.freedesktop.portal.Desktop
dbus-user.talk org.freedesktop.Notifications
# The login keyring holds the key of an account with no PIN or password. This lets the sandbox
# read any unlocked keyring item: remove it ONLY if every account has a PIN or password.
dbus-user.talk org.freedesktop.secrets
dbus-user.talk org.kde.StatusNotifierWatcher
