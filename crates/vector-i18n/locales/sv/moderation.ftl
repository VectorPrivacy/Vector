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

moderation-ago-hours = { $count } h

moderation-ago-days = { $count } d

moderation-ago-years = { NUMBER($count, minimumFractionDigits: 1, maximumFractionDigits: 1) } år

moderation-raid = { $count ->
    [one] Raid: { $count } konto flaggat.
   *[other] Raid: { $count } konton flaggade.
}

moderation-raid-cohort = { $count } postade ”{ $sample }”.

moderation-raid-burst = { $count } gick med inom { $span } från varandra.

moderation-raid-unticked = De är avbockade från start, så det är de som tas bort.

moderation-publishing = Publicerar. Låt det här vara öppet tills det är klart.

moderation-stat-members = Medlemmar

moderation-stat-trusted = Betrodda

moderation-stat-staff = Personal

moderation-stat-flagged = Flaggade

moderation-filter-all = Alla

moderation-filter-removing = Tas bort

moderation-filter-staying = Stannar

moderation-kept-note = Alla behålls som standard. Avmarkera någon för att stänga ute personen vid nästa rotation.

moderation-no-match = Inga medlemmar matchar.

moderation-protected = Skyddad

moderation-badge-owner = Ägare

moderation-badge-you = Du

moderation-badge-staff = Personal

moderation-badge-regular = Stammis

moderation-badge-check = Kolla

moderation-meta-here = här <b>{ $age }</b>

moderation-meta-age-unknown = okänd ålder

moderation-meta-messages = { $count ->
    [one] <b>{ $count }</b> medd.
   *[other] <b>{ $count }</b> medd.
}

moderation-meta-distinct = <b>{ $count }</b> olika

moderation-meta-via = via { $label }

moderation-staying = <b>{ $count }</b> stannar

moderation-removing = <b>{ $count }</b> tas bort

moderation-banlist = bannlista { $count }/{ $max }

moderation-revoke = { $count ->
    [one] Återkalla { $count } inbjudan
   *[other] Återkalla { $count } inbjudningar
}

moderation-no-invites = Inga inbjudningslänkar

moderation-remove-rotate = Ta bort { $count } och rotera

moderation-rotate = Rotera nycklar

moderation-ban-rotate-count = Bannlys { $count } och rotera

moderation-ban-rotate = Bannlys och rotera

moderation-banlist-full = { $room ->
    [one] Bannlistan rymmer { $max }; bara { $room } plats är ledig. Rotera i stället: det har ingen gräns.
   *[other] Bannlistan rymmer { $max }; bara { $room } platser är lediga. Rotera i stället: det har ingen gräns.
}

moderation-revoke-title = Återkalla alla inbjudningslänkar

moderation-revoke-text = { $count ->
    [one] Dra tillbaka den publika inbjudningslänken? Den som har den kan inte längre gå med. Befintliga medlemmar påverkas inte.
   *[other] Dra tillbaka alla { $count } publika inbjudningslänkar? Den som har en kan inte längre gå med. Befintliga medlemmar påverkas inte.
}

moderation-remove-title = Ta bort medlemmar och rotera

moderation-remove-text = { $count ->
    [one] Ta bort { $count } medlem från communityn och skapa sedan en ny epok som bara de { $kept } återstående kan följa. Medlemmen tas bort från allas medlemslistor och förlorar åtkomst, utan att bli bannlyst.
   *[other] Ta bort { $count } medlemmar från communityn och skapa sedan en ny epok som bara de { $kept } återstående kan följa. De tas bort från allas medlemslistor och förlorar åtkomst, utan att bli bannlysta.
}

moderation-remove-slow = Detta publicerar en borttagning per medlem, så { $count } tar ett tag.

moderation-rotate-title = Rotera nycklar

moderation-rotate-text = Skapa en ny epok för alla som just nu är med i communityn. Använd detta när en inbjudningslänk har läckt men medlemmarna alla är riktiga.

moderation-links-live = { $count ->
    [one] 1 inbjudningslänk är fortfarande aktiv. Den som har den kan gå med igen direkt efter detta. Återkalla den först.
   *[other] { $count } inbjudningslänkar är fortfarande aktiva. Den som har en kan gå med igen direkt efter detta. Återkalla dem först.
}

moderation-ban-title = Bannlys och rotera

moderation-ban-text = { $count ->
    [one] Bannlys { $count } medlem och rotera nycklarna runt hen. Hen läggs till på bannlistan, förlorar alla roller och kan inte gå med igen förrän bannlysningen hävs.
   *[other] Bannlys { $count } medlemmar och rotera nycklarna runt dem. De läggs till på bannlistan, förlorar alla roller och kan inte gå med igen förrän bannlysningen hävs.
}

moderation-revoking = Återkallar inbjudningslänkar…

moderation-revoked = { $count ->
    [one] Återkallade { $count } inbjudningslänk
   *[other] Återkallade { $count } inbjudningslänkar
}

moderation-revoked-some = Återkallade { $count }, { $failed } misslyckades

moderation-revoke-failed = Det gick inte att återkalla

moderation-banning = Bannlyser { $count }…

moderation-removing-progress = Tar bort { $done }/{ $total }

moderation-removing-percent = { $percent } % — låt det här vara öppet tills det är klart.

moderation-rotating = Roterar nycklar…

moderation-banned = Bannlyste { $count } och roterade.

moderation-removed = Tog bort { $count } och roterade.

moderation-removed-refused = Tog bort { $count } och roterade. { $refused } vägrade.

moderation-rotated = Nycklarna roterade.

moderation-ban-failed = Det gick inte att bannlysa

moderation-ban-unrotated = Bannlyst, men nycklarna roterades INTE

moderation-ban-unrotated-text = { $count ->
    [one] Kontot är bannlyst och kan inte posta. Det har fortfarande den nuvarande nyckeln och kan LÄSA tills en rotation görs. Använd Rotera nycklar för att slutföra.
   *[other] De { $count } kontona är bannlysta och kan inte posta. De har fortfarande den nuvarande nyckeln och kan LÄSA tills en rotation görs. Använd Rotera nycklar för att slutföra.
}

moderation-remove-failed = Det gick inte att slutföra borttagningen

moderation-no-data = Inga moderingsdata.
