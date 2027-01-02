### ms: machine-drafted, awaiting review by native speakers.

audit-family-all = Semua tindakan
audit-family-community = Komuniti
audit-family-roles = Peranan
audit-family-members = Ahli
audit-family-channels = Saluran
audit-family-messages = Mesej
audit-family-voice = Suara

audit-someone = Seseorang
audit-deleted-role = peranan yang dipadam
audit-private-channel = saluran persendirian
audit-unknown-category = satu kategori
audit-permission-unknown = Kebenaran { $bit }

audit-community-create = { $actor } mencipta komuniti
audit-community-update = { $actor } mengemas kini komuniti
audit-roles-activate = { $actor } menukar komuniti kepada peranan barunya
audit-everyone-update = { $actor } mengubah apa yang boleh dilakukan oleh { $role }
audit-role-create = { $actor } mencipta peranan { $role }
audit-role-update = { $actor } mengemas kini peranan { $role }
audit-role-delete = { $actor } memadam peranan { $role }
audit-member-role-give = { $actor } memberi { $member } peranan { $role }
audit-member-role-take = { $actor } mengambil { $role } daripada { $member }
audit-member-roles-update = { $actor } mengubah peranan { $member }
audit-member-ban = { $actor } melarang { $member }
audit-member-unban = { $actor } membatalkan larangan { $member }
audit-banlist-update = { $actor } mengemas kini senarai larangan
audit-member-kick = { $actor } menendang { $member }
audit-member-timeout = { $actor } mengenakan timeout pada { $member }
audit-member-timeout-until = { $actor } mengenakan timeout pada { $member } sehingga { $until }
audit-member-timeout-remove = { $actor } menarik balik timeout { $member }
audit-nick-set-own = { $actor } menetapkan nama panggilan sendiri kepada { $nick }
audit-nick-set = { $actor } menetapkan nama panggilan { $member } kepada { $nick }
audit-nick-remove-own = { $actor } mengalih keluar nama panggilan sendiri
audit-nick-remove = { $actor } mengalih keluar nama panggilan { $member }
audit-channel-create = { $actor } mencipta saluran { $channel }
audit-channel-create-private = { $actor } mencipta saluran persendirian { $channel }
audit-channel-create-voice = { $actor } mencipta saluran suara { $channel }
audit-channel-create-private-voice = { $actor } mencipta saluran suara persendirian { $channel }
audit-channel-update = { $actor } mengemas kini { $channel }
audit-channel-delete = { $actor } memadam saluran { $channel }
audit-category-create = { $actor } mencipta kategori { $category }
audit-category-update = { $actor } mengemas kini kategori { $category }
audit-category-delete = { $actor } memadam kategori { $category }
audit-overwrite-create = { $actor } menetapkan kebenaran untuk { $target } dalam { $channel }
audit-overwrite-update = { $actor } mengubah kebenaran untuk { $target } dalam { $channel }
audit-overwrite-delete = { $actor } mengosongkan kebenaran untuk { $target } dalam { $channel }
audit-channel-sync = { $actor } menyegerakkan { $channel } dengan { $category }
audit-channel-unsync = { $actor } menamatkan penyegerakan { $channel } daripada kategorinya
audit-message-pin = { $actor } menyemat mesej oleh { $author } dalam { $channel }
audit-message-unpin = { $actor } menyahsemat mesej oleh { $author } dalam { $channel }
audit-pins-update = { $actor } mengubah semat dalam { $channel }
audit-message-delete = { $actor } memadam mesej oleh { $author } dalam { $channel }
audit-invite-create = { $count ->
    [one] { $actor } mencipta satu pautan jemputan
   *[other] { $actor } mencipta { $count } pautan jemputan
}
audit-invite-delete = { $count ->
    [one] { $actor } membatalkan satu pautan jemputan
   *[other] { $actor } membatalkan { $count } pautan jemputan
}
audit-keys-lockdown = { $actor } mengunci komuniti dan memutar kunci komuniti
audit-keys-rotate = { $actor } memutar kunci komuniti
audit-voice-mute = { $actor } menyenyapkan { $member } dalam { $channel }
audit-voice-unmute = { $actor } menyahsenyap { $member } dalam { $channel }
audit-voice-deafen = { $actor } mematikan pendengaran { $member } dalam { $channel }
audit-voice-undeafen = { $actor } menghidupkan semula pendengaran { $member } dalam { $channel }
audit-voice-move = { $actor } memindahkan { $member } ke { $channel }
audit-voice-disconnect = { $actor } memutuskan sambungan { $member } daripada { $channel }
audit-unknown = { $actor } membuat perubahan

audit-view-chat = Teks
audit-view-voice = Suara
audit-view-forum = Forum
audit-colour-none = tiada
audit-detail-rename = Nama: { $old } → { $new }
audit-detail-name = Nama: { $new }
audit-detail-description = Mengubah penerangan
audit-detail-description-removed = Mengalih keluar penerangan
audit-detail-topic = Topik: { $topic }
audit-detail-topic-removed = Mengalih keluar topik
audit-detail-icon-added = Menambah ikon
audit-detail-icon-removed = Mengalih keluar ikon
audit-detail-icon-changed = Mengubah ikon
audit-detail-banner-added = Menambah sepanduk
audit-detail-banner-removed = Mengalih keluar sepanduk
audit-detail-banner-changed = Mengubah sepanduk
audit-detail-landing = Ahli baharu bermula dalam { $channel }
audit-detail-landing-default = Ahli baharu bermula dalam saluran lalai
audit-detail-system-off = Mematikan mesej sertai dan keluar
audit-detail-system = Mesej sertai dan keluar dihantar ke { $channel }
audit-detail-system-default = Mesej sertai dan keluar dihantar ke saluran lalai
audit-detail-relay-added = Menambah geganti { $relay }
audit-detail-relay-removed = Mengalih keluar geganti { $relay }
audit-detail-voice-relay-added = Menambah geganti suara { $relay }
audit-detail-voice-relay-removed = Mengalih keluar geganti suara { $relay }
audit-detail-recolour = Warna: { $old } → { $new }
audit-detail-colour = Warna: { $new }
audit-detail-permissions = Kebenaran: { $list }
audit-detail-granted = Diberikan: { $list }
audit-detail-revoked = Ditarik balik: { $list }
audit-detail-allowed = Dibenarkan: { $list }
audit-detail-unallowed = Tidak lagi dibenarkan: { $list }
audit-detail-denied = Dinafikan: { $list }
audit-detail-undenied = Tidak lagi dinafikan: { $list }
audit-detail-position = Mengalihkannya dalam senarai
audit-detail-display = Dipaparkan berasingan dalam senarai ahli
audit-detail-display-off = Tidak lagi dipaparkan berasingan dalam senarai ahli
audit-detail-mentionable = Sesiapa boleh menyebutnya
audit-detail-mentionable-off = Tidak lagi boleh disebut oleh semua orang
audit-detail-view = Jenis: { $old } → { $new }
audit-detail-private = Dijadikan persendirian
audit-detail-moved = Dialihkan ke { $category }
audit-detail-uncategorised = Dikeluarkan daripada kategorinya
audit-detail-role-added = Menambah { $role }
audit-detail-role-removed = Mengalih keluar { $role }
audit-detail-no-roles = Tiada sebarang peranan
audit-detail-roles = Memegang { $roles }
audit-detail-renick = Nama panggilan: { $old } → { $new }
audit-detail-nick-removed = Dahulunya { $old }
audit-detail-no-bans = Tiada sesiapa dilarang
audit-detail-bans = Dilarang: { $members }
audit-detail-partial = Apa yang berlaku sebelum ini telah dipadatkan apabila kunci komuniti diputar, jadi perubahannya tidak diketahui.

audit-just-now = Sebentar tadi
audit-minutes-ago = { $count ->
   *[other] { $count } minit lalu
}
audit-today-at = Hari ini pada { $time }
audit-yesterday-at = Semalam pada { $time }
