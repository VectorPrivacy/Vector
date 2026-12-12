### id: machine-drafted, awaiting review by native speakers.

## Sections

roles-section-role-list = Daftar Peran
    .keys = peran daftar urutan peringkat buat izin roles role list order rank create permissions
roles-section-everyone-permissions = Izin
    .keys = semua orang peran izin blokir keluarkan kelola everyone role permissions ban kick manage
roles-section-role-display = Tampilan
    .keys = peran nama warna akses kanal cakupan role name colour color access channel scope
roles-section-role-permissions = Izin
    .keys = peran izin blokir keluarkan kelola role permissions ban kick manage
roles-section-role-members = Anggota
    .keys = peran anggota pemegang tetapkan beri role members holders assign give

## Permissions

roles-perm-manage-community = Kelola Komunitas
    .desc = Mengubah nama, ikon, dan deskripsi komunitas.
roles-perm-manage-channels = Kelola Kanal
    .desc = Membuat, mengganti nama, dan menghapus kanal.
roles-perm-manage-roles = Kelola Peran
    .desc = Membuat dan mengedit peran di bawah peran mereka, dan memberikannya ke anggota.
roles-perm-create-invites = Buat Undangan
    .desc = Membuat tautan undangan dan mengundang orang secara langsung.
roles-perm-view-audit-log = Lihat Log Audit
    .desc = Melihat catatan tindakan moderasi dan pengelolaan.
roles-perm-kick = Keluarkan Anggota
    .desc = Mengeluarkan anggota di bawah mereka. Anggota yang dikeluarkan bisa bergabung kembali.
roles-perm-ban = Blokir Anggota
    .desc = Memblokir anggota di bawah mereka, membungkam dan memutus mereka secara permanen.
roles-perm-manage-messages = Kelola Pesan
    .desc = Menyembunyikan pesan dari anggota di bawah mereka.
roles-perm-pin = Sematkan Pesan
    .desc = Menyematkan pesan di kanal agar dilihat semua orang.
roles-perm-timeout = Timeout Anggota
    .desc = Membungkam anggota di bawah mereka untuk sementara.
roles-perm-manage-nicknames = Kelola Nama Panggilan
    .desc = Mengubah nama panggilan anggota di bawah mereka.
roles-perm-view-channels = Lihat Kanal
    .desc = Melihat kanal dan membaca isinya.
roles-perm-send = Kirim Pesan
    .desc = Memposting di kanal.
roles-perm-threads = Kirim di Utas
    .desc = Membalas di utas.
roles-perm-attach = Lampirkan File
    .desc = Membagikan gambar, video, dan file.
roles-perm-react = Tambah Reaksi
    .desc = Memberi reaksi pada pesan.
roles-perm-history = Baca Riwayat Pesan
    .desc = Membaca apa yang diposting sebelum mereka bisa melihat kanal.
roles-perm-connect = Terhubung
    .desc = Bergabung ke panggilan.
roles-perm-speak = Bicara
    .desc = Berbicara di panggilan.
roles-perm-video = Video
    .desc = Membagikan kamera atau layar di panggilan.
roles-perm-priority = Pembicara Prioritas
    .desc = Terdengar di atas yang lain saat mereka berbicara.
roles-perm-mute = Bisukan Anggota
    .desc = Membisukan anggota di bawah mereka di panggilan.
roles-perm-deafen = Matikan Suara Masuk Anggota
    .desc = Mematikan suara masuk anggota di bawah mereka di panggilan.
roles-perm-move = Pindahkan Anggota
    .desc = Memindahkan anggota di bawah mereka antar panggilan.
roles-perm-mention-everyone = Sebut @everyone
    .desc = Memberi notifikasi ke semua orang sekaligus, dan menyebut peran apa pun.
roles-perm-change-nickname = Ubah Nama Panggilan
    .desc = Memilih nama yang dipakai di komunitas ini.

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
roles-none = Belum ada peran. Buat satu untuk mulai memberi izin ke anggota.
roles-unnamed = Peran tanpa nama
roles-held = { $count } anggota
roles-held-everyone = semua anggota
roles-upgrade-title = Peran baru tersedia
roles-upgrade-text = @everyone, izin kanal dan suara, serta peran yang bisa dihapus. Setiap peran tetap ada, dan kanal privat mempertahankan siapa yang bisa membacanya.
roles-upgrade = Beralih
roles-create = Buat Peran
roles-lede = Anggota mendapat izin dari setiap peran yang mereka pegang. Peran hanya bisa mengelola peran di bawahnya, jadi urutan penting: seret untuk mengatur.
roles-count = { $count } dari { $max } peran

## One role's pages

roles-back = Semua Peran
roles-everyone-lede = Apa yang dimiliki setiap anggota sebelum peran apa pun. Peran bisa menambahkannya, tidak pernah mengurangi.
roles-custom-colour = Warna kustom
roles-preview-unnamed = peran baru
roles-new = Peran Baru
roles-read-only = Peran ini setara atau di atas perananmu sendiri, jadi kamu bisa melihatnya tetapi tidak mengubahnya.
roles-name = Nama Peran
roles-colour = Warna Peran
roles-display-separately = Tampilkan anggota secara terpisah
    .desc = Daftarkan anggotanya di bawah nama peran dalam daftar anggota.
roles-mentionable = Izinkan siapa saja menyebut peran ini
    .desc = Jika tidak, hanya anggota yang bisa menyebut @everyone yang memberi notifikasinya.
roles-access = Akses
roles-access-every-channel = Semua kanal
roles-access-only = Hanya #{ $channel }
roles-access-hint = Peran yang dibatasi ke kanal privat adalah daftar akses kanal itu: memegangnya yang memungkinkan seseorang membaca di sana. Ini tidak bisa diubah setelah peran dibuat.
roles-access-scoped = Hanya #{ $channel }. Memegang peran ini yang memungkinkan seseorang membaca kanal itu.
roles-access-everywhere = Semua kanal.
roles-permissions-lede = Kamu hanya bisa mengaktifkan izin yang kamu pegang sendiri.
roles-all-hold = Semua orang sudah memegang peran ini.
roles-no-matches = Tidak ada yang cocok.
roles-cancel = Batal
roles-adding = Menambahkan...
roles-add = Tambah
roles-add-count = Tambah { $count }
roles-nobody = Belum ada yang memegang peran ini.
roles-remove = Hapus dari peran
roles-members = Anggota
roles-add-members = Tambah Anggota
roles-delete = Hapus Peran

## Deleting a role

roles-new-name = peran baru
roles-this-role = peran ini
roles-delete-title = Hapus peran
roles-delete-text = { $holders ->
    [0] Hapus { $name }? Tindakan ini tidak bisa dibatalkan.
   *[other] Hapus { $name }? { $holders } anggota yang memegangnya kehilangan izinnya. Tindakan ini tidak bisa dibatalkan.
}
roles-switch-title = Beralih ke peran baru
roles-switch-text = Menambahkan @everyone, izin kanal, dan penghapusan peran. Setiap peran tetap ada. Anggota di Vector versi lama mempertahankan peran sebelum peralihan dan tidak melihat perubahan berikutnya sampai mereka memperbarui.
roles-switch = Beralih
roles-name-required = Peran membutuhkan nama
roles-change-failed = Peran tidak bisa diubah
roles-holders-failed = Tidak bisa mengubah siapa yang memegang peran ini
