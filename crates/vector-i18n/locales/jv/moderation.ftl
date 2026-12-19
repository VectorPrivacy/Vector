### jv: machine-drafted, awaiting review by native speakers.

moderation-title = Moderasi

moderation-unnamed = Komunitas

moderation-epoch = Epoch { $epoch }

moderation-close = Tutup

moderation-tab-members = Anggota

moderation-tab-policies = Kebijakan

moderation-search = Goleki anggota...

moderation-ago-unknown = ora dingerteni

moderation-ago-seconds = { $count }d

moderation-ago-minutes = { $count }m

moderation-ago-hours = { $count }j

moderation-ago-days = { $count }d

moderation-ago-years = { NUMBER($count, minimumFractionDigits: 1, maximumFractionDigits: 1) }th

moderation-raid = { $count ->
   *[other] Raid: { $count } akun ditandhani.
}

moderation-raid-cohort = { $count } ngirim “{ $sample }”.

moderation-raid-burst = { $count } melu ing jarak { $span }.

moderation-raid-unticked = Dheweke diwiwiti tanpa centhang, mula dheweke sing bakal disingkirake.

moderation-publishing = Lagi nerbitake. Aja ditutup nganti rampung.

moderation-stat-members = Anggota

moderation-stat-trusted = Dipercaya

moderation-stat-staff = Staf

moderation-stat-flagged = Ditandhani

moderation-filter-all = Kabeh

moderation-filter-removing = Disingkirake

moderation-filter-staying = Tetep

moderation-kept-note = Kabeh dijaga kanthi bawaan. Copot centhang wong kanggo mungkasi aksese ing rotasi sabanjure.

moderation-no-match = Ora ana anggota sing cocog.

moderation-protected = Dilindhungi

moderation-badge-owner = Pemilik

moderation-badge-you = Kowe

moderation-badge-staff = Staf

moderation-badge-regular = Biasa

moderation-badge-check = Priksa

moderation-meta-here = ing kene <b>{ $age }</b>

moderation-meta-age-unknown = umur ora dingerteni

moderation-meta-messages = { $count ->
   *[other] <b>{ $count }</b> pesen
}

moderation-meta-distinct = <b>{ $count }</b> beda

moderation-meta-via = liwat { $label }

moderation-staying = <b>{ $count }</b> tetep

moderation-removing = <b>{ $count }</b> disingkirake

moderation-banlist = dhaptar blokir { $count }/{ $max }

moderation-revoke = { $count ->
   *[other] Cabut { $count } undhangan
}

moderation-no-invites = Ora ana link undhangan

moderation-remove-rotate = Singkirake { $count } & rotasi

moderation-rotate = Rotasi kunci

moderation-ban-rotate-count = Blokir { $count } & rotasi

moderation-ban-rotate = Blokir & rotasi

moderation-banlist-full = { $room ->
   *[other] Dhaptar blokir isine { $max }; mung { $room } slot sing kosong. Luwih becik rotasi: ora ana watese.
}

moderation-revoke-title = Cabut kabeh link undhangan

moderation-revoke-text = { $count ->
   *[other] Pensiunake kabeh { $count } link undhangan umum? Sapa wae sing nyekel ora bisa melu maneh. Anggota sing wis ana ora kena pengaruh.
}

moderation-remove-title = Singkirake anggota lan rotasi

moderation-remove-text = { $count ->
   *[other] Singkirake { $count } anggota saka komunitas, banjur gawe epoch anyar sing mung bisa dituruti { $kept } sing isih ana. Dheweke dibusak saka dhaptar anggota kabeh wong lan kelangan akses, tanpa diblokir.
}

moderation-remove-slow = Iki nerbitake siji penyingkiran saben anggota, mula { $count } bakal suwe.

moderation-rotate-title = Rotasi kunci

moderation-rotate-text = Gawe epoch anyar kanggo kabeh wong sing saiki ana ing komunitas. Gunakake iki yen link undhangan bocor nanging kabeh anggota asli.

moderation-links-live = { $count ->
   *[other] { $count } link undhangan isih aktif. Sapa wae sing nyekel bisa melu maneh sawise iki. Cabut dhisik.
}

moderation-ban-title = Blokir lan rotasi

moderation-ban-text = { $count ->
   *[other] Blokir { $count } anggota lan rotasi kunci ngubengi dheweke. Dheweke ditambah menyang dhaptar blokir, kelangan peran apa wae, lan ora bisa melu maneh nganti blokire dibukak.
}

moderation-revoking = Nyabut link undhangan…

moderation-revoked = { $count ->
   *[other] { $count } link undhangan dicabut
}

moderation-revoked-some = { $count } dicabut, { $failed } gagal

moderation-revoke-failed = Ora bisa nyabut

moderation-banning = Mblokir { $count }…

moderation-removing-progress = Nyingkirake { $done }/{ $total }

moderation-removing-percent = { $percent }% — aja ditutup nganti rampung.

moderation-rotating = Rotasi kunci…

moderation-banned = { $count } diblokir lan dirotasi.

moderation-removed = { $count } disingkirake lan dirotasi.

moderation-removed-refused = { $count } disingkirake lan dirotasi. { $refused } nolak.

moderation-rotated = Kunci wis dirotasi.

moderation-ban-failed = Ora bisa mblokir

moderation-ban-unrotated = Diblokir, nanging kunci ORA dirotasi

moderation-ban-unrotated-text = { $count ->
   *[other] { $count } akun diblokir lan ora bisa ngirim. Isih nyekel kunci saiki lan bisa MACA nganti rotasi rampung. Gunakake Rotasi kunci kanggo nuntasake.
}

moderation-remove-failed = Ora bisa nuntasake penyingkiran

moderation-no-data = Ora ana data moderasi.
