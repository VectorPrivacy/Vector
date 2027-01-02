### fi: machine-drafted, awaiting review by native speakers.
### App Store: selaus, sovelluksen sivu ja sen käyttöoikeudet.

store-title = Sovelluskauppa

## Mitä sovellus tarvitsee pelattavaksi, lauseissa "Tehty …" ja "Laitteelle …"

store-needs-keys = näppäimistö
store-needs-pad = ohjain
store-needs-touch = kosketusnäyttö
store-needs-keys-pad = näppäimistö tai ohjain
store-needs-keys-touch = näppäimistö tai kosketusnäyttö
store-needs-pad-touch = ohjain tai kosketusnäyttö
store-needs-all = näppäimistö, ohjain tai kosketusnäyttö
store-needs-none = näppäimistö ja hiiri
store-for = Vaatii: { $needs }
store-made-for = Vaatii: { $needs }. Tällä laitteella ei näytä olevan sopivaa ohjaustapaa

## Ohjaimet

store-control-touch = Kosketus
store-control-keys = Näppäimistö ja hiiri
store-control-pad = Ohjain

## Toiminnot

store-play = Pelaa
store-open = Avaa
store-launching = Käynnistetään…
store-opening = Avataan…
store-update = Päivitä
store-install = Asenna
store-update-ready = Päivitys valmis
store-see-all = Näytä kaikki
store-play-with-friends = Pelaa kavereiden kanssa
store-details = Tiedot
store-edit-listing = Muokkaa tietoja
store-copy-link = Kopioi linkki
store-refresh = Päivitä
store-try-again = Yritä uudelleen
store-uninstall = Poista sovellus { $name }

## Milloin sovellusta viimeksi pelattiin

store-played-now = juuri nyt
store-played-minutes = { $count } min sitten
store-played-hours = { $count } t sitten
store-played-days = { $count } pv sitten
store-played = Pelattu: { $when }
store-not-played = Ei vielä pelattu

## Sivupalkki ja puhelimen chipit

store-discover = Tutustu
store-library = Kirjasto
store-updates = Päivitykset
store-all-apps = Kaikki sovellukset
store-all = Kaikki
store-categories = Kategoriat
store-apps-tools = Sovellukset ja työkalut
store-fewer = Vähemmän
store-more = { $count } lisää
store-this-device = Tämä laite
store-no-controls = Ohjaimia ei löytynyt
store-add-controller = Lisää ohjain painamalla sen painiketta
store-fit-only = Vain sopivat
store-fits = Sopii tälle laitteelle
store-search = Haku
store-results = Tulokset
store-app-count = { $count ->
    [one] { $count } sovellus
   *[other] { $count } sovellusta
}

## Löydä

store-spotlight-together = Pelatkaa yhdessä
store-spotlight-new = Uutta Sovelluskaupassa
store-shelf-controller = Ohjain käteen
store-shelf-touch = Peliä tien päällä
store-shelf-keys = Näppäimistölle ja hiirelle
store-shelf-recent = Jatka siitä, mihin jäit
store-shelf-together = Pelatkaa yhdessä
store-new-arrivals = Uutuudet
store-browse = Selaa kategorioittain

## Listat

store-updates-ready = { $count ->
    [one] { $count } päivitys valmis
   *[other] { $count } päivitystä valmiina
}
store-updating = Päivitetään
store-update-all = Päivitä kaikki
store-no-results = Ei tuloksia haulle ”{ $query }”
store-no-results-hint = Kokeile nimeä, tekijää tai pelityyppiä
store-library-empty = Mitään ei ole vielä asennettu
store-library-empty-hint = Täällä ovat Sovelluskaupasta asentamasi sovellukset
store-discover-apps = Etsi sovelluksia
store-up-to-date = Kaikki on ajan tasalla
store-up-to-date-hint = Jokaisesta sovelluksestasi on uusin versio
store-nothing-fits = Mikään täällä ei sovi tälle laitteelle
store-nothing-fits-hint = Nämä on tehty muille ohjaustavoille
store-unfit = { $count ->
    [one] { $count } muu on tehty muille ohjaustavoille
   *[other] { $count } muuta on tehty muille ohjaustavoille
}
store-showing-unfit = Näytetään myös ne, jotka eivät ehkä sovi tälle laitteelle
store-show = Näytä
store-hide = Piilota
store-loading = Avataan Sovelluskauppaa
store-failed = Sovelluskauppaa ei voitu ladata

## Sovelluksen sivu

store-unknown-maker = Tuntematon tekijä
store-version = Versio
store-you-have = Sinulla on versio { $version }
store-size = Koko
store-released = Julkaistu
store-players = Pelaajat
store-kind = Tyyppi
store-multiplayer = Moninpeli
store-solo = Yksinpeli
store-app = Sovellus
store-game = Peli
store-plays-with = Ohjaustavat
store-about = Tietoja
store-whats-new = Uutta
store-version-number = Versio { $version }
store-publisher = Julkaisija
store-developer = Kehittäjä
store-category = Kategoria
store-installed = Asennettu
store-source = Lähde
store-app-id = Sovelluksen tunnus
store-information = Tiedot

## Käyttöoikeudet

store-permissions = Käyttöoikeudet
store-permissions-loading = Ladataan käyttöoikeuksia…
store-permissions-hint = Mitä { $name } saa käyttää. Voit poistaa minkä tahansa luvan milloin vain.
store-permissions-reset = Nollaa käyttöoikeudet

## Storen ympärillä

store-search-placeholder = Hae Sovelluskaupasta
store-refresh-failed = Sovelluskauppaa ei voitu päivittää
store-link-copied = Sovelluksen linkki kopioitu
store-installing = Asennetaan
store-uninstalling = Poistetaan sovellusta…
store-failed-action = Ei onnistunut
store-uninstall-title = Poistetaanko { $name }?
store-uninstall-text = Sovellus poistetaan laitteelta. Voit asentaa sen uudelleen milloin vain.
store-uninstall-confirm = Poista asennus
store-uninstalled = Sovellus poistettu
store-install-first = Asenna se ensin

## Pelaaminen kavereiden kanssa: keskustelun valinta, johon sovellus lähetetään

store-friends-search = Hae keskusteluja
store-friends-community = Yhteisö
store-friends-dm = Yksityisviesti
store-friends-hint = Lähetä { $name } keskusteluun, niin se avautuu sinulle
store-friends-no-chats = Ei vielä keskusteluja. Aloita keskustelu, niin voitte pelata yhdessä
store-friends-no-match = Keskusteluja ei löytynyt
store-friends-send = Lähetä

## Käyttöoikeuksien kysyminen ennen sovelluksen avaamista

store-permissions-none = Ei käyttöoikeuksia
store-permissions-failed = Käyttöoikeuksia ei voitu ladata
store-permissions-ask = { $name } pyytää käyttöoikeutta
store-permissions-ask-text = Salli ne, jotka haluat. Sovellus voi toimia vähemmälläkin, ja voit muuttaa näitä myöhemmin sen sivulla Sovelluskaupassa.
store-permissions-continue = Jatka
store-filter-all = Kaikki
store-filter-vector = Vector
store-filter-steam = Steam
store-steam-activity-shown = Näkyy pelattavana pelinä. Piilota peli muilta napsauttamalla
store-steam-activity-hidden = Piilotettu muilta. Näytä pelattavana pelinä napsauttamalla
store-steam-playing = Pelaa
store-filter-programs = Ohjelmat
store-add-program = Lisää ohjelma
store-programs-empty = Ei vielä ohjelmia
store-add-program-hint = Valitse pelin .exe-tiedosto, niin voit käyttää sen päällä overlayta
store-add-program-hint-mac = Valitse pelin sovellus, niin voit käyttää sen päällä overlayta
store-add-program-hint-linux = Valitse pelin ohjelma, AppImage tai .exe-tiedosto, niin voit käyttää sen päällä overlayta
store-program-remove = Poista kirjastosta
store-program-not-exe = Vectorin overlay ei toimi tämän ohjelman päällä
store-program-failed = Ohjelmaa ei voitu käynnistää
store-program-missing = Tiedostoa { $name } ei enää löydy. Poista ohjelma kirjastosta ja lisää se uudelleen
store-program-not-executable = Tiedostoa { $name } ei saa suorittaa. Salli suorittaminen tiedoston ominaisuuksissa tai komennolla chmod +x ja yritä uudelleen
store-program-needs-wine = Asenna Wine, jotta voit käynnistää Windows-ohjelmia täällä
store-program-closed = Ohjelma { $name } sulkeutui heti käynnistyttyään
store-program-closed-appimage = Ohjelma { $name } sulkeutui heti käynnistyttyään. Jotkin AppImage-tiedostot tarvitsevat asennetun FUSEn (libfuse2)
store-overlay-shown = Overlay on käytössä pelissä. Poista se tästä pelistä napsauttamalla
store-overlay-hidden = Overlay ei ole käytössä pelissä. Ota se käyttöön napsauttamalla
