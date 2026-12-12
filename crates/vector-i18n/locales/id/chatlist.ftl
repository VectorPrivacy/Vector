### id: machine-drafted, awaiting review by native speakers.

### The list of chats, and a chat row's right-click menu.

chats-archived = Chat Diarsipkan

## A chat row's menu

chats-mark-read = Tandai Sudah Dibaca
chats-mark-unread = Tandai Belum Dibaca
# Pins the chat to the top of the list.
chats-pin = Sematkan
chats-unpin = Lepas Semat
chats-archive = Arsipkan
chats-unarchive = Batal Arsip
chats-block = Blokir
chats-mark-all-read = Tandai Semua Sudah Dibaca

## Toasts

chats-unarchived = Arsip Chat Dibatalkan
chats-archived-toast = Chat Diarsipkan
# The first time a chat is archived, saying where archived chats went.
chats-archived-hint = Chat diarsipkan. Tarik atau gulir melewati bagian atas daftar chat untuk menemukannya.

## A chat's preview line: its last message

# A chat with no messages yet: a DM, then a group (its member count when known, else nothing).
chats-preview-start = Mulai percakapan
chats-preview-empty = Belum ada pesan
# $count: how many members the group has.
chats-preview-members = { $count ->
   *[other] { $count } Anggota
}
chats-preview-file = Mengirim file
chats-preview-sending = Mengirim...
chats-preview-payment = Mengirim Pembayaran PIVX
# $kind is a file type's name, like "Picture" or "PDF Document".
chats-preview-sent = Mengirim { $kind }
# Stands in for a community invite link.
chats-preview-invite = Undangan Komunitas
# The last message was yours. $body is the preview, which may hold emoji and mentions.
chats-preview-mine = Kamu: { $body }

## How long ago a chat was active, in its row: short forms

ago-now = Baru saja
# $count is how many minutes.
ago-minutes = { $count }m
# $count is how many hours.
ago-hours = { $count }j
# $count is how many days.
ago-days = { $count }h
# $count is how many weeks.
ago-weeks = { $count }mg
# $count is how many months.
ago-months = { $count }bln
# $count is how many years.
ago-years = { $count }th

## The left column on a wide window

rail-messages = Pesan
rail-new-messages = Pesan Baru
rail-communities = Komunitas
rail-create-community = Buat Komunitas
rail-expand = Perluas bilah samping
rail-collapse-tip = Ciutkan bilah samping
rail-collapse = Ciutkan
rail-set-status = Atur Status
rail-switch-account = Ganti akun

## The chat list's header and tabs

chats-title = Chat
chats-new-tip = Pesan atau Komunitas Baru
chats-new-message = Pesan Baru
chats-new-community = Komunitas Baru
chats-tab-messages = Pesan
chats-tab-requests = Permintaan
chats-requests-empty = Orang baru yang mengirim pesan kepadamu muncul di sini.
chats-get-started = Mulai
chats-get-started-text = Buat chat pribadi pertamamu.

## The empty main pane

welcome-pick = Pilih percakapan untuk memulai
welcome-title = Selamat datang di Vector!
# <link> marks the words that open the public community.
welcome-text = Silakan <link>bergabung dengan komunitas publik</link> untuk mempelajari Vector lebih lanjut, berdiskusi tentang privasi, dan mencari teman baru.
# Screen readers read this for the dot on Vector's taskbar button.
badge-unread = Pesan belum dibaca
