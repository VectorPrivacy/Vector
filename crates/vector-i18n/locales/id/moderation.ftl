### id: machine-drafted, awaiting review by native speakers.

## Header and tabs

moderation-title = Moderasi
moderation-unnamed = Komunitas
moderation-epoch = Epoch { $epoch }
moderation-close = Tutup
moderation-tab-members = Anggota
moderation-tab-policies = Aturan
moderation-search = Cari anggota...

## Lengths of time

moderation-ago-unknown = tidak diketahui
moderation-ago-seconds = { $count } dtk
moderation-ago-minutes = { $count } mnt
moderation-ago-hours = { $count } jam
moderation-ago-days = { $count } hr
moderation-ago-years = { NUMBER($count, minimumFractionDigits: 1, maximumFractionDigits: 1) } thn

## The raid warning

moderation-raid = Raid: { $count } akun ditandai.
moderation-raid-cohort = { $count } akun mengirim “{ $sample }”.
moderation-raid-burst = { $count } akun bergabung dalam rentang { $span }.
moderation-raid-unticked = Centangnya sudah dilepas, jadi merekalah yang akan dikeluarkan.
moderation-publishing = Sedang dikirim. Jangan tutup jendela ini sampai selesai.

## Counts across the top

moderation-stat-members = Anggota
moderation-stat-trusted = Tepercaya
moderation-stat-staff = Staf
moderation-stat-flagged = Ditandai

## The member list

moderation-filter-all = Semua
moderation-filter-removing = Dikeluarkan
moderation-filter-staying = Tetap
moderation-kept-note = Awalnya semua orang dipertahankan. Hapus centang pada anggota yang ingin kamu putus aksesnya saat kunci diganti.
moderation-no-match = Tidak ada anggota yang cocok.
moderation-protected = Dilindungi
moderation-badge-owner = Pemilik
moderation-badge-you = Kamu
moderation-badge-staff = Staf
moderation-badge-regular = Biasa
moderation-badge-check = Perlu dicek
moderation-meta-here = <b>{ $age }</b> di sini
moderation-meta-age-unknown = lama bergabung tidak diketahui
moderation-meta-messages = <b>{ $count }</b> pesan
moderation-meta-distinct = <b>{ $count }</b> berbeda
moderation-meta-via = lewat { $label }

## The footer

moderation-staying = <b>{ $count }</b> bertahan
moderation-removing = <b>{ $count }</b> dikeluarkan
moderation-banlist = daftar ban { $count }/{ $max }
moderation-revoke = Cabut { $count } undangan
moderation-no-invites = Tidak ada tautan undangan
moderation-remove-rotate = Keluarkan { $count } & ganti kunci
moderation-rotate = Ganti kunci
moderation-ban-rotate-count = Ban { $count } & ganti kunci
moderation-ban-rotate = Ban & ganti kunci
moderation-banlist-full = Daftar ban memuat paling banyak { $max } orang dan hanya tersisa { $room } tempat. Ganti kunci saja: jumlahnya tidak dibatasi.

## Confirming an action

moderation-revoke-title = Cabut semua tautan undangan
moderation-revoke-text = Nonaktifkan { $count } tautan undangan publik? Orang yang punya tautannya tidak akan bisa bergabung lagi. Anggota yang sudah ada tidak terpengaruh.
moderation-remove-title = Keluarkan anggota dan ganti kunci
moderation-remove-text = Keluarkan { $count } anggota dari komunitas, lalu buat kunci baru yang hanya bisa dipakai { $kept } anggota yang tersisa. Mereka hilang dari daftar anggota semua orang dan kehilangan akses, tetapi tidak di-ban.
moderation-remove-slow = Anggota dikeluarkan satu per satu, jadi untuk { $count } orang ini butuh waktu.
moderation-rotate-title = Ganti kunci
moderation-rotate-text = Buat kunci baru untuk semua anggota komunitas saat ini. Pakai ini kalau tautan undangan bocor, tetapi semua anggotanya memang asli.
moderation-links-live = { $count } tautan undangan masih aktif. Siapa pun yang punya tautannya bisa langsung bergabung lagi setelah ini. Cabut dulu tautannya.
moderation-ban-title = Ban dan ganti kunci
moderation-ban-text = Ban { $count } anggota dan ganti kunci tanpa mereka. Mereka masuk daftar ban, kehilangan semua perannya, dan tidak bisa bergabung lagi sampai ban-nya dibatalkan.

## Progress and results

moderation-revoking = Mencabut tautan undangan…
moderation-revoked = { $count } tautan undangan dicabut
moderation-revoked-some = { $count } dicabut, { $failed } gagal
moderation-revoke-failed = Tidak bisa dicabut
moderation-banning = Mem-ban { $count } anggota…
moderation-removing-progress = Mengeluarkan { $done }/{ $total }
moderation-removing-percent = { $percent }%. Jangan tutup jendela ini sampai selesai.
moderation-rotating = Mengganti kunci…
moderation-banned = { $count } anggota di-ban dan kunci diganti.
moderation-removed = { $count } anggota dikeluarkan dan kunci diganti.
moderation-removed-refused = { $count } anggota dikeluarkan dan kunci diganti. { $refused } gagal dikeluarkan.
moderation-rotated = Kunci sudah diganti.
moderation-ban-failed = Gagal mem-ban
moderation-ban-unrotated = Sudah di-ban, tetapi kuncinya BELUM diganti
moderation-ban-unrotated-text = { $count } akun sudah di-ban dan tidak bisa mengirim pesan. Namun, mereka masih punya kunci yang sekarang dan tetap bisa MEMBACA sampai kunci diganti. Pilih “Ganti kunci” untuk menuntaskannya.
moderation-remove-failed = Pengeluaran anggota tidak selesai
moderation-no-data = Tidak ada data moderasi.
