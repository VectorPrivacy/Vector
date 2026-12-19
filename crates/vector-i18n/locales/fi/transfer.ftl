### Tämän tilin lähettäminen toiselle laitteelle

## Siirron hyväksyntä PIN-koodilla tai salasanalla

transfer-approve-title = Hyväksy siirto
transfer-approve-pin = Anna PIN-koodisi lähettääksesi tämän tilin uudelle laitteelle.
transfer-approve-password = Anna salasanasi lähettääksesi tämän tilin uudelle laitteelle.

## Kortin otsikko kussakin vaiheessa

transfer-title-match = Tarkista numero
transfer-title-approve = Kirjaudutaanko uudella laitteella?
transfer-title-finishing = Kirjaudutaan
transfer-title-sent = Lähetetty
transfer-title-done = Valmista
transfer-title-stopped = Siirto pysäytetty
transfer-title-send = Kirjaudu sisään toisella laitteella
transfer-title-receive = Kirjaudu sisään toisella laitteella

## Toisen laitteen koodin skannaus

transfer-pick-lead = Avaa kirjautuneella laitteellasi Asetukset ja valitse Kirjaudu sisään toisella laitteella. Skannaa sitten sen näyttämä QR-koodi.
transfer-scan = Skannaa QR-koodi
transfer-text-instead = Käytä tekstikoodia
transfer-scan-other-instead = Skannaa toinen laite
transfer-scan-instead = Skannaa

## Koodin näyttäminen

transfer-unnamed = Nimetön tili
transfer-code-lead-send = Napauta uudella laitteella Kirjaudu, sitten Kirjaudu toisella laitteella, ja skannaa tämä tai kirjoita koodi.
transfer-code-lead-receive = Avaa kirjautuneella laitteellasi Asetukset ja valitse Kirjaudu sisään toisella laitteella, skannaa sitten tämä tai kirjoita koodi.
transfer-copy = Kopioi
transfer-code-copied = Koodi kopioitu
transfer-expires = Vanhenee: { $clock }
transfer-expired = Vanhentunut
transfer-new-code = Hae uusi koodi
transfer-type-instead = Kirjoita toisen laitteen koodi

## Koodin kirjoittaminen

transfer-enter-lead = Kirjoita toisella laitteellasi näkyvä koodi. Se on numero ja kolme sanaa.
transfer-connect = Yhdistä
transfer-connecting = Yhdistetään…
transfer-show-instead = Näytä koodi tällä laitteella

## Numeron täsmäytys

transfer-match-lead = Kirjoita tämä numero toisella laitteellasi hyväksyäksesi.
transfer-signing-in-as = Kirjaudutaan tilille
transfer-approve-warning = Annat tämän tilin täyden ja pysyvän hallinnan toiselle laitteelle. <b>Jatka vain, jos otat omaa laitettasi käyttöön juuri nyt.</b> Vector ei koskaan pyydä tätä vahvistamiseen, avaamiseen tai mihinkään liittymiseen.
transfer-number-label = Uudella laitteella näkyvä numero
transfer-approve = Hyväksy
transfer-deny = Hylkää
transfer-wrong-number = { $count ->
    [one] Tuo ei ole uuden laitteen numero. { $count } yritys jäljellä.
   *[other] Tuo ei ole uuden laitteen numero. { $count } yritystä jäljellä.
}

## Lähetys ja viimeistely

transfer-sending = Lähetetään tiliäsi…
transfer-sent-unconfirmed = Tilisi on matkalla. Viimeistele kirjautuminen uudella laitteella.
transfer-sent = Uusi laitteesi kirjautuu sisään. Keskustelusi ja yhteisösi synkronoituvat sinne itsestään.
transfer-done = Valmis
transfer-signing-in = Kirjaudutaan…
transfer-try-again = Yritä uudelleen

## Kun siirto pysähtyy

transfer-stopped-early = Siirto pysähtyi ennen alkamistaan
transfer-ended = Siirto on päättynyt
transfer-stopped = Siirto pysähtyi.
transfer-arrival-expired = Saapunut tili on vanhentunut. Aloita alusta.
transfer-finish-failed = Kirjautumista ei voitu viimeistellä: { $error }

## Miksi tilin siirto evättiin

transfer-not-waiting = Siirto ei enää odota hyväksyntää
transfer-signer-account = Tämän tilin avain on allekirjoitussovelluksessasi, joten täältä ei voi lähettää mitään. Kirjaudu allekirjoittajallasi toisella laitteella.
transfer-sign-in-first = Kirjaudu ensin sisään
transfer-account-changed = Tili vaihtui, joten mitään ei lähetetty
transfer-key-mismatch = Tämän laitteen tallennettu avain ei vastaa tiliä, joten mitään ei lähetetty
