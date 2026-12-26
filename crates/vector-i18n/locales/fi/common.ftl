### fi: machine-drafted, awaiting review by native speakers.
### Useilla näytöillä jaetut sanat ja rivit.

## Ponnahdusikkunoiden painikkeet

dialog-okay = OK
dialog-confirm = Vahvista
dialog-cancel = Peruuta
dialog-close = Sulje
dialog-open = Avaa
dialog-rename = Nimeä uudelleen
dialog-save = Tallenna
dialog-shift-skip = Vinkki: ohitat tämän vahvistuksen pitämällä Shiftiä painettuna, kun napsautat.

## Ikkunan otsikkopalkki

window-minimize = Pienennä
window-restore = Palauta koko
window-maximize = Suurenna
window-close = Sulje
help = Ohje

## Vector Web: piilotettu painike sivun ensimmäisenä, jonka ruudunlukija löytää. Selain ei kerro, onko ruudunlukija käytössä, joten Vector piirtää sille vasta pyydettäessä.

a11y-web-enable = Ota ruudunlukijatuki käyttöön

## Näytetään, kun toiminnon vastausta ei koskaan tullut, koska sovelluksen taustaosa pysähtyi

backend-stopped = Taustaprosessi pysähtyi

## Ilmoitukset, kun jotain on leikepöydällä

copied = Kopioitu
copied-link = Linkki kopioitu
copied-clipboard = Kopioitu leikepöydälle
copied-app-link = Sovelluksen linkki kopioitu
copy-link = Kopioi linkki
save-failed = Tallentaminen ei onnistunut

## Latauksen edistyminen

progress-mb = { NUMBER($done, minimumFractionDigits: 1, maximumFractionDigits: 1) }/{ NUMBER($total, minimumFractionDigits: 1, maximumFractionDigits: 1) } Mt

## Näytetään, kun toiminto keskeytyi ennen valmistumista

cancelled = Peruttu

## Hakukentän täyte

search = Haku

## Tunnuksen kopiointi Lisäasetustilassa: valikkorivi, ja .done on ilmoitus kopioinnin jälkeen

copy-id-message = Kopioi viestin tunnus
    .done = Viestin tunnus kopioitu
copy-id-user = Kopioi käyttäjän tunnus
    .done = Käyttäjän tunnus kopioitu
copy-id-role = Kopioi roolin tunnus
    .done = Roolin tunnus kopioitu
copy-id-community = Kopioi yhteisön tunnus
    .done = Yhteisön tunnus kopioitu
copy-id-channel = Kopioi kanavan tunnus
    .done = Kanavan tunnus kopioitu

## Aikavälit, esim. aikakatkaisun valintoihin

time-seconds = { $count ->
    [one] { $count } sekunti
   *[other] { $count } sekuntia
}
time-minutes = { $count ->
    [one] { $count } minuutti
   *[other] { $count } minuuttia
}
time-hours = { $count ->
    [one] { $count } tunti
   *[other] { $count } tuntia
}
time-days = { $count ->
    [one] { $count } päivä
   *[other] { $count } päivää
}
time-weeks = { $count ->
    [one] { $count } viikko
   *[other] { $count } viikkoa
}

## Lyhyt lähtölaskenta yli minuutille

countdown-days = { $days } pv { $hours } t
countdown-hours = { $hours } t { $minutes } min

## Päävalikon kytkin kaikelle, minkä voi kiinnittää sinne

main-menu-pin = Kiinnitä päävalikkoon
main-menu-unpin = Poista kiinnitys

## Numerot

percent = { $value } %

## Nimien yhdistäminen

either = { $first } tai { $second }

## Paikkanimet

community-unnamed = Yhteisö

## Tiedostotyypit järjestelmän tiedostovalitsimessa

picker-filter-images = Kuvat
picker-filter-image = Kuva
picker-filter-audio = Äänitiedostot
picker-filter-program = Ohjelmat
picker-filter-files = Tiedostot
select-search = Hae
select-no-match = Ei osumia
