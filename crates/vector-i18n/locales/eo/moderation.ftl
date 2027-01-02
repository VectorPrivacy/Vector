### eo: machine-drafted, awaiting review by native speakers.

moderation-title = Moderigado

moderation-unnamed = Komunumo

moderation-epoch = Epoko { $epoch }

moderation-close = Fermi

moderation-tab-members = Membroj

moderation-tab-policies = Regularoj

moderation-search = Serĉi membrojn…

moderation-ago-unknown = nekonata

moderation-ago-seconds = { $count } s

moderation-ago-minutes = { $count } min

moderation-ago-hours = { $count } h

moderation-ago-days = { $count } t

moderation-ago-years = { NUMBER($count, minimumFractionDigits: 1, maximumFractionDigits: 1) } j

moderation-raid = { $count ->
    [one] Invado: { $count } suspektata konto.
   *[other] Invado: { $count } suspektataj kontoj.
}

moderation-raid-cohort = { $count } skribis “{ $sample }”.

moderation-raid-burst = { $count } aliĝis ene de { $span }.

moderation-raid-unticked = Ili komence estas malmarkitaj, do forigotaj estas ĝuste ili.

moderation-publishing = Publikigado. Ne fermu ĉi tion antaŭ la fino.

moderation-stat-members = Membroj

moderation-stat-trusted = Fidataj

moderation-stat-staff = Teamo

moderation-stat-flagged = Suspektataj

moderation-filter-all = Ĉiuj

moderation-filter-removing = Forigotaj

moderation-filter-staying = Restantaj

moderation-kept-note = Komence restas ĉiuj. Malmarku tiujn, kiuj perdu sian aliron ĉe la sekva renovigo de ŝlosiloj.

moderation-no-match = Neniu membro trovita.

moderation-protected = Protektata

moderation-badge-owner = Posedanto

moderation-badge-you = Vi

moderation-badge-staff = Teamo

moderation-badge-regular = Kutimulo

moderation-badge-check = Kontrolinda

moderation-meta-here = jam <b>{ $age }</b> ĉi tie

moderation-meta-age-unknown = aliĝdato nekonata

moderation-meta-messages = { $count ->
    [one] <b>{ $count }</b> mesaĝo
   *[other] <b>{ $count }</b> mesaĝoj
}

moderation-meta-distinct = <b>{ $count }</b> malsamaj

moderation-meta-via = per { $label }

moderation-staying = restantaj: <b>{ $count }</b>

moderation-removing = forigotaj: <b>{ $count }</b>

moderation-banlist = forbaritaj { $count }/{ $max }

moderation-revoke = { $count ->
    [one] Nuligi { $count } inviton
   *[other] Nuligi { $count } invitojn
}

moderation-no-invites = Neniuj invitligiloj

moderation-remove-rotate = Forigi { $count } kaj renovigi

moderation-rotate = Renovigi ŝlosilojn

moderation-ban-rotate-count = Forbari { $count } kaj renovigi

moderation-ban-rotate = Forbari kaj renovigi

moderation-banlist-full = { $room ->
    [one] La listo de forbaritoj povas enteni { $max }, kaj restas nur { $room } libera loko. Anstataŭe forigu kaj renovigu la ŝlosilojn: tio ne havas limon.
   *[other] La listo de forbaritoj povas enteni { $max }, kaj restas nur { $room } liberaj lokoj. Anstataŭe forigu kaj renovigu la ŝlosilojn: tio ne havas limon.
}

moderation-revoke-title = Nuligi ĉiujn invitligilojn

moderation-revoke-text = { $count ->
    [one] Ĉu nuligi la publikan invitligilon? Neniu plu povos aliĝi per ĝi. Por la nunaj membroj nenio ŝanĝiĝos.
   *[other] Ĉu nuligi ĉiujn { $count } publikajn invitligilojn? Neniu plu povos aliĝi per ili. Por la nunaj membroj nenio ŝanĝiĝos.
}

moderation-remove-title = Forigi membrojn kaj renovigi ŝlosilojn

moderation-remove-text = { $count ->
    [one] { $count } membro foriĝos el la komunumo, kaj poste kreiĝos novaj ŝlosiloj nur por la { $kept } restantaj. La forigito malaperos el ĉies membrolisto kaj perdos sian aliron, sed ne estos forbarita.
   *[other] { $count } membroj foriĝos el la komunumo, kaj poste kreiĝos novaj ŝlosiloj nur por la { $kept } restantaj. La forigitoj malaperos el ĉies membrolisto kaj perdos sian aliron, sed ne estos forbaritaj.
}

moderation-remove-slow = Ĉiu forigo publikiĝas aparte, do { $count } daŭros iom da tempo.

moderation-rotate-title = Renovigi ŝlosilojn

moderation-rotate-text = Kreas novajn ŝlosilojn por ĉiuj, kiuj nun estas en la komunumo. Uzu tion, se invitligilo tro disvastiĝis, sed ĉiuj membroj estas veraj homoj.

moderation-links-live = { $count ->
    [one] { $count } invitligilo ankoraŭ validas. Per ĝi oni povos tuj poste reveni. Unue nuligu ĝin.
   *[other] { $count } invitligiloj ankoraŭ validas. Per ili oni povos tuj poste reveni. Unue nuligu ilin.
}

moderation-ban-title = Forbari kaj renovigi ŝlosilojn

moderation-ban-text = { $count ->
    [one] Ĉu forbari { $count } membron kaj renovigi la ŝlosilojn? La forbarito perdos ĉiujn rolojn kaj ne povos reveni, ĝis vi nuligos la forbaron.
   *[other] Ĉu forbari { $count } membrojn kaj renovigi la ŝlosilojn? La forbaritoj perdos ĉiujn rolojn kaj ne povos reveni, ĝis vi nuligos la forbaron.
}

moderation-revoking = Nuligado de invitligiloj…

moderation-revoked = { $count ->
    [one] { $count } invitligilo nuligita
   *[other] { $count } invitligiloj nuligitaj
}

moderation-revoked-some = Nuligitaj: { $count }, malsukcesaj: { $failed }

moderation-revoke-failed = Ne eblis nuligi

moderation-banning = Forbarado de { $count }…

moderation-removing-progress = Forigado: { $done }/{ $total }

moderation-removing-percent = { $percent }%. Ne fermu ĉi tion antaŭ la fino.

moderation-rotating = Renovigado de ŝlosiloj…

moderation-banned = Forbaritaj: { $count }. Ŝlosiloj renovigitaj.

moderation-removed = Forigitaj: { $count }. Ŝlosiloj renovigitaj.

moderation-removed-refused = Forigitaj: { $count }. Ŝlosiloj renovigitaj. Rifuzis: { $refused }.

moderation-rotated = Ŝlosiloj renovigitaj.

moderation-ban-failed = Ne eblis forbari

moderation-ban-unrotated = Forbaro sukcesis, sed la ŝlosiloj NE renoviĝis

moderation-ban-unrotated-text = { $count ->
    [one] { $count } konto estas forbarita kaj ne povas skribi. Sed ĝi ankoraŭ havas la nunan ŝlosilon kaj povas LEGI, ĝis la ŝlosiloj renoviĝos. Uzu “Renovigi ŝlosilojn” por fini.
   *[other] { $count } kontoj estas forbaritaj kaj ne povas skribi. Sed ili ankoraŭ havas la nunan ŝlosilon kaj povas LEGI, ĝis la ŝlosiloj renoviĝos. Uzu “Renovigi ŝlosilojn” por fini.
}

moderation-remove-failed = Ne eblis fini la forigon

moderation-no-data = Neniuj datumoj pri moderigado.
