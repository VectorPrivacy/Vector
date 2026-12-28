### fi: machine-drafted, awaiting review by native speakers.
### Vectorin brittienglanti, ainoa sovellukseen sisäänrakennettu kieli. Kaikki muut kielet
### peilaavat näitä tiedostoja.

## Päivämääräerottimet viestien aikajanalla

day-today = Tänään
day-yesterday = Eilen

## Kirjoittaminen

typing-dm = Kirjoittaa…

typing-group = { $count ->
    [1] { $first } kirjoittaa…
    [2] { $first } ja { $second } kirjoittavat…
    [3] { $first }, { $second } ja { $third } kirjoittavat…
   *[other] Useampi henkilö kirjoittaa…
}

typing-strip = { $count ->
    [1] <b>{ $first }</b> kirjoittaa
    [2] <b>{ $first }</b> ja <b>{ $second }</b> kirjoittavat
    [3] <b>{ $first }</b>, <b>{ $second }</b> ja <b>{ $third }</b> kirjoittavat
   *[other] { $count } henkilöä kirjoittaa
}
doing-recording = <b>{ $name }</b> nauhoittaa ääniviestiä
doing-recording-short = <b>{ $name }</b> nauhoittaa
doing-sending-file = <b>{ $name }</b> lähettää tiedostoa
doing-sending-image = <b>{ $name }</b> lähettää kuvaa
doing-sending-video = <b>{ $name }</b> lähettää videota
doing-sending-audio = <b>{ $name }</b> lähettää äänitiedostoa
doing-sending-voice = <b>{ $name }</b> lähettää ääniviestiä
doing-and-others = { $said }, { $count ->
    [one] { $count } muu kirjoittaa
   *[other] { $count } muuta kirjoittaa
}
doing-as-yapping = <b>{ $name }</b> höpöttää
doing-as-scribing = <b>{ $name }</b> raapustaa
doing-as-pondering = <b>{ $name }</b> pohtii
doing-as-waffling = <b>{ $name }</b> jaarittelee
doing-as-spilling-tea = <b>{ $name }</b> juoruaa
doing-as-ranting = <b>{ $name }</b> paasaa
doing-as-cooking = <b>{ $name }</b> kokkaa jotain
doing-as-scheming = <b>{ $name }</b> juonittelee
doing-as-strongly-debating = <b>{ $name }</b> väittelee tosissaan
doing-as-daydreaming = <b>{ $name }</b> haaveilee
doing-as-overthinking = <b>{ $name }</b> ylianalysoi
doing-as-typing-with-paws = <b>{ $name }</b> näpyttää tassuilla
doing-words-typing = kirjoittaa
doing-words-yapping = höpöttää
doing-words-scribing = raapustaa
doing-words-pondering = pohtii
doing-words-waffling = jaarittelee
doing-words-spilling-tea = juoruaa
doing-words-ranting = paasaa
doing-words-cooking = kokkaa jotain
doing-words-scheming = juonittelee
doing-words-strongly-debating = väittelee tosissaan
doing-words-daydreaming = haaveilee
doing-words-overthinking = ylianalysoi
doing-words-typing-with-paws = näpyttää tassuilla
doing-own-hint = juonii kostoa
doing-preview-recording = Nauhoittaa ääniviestiä...
doing-preview-file = Lähettää tiedostoa...
doing-preview-image = Lähettää kuvaa...
doing-preview-video = Lähettää videota...
doing-preview-audio = Lähettää äänitiedostoa...
doing-preview-voice = Lähettää ääniviestiä...

## Tiivistetyt viestit, ne paljastavassa painikkeessa

hidden-blocked = Viesti estetyltä käyttäjältä
hidden-unauthorized = Kirjoittajalla ei ole oikeuksia
hidden-no-send = Lähetetty ilman kirjoitusoikeutta
hidden-timed-out = Lähetetty jäähyn aikana
hidden-blocked-run = { $count ->
    [one] { $count } viesti estetyltä käyttäjältä
   *[other] { $count } viestiä estetyiltä käyttäjiltä
}
hidden-hide = { $what } · Piilota

## Jäsenyys- ja keskustelutapahtumat aikajanan riveinä

system-left = <b>{ $name }</b> poistui
system-joined = <b>{ $name }</b> liittyi
system-joined-via = <b>{ $name }</b> liittyi linkillä { $link }
system-removed = <b>{ $name }</b> poistettiin
system-wallpaper-changed = { $count ->
    [one] <b>{ $name }</b> vaihtoi taustakuvan
   *[other] <b>{ $name }</b> vaihtoi taustakuvaa { $count } kertaa
}
system-wallpaper-removed = { $count ->
    [one] <b>{ $name }</b> poisti taustakuvan
   *[other] <b>{ $name }</b> poisti taustakuvan { $count } kertaa
}
system-pins-modified = { $count ->
    [one] <b>{ $name }</b> muutti kiinnityksiä
   *[other] <b>{ $name }</b> muutti kiinnityksiä { $count } kertaa
}
system-hide-title = { $count ->
    [one] Piilotetaanko järjestelmäviesti?
   *[other] Piilotetaanko { $count } järjestelmäviestiä?
}
system-hide-text = { $count ->
    [one] Järjestelmäviesti piilotetaan pysyvästi kaikilta yhteisön jäseniltä. Tätä ei voi perua.
   *[other] Järjestelmäviestit piilotetaan pysyvästi kaikilta yhteisön jäseniltä. Tätä ei voi perua.
}
system-timer-set = <b>{ $name }</b> asetti itsetuhoajastimen: { $duration }
system-timer-off = <b>{ $name }</b> poisti itsetuhoajastimen käytöstä
system-via-tip = kutsulinkki käyttäjältä { $name }

## Miksi viestikenttä ei voi lähettää, näytetään sen täytetekstinä

compose-lock-blocked = Jos haluat lähettää viestejä, poista ensin esto
compose-lock-dissolved = Yhteisö on lakkautettu.
compose-lock-no-permission = Et voi lähettää viestejä tälle kanavalle
compose-lock-key-pending = Kanavan kirjoitusavaimesi on vielä matkalla
compose-lock-timed-out = Olet jäähyllä. Jäähy päättyy { $until }

## Mikä päättää aikajanan

chat-end-blocked = Estetty: et saa häneltä enää viestejä
chat-end-dissolved = Omistaja on lakkauttanut tämän yhteisön.
chat-end-dissolved-named = Omistaja on lakkauttanut yhteisön { $name }.

## Keskustelun taustakuva

wallpaper-remove-title = Poistetaanko taustakuva?
wallpaper-remove-text = Taustakuva poistetaan ja oletusteema palautetaan. Muutos näkyy myös keskustelukumppanillasi ja muilla laitteillasi.
wallpaper-uploading = Lähetetään…
wallpaper-uploading-percent = Lähetetään… { $percent } %

## Jonkun estäminen keskustelusta

block-user-title = Estä käyttäjä
block-user-text = Haluatko varmasti estää tämän käyttäjän? Et enää saa häneltä yksityisviestejä.

## Ponnahdusikkunan otsikot, kun ilmoitusasetusta ei voitu tallentaa

chat-notify-failed = Ilmoitusasetukset
chat-mute-failed = Mykistä

## Hyppääminen ensimmäiseen lukemattomaan viestiin

unread-jump-syncing = Synkronoidaan…
unread-jump-syncing-percent = Synkronoidaan… { $percent } %
unread-jump-unreachable = Ensimmäistä lukematonta viestiä ei löytynyt.

## Mukautettu emoji, joka ei latautunut, sitä napsautettaessa

emoji-unavailable-title = Emoji ei ole saatavilla
emoji-unavailable-text = Emojia ei voitu ladata (palvelin voi olla poissa verkosta tai tiedosto on poistettu).
emoji-unavailable-why = Emojia ei voitu ladata ({ $why }).

## Estäminen ja eston poisto: ilmoitus valmistumisen jälkeen

block-user-done = Käyttäjä estetty
unblock-user-done = Käyttäjän esto poistettu
unblock-user-title = Poista käyttäjän esto
unblock-user-text = Poistetaanko käyttäjän { $name } esto?
request-accept-failed = Hyväksyminen ei onnistunut
wallpaper-remove-failed = Taustakuvaa ei poistettu
self-destruct-share-failed = Itsetuhoajastinta ei muutettu
self-destruct-unshared = Uusin viesti käyttäjältä { $name } ei ole katoava. Hänen sovelluksensa ei ehkä vielä tue ajastimen jakamista.
wallpaper-processing = Käsitellään kuvaa…
wallpaper-bad-image = Tuota kuvaa ei voitu käyttää
wallpaper-edit-mode = Muokkaustila on käytössä.
wallpaper-static-title = Taustakuva ei liiku
wallpaper-static-text = Vectorin taustakuvissa ei näy animaatioita, joten otimme käyttöön kuvasi ensimmäisen ruudun.
wallpaper-hidden-title = Taustakuva
wallpaper-hidden-text = Taustakuva on asetettu. Saat sen näkyviin ottamalla käyttöön asetuksen <b>Asetukset → Näyttö → Taustakuva</b>.
wallpaper-not-sent = Taustakuvaa ei lähetetty

## Keskustelun otsikko

chat-notes = Muistiinpanot
chat-notes-subtitle = Salatut muistiinpanot itselle
chat-call = Soita
chat-options = Keskustelun asetukset
chat-menu-self-destruct = Itsetuhoajastin
chat-menu-auto-translate = Käännä automaattisesti
chat-menu-edit-channel = Muokkaa kanavaa
chat-menu-wallpaper-change = Vaihda taustakuva
chat-menu-wallpaper-remove = Poista taustakuva

## Kuinka kauan uudet viestit säilyvät, Itsetuhoajastin-valikossa

self-destruct-permanent = Pysyvä
self-destruct-channel = Kanavan ajastin ({ $duration })
self-destruct-years = { $count ->
    [one] { $count } vuosi
   *[other] { $count } vuotta
}
self-destruct-weeks = { $count ->
    [one] { $count } viikko
   *[other] { $count } viikkoa
}
self-destruct-days = { $count ->
    [one] { $count } päivä
   *[other] { $count } päivää
}
self-destruct-hours = { $count ->
    [one] { $count } tunti
   *[other] { $count } tuntia
}
self-destruct-minutes = { $count ->
    [one] { $count } minuutti
   *[other] { $count } minuuttia
}
self-destruct-seconds = { $count ->
    [one] { $count } sekunti
   *[other] { $count } sekuntia
}

## Aikajana

chat-timeline = Viestit
day-divider = <b>{ $day }</b>, { $time }
history-loading = Ladataan vanhempia viestejä…
history-failed = Vanhempia viestejä ei voitu ladata
history-retry = Yritä uudelleen
chat-unread-divider = Uusi
chat-start-channel-title = Tervetuloa kanavalle #{ $name }
chat-start-channel = Kanava alkaa tästä.
chat-start-channel-alone = Tästä kanava alkaa, sano moi! 👋
chat-start-limited = Historiasi alkaa tästä.
chat-start-notes = Muistiinpanosi alkavat tästä.
chat-start-dm = Keskustelunne alkaa tästä.
unread-jump-lots = Lukematonta on paljon. Jatketaanko lataamista?
unread-jump-count = { NUMBER($count) }+ uutta viestiä

## Viestipyyntö viestikentän yläpuolella

request-title = Viestipyyntö
request-load-pictures = Hyväksy, niin näet median ja profiilin
request-load = Hyväksy, niin näet median
request-block = Estä
request-accept = Hyväksy
emoji-why-cancelled = Peruttu
emoji-why-not-found = Ei löytynyt
emoji-why-invalid = Virheellinen kuva
emoji-why-too-large = Kuva on liian suuri
emoji-why-no-cache = Välimuistikansiota ei ole
emoji-why-bad-url = Virheellinen emojin URL-osoite
emoji-why-integrity = Kuva ei läpäissyt eheystarkistusta
wallpaper-blur = Sumennus
wallpaper-brightness = Kirkkaus

## Kuka reagoi, reaktion päällä leijuttaessa

react-by-1 = reagoi: { $a }
react-by-2 = reagoivat: { $a } ja { $b }
react-by-3 = reagoivat: { $a }, { $b } ja { $c }
react-by-more = { $count ->
    [one] reagoivat: { $a }, { $b }, { $c } ja { $count } muu
   *[other] reagoivat: { $a }, { $b }, { $c } ja { $count } muuta
}
react-details = Lisätietoja hiiren kakkospainikkeella

## Painike takaisin uusimpaan viestiin

jump-present = Siirry uusimpiin
jump-new = { $count ->
    [one] { $count } uusi viesti
   *[other] { $count } uutta viestiä
}
jump-new-many = 99+ uutta viestiä
share-choose-chat = Valitse keskustelu, johon viesti välitetään
