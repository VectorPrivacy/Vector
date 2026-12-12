### id: machine-drafted, awaiting review by native speakers.

## Pages

community-settings-page-overview = Ikhtisar
community-settings-page-relays = Relay
community-settings-page-roles = Peran
community-settings-page-bans = Blokir
community-settings-page-audit = Log Audit

## Sections

community-settings-section-identity = Ikon & Nama
    .keys = ikon avatar logo gambar foto nama judul ganti nama icon name rename
community-settings-section-banner = Banner
    .keys = banner sampul header gambar latar foto cover background image
community-settings-section-description = Deskripsi
    .keys = deskripsi tentang bio ringkasan description about
community-settings-section-system-messages = Pesan Sistem
    .keys = pesan sistem bergabung keluar masuk selamat datang kanal system messages join leave welcome channel
community-settings-section-landing-channel = Kanal Awal
    .keys = kanal awal pertama mulai anggota baru aturan selamat datang verifikasi captcha onboarding landing channel rules
community-settings-section-relay-list = Relay Hosting
    .keys = relay server hosting jaringan nostr
community-settings-section-voice-relays = Relay Suara
    .keys = relay suara iroh panggilan audio voice relays calls
community-settings-section-ban-list = Anggota yang Diblokir
    .keys = blokir diblokir buka blokir dikeluarkan ban banned unban blocked removed
community-settings-section-audit-list = Log Audit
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
community-settings-remove-banner = Hapus Banner
community-settings-name = Nama Komunitas
community-settings-icon-hint = Ikon tampil di bilah komunitas dan di samping setiap undangan. Gambar persegi paling pas dipotong.
community-settings-description-hint = Tentang apa komunitas ini
community-settings-system-messages = Pesan bergabung dan keluar
community-settings-system-messages-hint = Di kanal privat, hanya anggota yang bisa membacanya yang melihat pesan ini.
community-settings-landing = Tempat anggota baru memulai
community-settings-landing-hint = Kanal ini terbuka lebih dulu setelah bergabung, sampai mereka memilih kanal lain.
community-settings-landing-first = Kanal pertama yang bisa mereka baca
community-settings-system-messages-off = Mati

## Relays

community-settings-auth-tip = Arti AUTH
community-settings-add = Tambah
community-settings-no-relays = Belum ada relay yang tercatat untuk komunitas ini.
community-settings-iroh-relays = Memakai relay publik iroh, dijalankan oleh n0.
community-settings-learn-more = Pelajari selengkapnya
community-settings-relays-lede = Setiap pesan, kanal, dan daftar anggota di komunitas ini tersimpan di relay ini, terenkripsi ujung ke ujung.
community-settings-relays-hint = Relay baru diperiksa dan diberi seluruh riwayat komunitas ini sebelum ada yang pindah ke sana, dan relay lama memberi tahu anggota ke mana semua orang pindah.
community-settings-relay-auth = Auth
community-settings-voice-relays-lede = Kanal suara terhubung lewat relay ini, terenkripsi ujung ke ujung. Setiap relay melihat dari mana penelepon terhubung.

## Bans

community-settings-no-matches = Tidak ada yang cocok.
community-settings-no-bans = Tidak ada yang diblokir dari komunitas ini.
community-settings-select-all = Pilih semua ({ $count })
community-settings-deselect-all = Batalkan semua ({ $count })
community-settings-select-matches = Pilih yang cocok ({ $count })
community-settings-deselect-matches = Batalkan yang cocok ({ $count })
community-settings-bans-lede = Anggota yang diblokir dibungkam di seluruh komunitas ini dan tidak bisa bergabung kembali sampai blokirnya dibuka.
community-settings-bans-count = { $count } dari { $max }
community-settings-unban-all = Buka Semua Blokir
community-settings-unban = Buka Blokir { $count }
community-settings-unbanning = Membuka blokir { $count }...
community-settings-selected = { $count } anggota dipilih
community-settings-clear = Bersihkan

## Audit Log

community-settings-audit-reading = Membaca riwayat komunitas ini…
community-settings-audit-empty = Belum ada yang terjadi di sini.
community-settings-show-more = Tampilkan lainnya
community-settings-audit-compacted = Sebagian riwayat dari sebelum rotasi kunci yang tidak dialami perangkat ini tidak bisa dibaca kembali.
community-settings-sync-report = Laporan Sinkronisasi
community-settings-refresh = Segarkan
community-settings-audit-lede = Setiap perubahan pada komunitas ini, ditandatangani oleh pembuatnya.

## The save bar

community-settings-saving-progress = Menyimpan { $percent }%
community-settings-saving = Menyimpan...
community-settings-save-before-closing = Simpan atau atur ulang perubahanmu sebelum menutup
community-settings-unsaved = Ada perubahan yang belum disimpan
community-settings-reset = Atur Ulang
community-settings-save = Simpan Perubahan

community-settings-unnamed = Komunitas

## Sync Report

community-settings-report-reading = Membaca control plane…
community-settings-report-flagged = Perlu dicek
community-settings-report-full = Laporan lengkap
community-settings-report-lede = Cara perangkat ini membaca komunitas. Hanya versi dan ID pendek, aman dibagikan.
community-settings-report-close = Tutup
community-settings-report-copy = Salin Laporan

## Leaving or deleting a community

community-settings-not-deleted = Tidak Dihapus
community-settings-not-deleted-text = Namanya tidak cocok, jadi tidak ada yang diubah.
community-settings-delete-failed = Gagal Menghapus
community-settings-leave-failed = Gagal Keluar

## Relays

community-settings-auth-title = Relay ini memakai AUTH
community-settings-auth-text = Relay AUTH meminta setiap aplikasi masuk dengan kunci Nostr-nya. Vector masuk sebagai kamu, sehingga relay bisa mengaitkan npub-mu dengan komunitas ini setiap kali kamu terhubung. Tanpa AUTH, relay hanya melihat komunitas ini lewat kunci anonim Concord.

    Untuk koneksi lebih cepat dan privasi lebih baik, gunakan relay tanpa AUTH.
community-settings-relays-max = Maksimal { $max } relay.
community-settings-relays-checking = Memeriksa relay baru
community-settings-relay-refused = Relay ini tidak bisa menampung komunitas
community-settings-relay-cant-hold = { $relay } tidak bisa menampung komunitas ini.
community-settings-move-title = Sebelum komunitas ini pindah
community-settings-move-text = { $cautions }<br><br>Tetap pindah?
community-settings-move-anyway = Tetap Pindah
community-settings-moving = Pindah ke relay baru
community-settings-moved = Semua orang akan mengikuti komunitas ke relay barunya
community-settings-moved-gaps = Sudah pindah, dengan beberapa bagian hilang
community-settings-unban-failed = Gagal membuka blokir
community-settings-report-copied = Laporan Sinkronisasi disalin
community-settings-report-unread = Laporan tidak bisa dibaca.
community-settings-audit-unread = Log audit tidak bisa dibaca.

## Cautions

community-settings-caution-throttled = { $relays } memperlambat sejumlah kecil event uji yang datang bersamaan. Komunitas di relay yang dibatasi lajunya bisa kehilangan posting dan tidak sinkron saat sedang ramai.
community-settings-caution-tor = { $relays } hanya bisa dijangkau lewat Tor. Anggota yang memakai Vector lewat Standar atau I2P tidak akan menjangkaunya.
community-settings-caution-tor-last = { $relays } hanya bisa dijangkau lewat Tor. Anggota yang memakai Vector lewat Standar atau I2P tidak akan menjangkaunya, dan tanpa relay lain yang tersisa mereka akan kehilangan komunitas ini.
community-settings-caution-i2p = { $relays } hanya bisa dijangkau lewat I2P. Anggota yang memakai Vector lewat Standar atau Tor tidak akan menjangkaunya.
community-settings-caution-i2p-last = { $relays } hanya bisa dijangkau lewat I2P. Anggota yang memakai Vector lewat Standar atau Tor tidak akan menjangkaunya, dan tanpa relay lain yang tersisa mereka akan kehilangan komunitas ini.

## Changing a community's icon or banner

community-art-upload-stopped = Pengunggahan berhenti
community-art-icon-failed = Tidak Bisa Memperbarui Ikon
community-art-pick-icon = Pilih Ikon Komunitas
community-art-pick-image = Pilih Gambar
community-art-unreadable = Gambar itu tidak bisa dibaca
