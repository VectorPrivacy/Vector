### jv: machine-drafted, awaiting review by native speakers.

policies-relaxed = Longgar
    .desc = Rong kena ing siji pesen sadurunge ngandhani apa-apa, kanthi keyakinan sing luwih endhek.

policies-balanced = Seimbang
    .desc = Siji kena wis cukup, kanthi keyakinan bawaan cithakan iki.

policies-strict = Ketat
    .desc = Siji kena wis cukup, kanthi keyakinan sing luwih dhuwur.

policies-sensitivity = Sensitivitas

policies-sensitivity-intro = Sensitivitas nyetel pira sing dibutuhake kanggo ngaktifake aturan, lan sepira yakin asile.

policies-sensitivity-relaxed = Longgar: rong kena ing siji pesen, kanthi keyakinan luwih endhek.

policies-sensitivity-balanced = Seimbang: siji kena, kanthi keyakinan bawaan cithakan.

policies-sensitivity-strict = Ketat: siji kena, kanthi keyakinan luwih dhuwur.

policies-not-ready = Kebijakan iki durung siap.

policies-no-rules = Tambah paling ora siji aturan sadurunge pratinjau.

policies-no-domains = Salah siji aturanmu ora duwe domain.

policies-no-words = Salah siji aturanmu ora duwe tembung.

policies-invalid = Kebijakan iki ora sah.

policies-save-failed = Ora bisa nyimpen kebijakan

policies-builtin = Bawaan Vector

policies-builtin-running = Ngawasi gelombang raid · mlaku

policies-builtin-replaced = Diganti versimu dhewe ing ngisor.

policies-inspect = Deleng aturane

policies-active = { $count ->
   *[other] { $count } aturan · aktif
}

policies-paused = { $count ->
   *[other] { $count } aturan · dijeda
}

policies-not-running = Ora mlaku: { $reason }

policies-not-running-invalid = Ora mlaku: ora sah

policies-templates = Miwiti saka cithakan

policies-catches = Nangkep: { $example }

policies-after-another = mung sawise aturan liyane kena

policies-no-channels = Komunitas iki ora duwe kanal.

policies-loading-channels = Mbukak kanal…

policies-words-placeholder = siji tembung saben baris

policies-spoiler-placeholder = Filter spoiler

policies-preview-failed = Durung siap: { $reason }

policies-preview-head = Sajrone 7 dina pungkasan iki bakal nandhani { $count ->
   *[other] <b>{ $count }</b> anggota
} lan ngutip { $cited ->
   *[other] <b>{ $cited }</b> pesen
}.

policies-preview-nothing = { $count ->
   *[other] Dipriksa marang { $count } pesen, lan ora ana sing kena aturan iki. Biasane kabar becik, nanging uga tegese pratinjau ora bisa ngandhani apa aturane mlaku. Coba tembung sing kowe ngerti wis tau dienggo wong.
}

policies-shielded-name = { $count ->
   *[other] { $name } ({ $count } pesen)
}

policies-shielded = { $count ->
   *[other] { $count } anggota dipercaya uga cocog karo aturan iki lan mung ditulung dening kedudukane: { $names }. Yen aturan iki kanggo para raider, berarti nangkep obrolan biasa.
}

policies-unchecked = Ora dipriksa ing kene: { $rules }

policies-suspected = { $score } · dicurigai

policies-provable = { $score } · kabukten

policies-checking = Mriksa riwayat nyata…

policies-preview = Pratinjau ing riwayat nyata

policies-enable = Aktifake kebijakan iki

policies-preview-first = Pratinjau sadurunge Ngaktifake
