### sv: machine-drafted, awaiting review by native speakers.

moderation-title = Moderering

moderation-unnamed = Community

moderation-epoch = Epok { $epoch }

moderation-close = Stäng

moderation-tab-members = Medlemmar

moderation-tab-policies = Policyer

moderation-search = Sök medlemmar...

moderation-ago-unknown = okänd

moderation-ago-seconds = { $count } s

moderation-ago-minutes = { $count } min

moderation-ago-hours = { $count } tim

moderation-ago-days = { $count } d

moderation-ago-years = { NUMBER($count, minimumFractionDigits: 1, maximumFractionDigits: 1) } år

moderation-raid = { $count ->
    [one] Raid: { $count } konto flaggat.
   *[other] Raid: { $count } konton flaggade.
}

moderation-raid-cohort = { $count } skrev ”{ $sample }”.

moderation-raid-burst = { $count } gick med inom { $span }.

moderation-raid-unticked = De är avmarkerade från början, alltså är det de som tas bort.

moderation-publishing = Skickar. Låt det här vara öppet tills det är klart.

moderation-stat-members = Medlemmar

moderation-stat-trusted = Betrodda

moderation-stat-staff = Team

moderation-stat-flagged = Flaggade

moderation-filter-all = Alla

moderation-filter-removing = Tas bort

moderation-filter-staying = Stannar

moderation-kept-note = Alla behålls från början. Avmarkera den som ska stängas ute vid nästa nyckelbyte.

moderation-no-match = Inga medlemmar matchar.

moderation-protected = Skyddad

moderation-badge-owner = Ägare

moderation-badge-you = Du

moderation-badge-staff = Team

moderation-badge-regular = Stammis

moderation-badge-check = Kolla

moderation-meta-here = här <b>{ $age }</b>

moderation-meta-age-unknown = okänt hur länge

moderation-meta-messages = { $count ->
    [one] <b>{ $count }</b> medd.
   *[other] <b>{ $count }</b> medd.
}

moderation-meta-distinct = <b>{ $count }</b> olika

moderation-meta-via = via { $label }

moderation-staying = <b>{ $count }</b> stannar

moderation-removing = <b>{ $count }</b> tas bort

moderation-banlist = bannlysta { $count }/{ $max }

moderation-revoke = { $count ->
    [one] Återkalla { $count } inbjudan
   *[other] Återkalla { $count } inbjudningar
}

moderation-no-invites = Inga inbjudningslänkar

moderation-remove-rotate = Ta bort { $count } och byt nycklar

moderation-rotate = Byt nycklar

moderation-ban-rotate-count = Bannlys { $count } och byt nycklar

moderation-ban-rotate = Bannlys och byt nycklar

moderation-banlist-full = { $room ->
    [one] Listan över bannlysta rymmer { $max }, och bara { $room } plats är ledig. Ta bort och byt nycklar i stället, det har ingen gräns.
   *[other] Listan över bannlysta rymmer { $max }, och bara { $room } platser är lediga. Ta bort och byt nycklar i stället, det har ingen gräns.
}

moderation-revoke-title = Återkalla alla inbjudningslänkar

moderation-revoke-text = { $count ->
    [one] Återkalla den offentliga inbjudningslänken? Den som har den kan inte längre gå med. Nuvarande medlemmar påverkas inte.
   *[other] Återkalla alla { $count } offentliga inbjudningslänkar? Den som har en kan inte längre gå med. Nuvarande medlemmar påverkas inte.
}

moderation-remove-title = Ta bort medlemmar och byt nycklar

moderation-remove-text = { $count ->
    [one] Ta bort { $count } medlem från communityn och byt nycklar, så att bara de { $kept } som är kvar kan följa med. Medlemmen försvinner från medlemslistan och förlorar åtkomsten, utan att bannlysas.
   *[other] Ta bort { $count } medlemmar från communityn och byt nycklar, så att bara de { $kept } som är kvar kan följa med. De försvinner från medlemslistan och förlorar åtkomsten, utan att bannlysas.
}

moderation-remove-slow = Medlemmarna tas bort en i taget, så { $count } tar en stund.

moderation-rotate-title = Byt nycklar

moderation-rotate-text = Byt nycklar för alla som är med i communityn nu. Använd det när en inbjudningslänk har läckt men alla medlemmar är äkta.

moderation-links-live = { $count ->
    [one] { $count } inbjudningslänk är fortfarande aktiv. Den som har den kan gå med igen direkt efteråt. Återkalla den först.
   *[other] { $count } inbjudningslänkar är fortfarande aktiva. Den som har en kan gå med igen direkt efteråt. Återkalla dem först.
}

moderation-ban-title = Bannlys och byt nycklar

moderation-ban-text = { $count ->
    [one] Bannlys { $count } medlem och byt nycklar. Medlemmen förlorar alla roller och kan inte gå med igen förrän bannlysningen hävs.
   *[other] Bannlys { $count } medlemmar och byt nycklar. De förlorar alla roller och kan inte gå med igen förrän bannlysningen hävs.
}

moderation-revoking = Återkallar inbjudningslänkar…

moderation-revoked = { $count ->
    [one] Återkallade { $count } inbjudningslänk
   *[other] Återkallade { $count } inbjudningslänkar
}

moderation-revoked-some = { $count } återkallades, { $failed } gick inte att återkalla

moderation-revoke-failed = Det gick inte att återkalla

moderation-banning = Bannlyser { $count }…

moderation-removing-progress = Tar bort { $done }/{ $total }

moderation-removing-percent = { $percent } % – låt det här vara öppet tills det är klart.

moderation-rotating = Byter nycklar…

moderation-banned = { $count } bannlystes och nycklarna byttes.

moderation-removed = { $count } togs bort och nycklarna byttes.

moderation-removed-refused = { $count } togs bort och nycklarna byttes. { $refused } gick inte att ta bort.

moderation-rotated = Nycklarna har bytts.

moderation-ban-failed = Det gick inte att bannlysa

moderation-ban-unrotated = Bannlysningen är klar, men nycklarna har INTE bytts

moderation-ban-unrotated-text = { $count ->
    [one] Kontot är bannlyst och kan inte skriva. Det har fortfarande den nuvarande nyckeln och kan LÄSA tills nycklarna byts. Välj Byt nycklar för att göra klart.
   *[other] De { $count } kontona är bannlysta och kan inte skriva. De har fortfarande den nuvarande nyckeln och kan LÄSA tills nycklarna byts. Välj Byt nycklar för att göra klart.
}

moderation-remove-failed = Det gick inte att ta bort alla

moderation-no-data = Det finns inga modereringsdata.
