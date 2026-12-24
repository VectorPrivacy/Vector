### fi: machine-drafted, awaiting review by native speakers.
### Äänikanavat: osallistujan oikean napsautuksen valikko.

voice-mute-for-me = Mykistä vain minulta
voice-unmute-for-me = Poista oma mykistys
voice-volume = Äänenvoimakkuus

## Moderaattorin rivit

voice-server-mute = Mykistä kaikilta
voice-server-unmute = Poista mykistys kaikilta
voice-server-deafen = Katkaise äänet jäseneltä
voice-server-undeafen = Palauta äänet jäsenelle
voice-move-to = Siirrä kanavalle { $channel }
voice-disconnect = Katkaise yhteys

## Osallistujan tila, pienen kuvakkeen työkaluvihjeenä

voice-sharing-their-screen = Jakaa näyttöään
voice-camera-on = Kamera päällä
voice-muted = Mykistetty
voice-muted-by-mod = Moderaattorin mykistämä
voice-deafened = Äänet katkaistu
voice-deafened-by-mod = Moderaattori katkaisi äänet
voice-live = Live
voice-you = Sinä
voice-stage-compact = Näytä vain kasvot
voice-stage-minimise = Tiivistä yhdelle riville
voice-stage-expand = Näytä koko puhelu
voice-note-elsewhere = toinen sovellus
voice-note-connecting = yhdistetään
voice-elsewhere-tip = Puhelussa toisella sovelluksella: ette kuule toisianne
voice-path-direct = { $ms } ms, häviö { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) } %, suora yhteys
voice-path-relay = { $ms } ms, häviö { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) } %, releen kautta
voice-path-usual-direct = { $ms } ms (yleensä { $usual } ms), häviö { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) } %, suora yhteys
voice-path-usual-relay = { $ms } ms (yleensä { $usual } ms), häviö { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) } %, releen kautta
voice-link-loss = häviö { $percent } %
voice-hide-their-screen = Piilota jaettu näyttö
voice-show-their-screen = Näytä jaettu näyttö

## Omat hallintapainikkeesi. $key on pikanäppäin, kuten "Ctrl+Shift+M".

voice-mute-key = Mykistä ({ $key })
voice-unmute-key = Poista mykistys ({ $key })
voice-deafen-key = Katkaise äänet ({ $key })
voice-undeafen-key = Palauta äänet ({ $key })
voice-camera-turn-off = Sammuta kamera
voice-camera-turn-on = Käynnistä kamera
voice-screen-stop = Lopeta näytön jakaminen
voice-screen-share = Jaa näyttö
voice-leave = Poistu puhelusta
voice-join = Liity puheluun
voice-joining = Liitytään…

## Jaettu näyttö

voice-your-screen = Oma näyttösi
voice-their-screen = Näyttö: { $name }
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
    [one] Jaat näyttöäsi · { $count } katsoja
   *[other] Jaat näyttöäsi · { $count } katsojaa
}
voice-no-mic = Mikrofonin käyttöä ei ole sallittu, joten muut eivät kuule sinua
voice-unstable = Yhteytesi on epävakaa
voice-unstable-tip = Useimmat yhteytesi ovat hitaita tai pätkivät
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
