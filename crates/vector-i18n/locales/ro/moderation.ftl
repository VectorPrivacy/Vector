### ro: machine-drafted, awaiting review by native speakers.

moderation-title = Moderare

moderation-unnamed = Comunitate

moderation-epoch = Epoca { $epoch }

moderation-close = Închide

moderation-tab-members = Membri

moderation-tab-policies = Politici

moderation-search = Caută membri...

moderation-ago-unknown = necunoscut

moderation-ago-seconds = { $count } s

moderation-ago-minutes = { $count } min

moderation-ago-hours = { $count } h

moderation-ago-days = { $count } z

moderation-ago-years = { NUMBER($count, minimumFractionDigits: 1, maximumFractionDigits: 1) } a

moderation-raid = { $count ->
    [one] Raid: { $count } cont marcat.
    [few] Raid: { $count } conturi marcate.
   *[other] Raid: { $count } de conturi marcate.
}

moderation-raid-cohort = { $count } au postat „{ $sample }”.

moderation-raid-burst = { $count } s-au alăturat la mai puțin de { $span } unul de celălalt.

moderation-raid-unticked = Încep nebifați, deci sunt cei care vor fi eliminați.

moderation-publishing = Se publică. Lasă această fereastră deschisă până se termină.

moderation-stat-members = Membri

moderation-stat-trusted = De încredere

moderation-stat-staff = Personal

moderation-stat-flagged = Marcați

moderation-filter-all = Toți

moderation-filter-removing = Eliminați

moderation-filter-staying = Rămân

moderation-kept-note = Toți sunt păstrați implicit. Debifează pe cineva pentru a-l exclude la următoarea rotire.

moderation-no-match = Niciun membru nu se potrivește.

moderation-protected = Protejat

moderation-badge-owner = Proprietar

moderation-badge-you = Tu

moderation-badge-staff = Personal

moderation-badge-regular = Obișnuit

moderation-badge-check = Verifică

moderation-meta-here = aici de <b>{ $age }</b>

moderation-meta-age-unknown = vechime necunoscută

moderation-meta-messages = { $count ->
    [one] <b>{ $count }</b> msg
    [few] <b>{ $count }</b> msg
   *[other] <b>{ $count }</b> msg
}

moderation-meta-distinct = <b>{ $count }</b> distincte

moderation-meta-via = prin { $label }

moderation-staying = <b>{ $count }</b> rămân

moderation-removing = <b>{ $count }</b> eliminați

moderation-banlist = listă de interziceri { $count }/{ $max }

moderation-revoke = { $count ->
    [one] Revocă { $count } invitație
    [few] Revocă { $count } invitații
   *[other] Revocă { $count } de invitații
}

moderation-no-invites = Niciun link de invitație

moderation-remove-rotate = Elimină { $count } și rotește

moderation-rotate = Rotește cheile

moderation-ban-rotate-count = Interzice { $count } și rotește

moderation-ban-rotate = Interzice și rotește

moderation-banlist-full = { $room ->
    [one] Lista de interziceri conține { $max }; este liber doar { $room } loc. Rotește în schimb: nu are limită.
    [few] Lista de interziceri conține { $max }; sunt libere doar { $room } locuri. Rotește în schimb: nu are limită.
   *[other] Lista de interziceri conține { $max }; sunt libere doar { $room } de locuri. Rotește în schimb: nu are limită.
}

moderation-revoke-title = Revocă toate linkurile de invitație

moderation-revoke-text = { $count ->
    [one] Retragi linkul public de invitație? Cine îl deține nu se mai poate alătura. Membrii existenți nu sunt afectați.
    [few] Retragi toate cele { $count } linkuri publice de invitație? Cine deține unul nu se mai poate alătura. Membrii existenți nu sunt afectați.
   *[other] Retragi toate cele { $count } de linkuri publice de invitație? Cine deține unul nu se mai poate alătura. Membrii existenți nu sunt afectați.
}

moderation-remove-title = Elimină membri și rotește

moderation-remove-text = { $count ->
    [one] Elimini { $count } membru din comunitate, apoi se creează o epocă nouă pe care o pot urma doar cei { $kept } rămași. Este scos din lista de membri a tuturor și pierde accesul, fără a fi interzis.
    [few] Elimini { $count } membri din comunitate, apoi se creează o epocă nouă pe care o pot urma doar cei { $kept } rămași. Sunt scoși din lista de membri a tuturor și pierd accesul, fără a fi interziși.
   *[other] Elimini { $count } de membri din comunitate, apoi se creează o epocă nouă pe care o pot urma doar cei { $kept } rămași. Sunt scoși din lista de membri a tuturor și pierd accesul, fără a fi interziși.
}

moderation-remove-slow = Aceasta publică câte o eliminare pe membru, deci { $count } vor dura ceva timp.

moderation-rotate-title = Rotește cheile

moderation-rotate-text = Creează o epocă nouă pentru toți cei aflați acum în comunitate. Folosește-o când un link de invitație a fost scurs, dar toți membrii sunt reali.

moderation-links-live = { $count ->
    [one] 1 link de invitație este încă activ. Cine îl deține se poate realătura imediat după asta. Revocă-l mai întâi.
    [few] { $count } linkuri de invitație sunt încă active. Cine deține unul se poate realătura imediat după asta. Revocă-le mai întâi.
   *[other] { $count } de linkuri de invitație sunt încă active. Cine deține unul se poate realătura imediat după asta. Revocă-le mai întâi.
}

moderation-ban-title = Interzice și rotește

moderation-ban-text = { $count ->
    [one] Interzici { $count } membru și rotești cheile în jurul lui. Este adăugat pe lista de interziceri, pierde orice rol și nu se poate realătura până nu este deblocat.
    [few] Interzici { $count } membri și rotești cheile în jurul lor. Sunt adăugați pe lista de interziceri, pierd orice rol și nu se pot realătura până nu sunt deblocați.
   *[other] Interzici { $count } de membri și rotești cheile în jurul lor. Sunt adăugați pe lista de interziceri, pierd orice rol și nu se pot realătura până nu sunt deblocați.
}

moderation-revoking = Se revocă linkurile de invitație…

moderation-revoked = { $count ->
    [one] A fost revocat { $count } link de invitație
    [few] Au fost revocate { $count } linkuri de invitație
   *[other] Au fost revocate { $count } de linkuri de invitație
}

moderation-revoked-some = Revocate: { $count }, eșuate: { $failed }

moderation-revoke-failed = Nu s-a putut revoca

moderation-banning = Se interzic { $count }…

moderation-removing-progress = Se elimină { $done }/{ $total }

moderation-removing-percent = { $percent }% — lasă această fereastră deschisă până se termină.

moderation-rotating = Se rotesc cheile…

moderation-banned = Interziși: { $count }, cu rotire.

moderation-removed = Eliminați: { $count }, cu rotire.

moderation-removed-refused = Eliminați: { $count }, cu rotire. { $refused } refuzați.

moderation-rotated = Chei rotite.

moderation-ban-failed = Interdicția nu a reușit

moderation-ban-unrotated = Interzis, dar cheile NU au fost rotite

moderation-ban-unrotated-text = { $count ->
    [one] Contul { $count } este interzis și nu poate posta. Încă deține cheia curentă și poate CITI până când se face o rotire. Folosește Rotește cheile pentru a termina.
    [few] Cele { $count } conturi sunt interzise și nu pot posta. Încă dețin cheia curentă și pot CITI până când se face o rotire. Folosește Rotește cheile pentru a termina.
   *[other] Cele { $count } de conturi sunt interzise și nu pot posta. Încă dețin cheia curentă și pot CITI până când se face o rotire. Folosește Rotește cheile pentru a termina.
}

moderation-remove-failed = Eliminarea nu a putut fi finalizată

moderation-no-data = Nicio dată de moderare.
