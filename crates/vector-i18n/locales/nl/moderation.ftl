### nl: machine-drafted, awaiting review by native speakers.

## Header and tabs

moderation-title = Moderatie
moderation-unnamed = Community
moderation-epoch = Epoch { $epoch }
moderation-close = Sluiten
moderation-tab-members = Leden
moderation-tab-policies = Beleid
moderation-search = Leden zoeken...

## Lengths of time, written short

moderation-ago-unknown = onbekend
moderation-ago-seconds = { $count }s
moderation-ago-minutes = { $count }m
moderation-ago-hours = { $count }u
moderation-ago-days = { $count }d
moderation-ago-years = { NUMBER($count, minimumFractionDigits: 1, maximumFractionDigits: 1) }j

## The raid warning

moderation-raid = { $count ->
    [one] Raid: { $count } account gemarkeerd.
   *[other] Raid: { $count } accounts gemarkeerd.
}
moderation-raid-cohort = { $count } plaatsten “{ $sample }”.
moderation-raid-burst = { $count } traden binnen { $span } van elkaar toe.
moderation-raid-unticked = Ze staan standaard uitgevinkt, dus zij worden verwijderd.
moderation-publishing = Publiceren. Laat dit open tot het klaar is.

## Counts across the top

moderation-stat-members = Leden
moderation-stat-trusted = Vertrouwd
moderation-stat-staff = Team
moderation-stat-flagged = Gemarkeerd

## The member list

moderation-filter-all = Iedereen
moderation-filter-removing = Verwijderen
moderation-filter-staying = Blijven
moderation-kept-note = Standaard blijft iedereen. Vink iemand uit om die bij de volgende rotatie buiten te sluiten.
moderation-no-match = Geen leden gevonden.
moderation-protected = Beschermd
moderation-badge-owner = Eigenaar
moderation-badge-you = Jij
moderation-badge-staff = Team
moderation-badge-regular = Vaste gast
moderation-badge-check = Controleren
moderation-meta-here = hier <b>{ $age }</b>
moderation-meta-age-unknown = leeftijd onbekend
moderation-meta-messages = { $count ->
    [one] <b>{ $count }</b> ber.
   *[other] <b>{ $count }</b> ber.
}
moderation-meta-distinct = <b>{ $count }</b> verschillend
moderation-meta-via = via { $label }

## The footer

moderation-staying = <b>{ $count }</b> blijven
moderation-removing = <b>{ $count }</b> verwijderen
moderation-banlist = banlijst { $count }/{ $max }
moderation-revoke = { $count ->
    [one] { $count } uitnodiging intrekken
   *[other] { $count } uitnodigingen intrekken
}
moderation-no-invites = Geen uitnodigingslinks
moderation-remove-rotate = { $count } verwijderen en roteren
moderation-rotate = Sleutels roteren
moderation-ban-rotate-count = { $count } bannen en roteren
moderation-ban-rotate = Bannen en roteren
moderation-banlist-full = { $room ->
    [one] De banlijst bevat { $max }; nog maar { $room } plek vrij. Roteer in plaats daarvan: die heeft geen plafond.
   *[other] De banlijst bevat { $max }; nog maar { $room } plekken vrij. Roteer in plaats daarvan: die heeft geen plafond.
}

## Confirming an action

moderation-revoke-title = Alle uitnodigingslinks intrekken
moderation-revoke-text = { $count ->
    [one] De openbare uitnodigingslink buiten gebruik stellen? Wie hem heeft kan niet meer toetreden. Bestaande leden merken er niets van.
   *[other] Alle { $count } openbare uitnodigingslinks buiten gebruik stellen? Wie er een heeft kan niet meer toetreden. Bestaande leden merken er niets van.
}
moderation-remove-title = Leden verwijderen en roteren
moderation-remove-text = { $count ->
    [one] { $count } lid uit de community verwijderen en dan een nieuw epoch aanmaken dat alleen de { $kept } overblijvende leden kunnen volgen. Het lid verdwijnt uit ieders ledenlijst en verliest de toegang, zonder te worden gebannen.
   *[other] { $count } leden uit de community verwijderen en dan een nieuw epoch aanmaken dat alleen de { $kept } overblijvende leden kunnen volgen. Ze verdwijnen uit ieders ledenlijst en verliezen de toegang, zonder te worden gebannen.
}
moderation-remove-slow = Dit publiceert één verwijdering per lid, dus { $count } duurt even.
moderation-rotate-title = Sleutels roteren
moderation-rotate-text = Maak een nieuw epoch aan voor iedereen die nu in de community zit. Gebruik dit als een uitnodigingslink is uitgelekt maar alle leden echt zijn.
moderation-links-live = { $count ->
    [one] 1 uitnodigingslink is nog actief. Wie hem heeft kan hierna meteen opnieuw toetreden. Trek hem eerst in.
   *[other] { $count } uitnodigingslinks zijn nog actief. Wie er een heeft kan hierna meteen opnieuw toetreden. Trek ze eerst in.
}
moderation-ban-title = Bannen en roteren
moderation-ban-text = { $count ->
    [one] { $count } lid bannen en de sleutels eromheen roteren. Het lid komt op de banlijst, verliest alle rollen en kan niet opnieuw toetreden tot de ban is opgeheven.
   *[other] { $count } leden bannen en de sleutels eromheen roteren. Ze komen op de banlijst, verliezen alle rollen en kunnen niet opnieuw toetreden tot de ban is opgeheven.
}

## Progress and results

moderation-revoking = Uitnodigingslinks intrekken…
moderation-revoked = { $count ->
    [one] { $count } uitnodigingslink ingetrokken
   *[other] { $count } uitnodigingslinks ingetrokken
}
moderation-revoked-some = { $count } ingetrokken, { $failed } mislukt
moderation-revoke-failed = Kon niet intrekken
moderation-banning = { $count } bannen…
moderation-removing-progress = Verwijderen { $done }/{ $total }
moderation-removing-percent = { $percent }% — laat dit open tot het klaar is.
moderation-rotating = Sleutels roteren…
moderation-banned = { $count } gebannen en geroteerd.
moderation-removed = { $count } verwijderd en geroteerd.
moderation-removed-refused = { $count } verwijderd en geroteerd. { $refused } weigerden.
moderation-rotated = Sleutels geroteerd.
moderation-ban-failed = Kon niet bannen
moderation-ban-unrotated = Gebanned, maar de sleutels zijn NIET geroteerd
moderation-ban-unrotated-text = { $count ->
    [one] Het account is gebannen en kan niet plaatsen. Het heeft nog de huidige sleutel en kan LEZEN tot een rotatie is doorgevoerd. Gebruik Sleutels roteren om af te ronden.
   *[other] De { $count } accounts zijn gebannen en kunnen niet plaatsen. Ze hebben nog de huidige sleutel en kunnen LEZEN tot een rotatie is doorgevoerd. Gebruik Sleutels roteren om af te ronden.
}
moderation-remove-failed = Kon de verwijdering niet voltooien
moderation-no-data = Geen moderatiegegevens.
