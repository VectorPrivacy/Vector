### jv: machine-drafted, awaiting review by native speakers.

roles-section-role-list = Dhaptar Peran
    .keys = peran dhaptar urutan pangkat gawe ijin roles role list order rank create permissions

roles-section-everyone-permissions = Ijin
    .keys = kabeh peran ijin blokir tendhang kelola everyone role permissions ban kick manage

roles-section-role-display = Tampilan
    .keys = peran jeneng warna akses kanal cakupan role name colour color access channel scope

roles-section-role-permissions = Ijin
    .keys = peran ijin blokir tendhang kelola role permissions ban kick manage

roles-section-role-members = Anggota
    .keys = peran anggota pemegang menehi role members holders assign give

roles-perm-manage-community = Kelola Komunitas
    .desc = Ngowahi jeneng, ikon lan katrangan komunitas.

roles-perm-manage-channels = Kelola Kanal
    .desc = Nggawe, ngganti jeneng lan mbusak kanal.

roles-perm-manage-roles = Kelola Peran
    .desc = Nggawe lan nyunting peran ing ngisor perane dhewe, lan menehi menyang anggota.

roles-perm-create-invites = Gawe Undhangan
    .desc = Nggawe link undhangan lan ngundang wong langsung.

roles-perm-view-audit-log = Deleng Log Audit
    .desc = Ndeleng cathetan tindakan moderasi lan pangelolaan.

roles-perm-kick = Tendhang Anggota
    .desc = Nyingkirake anggota ing ngisor perane. Anggota sing ditendhang bisa melu maneh.

roles-perm-ban = Blokir Anggota
    .desc = Mblokir anggota ing ngisor perane, nyenyapke lan megat dheweke kanggo salawase.

roles-perm-manage-messages = Kelola Pesen
    .desc = Ndhelikake pesen saka anggota ing ngisor perane.

roles-perm-pin = Pin Pesen
    .desc = Nyematake pesen ing kanal supaya kabeh wong weruh.
roles-perm-manage-threads = Kelola Utas
    .desc = Ngunci kiriman, nyunting judhul lan tag kiriman sapa wae.

roles-perm-timeout = Timeout Anggota
    .desc = Nyenyapke anggota ing ngisor perane kanggo sawetara wektu.

roles-perm-manage-nicknames = Kelola Jeneng Julukan
    .desc = Ngowahi jeneng julukan anggota ing ngisor perane.

roles-perm-view-channels = Deleng Kanal
    .desc = Ndeleng kanal lan maca apa sing dikirim ing kana.
roles-perm-view-channels-locks = Yen dipateni, kanal dadi pribadi: mung peran lan anggota sing diparengake kanal sing bisa maca.

roles-perm-send = Kirim Pesen
    .desc = Ngirim ing kanal.

roles-perm-threads = Kirim ing Utas
    .desc = Mangsuli ing utas.

roles-perm-attach = Lampirake Berkas
    .desc = Nuduhake gambar, video lan berkas.

roles-perm-react = Tambah Reaksi
    .desc = Menehi reaksi marang pesen.

roles-perm-history = Maca Riwayat Pesen
    .desc = Maca apa sing dikirim sadurunge bisa ndeleng kanal.

roles-perm-connect = Nyambung
    .desc = Melu telpon.

roles-perm-speak = Ngomong
    .desc = Ngomong ing telpon.

roles-perm-video = Video
    .desc = Nuduhake kamera utawa layar ing telpon.

roles-perm-priority = Penutur Prioritas
    .desc = Keprungu ngungkuli liyane nalika ngomong.

roles-perm-mute = Senyapke Anggota
    .desc = Nyenyapke anggota ing ngisor perane ing telpon.

roles-perm-deafen = Tulikake Anggota
    .desc = Nulikake anggota ing ngisor perane ing telpon.

roles-perm-move = Pindhahake Anggota
    .desc = Mindhahake anggota ing ngisor perane antarane telpon.

roles-perm-mention-everyone = Sebut @everyone
    .desc = Ngabari kabeh wong sekaligus, lan nyebut peran apa wae.

roles-perm-change-nickname = Ganti Jeneng Julukan
    .desc = Milih jeneng sing dienggo ing komunitas iki.

roles-group-community = Komunitas

roles-group-moderation = Moderasi

roles-group-channels = Kanal

roles-group-voice = Swara

roles-group-chat = Obrolan

roles-title = Peran

roles-loading = Mbukak...

roles-private-channel = kanal pribadi

roles-owner = Pemilik

roles-none = Durung ana peran. Gawe siji kanggo miwiti menehi ijin marang anggota.

roles-unnamed = Peran tanpa jeneng

roles-held = { $count ->
   *[other] { $count } anggota
}

roles-held-everyone = kabeh anggota

roles-upgrade-title = Peran anyar kasedhiya

roles-upgrade-text = @everyone, ijin kanal lan swara, lan peran sing bisa kok busak. Saben peran tetep ana, lan kanal pribadi njaga sapa sing bisa maca.

roles-upgrade = Pindhah

roles-create = Gawe Peran

roles-lede = Anggota entuk ijin saka saben peran sing dicekel. Peran mung bisa ngelola peran ing ngisore, mula urutan penting: seret kanggo ngatur.

roles-count = { $max ->
   *[other] { $count } saka { $max } peran
}

roles-back = Kabeh Peran

roles-everyone-lede = Apa sing dicekel saben anggota sadurunge ana peran. Peran bisa nambah, ora bisa nyuda.

roles-custom-colour = Warna khusus

roles-preview-unnamed = peran anyar

roles-new = Peran Anyar

roles-read-only = Peran iki padha utawa luwih dhuwur tinimbang perananmu, mula kowe mung bisa ndeleng nanging ora bisa ngowahi.

roles-name = Jeneng Peran

roles-colour = Warna Peran

roles-display-separately = Tuduhake anggota kanthi pisah
    .desc = Dhaptarake anggotane ing ngisor jeneng peran ing dhaptar anggota.

roles-mentionable = Parengake sapa wae nyebut peran iki
    .desc = Yen ora, mung anggota sing bisa nyebut @everyone sing bisa ngabari.

roles-access = Akses

roles-access-every-channel = Saben kanal

roles-access-only = Mung #{ $channel }

roles-access-hint = Peran sing dibatesi menyang kanal pribadi iku dhaptar akses kanal kuwi: nyekel peran iki sing ngidini wong maca ing kana. Iki ora bisa diganti sawise peran digawe.

roles-access-scoped = Mung #{ $channel }. Nyekel peran iki sing ngidini wong maca kanal kuwi.

roles-access-everywhere = Saben kanal.

roles-permissions-lede = Kowe mung bisa ngaktifake ijin sing kowe duwe dhewe.

roles-all-hold = Kabeh wong wis nyekel peran iki.

roles-no-matches = Ora ana sing cocog.

roles-cancel = Batal

roles-adding = Nambah...

roles-add = Tambah

roles-add-count = Tambah { $count }

roles-nobody = Durung ana sing nyekel peran iki.

roles-remove = Busak saka peran

roles-members = Anggota

roles-add-members = Tambah Anggota

roles-delete = Busak Peran

roles-new-name = peran anyar

roles-this-role = peran iki

roles-delete-title = Busak peran

roles-delete-text = { $holders ->
    [0] Busak { $name }? Iki ora bisa dibatalake.
   *[other] Busak { $name }? { $holders } anggota sing nyekel bakal kelangan ijine. Iki ora bisa dibatalake.
}

roles-switch-title = Pindhah menyang peran anyar

roles-switch-text = Nambah @everyone, ijin kanal lan penghapusan peran. Saben peran tetep ana. Anggota sing nganggo Vector lawas njaga peran sadurunge pindhah lan ora bakal weruh owah-owahan sabanjure nganti nganyari.

roles-switch = Pindhah

roles-name-required = Peran butuh jeneng

roles-change-failed = Peran ora bisa diowahi

roles-holders-failed = Ora bisa ngowahi sapa sing nyekel peran iki
