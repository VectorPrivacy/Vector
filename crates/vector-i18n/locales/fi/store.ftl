### App Store: selaus, sovelluksen sivu ja sen käyttöoikeudet.

store-title = App Store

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
store-made-for = Vaatii: { $needs }. Tällä laitteella ei näytä olevan sellaista

## Ohjaimet

store-control-touch = Kosketus
store-control-keys = Näppäimistö ja hiiri
store-control-pad = Ohjain

## Toiminnot

store-play = Pelaa
store-open = Avaa
store-launching = Käynnistetään...
store-opening = Avataan...
store-update = Päivitä
store-install = Asenna
store-update-ready = Päivitys valmis
store-see-all = Näytä kaikki
store-play-with-friends = Pelaa kavereiden kanssa
store-details = Tiedot
store-edit-listing = Muokkaa listausta
store-copy-link = Kopioi linkki
store-refresh = Päivitä
store-try-again = Yritä uudelleen
store-uninstall = Poista asennus: { $name }

## Milloin sovellusta viimeksi pelattiin

store-played-now = juuri nyt
store-played-minutes = { $count } min sitten
store-played-hours = { $count } t sitten
store-played-days = { $count } pv sitten
store-played = Pelattu: { $when }
store-not-played = Ei vielä pelattu

## Sivupalkki ja puhelimen chipit

store-discover = Löydä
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
store-spotlight-new = Uutta App Storessa
store-shelf-controller = Tartu ohjaimeen
store-shelf-touch = Pelaa liikkeellä
store-shelf-keys = Tehty näppäimistölle ja hiirelle
store-shelf-recent = Takaisin pelin pariin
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
store-no-results = Ei tuloksia haulle “{ $query }”
store-no-results-hint = Kokeile nimeä, tekijää tai pelilajia
store-library-empty = Mitään ei ole vielä asennettu
store-library-empty-hint = App Storesta asentamasi sovellukset ovat täällä
store-discover-apps = Löydä sovelluksia
store-up-to-date = Kaikki on ajan tasalla
store-up-to-date-hint = Jokaisesta sovelluksestasi on uusin versio
store-nothing-fits = Mikään täällä ei sovi tälle laitteelle
store-nothing-fits-hint = Nämä on tehty muille ohjaimille
store-unfit = { $count ->
    [one] { $count } muu on tehty muille ohjaimille
   *[other] { $count } muuta on tehty muille ohjaimille
}
store-showing-unfit = Näytetään myös ne, jotka eivät välttämättä sovi tälle laitteelle
store-show = Näytä
store-hide = Piilota
store-loading = Avataan App Storea
store-failed = App Storea ei voitu ladata

## Sovelluksen sivu

store-unknown-maker = Tuntematon tekijä
store-version = Versio
store-you-have = Sinulla on versio { $version }
store-size = Koko
store-released = Julkaistu
store-players = Pelaajat
store-kind = Laji
store-multiplayer = Moninpeli
store-solo = Yksinpeli
store-app = Sovellus
store-game = Peli
store-plays-with = Pelataan käyttäen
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
store-permissions-hint = Mitä sovellus { $name } saa käyttää. Voit kytkeä minkä tahansa pois milloin vain.
store-permissions-reset = Nollaa käyttöoikeudet

## Storen ympärillä

store-search-placeholder = Hae App Storesta
store-refresh-failed = App Storen päivitys epäonnistui
store-link-copied = Sovelluksen linkki kopioitu
store-installing = Asennetaan
store-uninstalling = Poistetaan asennusta...
store-failed-action = Epäonnistui
store-uninstall-title = Poistetaanko asennus: { $name }?
store-uninstall-text = Tämä poistaa sovelluksen laitteeltasi. Voit asentaa sen uudelleen milloin vain.
store-uninstall-confirm = Poista asennus
store-uninstalled = Sovelluksen asennus poistettu
store-install-first = Asenna se ensin

## Pelaaminen kavereiden kanssa: keskustelun valinta, johon sovellus lähetetään

store-friends-search = Hae keskusteluja
store-friends-community = Yhteisö
store-friends-dm = Yksityisviesti
store-friends-hint = Lähetä keskusteluun sovellus { $name }, niin se aukeaa myös sinulle
store-friends-no-chats = Ei vielä keskusteluja: aloita yksi pelataksenne yhdessä
store-friends-no-match = Mikään keskustelu ei täsmää
store-friends-send = Lähetä

## Käyttöoikeuksien kysyminen ennen sovelluksen avaamista

store-permissions-none = Ei käyttöoikeuksia saatavilla
store-permissions-failed = Käyttöoikeuksien lataus epäonnistui
store-permissions-ask = { $name } pyytää käyttöoikeutta
store-permissions-ask-text = Kytke päälle se, minkä olet valmis jakamaan. Se voi toimia vähemmälläkin, ja voit muuttaa näitä myöhemmin sen App Store -sivulla.
store-permissions-continue = Jatka
