### id: machine-drafted, awaiting review by native speakers.

## Header and tabs

moderation-title = Moderasi
moderation-unnamed = Komunitas
moderation-epoch = Epoch { $epoch }
moderation-close = Tutup
moderation-tab-members = Anggota
moderation-tab-policies = Kebijakan
moderation-search = Cari anggota...

## Lengths of time

moderation-ago-unknown = tidak diketahui
moderation-ago-seconds = { $count } dtk
moderation-ago-minutes = { $count } mnt
moderation-ago-hours = { $count } j
moderation-ago-days = { $count } h
moderation-ago-years = { NUMBER($count, minimumFractionDigits: 1, maximumFractionDigits: 1) } th

## The raid warning

moderation-raid = Raid: { $count } akun ditandai.
moderation-raid-cohort = { $count } memposting “{ $sample }”.
moderation-raid-burst = { $count } bergabung dalam rentang { $span } satu sama lain.
moderation-raid-unticked = Mereka tidak dicentang, jadi merekalah yang dikeluarkan.
moderation-publishing = Menerbitkan. Biarkan ini terbuka sampai selesai.

## Counts across the top

moderation-stat-members = Anggota
moderation-stat-trusted = Tepercaya
moderation-stat-staff = Staf
moderation-stat-flagged = Ditandai

## The member list

moderation-filter-all = Semua
moderation-filter-removing = Dikeluarkan
moderation-filter-staying = Tetap
moderation-kept-note = Semua orang dipertahankan secara bawaan. Hapus centang seseorang untuk memutusnya saat rotasi berikutnya.
moderation-no-match = Tidak ada anggota yang cocok.
moderation-protected = Dilindungi
moderation-badge-owner = Pemilik
moderation-badge-you = Kamu
moderation-badge-staff = Staf
moderation-badge-regular = Reguler
moderation-badge-check = Periksa
moderation-meta-here = di sini <b>{ $age }</b>
moderation-meta-age-unknown = usia tidak diketahui
moderation-meta-messages = <b>{ $count }</b> pesan
moderation-meta-distinct = <b>{ $count }</b> berbeda
moderation-meta-via = lewat { $label }

## The footer

moderation-staying = <b>{ $count }</b> tetap
moderation-removing = <b>{ $count }</b> dikeluarkan
moderation-banlist = daftar blokir { $count }/{ $max }
moderation-revoke = Cabut { $count } undangan
moderation-no-invites = Tidak ada tautan undangan
moderation-remove-rotate = Keluarkan { $count } & rotasi
moderation-rotate = Rotasi kunci
moderation-ban-rotate-count = Blokir { $count } & rotasi
moderation-ban-rotate = Blokir & rotasi
moderation-banlist-full = Daftar blokir menampung { $max }; hanya { $room } slot yang kosong. Gunakan rotasi saja: tanpa batas.

## Confirming an action

moderation-revoke-title = Cabut setiap tautan undangan
moderation-revoke-text = Nonaktifkan semua { $count } tautan undangan publik? Siapa pun yang memegangnya tidak bisa lagi bergabung. Anggota yang ada tidak terpengaruh.
moderation-remove-title = Keluarkan anggota dan rotasi
moderation-remove-text = Keluarkan { $count } anggota dari komunitas, lalu buat epoch baru yang hanya bisa diikuti { $kept } anggota yang tersisa. Mereka dihapus dari daftar anggota semua orang dan kehilangan akses, tanpa diblokir.
moderation-remove-slow = Ini menerbitkan satu pengeluaran per anggota, jadi { $count } akan memakan waktu.
moderation-rotate-title = Rotasi kunci
moderation-rotate-text = Buat epoch baru untuk semua yang saat ini ada di komunitas. Gunakan ini saat tautan undangan bocor tetapi semua anggotanya asli.
moderation-links-live = { $count ->
    [1] 1 tautan undangan masih aktif. Siapa pun yang memegangnya bisa langsung bergabung kembali setelah ini. Cabut dulu.
   *[other] { $count } tautan undangan masih aktif. Siapa pun yang memegangnya bisa langsung bergabung kembali setelah ini. Cabut dulu.
}
moderation-ban-title = Blokir dan rotasi
moderation-ban-text = Blokir { $count } anggota dan rotasi kunci di sekitar mereka. Mereka ditambahkan ke daftar blokir, dicabut semua perannya, dan tidak bisa bergabung kembali sampai blokirnya dibuka.

## Progress and results

moderation-revoking = Mencabut tautan undangan…
moderation-revoked = { $count } tautan undangan dicabut
moderation-revoked-some = { $count } dicabut, { $failed } gagal
moderation-revoke-failed = Tidak bisa mencabut
moderation-banning = Memblokir { $count }…
moderation-removing-progress = Mengeluarkan { $done }/{ $total }
moderation-removing-percent = { $percent }% — biarkan ini terbuka sampai selesai.
moderation-rotating = Merotasi kunci…
moderation-banned = { $count } diblokir dan dirotasi.
moderation-removed = { $count } dikeluarkan dan dirotasi.
moderation-removed-refused = { $count } dikeluarkan dan dirotasi. { $refused } menolak.
moderation-rotated = Kunci dirotasi.
moderation-ban-failed = Tidak bisa memblokir
moderation-ban-unrotated = Diblokir, tetapi kunci TIDAK dirotasi
moderation-ban-unrotated-text = { $count } akun diblokir dan tidak bisa memposting. Akun itu masih memegang kunci saat ini dan bisa MEMBACA sampai rotasi berlangsung. Gunakan Rotasi kunci untuk menyelesaikannya.
moderation-remove-failed = Tidak bisa menyelesaikan pengeluaran
moderation-no-data = Tidak ada data moderasi.
