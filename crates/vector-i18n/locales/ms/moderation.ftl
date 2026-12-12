### ms: machine-drafted, awaiting review by native speakers.

## Header and tabs

moderation-title = Moderasi
moderation-unnamed = Komuniti
moderation-epoch = Epok { $epoch }
moderation-close = Tutup
moderation-tab-members = Ahli
moderation-tab-policies = Dasar
moderation-search = Cari ahli...

## Lengths of time, written short

moderation-ago-unknown = tidak diketahui
moderation-ago-seconds = { $count }s
moderation-ago-minutes = { $count }m
moderation-ago-hours = { $count }j
moderation-ago-days = { $count }h
moderation-ago-years = { NUMBER($count, minimumFractionDigits: 1, maximumFractionDigits: 1) }t

## The raid warning

moderation-raid = { $count ->
   *[other] Serbuan: { $count } akaun ditanda.
}
moderation-raid-cohort = { $count } menyiarkan “{ $sample }”.
moderation-raid-burst = { $count } menyertai dalam masa { $span } antara satu sama lain.
moderation-raid-unticked = Mereka bermula tanpa tanda, jadi merekalah yang akan dikeluarkan.
moderation-publishing = Menerbitkan. Biarkan ini terbuka sehingga selesai.

## Counts across the top

moderation-stat-members = Ahli
moderation-stat-trusted = Dipercayai
moderation-stat-staff = Kakitangan
moderation-stat-flagged = Ditanda

## The member list

moderation-filter-all = Semua orang
moderation-filter-removing = Dikeluarkan
moderation-filter-staying = Kekal
moderation-kept-note = Semua orang dikekalkan secara lalai. Nyahtanda seseorang untuk memutuskan mereka pada putaran seterusnya.
moderation-no-match = Tiada ahli sepadan.
moderation-protected = Dilindungi
moderation-badge-owner = Pemilik
moderation-badge-you = Anda
moderation-badge-staff = Kakitangan
moderation-badge-regular = Tetap
moderation-badge-check = Semak
moderation-meta-here = di sini <b>{ $age }</b>
moderation-meta-age-unknown = tempoh tidak diketahui
moderation-meta-messages = { $count ->
   *[other] <b>{ $count }</b> mesej
}
moderation-meta-distinct = <b>{ $count }</b> berbeza
moderation-meta-via = melalui { $label }

## The footer

moderation-staying = <b>{ $count }</b> kekal
moderation-removing = <b>{ $count }</b> dikeluarkan
moderation-banlist = senarai larangan { $count }/{ $max }
moderation-revoke = { $count ->
   *[other] Batalkan { $count } jemputan
}
moderation-no-invites = Tiada pautan jemputan
moderation-remove-rotate = Keluarkan { $count } & putar
moderation-rotate = Putar kunci
moderation-ban-rotate-count = Larang { $count } & putar
moderation-ban-rotate = Larang & putar
moderation-banlist-full = { $room ->
   *[other] Senarai larangan memuatkan { $max }; hanya { $room } tempat kosong. Putar sahaja sebaliknya: ia tiada had.
}

## Confirming an action

moderation-revoke-title = Batalkan setiap pautan jemputan
moderation-revoke-text = { $count ->
   *[other] Tamatkan { $count } pautan jemputan awam? Sesiapa yang memegangnya tidak lagi boleh menyertai. Ahli sedia ada tidak terjejas.
}
moderation-remove-title = Keluarkan ahli dan putar
moderation-remove-text = { $count ->
   *[other] Keluarkan { $count } ahli daripada komuniti, kemudian cipta epok baharu yang hanya boleh diikuti oleh { $kept } yang tinggal. Mereka digugurkan daripada senarai ahli semua orang dan kehilangan akses, tanpa dilarang.
}
moderation-remove-slow = Ini menerbitkan satu pengeluaran bagi setiap ahli, jadi { $count } akan mengambil sedikit masa.
moderation-rotate-title = Putar kunci
moderation-rotate-text = Cipta epok baharu untuk semua yang kini berada dalam komuniti. Gunakan ini apabila pautan jemputan bocor tetapi semua ahli adalah sebenar.
moderation-links-live = { $count ->
   *[other] { $count } pautan jemputan masih aktif. Sesiapa yang memegangnya boleh menyertai semula sebaik sahaja ini selesai. Batalkannya dahulu.
}
moderation-ban-title = Larang dan putar
moderation-ban-text = { $count ->
   *[other] Larang { $count } ahli dan putar kunci di sekeliling mereka. Mereka ditambah ke senarai larangan, dilucutkan sebarang peranan, dan tidak boleh menyertai semula sehingga larangan dibatalkan.
}

## Progress and results

moderation-revoking = Membatalkan pautan jemputan…
moderation-revoked = { $count ->
   *[other] { $count } pautan jemputan dibatalkan
}
moderation-revoked-some = { $count } dibatalkan, { $failed } gagal
moderation-revoke-failed = Tidak dapat membatalkan
moderation-banning = Melarang { $count }…
moderation-removing-progress = Mengeluarkan { $done }/{ $total }
moderation-removing-percent = { $percent }% — biarkan ini terbuka sehingga selesai.
moderation-rotating = Memutar kunci…
moderation-banned = { $count } dilarang dan kunci diputar.
moderation-removed = { $count } dikeluarkan dan kunci diputar.
moderation-removed-refused = { $count } dikeluarkan dan kunci diputar. { $refused } menolak.
moderation-rotated = Kunci diputar.
moderation-ban-failed = Tidak dapat melarang
moderation-ban-unrotated = Dilarang, tetapi kunci TIDAK diputar
moderation-ban-unrotated-text = { $count ->
   *[other] { $count } akaun dilarang dan tidak boleh menyiarkan. Ia masih memegang kunci semasa dan boleh MEMBACA sehingga putaran berlaku. Gunakan Putar kunci untuk menyelesaikannya.
}
moderation-remove-failed = Tidak dapat melengkapkan pengeluaran
moderation-no-data = Tiada data moderasi.
