### Äänikanavat: osallistujan oikean napsautuksen valikko.

voice-mute-for-me = Mykistä minulta
voice-unmute-for-me = Poista mykistys minulta
voice-volume = Äänenvoimakkuus

## Moderaattorin rivit

voice-server-mute = Mykistä palvelimella
voice-server-unmute = Poista mykistys palvelimella
voice-server-deafen = Mykistä kuuloke palvelimella
voice-server-undeafen = Palauta kuuloke palvelimella
voice-move-to = Siirrä kanavalle: { $channel }
voice-disconnect = Katkaise yhteys

## Osallistujan tila, pienen kuvakkeen työkaluvihjeenä

voice-sharing-their-screen = Jakaa näyttöään
voice-camera-on = Kamera päällä
voice-muted = Mykistetty
voice-muted-by-mod = Moderaattorin mykistämä
voice-deafened = Kuuloke mykistetty
voice-deafened-by-mod = Moderaattori mykisti kuulokkeen
voice-live = Live
voice-you = Sinä
voice-stage-compact = Näytä vain kasvot
voice-stage-minimise = Tiivistä yhdelle riville
voice-stage-expand = Näytä koko puhelu
voice-note-elsewhere = toinen sovellus
voice-note-connecting = yhdistetään
voice-elsewhere-tip = Tässä puhelussa toisella sovelluksella: ette kuule toisianne
voice-path-direct = { $ms } ms, { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) } % häviö, suora
voice-path-relay = { $ms } ms, { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) } % häviö, releen kautta
voice-path-usual-direct = { $ms } ms (yleensä { $usual } ms), { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) } % häviö, suora
voice-path-usual-relay = { $ms } ms (yleensä { $usual } ms), { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) } % häviö, releen kautta
voice-link-loss = { $percent } % häviö
voice-hide-their-screen = Piilota heidän näyttönsä
voice-show-their-screen = Näytä heidän näyttönsä

## Omat hallintapainikkeesi. $key on pikanäppäin, kuten "Ctrl+Shift+M".

voice-mute-key = Mykistä ({ $key })
voice-unmute-key = Poista mykistys ({ $key })
voice-deafen-key = Mykistä kuuloke ({ $key })
voice-undeafen-key = Palauta kuuloke ({ $key })
voice-camera-turn-off = Sammuta kamera
voice-camera-turn-on = Kytke kamera päälle
voice-screen-stop = Lopeta näytön jakaminen
voice-screen-share = Jaa näyttösi
voice-leave = Poistu puhelusta
voice-join = Liity ääneen
voice-joining = Liitytään…

## Jaettu näyttö

voice-your-screen = Sinun näyttösi
voice-their-screen = Käyttäjän näyttö: { $name }
voice-smaller = Pienempi
voice-bigger = Suurempi
voice-hide = Piilota

## Kanavan tilarivi ja pilleri, kun olet muualla

voice-nobody = Täällä ei ole vielä ketään
voice-in-call = { $count ->
    [one] { $count } puhelussa
   *[other] { $count } puhelussa
}
voice-sharing = Jaat näyttöäsi
voice-sharing-watched = { $count ->
    [one] Jaat näyttöäsi · { $count } katsoo
   *[other] Jaat näyttöäsi · { $count } katsoo
}
voice-no-mic = Ei mikrofonin käyttöoikeutta: muut eivät kuule sinua
voice-unstable = Yhteytesi on epävakaa
voice-unstable-tip = Useimmat yhteytesi ovat hitaita tai pudottavat paketteja
voice-no-audio = Ilman ääntä
voice-waiting = Odotetaan muita · { $time }
voice-in-call-time = { $count ->
    [one] { $count } puhelussa · { $time }
   *[other] { $count } puhelussa · { $time }
}
voice-fallback-name = Ääni
voice-here-you = Olet täällä äänipuhelussa
voice-here-someone = Joku on äänipuhelussa
voice-restore = Takaisin kanavalle (Esc)
