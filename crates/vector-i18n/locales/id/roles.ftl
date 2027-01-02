### id: machine-drafted, awaiting review by native speakers.

## Sections

roles-section-role-list = Daftar peran
    .keys = peran daftar urutan peringkat buat izin roles role list order rank create permissions
roles-section-everyone-permissions = Izin
    .keys = semua orang peran izin cekal keluarkan kelola everyone role permissions ban kick manage
roles-section-role-display = Tampilan
    .keys = peran nama warna akses kanal cakupan role name colour color access channel scope
roles-section-role-permissions = Izin
    .keys = peran izin cekal keluarkan kelola role permissions ban kick manage
roles-section-role-members = Anggota
    .keys = peran anggota pemegang tetapkan beri role members holders assign give

## Permissions

roles-perm-manage-community = Kelola komunitas
    .desc = Mengubah nama, ikon, dan deskripsi komunitas.
roles-perm-manage-channels = Kelola kanal
    .desc = Membuat, mengganti nama, dan menghapus kanal.
roles-perm-manage-roles = Kelola peran
    .desc = Membuat dan mengedit peran di bawah perannya sendiri, dan memberikannya ke anggota.
roles-perm-create-invites = Buat undangan
    .desc = Membuat tautan undangan dan mengundang orang secara langsung.
roles-perm-view-audit-log = Lihat log audit
    .desc = Melihat catatan tindakan moderasi dan pengelolaan.
roles-perm-kick = Keluarkan anggota
    .desc = Mengeluarkan anggota dengan peran di bawahnya. Anggota yang dikeluarkan bisa bergabung lagi.
roles-perm-ban = Ban anggota
    .desc = Mem-ban anggota dengan peran di bawahnya, sehingga mereka tidak bisa mengirim pesan dan kehilangan akses untuk seterusnya.
roles-perm-manage-messages = Kelola pesan
    .desc = Menyembunyikan pesan dari anggota dengan peran di bawahnya.
roles-perm-pin = Sematkan pesan
    .desc = Menyematkan pesan di kanal supaya terlihat semua orang.
roles-perm-manage-threads = Kelola utas
    .desc = Mengunci postingan, serta mengedit judul dan tag postingan siapa pun.
roles-perm-timeout = Timeout anggota
    .desc = Membuat anggota dengan peran di bawahnya tidak bisa mengirim pesan untuk sementara.
roles-perm-manage-nicknames = Kelola nama panggilan
    .desc = Mengubah nama panggilan anggota dengan peran di bawahnya.
roles-perm-view-channels = Lihat kanal
    .desc = Melihat kanal dan membaca isinya.
roles-perm-view-channels-locks = Saat nonaktif, kanal menjadi privat: hanya peran dan anggota yang diizinkan kanal yang bisa membacanya.
roles-perm-send = Kirim pesan
    .desc = Mengirim pesan di kanal.
roles-perm-threads = Kirim di utas
    .desc = Membalas di utas.
roles-perm-attach = Lampirkan file
    .desc = Membagikan gambar, video, dan file.
roles-perm-react = Tambah reaksi
    .desc = Memberi reaksi pada pesan.
roles-perm-history = Baca riwayat pesan
    .desc = Membaca isi kanal dari sebelum mereka bisa melihatnya.
roles-perm-connect = Gabung panggilan
    .desc = Bergabung ke panggilan.
roles-perm-speak = Bicara
    .desc = Berbicara dalam panggilan.
roles-perm-video = Video
    .desc = Membagikan kamera atau layar dalam panggilan.
roles-perm-priority = Pembicara prioritas
    .desc = Suaranya terdengar lebih jelas dari yang lain saat berbicara.
roles-perm-mute = Bisukan anggota
    .desc = Membisukan anggota dengan peran di bawahnya dalam panggilan.
roles-perm-deafen = Matikan suara anggota
    .desc = Mematikan suara panggilan bagi anggota dengan peran di bawahnya.
roles-perm-move = Pindahkan anggota
    .desc = Memindahkan anggota dengan peran di bawahnya ke panggilan lain.
roles-perm-mention-everyone = Sebut @everyone
    .desc = Mengirim notifikasi ke semua orang sekaligus, dan menyebut peran apa pun.
roles-perm-change-nickname = Ganti nama panggilan
    .desc = Mengganti nama panggilannya sendiri di komunitas ini.

## Groups

roles-group-community = Komunitas
roles-group-moderation = Moderasi
roles-group-channels = Kanal
roles-group-voice = Suara
roles-group-chat = Obrolan

## The role list

roles-title = Peran
roles-loading = Memuat...
roles-private-channel = kanal privat
roles-owner = Pemilik
roles-none = Belum ada peran. Buat satu untuk mulai memberi izin kepada anggota.
roles-unnamed = Peran tanpa nama
roles-held = { $count } anggota
roles-held-everyone = semua anggota
roles-upgrade-title = Sistem peran baru tersedia
roles-upgrade-text = @everyone, izin kanal dan suara, serta peran yang bisa dihapus. Semua peran yang ada tetap dipakai, dan yang bisa membaca kanal privat tidak berubah.
roles-upgrade = Aktifkan
roles-create = Buat peran
roles-lede = Anggota mendapat izin dari semua peran yang dimilikinya. Sebuah peran hanya bisa mengelola peran di bawahnya, jadi urutannya penting: seret untuk mengatur.
roles-count = { $count } dari { $max } peran

## One role's pages

roles-back = Semua peran
roles-everyone-lede = Izin dasar yang dimiliki semua anggota. Peran bisa menambah izin ini, tetapi tidak bisa menguranginya.
roles-custom-colour = Warna kustom
roles-preview-unnamed = peran baru
roles-new = Peran baru
roles-read-only = Peran ini setara dengan atau di atas peranmu, jadi kamu bisa melihatnya tetapi tidak bisa mengubahnya.
roles-name = Nama peran
roles-colour = Warna peran
roles-display-separately = Tampilkan anggotanya terpisah
    .desc = Kelompokkan anggotanya di bawah nama peran ini di daftar anggota.
roles-mentionable = Izinkan siapa saja menyebut peran ini
    .desc = Kalau dimatikan, hanya anggota yang boleh menyebut @everyone yang bisa memberi notifikasi ke peran ini.
roles-access = Akses
roles-access-every-channel = Semua kanal
roles-access-only = Hanya #{ $channel }
roles-access-hint = Peran untuk satu kanal privat berfungsi sebagai daftar akses kanal itu: hanya pemilik peran ini yang bisa membacanya. Setelah peran dibuat, ini tidak bisa diubah.
roles-access-scoped = Hanya #{ $channel }. Peran inilah yang membuat seseorang bisa membaca kanal itu.
roles-access-everywhere = Semua kanal.
roles-permissions-lede = Kamu hanya bisa mengaktifkan izin yang kamu miliki.
roles-all-hold = Semua orang sudah punya peran ini.
roles-no-matches = Tidak ditemukan.
roles-cancel = Batal
roles-adding = Menambahkan...
roles-add = Tambah
roles-add-count = Tambah { $count }
roles-nobody = Belum ada yang punya peran ini.
roles-remove = Keluarkan dari peran
roles-members = Anggota
roles-add-members = Tambah anggota
roles-delete = Hapus peran

## Deleting a role

roles-new-name = peran baru
roles-this-role = peran ini
roles-delete-title = Hapus peran
roles-delete-text = { $holders ->
    [0] Hapus { $name }? Tindakan ini tidak bisa dibatalkan.
   *[other] Hapus { $name }? { $holders } anggota yang punya peran ini akan kehilangan izinnya. Tindakan ini tidak bisa dibatalkan.
}
roles-switch-title = Aktifkan sistem peran baru
roles-switch-text = Menambahkan @everyone, izin kanal, dan penghapusan peran. Semua peran yang ada tetap dipakai. Anggota yang memakai Vector versi lama tetap melihat peran yang lama, dan perubahan berikutnya baru terlihat setelah mereka memperbarui Vector.
roles-switch = Aktifkan
roles-name-required = Peran harus punya nama
roles-change-failed = Perubahan peran tidak bisa disimpan
roles-holders-failed = Pemilik peran ini tidak bisa diubah
