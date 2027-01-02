### id: machine-drafted, awaiting review by native speakers.

### A community's Audit Log: each entry as a sentence, the details it opens to, and the filter.
### Names in a sentence ($actor, $member, $role, $channel and the like) are shown in bold.

## The filter

audit-family-all = Semua tindakan
audit-family-community = Komunitas
audit-family-roles = Peran
audit-family-members = Anggota
audit-family-channels = Kanal
audit-family-messages = Pesan
audit-family-voice = Suara

## Names standing in for what can't be named

# The actor, when the entry doesn't say who
audit-someone = Seseorang
audit-deleted-role = peran yang dihapus
audit-private-channel = kanal privat
audit-unknown-category = sebuah kategori
# $bit is the number of a permission this version doesn't know.
audit-permission-unknown = Izin { $bit }

## Sentences. $actor is who did it.

# $actor is who did it.
audit-community-create = { $actor } membuat komunitas
# $actor is who did it.
audit-community-update = { $actor } memperbarui komunitas
# $actor is who did it.
audit-roles-activate = { $actor } mengalihkan komunitas ke sistem peran baru
# $actor is who did it, $role is @everyone.
audit-everyone-update = { $actor } mengubah izin peran { $role }
# $actor is who did it, $role the role.
audit-role-create = { $actor } membuat peran { $role }
# $actor is who did it, $role the role.
audit-role-update = { $actor } memperbarui peran { $role }
# $actor is who did it, $role the role.
audit-role-delete = { $actor } menghapus peran { $role }
# $actor is who did it, $member who got the role, $role the role.
audit-member-role-give = { $actor } memberikan peran { $role } kepada { $member }
# $actor is who did it, $role the role, $member who lost it.
audit-member-role-take = { $actor } mencabut peran { $role } dari { $member }
# $actor is who did it, $member whose roles changed.
audit-member-roles-update = { $actor } mengubah peran { $member }
# $actor is who did it, $member who was banned.
audit-member-ban = { $actor } mem-ban { $member }
# $actor is who did it, $member who was unbanned.
audit-member-unban = { $actor } membatalkan ban { $member }
# $actor is who did it.
audit-banlist-update = { $actor } memperbarui daftar ban
# $actor is who did it, $member who was kicked.
audit-member-kick = { $actor } mengeluarkan { $member }
# $actor is who did it, $member who was timed out.
audit-member-timeout = { $actor } memberi timeout kepada { $member }
# $actor is who did it, $member who was timed out, $until the date and time it ends.
audit-member-timeout-until = { $actor } memberi timeout kepada { $member } hingga { $until }
# $actor is who did it, $member whose timeout ended.
audit-member-timeout-remove = { $actor } mencabut timeout untuk { $member }
# $actor is who did it, $nick the nickname.
audit-nick-set-own = { $actor } mengganti nama panggilannya menjadi { $nick }
# $actor is who did it, $member whose nickname it is, $nick the nickname.
audit-nick-set = { $actor } mengganti nama panggilan { $member } menjadi { $nick }
# $actor is who did it.
audit-nick-remove-own = { $actor } menghapus nama panggilannya
# $actor is who did it, $member whose nickname it was.
audit-nick-remove = { $actor } menghapus nama panggilan { $member }
# $actor is who did it, $channel the channel.
audit-channel-create = { $actor } membuat kanal { $channel }
# $actor is who did it, $channel the channel.
audit-channel-create-private = { $actor } membuat kanal privat { $channel }
# $actor is who did it, $channel the channel.
audit-channel-create-voice = { $actor } membuat kanal suara { $channel }
# $actor is who did it, $channel the channel.
audit-channel-create-private-voice = { $actor } membuat kanal suara privat { $channel }
# $actor is who did it, $channel the channel.
audit-channel-update = { $actor } memperbarui { $channel }
# $actor is who did it, $channel the channel.
audit-channel-delete = { $actor } menghapus kanal { $channel }
# $actor is who did it, $category the category.
audit-category-create = { $actor } membuat kategori { $category }
# $actor is who did it, $category the category.
audit-category-update = { $actor } memperbarui kategori { $category }
# $actor is who did it, $category the category.
audit-category-delete = { $actor } menghapus kategori { $category }
# $actor is who did it, $target the role or member, $channel the channel or category.
audit-overwrite-create = { $actor } mengatur izin untuk { $target } di { $channel }
# $actor is who did it, $target the role or member, $channel the channel or category.
audit-overwrite-update = { $actor } mengubah izin untuk { $target } di { $channel }
# $actor is who did it, $target the role or member, $channel the channel or category.
audit-overwrite-delete = { $actor } menghapus izin untuk { $target } di { $channel }
# $actor is who did it, $channel the channel, $category its category.
audit-channel-sync = { $actor } menyinkronkan { $channel } dengan { $category }
# $actor is who did it, $channel the channel.
audit-channel-unsync = { $actor } berhenti menyinkronkan { $channel } dengan kategorinya
# $actor is who did it, $author who wrote the message, $channel where it is.
audit-message-pin = { $actor } menyematkan pesan dari { $author } di { $channel }
# $actor is who did it, $author who wrote the message, $channel where it is.
audit-message-unpin = { $actor } melepas sematan pesan dari { $author } di { $channel }
# $actor is who did it, $channel the channel.
audit-pins-update = { $actor } mengubah pesan tersemat di { $channel }
# $actor is who did it, $author who wrote the message, $channel where it was.
audit-message-delete = { $actor } menghapus pesan dari { $author } di { $channel }
# $actor is who did it, $count how many links.
audit-invite-create = { $count ->
    [1] { $actor } membuat tautan undangan
   *[other] { $actor } membuat { $count } tautan undangan
}
# $actor is who did it, $count how many links.
audit-invite-delete = { $count ->
    [1] { $actor } mencabut tautan undangan
   *[other] { $actor } mencabut { $count } tautan undangan
}
# $actor is who did it.
audit-keys-lockdown = { $actor } mengaktifkan lockdown komunitas dan mengganti kuncinya
# $actor is who did it.
audit-keys-rotate = { $actor } mengganti kunci komunitas
# $actor is who did it, $member who was muted, $channel the call.
audit-voice-mute = { $actor } membisukan { $member } di { $channel }
# $actor is who did it, $member who was unmuted, $channel the call.
audit-voice-unmute = { $actor } batal membisukan { $member } di { $channel }
# $actor is who did it, $member who was deafened, $channel the call.
audit-voice-deafen = { $actor } mematikan suara untuk { $member } di { $channel }
# $actor is who did it, $member who was undeafened, $channel the call.
audit-voice-undeafen = { $actor } menyalakan kembali suara untuk { $member } di { $channel }
# $actor is who did it, $member who was moved, $channel the call they went to.
audit-voice-move = { $actor } memindahkan { $member } ke { $channel }
# $actor is who did it, $member who was disconnected, $channel the call.
audit-voice-disconnect = { $actor } memutus { $member } dari panggilan di { $channel }
# $actor is who did it, for an action this version doesn't know.
audit-unknown = { $actor } melakukan perubahan

## Details, one line each

audit-view-chat = Teks
audit-view-voice = Suara
audit-view-forum = Forum
# A role's colour when it has none
audit-colour-none = tidak ada
# $old is the name before, $new after.
audit-detail-rename = Nama: { $old } → { $new }
# $new is the name given.
audit-detail-name = Nama: { $new }
audit-detail-description = Mengubah deskripsi
audit-detail-description-removed = Menghapus deskripsi
# $topic is the new topic.
audit-detail-topic = Topik: { $topic }
audit-detail-topic-removed = Menghapus topik
audit-detail-icon-added = Menambahkan ikon
audit-detail-icon-removed = Menghapus ikon
audit-detail-icon-changed = Mengubah ikon
audit-detail-banner-added = Menambahkan banner
audit-detail-banner-removed = Menghapus banner
audit-detail-banner-changed = Mengubah banner
# $channel is where new members start.
audit-detail-landing = Kanal pertama anggota baru: { $channel }
audit-detail-landing-default = Kanal pertama anggota baru: kanal bawaan
audit-detail-system-off = Mematikan pesan bergabung dan keluar
# $channel is where the messages go.
audit-detail-system = Pesan bergabung dan keluar dikirim ke { $channel }
audit-detail-system-default = Pesan bergabung dan keluar dikirim ke kanal bawaan
# $relay is the relay's address.
audit-detail-relay-added = Menambahkan relay { $relay }
# $relay is the relay's address.
audit-detail-relay-removed = Menghapus relay { $relay }
# $relay is the relay's address.
audit-detail-voice-relay-added = Menambahkan relay suara { $relay }
# $relay is the relay's address.
audit-detail-voice-relay-removed = Menghapus relay suara { $relay }
# $old and $new are colours, such as #59fcb3.
audit-detail-recolour = Warna: { $old } → { $new }
# $new is a colour, such as #59fcb3.
audit-detail-colour = Warna: { $new }
# A new role's permissions. $list names them, separated by commas.
audit-detail-permissions = Izin: { $list }
# $list names the permissions, separated by commas.
audit-detail-granted = Diberikan: { $list }
# $list names the permissions, separated by commas.
audit-detail-revoked = Dicabut: { $list }
# $list names the permissions, separated by commas.
audit-detail-allowed = Diizinkan: { $list }
# $list names the permissions, separated by commas.
audit-detail-unallowed = Tidak lagi diizinkan: { $list }
# $list names the permissions, separated by commas.
audit-detail-denied = Ditolak: { $list }
# $list names the permissions, separated by commas.
audit-detail-undenied = Tidak lagi ditolak: { $list }
audit-detail-position = Mengubah urutannya di daftar
audit-detail-display = Ditampilkan terpisah di daftar anggota
audit-detail-display-off = Tidak lagi ditampilkan terpisah di daftar anggota
audit-detail-mentionable = Bisa disebut siapa saja
audit-detail-mentionable-off = Tidak lagi bisa disebut semua orang
# $old is the channel's type before, $new after: Text, Voice or Forum.
audit-detail-view = Jenis: { $old } → { $new }
audit-detail-private = Dijadikan privat
# $category is the category it moved to.
audit-detail-moved = Dipindahkan ke { $category }
audit-detail-uncategorised = Dikeluarkan dari kategorinya
# $role is the role given.
audit-detail-role-added = Menambahkan { $role }
# $role is the role taken.
audit-detail-role-removed = Mencabut { $role }
audit-detail-no-roles = Tidak punya peran
# $roles names every role the member holds, separated by commas.
audit-detail-roles = Punya peran { $roles }
# $old is the nickname before, $new after.
audit-detail-renick = Nama panggilan: { $old } → { $new }
# $old is the nickname that was removed.
audit-detail-nick-removed = Sebelumnya { $old }
audit-detail-no-bans = Tidak ada yang di-ban
# $members names everyone banned, separated by commas.
audit-detail-bans = Di-ban: { $members }
audit-detail-partial = Riwayat sebelum ini diringkas saat kunci komunitas diganti, jadi perubahannya tidak diketahui.

## When an entry happened

audit-just-now = Baru saja
# $count is how many minutes ago.
audit-minutes-ago = { $count ->
    [1] Semenit lalu
   *[other] { $count } menit lalu
}
# $time is the time of day.
audit-today-at = Hari ini pukul { $time }
# $time is the time of day.
audit-yesterday-at = Kemarin pukul { $time }
