### id: machine-drafted, awaiting review by native speakers.

## Pages

community-settings-page-overview = Ringkasan
community-settings-page-relays = Relay
community-settings-page-roles = Peran
community-settings-page-bans = Ban
community-settings-page-audit = Log audit

## Sections

community-settings-section-identity = Ikon & nama
    .keys = ikon avatar logo gambar foto nama judul ganti nama icon name rename
community-settings-section-banner = Banner
    .keys = banner sampul header gambar latar foto cover background image
community-settings-section-description = Deskripsi
    .keys = deskripsi tentang bio ringkasan description about
community-settings-section-system-messages = Pesan sistem
    .keys = pesan sistem bergabung keluar masuk selamat datang kanal system messages join leave welcome channel
community-settings-section-landing-channel = Kanal awal
    .keys = kanal awal pertama mulai anggota baru aturan selamat datang verifikasi captcha onboarding landing channel rules
community-settings-section-relay-list = Relay komunitas
    .keys = relay server hosting jaringan nostr
community-settings-section-voice-relays = Relay suara
    .keys = relay suara iroh panggilan audio voice relays calls
community-settings-section-ban-list = Anggota yang di-ban
    .keys = ban di-ban batalkan ban blokir dikeluarkan bans banned unban blocked removed
community-settings-section-audit-list = Log audit
    .keys = log audit riwayat perubahan tindakan siapa kapan catatan history changes actions

## Checking a relay address as it's added

community-settings-relay-invalid = Itu bukan alamat relay.
community-settings-relay-scheme = Gunakan wss://, atau ws:// untuk alamat .onion atau .i2p.
community-settings-relay-listed = Relay itu sudah ada di daftar.
community-settings-voice-relay-scheme = Relay suara adalah alamat https://.
community-settings-voice-relays-max = Maksimal { $count } relay suara.

## Overview

community-settings-new = Baru
community-settings-add-banner = Tambah banner
community-settings-no-banner = Tanpa banner
community-settings-change-icon = Ganti ikon
community-settings-change-banner = Ganti banner
community-settings-remove = Hapus
community-settings-remove-banner = Hapus banner
community-settings-name = Nama komunitas
community-settings-icon-hint = Ikon ini tampil di bilah komunitas dan di setiap undangan. Gambar persegi paling pas.
community-settings-description-hint = Komunitas ini tentang apa
community-settings-system-messages = Pesan bergabung dan keluar
community-settings-system-messages-hint = Di kanal privat, pesan ini hanya terlihat oleh anggota yang bisa membaca kanalnya.
community-settings-landing = Kanal pertama anggota baru
community-settings-landing-hint = Kanal ini yang pertama terbuka setelah bergabung, sampai mereka memilih kanal lain.
community-settings-landing-first = Kanal pertama yang bisa mereka baca
community-settings-system-messages-off = Mati

## Relays

community-settings-auth-tip = Apa itu AUTH
community-settings-add = Tambah
community-settings-no-relays = Belum ada relay untuk komunitas ini.
community-settings-iroh-relays = Memakai relay publik iroh yang dikelola n0.
community-settings-learn-more = Selengkapnya
community-settings-relays-lede = Semua pesan, kanal, dan daftar anggota komunitas ini tersimpan di relay berikut, terenkripsi end-to-end.
community-settings-relays-hint = Relay baru diperiksa dan diisi seluruh riwayat komunitas ini sebelum ada yang pindah ke sana. Relay lama lalu memberi tahu anggota ke mana semuanya pindah.
community-settings-relay-auth = Auth
community-settings-voice-relays-lede = Kanal suara tersambung lewat relay ini, terenkripsi end-to-end. Setiap relay bisa melihat dari mana peserta panggilan terhubung.

## Bans

community-settings-no-matches = Tidak ditemukan.
community-settings-no-bans = Tidak ada yang di-ban dari komunitas ini.
community-settings-select-all = Pilih semua ({ $count })
community-settings-deselect-all = Batal pilih semua ({ $count })
community-settings-select-matches = Pilih hasil pencarian ({ $count })
community-settings-deselect-matches = Batal pilih hasil pencarian ({ $count })
community-settings-bans-lede = Anggota yang di-ban tidak bisa bicara di mana pun dalam komunitas ini dan tidak bisa bergabung lagi sampai ban-nya dibatalkan.
community-settings-bans-count = { $count } dari { $max }
community-settings-unban-all = Batalkan semua ban
community-settings-unban = Batalkan { $count } ban
community-settings-unbanning = Membatalkan { $count } ban...
community-settings-selected = { $count } anggota dipilih
community-settings-clear = Batal pilih

## Audit Log

community-settings-audit-reading = Membaca riwayat komunitas ini…
community-settings-audit-empty = Belum ada aktivitas di sini.
community-settings-show-more = Tampilkan lainnya
community-settings-audit-compacted = Sebagian riwayat dari sebelum kunci diganti tidak bisa dibaca, karena perangkat ini belum bergabung saat itu.
community-settings-sync-report = Laporan sinkronisasi
community-settings-refresh = Segarkan
community-settings-audit-lede = Semua perubahan pada komunitas ini, ditandatangani oleh orang yang melakukannya.

## The save bar

community-settings-saving-progress = Menyimpan { $percent }%
community-settings-saving = Menyimpan...
community-settings-save-before-closing = Simpan atau reset dulu perubahanmu sebelum menutup
community-settings-unsaved = Perubahanmu belum disimpan
community-settings-reset = Reset
community-settings-save = Simpan perubahan

community-settings-unnamed = Komunitas

## Sync Report

community-settings-report-reading = Membaca data komunitas…
community-settings-report-flagged = Perlu dicek
community-settings-report-full = Laporan lengkap
community-settings-report-lede = Begini perangkat ini membaca komunitas. Isinya hanya versi dan ID pendek, jadi aman dibagikan.
community-settings-report-close = Tutup
community-settings-report-copy = Salin laporan

## Leaving or deleting a community

community-settings-not-deleted = Tidak jadi dihapus
community-settings-not-deleted-text = Namanya tidak cocok, jadi tidak ada yang diubah.
community-settings-delete-failed = Gagal menghapus
community-settings-leave-failed = Gagal keluar

## Relays

community-settings-auth-title = Relay ini memakai AUTH
community-settings-auth-text = Relay AUTH meminta setiap aplikasi masuk dengan kunci Nostr-nya. Vector masuk atas namamu, jadi relay bisa mengaitkan npub-mu dengan komunitas ini setiap kali kamu terhubung. Tanpa AUTH, relay hanya melihat komunitas ini lewat kunci anonim Concord.

    Untuk koneksi lebih cepat dan privasi lebih baik, gunakan relay tanpa AUTH.
community-settings-relays-max = Maksimal { $max } relay.
community-settings-relays-checking = Memeriksa relay baru
community-settings-relay-refused = Relay ini tidak bisa menampung komunitas
community-settings-relay-cant-hold = { $relay } tidak bisa menampung komunitas ini.
community-settings-move-title = Sebelum komunitas ini pindah
community-settings-move-text = { $cautions }<br><br>Tetap pindahkan?
community-settings-move-anyway = Tetap pindahkan
community-settings-moving = Memindahkan ke relay baru
community-settings-moved = Semua orang akan mengikuti komunitas ke relay barunya
community-settings-moved-gaps = Sudah pindah, tetapi ada sedikit yang tertinggal
community-settings-unban-failed = Gagal membatalkan ban
community-settings-report-copied = Laporan sinkronisasi disalin
community-settings-report-unread = Laporan tidak bisa dibaca.
community-settings-audit-unread = Log audit tidak bisa dibaca.

## Cautions

community-settings-caution-throttled = { $relays } melambat saat menerima beberapa data uji sekaligus. Di relay yang membatasi kiriman, postingan komunitas bisa hilang dan tidak sinkron saat sedang ramai.
community-settings-caution-tor = { $relays } hanya bisa diakses lewat Tor. Anggota yang memakai Vector lewat Standar atau I2P tidak akan bisa mengaksesnya.
community-settings-caution-tor-last = { $relays } hanya bisa diakses lewat Tor. Anggota yang memakai Vector lewat Standar atau I2P tidak akan bisa mengaksesnya, dan karena tidak ada relay lain, mereka akan kehilangan komunitas ini.
community-settings-caution-i2p = { $relays } hanya bisa diakses lewat I2P. Anggota yang memakai Vector lewat Standar atau Tor tidak akan bisa mengaksesnya.
community-settings-caution-i2p-last = { $relays } hanya bisa diakses lewat I2P. Anggota yang memakai Vector lewat Standar atau Tor tidak akan bisa mengaksesnya, dan karena tidak ada relay lain, mereka akan kehilangan komunitas ini.

## Changing a community's icon or banner

community-art-upload-stopped = Unggahan terhenti
community-art-icon-failed = Tidak bisa memperbarui ikon
community-art-pick-icon = Pilih ikon komunitas
community-art-pick-image = Pilih gambar
community-art-unreadable = Gambar itu tidak bisa dibaca
