### nl: machine-drafted, awaiting review by native speakers.

## Header and tabs

moderation-title = Moderatie
moderation-unnamed = Community
moderation-epoch = Sleutelversie { $epoch }
moderation-close = Sluiten
moderation-tab-members = Leden
moderation-tab-policies = Filters
moderation-search = Leden zoeken...

## Lengths of time, written short

moderation-ago-unknown = onbekend
moderation-ago-seconds = { $count } s
moderation-ago-minutes = { $count }m
moderation-ago-hours = { $count }u
moderation-ago-days = { $count }d
moderation-ago-years = { NUMBER($count, minimumFractionDigits: 1, maximumFractionDigits: 1) }j

## The raid warning

moderation-raid = { $count ->
    [one] Raid: { $count } verdacht account.
   *[other] Raid: { $count } verdachte accounts.
}
moderation-raid-cohort = { $count } accounts plaatsten ‘{ $sample }’.
moderation-raid-burst = { $count } accounts werden binnen { $span } lid.
moderation-raid-unticked = Deze accounts zijn alvast uitgevinkt en worden dus verwijderd.
moderation-publishing = Publiceren. Laat dit open tot het klaar is.

## Counts across the top

moderation-stat-members = Leden
moderation-stat-trusted = Vertrouwd
moderation-stat-staff = Team
moderation-stat-flagged = Verdacht

## The member list

moderation-filter-all = Iedereen
moderation-filter-removing = Gaat eruit
moderation-filter-staying = Blijft
moderation-kept-note = Standaard blijft iedereen. Vink iemand uit om die persoon buiten te sluiten zodra de sleutels worden vernieuwd.
moderation-no-match = Geen leden gevonden.
moderation-protected = Beschermd
moderation-badge-owner = Eigenaar
moderation-badge-you = Jij
moderation-badge-staff = Team
moderation-badge-regular = Vast lid
moderation-badge-check = Controleren
moderation-meta-here = <b>{ $age }</b> lid
moderation-meta-age-unknown = lidduur onbekend
moderation-meta-messages = { $count ->
    [one] <b>{ $count }</b> ber.
   *[other] <b>{ $count }</b> ber.
}
moderation-meta-distinct = <b>{ $count }</b> uniek
moderation-meta-via = via { $label }

## The footer

moderation-staying = Blijft: <b>{ $count }</b>
moderation-removing = Gaat eruit: <b>{ $count }</b>
moderation-banlist = banlijst { $count }/{ $max }
moderation-revoke = { $count ->
    [one] { $count } uitnodiging intrekken
   *[other] { $count } uitnodigingen intrekken
}
moderation-no-invites = Geen uitnodigingslinks
moderation-remove-rotate = { $count } verwijderen en sleutels vernieuwen
moderation-rotate = Sleutels vernieuwen
moderation-ban-rotate-count = { $count } bannen en sleutels vernieuwen
moderation-ban-rotate = Bannen en sleutels vernieuwen
moderation-banlist-full = { $room ->
    [one] Op de banlijst passen { $max } leden en er is nog maar { $room } plek vrij. Vernieuw liever de sleutels: daarvoor geldt geen limiet.
   *[other] Op de banlijst passen { $max } leden en er zijn nog maar { $room } plekken vrij. Vernieuw liever de sleutels: daarvoor geldt geen limiet.
}

## Confirming an action

moderation-revoke-title = Alle uitnodigingslinks intrekken
moderation-revoke-text = { $count ->
    [one] De openbare uitnodigingslink intrekken? Wie hem heeft, kan niet meer lid worden. Voor huidige leden verandert er niets.
   *[other] Alle { $count } openbare uitnodigingslinks intrekken? Wie er een heeft, kan niet meer lid worden. Voor huidige leden verandert er niets.
}
moderation-remove-title = Leden verwijderen en sleutels vernieuwen
moderation-remove-text = { $count ->
    [one] { $count } lid wordt uit de community verwijderd. Daarna komen er nieuwe sleutels voor de { $kept } leden die blijven. Het lid verdwijnt uit ieders ledenlijst en verliest de toegang, maar wordt niet gebannen.
   *[other] { $count } leden worden uit de community verwijderd. Daarna komen er nieuwe sleutels voor de { $kept } leden die blijven. De verwijderde leden verdwijnen uit ieders ledenlijst en verliezen de toegang, maar worden niet gebannen.
}
moderation-remove-slow = Dit gebeurt lid voor lid, dus met { $count } leden duurt het even.
moderation-rotate-title = Sleutels vernieuwen
moderation-rotate-text = Iedereen die nu in de community zit, krijgt nieuwe sleutels. Gebruik dit als er een uitnodigingslink is uitgelekt, maar alle leden te vertrouwen zijn.
moderation-links-live = { $count ->
    [one] Er werkt nog 1 uitnodigingslink. Wie hem heeft, kan hierna meteen weer lid worden. Trek hem eerst in.
   *[other] Er werken nog { $count } uitnodigingslinks. Wie er een heeft, kan hierna meteen weer lid worden. Trek ze eerst in.
}
moderation-ban-title = Bannen en sleutels vernieuwen
moderation-ban-text = { $count ->
    [one] { $count } lid wordt gebannen en de rest krijgt nieuwe sleutels. Het lid komt op de banlijst, verliest alle rollen en kan pas weer lid worden als de ban is opgeheven.
   *[other] { $count } leden worden gebannen en de rest krijgt nieuwe sleutels. Ze komen op de banlijst, verliezen alle rollen en kunnen pas weer lid worden als de ban is opgeheven.
}

## Progress and results

moderation-revoking = Uitnodigingslinks intrekken…
moderation-revoked = { $count ->
    [one] { $count } uitnodigingslink ingetrokken
   *[other] { $count } uitnodigingslinks ingetrokken
}
moderation-revoked-some = { $count } ingetrokken, { $failed } mislukt
moderation-revoke-failed = Intrekken mislukt
moderation-banning = { $count } bannen…
moderation-removing-progress = Verwijderen { $done }/{ $total }
moderation-removing-percent = { $percent }%. Laat dit open tot het klaar is.
moderation-rotating = Sleutels vernieuwen…
moderation-banned = { $count } gebannen en sleutels vernieuwd.
moderation-removed = { $count } verwijderd en sleutels vernieuwd.
moderation-removed-refused = { $count } verwijderd en sleutels vernieuwd. Bij { $refused } is het geweigerd.
moderation-rotated = Sleutels vernieuwd.
moderation-ban-failed = Bannen mislukt
moderation-ban-unrotated = Gebannen, maar de sleutels zijn NIET vernieuwd
moderation-ban-unrotated-text = { $count ->
    [one] Het account is gebannen en kan niets meer plaatsen. Het heeft de huidige sleutel nog en kan MEELEZEN tot de sleutels zijn vernieuwd. Kies ‘Sleutels vernieuwen’ om dit af te ronden.
   *[other] De { $count } accounts zijn gebannen en kunnen niets meer plaatsen. Ze hebben de huidige sleutel nog en kunnen MEELEZEN tot de sleutels zijn vernieuwd. Kies ‘Sleutels vernieuwen’ om dit af te ronden.
}
moderation-remove-failed = Het verwijderen is niet voltooid
moderation-no-data = Geen moderatiegegevens.
