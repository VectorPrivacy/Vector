### Vectorin brittienglanti, ainoa sovellukseen sisäänrakennettu kieli. Kaikki muut kielet
### peilaavat näitä tiedostoja.

## Päivämääräerottimet viestien aikajanalla

day-today = Tänään
day-yesterday = Eilen

## Kirjoittaminen

typing-dm = Kirjoittaa...

typing-group = { $count ->
    [1] { $first } kirjoittaa...
    [2] { $first } ja { $second } kirjoittavat...
    [3] { $first }, { $second } ja { $third } kirjoittavat...
   *[other] Useat ihmiset kirjoittavat...
}

typing-strip = { $count ->
    [1] <b>{ $first }</b> kirjoittaa
    [2] <b>{ $first }</b> ja <b>{ $second }</b> kirjoittavat
    [3] <b>{ $first }</b>, <b>{ $second }</b> ja <b>{ $third }</b> kirjoittavat
   *[other] Useat ihmiset kirjoittavat
}

## Tiivistetyt viestit, ne paljastavassa painikkeessa

hidden-blocked = Estetty viesti
hidden-unauthorized = Luvaton julkaisija
hidden-no-send = Julkaistu paikassa, jossa ei voi lähettää
hidden-timed-out = Lähetetty jäähyn aikana
hidden-blocked-run = { $count ->
    [one] { $count } estetty viesti
   *[other] { $count } estettyä viestiä
}
hidden-hide = { $what } · Piilota

## Jäsenyys- ja keskustelutapahtumat aikajanan riveinä

system-left = <b>{ $name }</b> poistui
system-joined = <b>{ $name }</b> liittyi
system-joined-via = <b>{ $name }</b> liittyi linkillä { $link }
system-removed = <b>{ $name }</b> poistettiin
system-wallpaper-changed = { $count ->
    [one] <b>{ $name }</b> vaihtoi taustakuvan
   *[other] <b>{ $name }</b> vaihtoi taustakuvan { $count } kertaa
}
system-wallpaper-removed = { $count ->
    [one] <b>{ $name }</b> poisti taustakuvan
   *[other] <b>{ $name }</b> poisti taustakuvan { $count } kertaa
}
system-pins-modified = { $count ->
    [one] <b>{ $name }</b> muokkasi kiinnityksiä
   *[other] <b>{ $name }</b> muokkasi kiinnityksiä { $count } kertaa
}
system-timer-set = <b>{ $name }</b> asetti itsetuhoajastimen: { $duration }
system-timer-off = <b>{ $name }</b> poisti itsetuhoajastimen käytöstä
system-via-tip = Kutsulinkin tekijä: { $name }

## Miksi viestikenttä ei voi lähettää, näytetään sen täytetekstinä

compose-lock-blocked = Poista esto lähettääksesi viestejä
compose-lock-dissolved = Tämä yhteisö on purettu.
compose-lock-no-permission = Et voi lähettää viestejä tällä kanavalla
compose-lock-key-pending = Avaimesi julkaisemiseen täällä on tulossa
compose-lock-timed-out = Olet jäähyllä { $until } asti

## Mikä päättää aikajanan

chat-end-blocked = Estetty: et saa uusia viestejä häneltä
chat-end-dissolved = Omistaja on purkanut tämän yhteisön.
chat-end-dissolved-named = Omistaja on purkanut yhteisön { $name }.

## Keskustelun taustakuva

wallpaper-remove-title = Poistetaanko taustakuva?
wallpaper-remove-text = Tämä poistaa taustakuvan ja palauttaa oletusteeman. Muutos synkronoituu yhteystietoosi ja muille laitteillesi.
wallpaper-uploading = Lähetetään…
wallpaper-uploading-percent = Lähetetään… { $percent } %

## Jonkun estäminen keskustelusta

block-user-title = Estä käyttäjä
block-user-text = Haluatko varmasti estää tämän käyttäjän? Et enää saa häneltä yksityisviestejä.

## Ponnahdusikkunan otsikot, kun ilmoitusasetusta ei voitu tallentaa

chat-notify-failed = Ilmoitusasetukset
chat-mute-failed = Mykistys

## Hyppääminen ensimmäiseen lukemattomaan viestiin

unread-jump-syncing = Synkronoidaan…
unread-jump-syncing-percent = Synkronoidaan… { $percent } %
unread-jump-unreachable = Ensimmäiseen lukemattomaan viestiin ei saatu yhteyttä.

## Mukautettu emoji, joka ei latautunut, sitä napsautettaessa

emoji-unavailable-title = Emoji ei ole saatavilla
emoji-unavailable-text = Tätä emojia ei voitu ladata (isäntä voi olla pois verkosta tai tiedosto on poistettu).
emoji-unavailable-why = Tätä emojia ei voitu ladata ({ $why }).

## Estäminen ja eston poisto: ilmoitus valmistumisen jälkeen

block-user-done = Käyttäjä estetty
unblock-user-done = Käyttäjän esto poistettu
unblock-user-title = Poista käyttäjän esto
unblock-user-text = Haluatko varmasti poistaa eston: { $name }?
request-accept-failed = Hyväksyminen epäonnistui
wallpaper-remove-failed = Taustakuvaa ei poistettu
wallpaper-processing = Käsitellään kuvaa...
wallpaper-bad-image = Tuota kuvaa ei voitu käyttää
wallpaper-edit-mode = Muokkaustila on käytössä.
wallpaper-static-title = Vain staattiset taustakuvat
wallpaper-static-text = Vectorin taustakuvat eivät animoidu. Otimme kuvasi ensimmäisen ruudun käyttöön sen sijaan.
wallpaper-hidden-title = Taustakuva
wallpaper-hidden-text = Taustakuvasi on asetettu. Jos haluat nähdä sen, ota käyttöön <b>Asetukset → Näyttö → Taustakuva</b>.
wallpaper-not-sent = Taustakuvaa ei lähetetty

## Keskustelun otsikko

chat-notes = Muistiinpanot
chat-notes-subtitle = Salatut muistiinpanot itsellesi
chat-call = Soita
chat-options = Keskusteluasetukset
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
history-failed = Vanhempien viestien lataus ei onnistunut
history-retry = Yritä uudelleen
chat-unread-divider = Uusi
chat-start-channel-title = Tervetuloa kanavalle #{ $name }
chat-start-channel = Tämä on kanavan alku.
chat-start-channel-alone = Tämä on aivan kanavan alku, sano hei! 👋
chat-start-limited = Tämä on historiasi alku.
chat-start-notes = Tämä on muistiinpanojesi alku.
chat-start-dm = Tämä on keskustelusi alku.
unread-jump-lots = Paljon lukematonta historiaa: jatketaanko latausta?
unread-jump-count = { NUMBER($count) }+ uutta viestiä

## Viestipyyntö viestikentän yläpuolella

request-title = Viestipyyntö
request-load-pictures = Hyväksy ladataksesi median ja profiilin
request-load = Hyväksy ladataksesi median
request-block = Estä
request-accept = Hyväksy
emoji-why-cancelled = Peruttu
emoji-why-not-found = Ei löytynyt
emoji-why-invalid = Virheellinen kuva
emoji-why-too-large = Kuva on liian suuri
emoji-why-no-cache = Ei välimuistihakemistoa
emoji-why-bad-url = Virheellinen emojin URL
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
react-details = Lisätietoja hiiren oikealla painikkeella

## Painike takaisin uusimpaan viestiin

jump-present = Hyppää nykyhetkeen
jump-new = { $count ->
    [one] { $count } uusi viesti
   *[other] { $count } uutta viestiä
}
jump-new-many = 99+ uutta viestiä
share-choose-chat = Valitse keskustelu, johon välitetään
