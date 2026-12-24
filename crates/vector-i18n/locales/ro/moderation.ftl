### ro: machine-drafted, awaiting review by native speakers.

moderation-title = Moderare

moderation-unnamed = Comunitate

moderation-epoch = Versiunea cheilor { $epoch }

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

moderation-raid-cohort = { $count } au scris „{ $sample }”.

moderation-raid-burst = { $count } au intrat în decurs de { $span }.

moderation-raid-unticked = Apar nebifate: sunt conturile care vor fi eliminate.

moderation-publishing = Se publică. Lasă această fereastră deschisă până se termină.

moderation-stat-members = Membri

moderation-stat-trusted = De încredere

moderation-stat-staff = Echipă

moderation-stat-flagged = Marcați

moderation-filter-all = Toți

moderation-filter-removing = Ies

moderation-filter-staying = Rămân

moderation-kept-note = Implicit rămân toți. Debifează pe cineva ca să piardă accesul la următoarea reînnoire a cheilor.

moderation-no-match = Niciun membru nu se potrivește.

moderation-protected = Protejat

moderation-badge-owner = Proprietar

moderation-badge-you = Tu

moderation-badge-staff = Echipă

moderation-badge-regular = Obișnuit

moderation-badge-check = De verificat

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

moderation-removing = <b>{ $count }</b> ies

moderation-banlist = listă de banuri { $count }/{ $max }

moderation-revoke = { $count ->
    [one] Revocă { $count } invitație
    [few] Revocă { $count } invitații
   *[other] Revocă { $count } de invitații
}

moderation-no-invites = Niciun link de invitație

moderation-remove-rotate = Elimină { $count } și reînnoiește cheile

moderation-rotate = Reînnoiește cheile

moderation-ban-rotate-count = Dă ban la { $count } și reînnoiește cheile

moderation-ban-rotate = Dă ban și reînnoiește cheile

moderation-banlist-full = { $room ->
    [one] În lista de banuri încap { $max } și mai este doar { $room } loc. Mai bine reînnoiește cheile: acolo nu e limită.
    [few] În lista de banuri încap { $max } și mai sunt doar { $room } locuri. Mai bine reînnoiește cheile: acolo nu e limită.
   *[other] În lista de banuri încap { $max } și mai sunt doar { $room } de locuri. Mai bine reînnoiește cheile: acolo nu e limită.
}

moderation-revoke-title = Revocă toate linkurile de invitație

moderation-revoke-text = { $count ->
    [one] Revoci linkul public de invitație? Cine îl are nu mai poate intra. Pentru membrii actuali nu se schimbă nimic.
    [few] Revoci toate cele { $count } linkuri publice de invitație? Cine are unul nu mai poate intra. Pentru membrii actuali nu se schimbă nimic.
   *[other] Revoci toate cele { $count } de linkuri publice de invitație? Cine are unul nu mai poate intra. Pentru membrii actuali nu se schimbă nimic.
}

moderation-remove-title = Elimină membri și reînnoiește cheile

moderation-remove-text = { $count ->
    [one] { $count } membru iese din comunitate și cheile se reînnoiesc, astfel încât doar cei { $kept } rămași pot citi în continuare. Dispare din lista de membri și pierde accesul, dar nu primește ban.
    [few] { $count } membri ies din comunitate și cheile se reînnoiesc, astfel încât doar cei { $kept } rămași pot citi în continuare. Dispar din lista de membri și pierd accesul, dar nu primesc ban.
   *[other] { $count } de membri ies din comunitate și cheile se reînnoiesc, astfel încât doar cei { $kept } rămași pot citi în continuare. Dispar din lista de membri și pierd accesul, dar nu primesc ban.
}

moderation-remove-slow = Se publică o eliminare pentru fiecare membru, deci cu { $count } va dura ceva.

moderation-rotate-title = Reînnoiește cheile

moderation-rotate-text = Reînnoiește cheile pentru toți membrii actuali. Folosește asta dacă a scăpat un link de invitație, dar toți membrii sunt de încredere.

moderation-links-live = { $count ->
    [one] Încă este activ 1 link de invitație. Cine îl are poate intra din nou imediat după asta. Revocă-l întâi.
    [few] Încă sunt active { $count } linkuri de invitație. Cine are unul poate intra din nou imediat după asta. Revocă-le întâi.
   *[other] Încă sunt active { $count } de linkuri de invitație. Cine are unul poate intra din nou imediat după asta. Revocă-le întâi.
}

moderation-ban-title = Dă ban și reînnoiește cheile

moderation-ban-text = { $count ->
    [one] { $count } membru primește ban și cheile se reînnoiesc fără el. Ajunge pe lista de banuri, pierde toate rolurile și nu mai poate reveni până nu i se scoate banul.
    [few] { $count } membri primesc ban și cheile se reînnoiesc fără ei. Ajung pe lista de banuri, pierd toate rolurile și nu mai pot reveni până nu li se scoate banul.
   *[other] { $count } de membri primesc ban și cheile se reînnoiesc fără ei. Ajung pe lista de banuri, pierd toate rolurile și nu mai pot reveni până nu li se scoate banul.
}

moderation-revoking = Se revocă linkurile de invitație…

moderation-revoked = { $count ->
    [one] A fost revocat { $count } link de invitație
    [few] Au fost revocate { $count } linkuri de invitație
   *[other] Au fost revocate { $count } de linkuri de invitație
}

moderation-revoked-some = Revocate: { $count }, eșuate: { $failed }

moderation-revoke-failed = Nu s-a putut revoca

moderation-banning = Se dă ban: { $count }…

moderation-removing-progress = Se elimină { $done }/{ $total }

moderation-removing-percent = { $percent }% — lasă această fereastră deschisă până se termină.

moderation-rotating = Se reînnoiesc cheile…

moderation-banned = Cu ban: { $count }. Chei reînnoite.

moderation-removed = Eliminați: { $count }. Chei reînnoite.

moderation-removed-refused = Eliminați: { $count }. Chei reînnoite. Neeliminați: { $refused }.

moderation-rotated = Chei reînnoite.

moderation-ban-failed = Nu s-a putut da ban

moderation-ban-unrotated = Ban aplicat, dar cheile NU au fost reînnoite

moderation-ban-unrotated-text = { $count ->
    [one] Contul ({ $count }) are ban și nu poate scrie, dar încă are cheia curentă și poate CITI până se reînnoiesc cheile. Folosește „Reînnoiește cheile” ca să termini.
    [few] Cele { $count } conturi au ban și nu pot scrie, dar încă au cheia curentă și pot CITI până se reînnoiesc cheile. Folosește „Reînnoiește cheile” ca să termini.
   *[other] Cele { $count } de conturi au ban și nu pot scrie, dar încă au cheia curentă și pot CITI până se reînnoiesc cheile. Folosește „Reînnoiește cheile” ca să termini.
}

moderation-remove-failed = Eliminarea nu a putut fi finalizată

moderation-no-data = Nicio dată de moderare.
