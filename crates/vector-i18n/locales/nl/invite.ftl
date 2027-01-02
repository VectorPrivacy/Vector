### nl: machine-drafted, awaiting review by native speakers.

## Naming a new invite link

invite-label-title = Geef deze link een label
invite-label-text = Optioneel. Met een label zie je via welke link mensen lid worden (bijv. ‘Reddit’ of ‘Twitter’). Laat leeg om over te slaan.
invite-label-create = Link maken
invite-label-placeholder = Label (optioneel)

## Progress

invite-creating = Link maken...
invite-revoking = Intrekken…
invite-privatizing = Community privé maken
invite-privatized = Community is nu privé
invite-privatize-failed = Privé maken mislukt

## Making a community public or private through its links

invite-public-title = Community openbaar maken?
invite-public-text = Met een uitnodigingslink wordt deze community <b>openbaar</b>: iedereen met de link kan lid worden. Trek alle links in om de community weer privé te maken.
invite-public-confirm = Openbaar maken
invite-private-title = Community privé maken?
invite-private-text = Als je de laatste uitnodigingslink intrekt, wordt deze community weer <b>privé</b>. Dit kan een paar seconden duren.
invite-private-confirm = Privé maken

## Inviting people directly

invite-sending = { $count ->
    [one] { $count } persoon uitnodigen…
   *[other] { $count } mensen uitnodigen…
}
invite-sent = { $count ->
    [one] { $count } persoon uitgenodigd!
   *[other] { $count } mensen uitgenodigd!
}
invite-partial = { $ok } uitgenodigd, { $failed } mislukt.

## A community link's visibility tag

invite-public = Openbaar
invite-private = Privé

## The invite screen

invite-public-tip = Iedereen met een link kan lid worden
invite-private-tip = Alleen op uitnodiging, geen openbare links
invite-view-others = { $count ->
    [one] { $count } andere uitnodiging bekijken
   *[other] { $count } andere uitnodigingen bekijken
}
invite-member-links = { $count ->
    [one] { $name } heeft { $count } actieve uitnodigingslink
   *[other] { $name } heeft { $count } actieve uitnodigingslinks
}
invite-none-yet = Nog geen actieve links. Maak er een om mensen uit te nodigen.
invite-none-own = Je hebt nog geen eigen links. Maak er een om mensen uit te nodigen.
invite-links-title = Uitnodigingslinks
invite-links-text = Iedereen met een link kan lid worden. Trek alle links in om de community weer privé te maken.
invite-link-unlabelled = Uitnodiging · { $tail }
invite-link-joins = { $count ->
    [one] { $count } lid via deze link
   *[other] { $count } leden via deze link
}
invite-copy-link = Link kopiëren
invite-revoke-link = Link intrekken
invite-creating-short = Maken…
invite-create-link = Uitnodigingslink maken
invite-title = Uitnodigen voor { $name }
invite-lead = Haal mensen naar je community.
invite-direct-title = Rechtstreeks uitnodigen
invite-direct-text = Kies contacten om uit te nodigen, of plak een npub van iemand die er nog niet bij staat.
invite-send = { $count } uitnodigen
invite-done = Klaar
