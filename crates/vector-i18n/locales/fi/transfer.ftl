### fi: machine-drafted, awaiting review by native speakers.
### Tämän tilin lähettäminen toiselle laitteelle

## Siirron hyväksyntä PIN-koodilla tai salasanalla

transfer-approve-title = Hyväksy siirto
transfer-approve-pin = Lähetä tili uudelle laitteelle antamalla PIN-koodi.
transfer-approve-password = Lähetä tili uudelle laitteelle antamalla salasana.

## Kortin otsikko kussakin vaiheessa

transfer-title-match = Tarkista numero
transfer-title-approve = Kirjaudutaanko uudella laitteella?
transfer-title-finishing = Kirjaudutaan
transfer-title-sent = Lähetetty
transfer-title-done = Valmista
transfer-title-stopped = Siirto keskeytyi
transfer-title-send = Kirjaudu toisella laitteella
transfer-title-receive = Kirjaudu toisen laitteen avulla

## Toisen laitteen koodin skannaus

transfer-pick-lead = Avaa Asetukset laitteella, jolla olet kirjautuneena, ja valitse ”Kirjaudu toisella laitteella”. Skannaa sitten sen näyttämä QR-koodi.
transfer-scan = Skannaa QR-koodi
transfer-text-instead = Käytä tekstikoodia
transfer-scan-other-instead = Skannaa toisen laitteen koodi
transfer-scan-instead = Skannaa koodi

## Koodin näyttäminen

transfer-unnamed = Nimetön tili
transfer-code-lead-send = Napauta uudella laitteella ”Kirjaudu sisään” ja sitten ”Kirjaudu toisen laitteen avulla”. Skannaa tämä tai kirjoita koodi.
transfer-code-lead-receive = Avaa Asetukset laitteella, jolla olet kirjautuneena, ja valitse ”Kirjaudu toisella laitteella”. Skannaa sitten tämä tai kirjoita koodi.
transfer-copy = Kopioi
transfer-code-copied = Koodi kopioitu
transfer-expires = Voimassa vielä { $clock }
transfer-expired = Vanhentunut
transfer-new-code = Hae uusi koodi
transfer-type-instead = Kirjoita toisen laitteen koodi

## Koodin kirjoittaminen

transfer-enter-lead = Kirjoita toisella laitteella näkyvä koodi. Siinä on numero ja kolme sanaa.
transfer-connect = Yhdistä
transfer-connecting = Yhdistetään…
transfer-show-instead = Näytä koodi tällä laitteella

## Numeron täsmäytys

transfer-match-lead = Hyväksy kirjoittamalla tämä numero toisella laitteella.
transfer-signing-in-as = Kirjaudutaan tilille
transfer-approve-warning = Annat tilin täyden ja pysyvän hallinnan toiselle laitteelle. <b>Jatka vain, jos olet juuri nyt ottamassa käyttöön omaa laitettasi.</b> Vector ei koskaan pyydä tätä minkään vahvistamiseksi, avaamiseksi tai johonkin liittymiseksi.
transfer-number-label = Uudella laitteella näkyvä numero
transfer-approve = Hyväksy
transfer-deny = Hylkää
transfer-wrong-number = { $count ->
    [one] Se ei ole uudella laitteella näkyvä numero. { $count } yritys jäljellä.
   *[other] Se ei ole uudella laitteella näkyvä numero. { $count } yritystä jäljellä.
}

## Lähetys ja viimeistely

transfer-sending = Lähetetään tiliäsi…
transfer-sent-unconfirmed = Tili on matkalla. Viimeistele kirjautuminen uudella laitteella.
transfer-sent = Uusi laite kirjautuu sisään. Keskustelusi ja yhteisösi synkronoituvat sinne itsestään.
transfer-done = Valmis
transfer-signing-in = Kirjaudutaan…
transfer-try-again = Yritä uudelleen

## Kun siirto pysähtyy

transfer-stopped-early = Siirto keskeytyi ennen kuin se alkoi
transfer-ended = Siirto on päättynyt
transfer-stopped = Siirto keskeytyi.
transfer-arrival-expired = Saapuneet tilin tiedot ovat vanhentuneet. Aloita alusta.
transfer-finish-failed = Kirjautumista ei voitu viedä loppuun: { $error }

## Miksi tilin siirto evättiin

transfer-not-waiting = Siirto ei enää odota hyväksyntää
transfer-signer-account = Tämän tilin avain on allekirjoitussovelluksessasi, joten täältä ei ole mitään lähetettävää. Kirjaudu toisella laitteella samalla allekirjoitussovelluksella.
transfer-sign-in-first = Kirjaudu ensin sisään
transfer-account-changed = Tili vaihtui, joten mitään ei lähetetty
transfer-key-mismatch = Laitteelle tallennettu avain ei kuulu tähän tiliin, joten mitään ei lähetetty
