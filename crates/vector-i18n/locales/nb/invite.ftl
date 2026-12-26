### nb: machine-drafted, awaiting review by native speakers.
invite-label-title = Gi lenken et navn
invite-label-text = Valgfritt. Med et navn ser du hvilken lenke folk bruker for å bli med (f.eks. «Reddit» eller «Twitter»). La feltet stå tomt for å hoppe over.
invite-label-create = Opprett lenke
invite-label-placeholder = Navn (valgfritt)

invite-creating = Oppretter lenke …
invite-revoking = Trekker tilbake …
invite-privatizing = Gjør fellesskapet privat
invite-privatized = Fellesskapet er nå privat
invite-privatize-failed = Kunne ikke gjøre fellesskapet privat

invite-public-title = Gjøre fellesskapet offentlig?
invite-public-text = Når du lager en invitasjonslenke, blir dette fellesskapet <b>offentlig</b>: Alle med lenken kan bli med. Du kan gjøre det privat igjen senere ved å trekke tilbake alle lenkene.
invite-public-confirm = Gjør offentlig
invite-private-title = Gjøre fellesskapet privat?
invite-private-text = Når du trekker tilbake den siste invitasjonslenken, blir dette fellesskapet <b>privat</b> igjen. Det kan ta noen sekunder.
invite-private-confirm = Gjør privat

invite-sending = { $count ->
    [one] Inviterer { $count } person …
   *[other] Inviterer { $count } personer …
}
invite-sent = { $count ->
    [one] { $count } person invitert!
   *[other] { $count } personer invitert!
}
invite-partial = { $ok } ble invitert, { $failed } kunne ikke inviteres.

invite-public = Offentlig
invite-private = Privat

invite-public-tip = Alle med en lenke kan bli med
invite-private-tip = Bare med invitasjon, ingen offentlige lenker
invite-view-others = { $count ->
    [one] Vis { $count } invitasjon til
   *[other] Vis { $count } invitasjoner til
}
invite-member-links = { $count ->
    [one] { $name } har { $count } aktiv invitasjonslenke
   *[other] { $name } har { $count } aktive invitasjonslenker
}
invite-none-yet = Ingen aktive lenker ennå. Opprett en for å begynne å invitere.
invite-none-own = Du har ingen egne lenker ennå. Opprett en for å begynne å invitere.
invite-links-title = Invitasjonslenker
invite-links-text = Alle med en lenke kan bli med. Trekk tilbake alle lenkene for å gjøre fellesskapet privat igjen.
invite-link-unlabelled = Invitasjon · { $tail }
invite-link-joins = { $count ->
    [one] { $count } medlem ble med via denne lenken
   *[other] { $count } medlemmer ble med via denne lenken
}
invite-copy-link = Kopier lenke
invite-revoke-link = Trekk tilbake lenke
invite-creating-short = Oppretter …
invite-create-link = Opprett invitasjonslenke
invite-title = Inviter til { $name }
invite-lead = Få med deg folk i fellesskapet.
invite-direct-title = Inviter direkte
invite-direct-text = Velg kontakter du vil invitere, eller lim inn en npub for å legge til en ny.
invite-send = Inviter { $count }
invite-done = Ferdig
