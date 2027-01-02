### fi: machine-drafted, awaiting review by native speakers.
core-upload-stalled-accepted-nothing-bytes = Lähetys jumiutui: { $server } ei ottanut mitään vastaan { $seconds } sekuntiin ({ $sent } / { $total } tavua lähetetty)
core-upload-stalled-received-all-bytes = Lähetys jumiutui: { $server } sai kaikki { $total } tavua mutta ei vastannut { $seconds } sekuntiin
core-upload-request-failed = Lähetyspyyntö ei onnistunut: { $error }
core-upload-no-upload-attempts-were = Lähetystä ei yritetty
core-upload-accepted-upload-but-blob = { $server } hyväksyi lähetyksen, mutta tiedostoa ei saa sieltä ladattua
core-upload-no-media-server-configured = Mediapalvelinta ei ole määritetty.
core-upload-accept-files = { $host } ei hyväksy tätä tiedostotyyppiä: { $kind }.
core-upload-refused-files-before = { $host } on aiemmin hylännyt tämänkokoisia tiedostoja ({ $size }).
core-upload-today-upload-allowance-used = Päivän lähetyskiintiö ({ $limit }) palvelimella { $host } on täynnä ({ $used } lähetetty). Kiintiö nollautuu keskiyöllä UTC-aikaa.
core-upload-today-s-upload-allowance-on-is = Päivän lähetyskiintiö palvelimella { $host } on täynnä. Kiintiö nollautuu keskiyöllä UTC-aikaa.
core-upload-storage-full-delete-some = Tallennustilasi palvelimella { $host } on täynnä ({ $used } / { $limit }). Poista sieltä tiedostoja tai käytä toista palvelinta.
core-upload-storage-full = Tallennustilasi palvelimella { $host } on täynnä.
core-upload-allows-files-up-account = { $host } hyväksyy tililtäsi enintään tämänkokoiset tiedostot: { $limit }.
core-upload-accept-file-large = { $host } ei hyväksy näin suurta tiedostoa.
core-upload-accept-kind-file = { $host } ei hyväksy tällaisia tiedostoja.
core-upload-only-takes-uploads-from = { $host } hyväksyy lähetyksiä vain tuntemiltaan Vector-tileiltä. { $detail }
core-upload-rate-limiting-try-again = { $host } rajoittaa pyyntöjesi määrää. Yritä uudelleen { $seconds } s kuluttua.
core-upload-is-rate-limiting-you-try-again = { $host } rajoittaa pyyntöjesi määrää. Yritä uudelleen hetken päästä.
core-upload-out-space = Palvelimen { $host } tallennustila on lopussa.
core-upload-blocked-file = { $host } on estänyt tämän tiedoston.
core-upload-vector-checking-time-relays = Vector tarkistaa kellonaikaa releiltäsi. Yritä uudelleen hetken päästä.
core-upload-turn-decentralised-clock-settings = Ota asetuksissa käyttöön Hajautettu kello tai aseta laitteen kello päivittymään automaattisesti.
core-upload-rejected-upload-signature-timestamp = { $host } hylkäsi lähetyksen allekirjoituksen aikaleiman takia. Laitteen kello voi olla väärässä.
core-upload-rejected-upload-authorization = { $host } ei hyväksynyt lähetyksen valtuutusta ({ $detail }).
core-upload-hit-internal-error = Palvelimella { $host } tapahtui sisäinen virhe.
core-upload-refused-vector-upload-signature = { $host } ei hyväksynyt Vectorin allekirjoitusta ({ $detail }).
core-upload-having-trouble-http = Palvelimella { $host } on ongelmia (HTTP { $status }).
core-upload-request-failed-short = Lähetyspyyntö ei onnistunut
core-upload-cancelled = Lähetys peruttu
core-upload-stalled = Lähetys jumiutui
core-upload-stopped-accepting-file-mid = { $host } lakkasi ottamasta tiedostoa vastaan kesken lähetyksen.
core-upload-could-not-reached = Palvelimeen { $host } ei saatu yhteyttä.
core-upload-altered-file-instead-storing = { $host } muutti tiedostoa eikä tallentanut sitä sellaisenaan.
core-upload-no-media-server-is-configured-add = Mediapalvelinta ei ole määritetty. Lisää sellainen kohdassa Asetukset → Verkko.
core-upload-no-media-server-accepted = Mikään mediapalvelin ei hyväksynyt tiedostoa:
core-upload-i2p-only-media-servers = Vain I2P on päällä, joten mediapalvelimet eivät ole käytössä.
core-upload-take-uploads-from-account = { $host } ei hyväksy lähetyksiä tältä tililtä.
core-upload-allows-files-up = { $host } hyväksyy enintään tämänkokoiset tiedostot: { $bytes }.
core-upload-invalid-server-url = Virheellinen palvelimen osoite: { $error }
core-upload-clock-slow = Palvelimen { $host } mukaan laitteen kello on noin { $span } jäljessä. { $hint }
core-upload-clock-fast = Palvelimen { $host } mukaan laitteen kello on noin { $span } edellä. { $hint }
core-span-seconds = { $count ->
    [one] { $count } sekunti
   *[other] { $count } sekuntia
}
core-span-minutes = { $count ->
    [one] { $count } minuutti
   *[other] { $count } minuuttia
}
core-span-hours = { $count ->
    [one] { $count } tunti
   *[other] { $count } tuntia
}
core-span-days = { $count ->
    [one] { $count } päivä
   *[other] { $count } päivää
}

core-media-server-url-cannot-empty = Osoite ei voi olla tyhjä
core-media-server-url-must-use-https = Osoitteen alussa on oltava https:// tai http://
core-media-server-url-must-include-host = Osoitteesta puuttuu palvelimen nimi
core-media-server-invalid-url = Virheellinen osoite: { $error }

core-reaction-message-reached-reaction-limit = Viestissä on jo enimmäismäärä reaktioita
core-reaction-used-all-new-reactions = Et voi enää lisätä uusia reaktioita tähän viestiin

core-call-calls-not-available = Puhelut eivät ole käytettävissä
core-call-voice-available-platform-yet = Äänikanavat eivät vielä toimi tällä alustalla
core-call-not-available-platform = Ei saatavilla tällä alustalla
core-call-not-valid-npub = npub ei kelpaa
core-call-leave-voice-channel-first = Poistu ensin äänikanavalta
core-call-already-call = Olet jo puhelussa
core-call-no-incoming-call-accept = Ei saapuvaa puhelua
core-call-no-call = Ei puhelua käynnissä
core-call-they-cannot-receive-video = Vastapuoli ei voi vastaanottaa videota
core-call-their-vector-cannot-play = Vastapuolen Vector ei osaa toistaa videotasi. Uudempi versio osaa.
core-call-screen-recording-off-vector = Vectorilla ei ole näytön tallennuslupaa Järjestelmäasetuksissa

core-voice-not-call = Et ole tässä puhelussa
core-voice-unavailable = Ääni ei ole käytettävissä: { $error }
core-voice-end-call-first = Lopeta ensin nykyinen puhelu
core-voice-channel = Se ei ole äänikanava
core-voice-channel-key-hasn-arrived = Tämän kanavan avain ei ole vielä saapunut
core-voice-connect-channel = Et voi liittyä tälle kanavalle
core-voice-share-video-channel = Et voi jakaa videota tällä kanavalla
core-voice-not-in-that-call = Et ole siinä puhelussa
core-voice-moderator-muted-call = Moderaattori mykisti sinut tässä puhelussa
core-voice-moderator-deafened-call = Moderaattori katkaisi sinulta äänet tässä puhelussa
core-voice-video-ready-call-yet = Video ei ole vielä valmiina tässä puhelussa
core-voice-they-share-video-here = Vastapuoli ei voi jakaa videota täällä
core-voice-no-such-channel = Kanavaa ei ole olemassa

core-preset-one-message = { $count ->
    [one] { $count } osuma
   *[other] { $count } osumaa
} yhdessä viestissä
core-preset-window = { $count ->
    [one] { $count } osuma
   *[other] { $count } osumaa
} ajanjakson aikana
core-preset-trips = Laukeaa, kun kertyy { $thresholds }.
core-preset-list-matched-whole-words = { $count ->
    [one] { $count } sana
   *[other] { $count } sanaa
} listalla. Haku etsii kokonaisia sanoja, ellei sanan ympärillä ole *-merkkejä.
core-preset-link-domains = Linkkien verkkotunnukset
core-preset-blocked-subdomains-included = { $count ->
    [one] { $count } verkkotunnus
   *[other] { $count } verkkotunnusta
} estetty aliverkkotunnuksineen.
core-preset-same-message-repeated = Sama viesti toistuvasti
core-preset-one-account-posting-same = Yksi tili lähettää samaa viestiä yhä uudelleen { $minutes } minuutin sisällä. Kirjainkokoa, välimerkkejä ja numeroita ei huomioida, joten niiden muuttaminen ei auta.
core-preset-one-account-posting-the-same-thing = Yksi tili lähettää samaa viestiä yhä uudelleen. Kirjainkokoa, välimerkkejä ja numeroita ei huomioida, joten niiden muuttaminen ei auta.
core-preset-posting-too-fast = Liian tiheä viestittely
core-preset-one-account-messages-counted = Yhden tilin viestien määrä { $seconds } sekunnin aikana, sisällöstä riippumatta.
core-preset-mass-tagging = Joukkomainitseminen
core-preset-how-many-distinct-people = Kuinka monta ERI ihmistä yhdessä viestissä mainitaan. Saman ihmisen toistuva mainitseminen lasketaan kerran.
core-preset-many-accounts-one-line = Monta tiliä, sama viesti
core-preset-more-separate-accounts-posting = Vähintään { $count } eri tiliä lähettää saman viestin samaan aikaan. Hyökkäyksen tuntomerkki.
core-preset-join-flood = Liittymistulva
core-preset-more-joins-within-minutes = Vähintään { $count } liittymistä { $minutes } minuutin sisällä.
core-preset-new-account = Uusi tili
core-preset-joined-less-than-hours = Liittynyt alle { $hours ->
    [one] tunti
   *[other] { $hours } tuntia
} sitten.
core-preset-barely-posted = Tuskin yhtään viestiä
core-preset-posted-most = Lähettänyt enintään { $count ->
    [one] { $count } viestin
   *[other] { $count } viestiä
}.
core-preset-someone-posts-word-from = Joku kirjoittaa sanan, joka on listallasi.
core-preset-words-catch = Sanat, joihin tartutaan
core-preset-one-per-line-use = Yksi per rivi. Muodolla *sana* löydät sanan myös pidempien sanojen sisältä.
core-preset-someone-posts-link-domain = Joku lähettää linkin, jonka verkkotunnus on listallasi.
core-preset-domains-block = Estettävät verkkotunnukset
core-preset-one-per-line-matches = Yksi per rivi. Koskee myös aliverkkotunnuksia.
core-preset-one-account-posting-same-thing-over-over = Yksi tili lähettää samaa viestiä yhä uudelleen puolen tunnin sisällä. Kirjainkokoa, välimerkkejä ja numeroita ei huomioida, joten niiden muuttaminen ei auta.
core-preset-one-message-naming-crowd = Yksi viesti mainitsee koko joukon. Vain eri ihmiset lasketaan, joten kaksikymmentä mainintaa samalle ihmiselle on yksi ihminen: ärsyttävää, mutta ei hyökkäys.
core-preset-one-account-posting-faster = Yksi tili lähettää viestejä nopeammin kuin kukaan ehtii kirjoittaa, sisällöstä riippumatta. Paljastaa spämmääjän, joka muuttaa tekstiään aina juuri sen verran, että se näyttää erilaiselta.
core-preset-over-how-many-seconds = Aikaikkuna sekunteina
core-preset-span-counts-within-10 = Aika, jolta viestit lasketaan. 10 paljastaa äkillisen ryöpyn, 60 jatkuvan tulvan.
core-preset-separate-accounts-posting-same = Eri tilit lähettävät saman viestin samaan aikaan. Hyökkäyksen tuntomerkki.
core-preset-vector-defaults = Vectorin oletukset
core-preset-raid-detection-running-here = Hyökkäysten tunnistus, joka on täällä jo käytössä. Avaa se, niin voit lukea kaikki säännöt tai tallentaa oman versiosi.
core-preset-swarm-fresh-accounts-posting = Liuta uusia tilejä lähettää samaa viestiä
core-preset-built-anti-raid-policy = Valmis käytäntö hyökkäyksiä vastaan: havaitsee hyökkäykset ajoissa ja näyttää listan epäillyistä, jotta voit toimia nopeasti.
core-preset-what-these-rules-do = Mitä nämä säännöt tekevät
core-preset-every-rule-runs-here = Kaikki täällä voimassa olevat säännöt järjestyksessä.
core-preset-how-much-takes-trip = Kuinka paljon säännön laukeamiseen tarvitaan ja kuinka varma tulos on.
core-preset-scam-links = Huijauslinkit
core-preset-blocks-link-shorteners-redirectors = Estää linkinlyhentäjät ja uudelleenohjaukset, joiden taakse huijaukset kätkeytyvät.
core-preset-claim-airdrop-bit-ly = Lunasta airdropisi osoitteessa bit.ly/…
core-preset-only-catches-shorteners-bundled = Tunnistaa vain mukana tulevan listan lyhentäjät ja itse lisäämäsi verkkotunnukset.
core-preset-also-block-these-domains = Estä myös nämä verkkotunnukset
core-preset-one-per-line-bundled = Yksi per rivi. Mukana tuleva lyhentäjien lista on aina käytössä.
core-preset-never-flag-these-domains = Älä koskaan merkitse näitä verkkotunnuksia
core-preset-own-links-docs-anything = Omat linkkisi, ohjeet ja kaikki muu, mihin luotat.
core-preset-no-spam = Ei spämmiä
core-preset-same-message-over-over = Sama viesti yhä uudelleen, yhdeltä tai monelta tililtä.
core-preset-same-pitch-twelve-times = Sama mainos kaksitoista kertaa
core-preset-counts-shapes-not-words = Katsoo viestin rakennetta, ei sanoja: kirjainkoon, välimerkkien tai numeroiden vaihtaminen ei auta spämmääjää.
core-preset-word-filter = Sanasuodatin
core-preset-any-list-words-choose = Haluamasi sanat listana, poikkeuksia voi tehdä kanavittain.
core-preset-spoilers-slurs-scam-phrase = Spoilerit, solvaukset tai huijausviestit
core-preset-whole-words-default-filtering = Oletuksena haetaan kokonaisia sanoja, joten sanan ”kala” suodatus ei koske sanaa ”kalastus”.
core-preset-allowed-these-channels = Sallittu näillä kanavilla
core-preset-filter-ignores-these-channels = Suodatin ei koske näitä kanavia lainkaan.
core-preset-mass-tagging-name = Joukkomainitseminen
core-preset-one-message-names-crowd = Yksi viesti, jossa mainitaan koko joukko eikä vain yhtä ihmistä.
core-preset-post-tagging-twelve-people = Viesti, jossa mainitaan kaksitoista ihmistä kerralla
core-preset-counts-distinct-people-per = Laskee, montako eri ihmistä viestissä mainitaan. Jos samaa ihmistä pingataan kaksikymmentä kertaa, tulos on silti yksi.
core-preset-announcement-channels-where-tagging = Tiedotuskanavat, joilla kaikkien mainitseminen on koko idea.
core-preset-rate-limit = Nopeusraja
core-preset-too-many-messages-too = Yhdeltä tililtä liikaa viestejä liian nopeasti, sisällöstä riippumatta.
core-preset-twelve-messages-ten-seconds = Kaksitoista viestiä kymmenessä sekunnissa
core-preset-counts-messages-not-content = Laskee viestejä, ei katso sisältöä: nopea kirjoittaja voi laukaista säännön vilkkaalla kanavalla, joten katso esikatselu ennen käyttöönottoa.
core-preset-start-from-scratch = Aloita alusta
core-preset-empty-policy-name-add = Tyhjä käytäntö. Nimeä se, lisää haluamasi säännöt ja katso esikatselu, ennen kuin mikään astuu voimaan.
core-preset-whatever-community-actually-needs = Juuri sitä, mitä tämä yhteisö tarvitsee
core-preset-policy-no-rules-catches = Käytäntö ilman sääntöjä ei tee mitään, ja esikatselu kertoo sen sinulle.
core-preset-policy-name = Käytännön nimi
core-preset-what-will-see-list = Tämä nimi näkyy listassa.
core-preset-add-many-like-any = Lisää niin monta kuin haluat. Jo yksikin osuma riittää merkitsemiseen.
core-preset-these-channels-ignored-entirely = Käytäntö ei koske näitä kanavia lainkaan.
core-preset-new-policy = Uusi käytäntö
core-preset-words = Sanat
core-preset-patterns = Hakulausekkeet
core-preset-rules = Säännöt
core-preset-expressions = { $count ->
    [one] { $count } hakulauseketta
   *[other] { $count } hakulauseketta
} verrataan jokaiseen viestiin.
core-preset-hits = { $count ->
    [one] { $count } osuma
   *[other] { $count } osumaa
}
core-preset-then = { $first }, sitten { $next }

core-policy-posted-same-message-other = Lähetti saman viestin kuin { $count ->
    [one] { $count } muu jäsen
   *[other] { $count } muuta jäsentä
} – ”{ $quoted }”
core-policy-joined-burst = Liittyi { $count } liittyjän ryöpyssä
core-policy-barely-posted = Tuskin yhtään viestiä
core-policy-repeated-one-message-times = { $count ->
    [one] Toisti samaa viestiä kerran
   *[other] Toisti samaa viestiä { $count } kertaa
}
core-policy-posted-flagged-link = Lähetti { $count ->
    [one] { $count } kielletyn linkin
   *[other] { $count } kiellettyä linkkiä
}
core-policy-posted-flagged-link-s = Lähetti { $count ->
    [one] { $count } kielletyn linkin
   *[other] { $count } kiellettyä linkkiä
}: { $domains }
core-policy-used-time = { $count ->
    [one] Käytti sanaa { $name } (kerran)
   *[other] Käytti sanaa { $name } ({ $count } kertaa)
}
core-policy-matched-rule = Osui sääntöön { $rule }
core-policy-long-standing-member = Pitkäaikainen jäsen
core-policy-sent-messages = Lähetti { $count ->
    [one] { $count } viestin
   *[other] { $count } viestiä
} { $seconds } sekunnissa

core-raid-community-owner = Yhteisön omistaja
core-raid-holds-role = On rooli
core-raid-posted-same-message-other = Lähetti saman viestin kuin { $count ->
    [one] { $count } muu jäsen
   *[other] { $count } muuta jäsentä
}
core-raid-joined-last-24h = Liittyi viimeisten 24 tunnin aikana
core-raid-never-posted = Ei yhtään viestiä
core-raid-only-message = Vain { $count ->
    [one] { $count } viesti
   *[other] { $count } viestiä
}
core-raid-repeats-one-message = Toistaa samaa viestiä
core-raid-long-standing-active-member = Pitkäaikainen, aktiivinen jäsen
core-raid-varied-conversation-history = Monipuolinen keskusteluhistoria

core-community-svg-supported-community-icons = SVG-kuvia ei voi käyttää yhteisön kuvakkeena tai bannerina
core-community-relay-stopped-answering = Rele lakkasi vastaamasta
core-community-still-connecting-wait-moment = Yhteys verkkoon { $network } on vielä kesken. Odota hetki ja yritä uudelleen.
core-community-none-community-relays-reachable = Yhteisön releisiin ei saada yhteyttä verkossa { $network }.
core-community-no-relay-accepted-event = Mikään rele ei ottanut tapahtumaa vastaan
core-community-no-relay-accepted-the-event-within = Mikään rele ei ottanut tapahtumaa vastaan { $seconds } sekunnissa
core-community-only-community-staff-hold = Kirjoitusavain on vain yhteisön ylläpidolla. Pyydä ylläpitäjää lähettämään ylennyksesi uudelleen
core-community-already-invite-link-labeled = Sinulla on jo kutsulinkki nimeltä ”{ $label }”. Valitse toinen nimi.
core-community-needs-permission = { $action }: tarvitset oikeuden ”{ $permission }”
core-community-category-needs-name = Kategorialla on oltava nimi
core-community-holds-most-categories = Yhteisössä voi olla enintään { $max } kategoriaa
core-community-no-room-another-category = Uudelle kategorialle ei ole tilaa
core-community-no-room-between-those = Kategorioiden väliin ei mahdu enää uutta
core-community-no-room-between-those-channels = Kanavien väliin ei mahdu enää uutta
core-community-category-sets-own-permissions = Kategorialla on omat oikeutensa, joten kanavan lisääminen siihen vaatii oikeuden ”Hallitse rooleja” kategoriassa
core-community-duplicate-private-channel-read = Et voi monistaa yksityistä kanavaa, jota et voi lukea
core-community-channel-permissions-set-above = Kanavalla on oikeuksia, jotka on asetettu sinun rooliesi yläpuolelta, joten sen voi monistaa vain joku sinua ylempänä oleva
core-community-channel-made-but-not = Kanava luotiin, mutta kaikkea ei voitu kopioida siihen: { $error }
core-community-no-room-order-these = Näitä ei mahdu järjestämään
core-community-making-channel-private-needs = Kanavan voi muuttaa yksityiseksi vain, jos yhteisössä ovat käytössä uudet roolit
core-community-only-edit-private-channel = Voit muokata yksityistä kanavaa vain, jos voit lukea sitä
core-community-turn-view-channel-back = Ota ”Näytä kanava” takaisin käyttöön kaikille ennen kuin teet tästä kanavasta julkisen
core-community-channel-public-every-member = Kanava on julkinen, joten kaikki jäsenet voivat jo lukea sitä
core-community-channel-is-public-every-member-already = Kanava on julkinen, joten kaikki jäsenet voivat jo lukea sitä
core-community-not-authorized-manage-channel = Sinulla ei ole oikeutta hallita pääsyä tälle kanavalle
core-community-channel-no-permission-less = Kanavalla ei ole pelkän pääsyn antavaa roolia, jonka voisi myöntää
core-community-channel-public-there-no = Kanava on julkinen, joten pääsyä ei voi poistaa
core-community-owner-supreme-cannot-removed = Omistajaa ei voi poistaa
core-community-channel-access-role-not = Kanavan pääsyrooli ei ole vielä saapunut. Yritä uudelleen, kun yhteisön hallintatiedot on haettu
core-community-we-hold-no-key = Tällä laitteella ei ole kanavan avainta, joten sitä ei voi vaihtaa
core-community-roster-read-whole-no = Jäsenluetteloa ei voitu lukea kokonaan, joten yhdenkään kanavan avainta ei vielä vaihdettu
core-community-the-roster-couldn-t-be-read = Jäsenluetteloa ei voitu lukea kokonaan, joten yhdenkään kanavan avainta ei vielä vaihdettu. Yritetään uudelleen seuraavan päivityksen yhteydessä
core-community-too-many-invite-links = Kutsulinkkejä on liikaa synkronoitavaksi. Mitätöi osa tai odota, että ne vanhenevat
core-community-private-channel-key-not = Yksityisen kanavan avain ei ole vielä saapunut
core-community-copy-invite-list-read = Kutsulistasi kopiota ei voitu lukea, joten sitä ei korvata: { $error }
core-community-channel-pins-sealed-under = Kanavan kiinnitykset on salattu avaimella, jota sinulla ei ole. Uusi kiinnitys poistaisi ne
core-community-channel-already-holds-pins = Kanavalla on jo { $max } kiinnitystä. Poista ensin yksi
core-dm-already-holds-pins = Tässä keskustelussa on jo { $max } kiinnitystä. Poista ensin yksi.
core-community-message-not-found-device = Viestiä ei löydy tämän laitteen historiasta
core-community-message-wrap-no-longer = Viestiä ei enää löydy yhteisön releiltä
core-community-message-from-key-epoch = Viesti on ajalta, jonka avainta tällä laitteella ei enää ole
core-community-message-seal-form-cannot = Tällä tavalla salattua viestiä ei voi kiinnittää
core-community-message-proof-did-not = Viestin aitoutta ei voitu varmistaa
core-community-message-from-root-epoch = Viesti on ajalta, jonka juuriavainta tällä laitteella ei enää ole
core-community-no-invite-list-found = Kutsulistaa ei löytynyt, joten mitään ei voitu mitätöidä
core-community-control-plane-read-whole = Yhteisön hallintatietoja ei voitu lukea kokonaan
core-community-invite-expired = Tämä kutsu on vanhentunut
core-community-invite-link-been-revoked = Kutsulinkki on mitätöity
core-community-invite-bundle-not-found = Kutsun tietoja ei löytynyt releiltä
core-community-timed-out-here-until = Olet täällä jäähyllä. Jäähy päättyy { $time }
core-community-not-authorized-kick-member = Sinulla ei ole oikeutta poistaa tätä jäsentä yhteisöstä
core-community-only-time-out-members = Voit antaa jäähyn vain sinua alempana oleville jäsenille, ja siihen tarvitset oikeuden ”Anna jäsenille jäähy”
core-community-nickname-hold-line-breaks = Lempinimessä ei voi olla rivinvaihtoja tai ohjausmerkkejä
core-community-nickname-most-characters = Lempinimessä voi olla enintään { $max } merkkiä
core-community-change-nickname-here = Et voi vaihtaa lempinimeäsi täällä
core-community-only-change-nicknames-members = Voit vaihtaa vain sinua alempana olevien jäsenten lempinimiä, ja siihen tarvitset oikeuden ”Hallitse lempinimiä”
core-community-do-not-outrank-member = Et ole tätä jäsentä ylempänä
core-community-rescuing-stranded-members-requires = Jälkeen jääneiden jäsenten palauttaminen vaatii oikeuden vaihtaa avaimet (omistaja tai porttikielto-oikeus)
core-community-rescue-requires-split-community = Palautus onnistuu vain, jos yhteisö on jakautunut (tällä laitteella ei ole hallinta-avainta)
core-community-dissolved-accepts-no-new = Yhteisö on lakkautettu, joten moderointi ei ole enää mahdollista
core-community-hide-message-channel = Et voi piilottaa tätä viestiä tällä kanavalla
core-community-hide-system-channel = Et voi piilottaa järjestelmäviestejä tällä kanavalla
core-community-only-owner-dissolve-community = Vain omistaja voi lakkauttaa yhteisön
core-community-been-dissolved-cannot-founded = Yhteisö on lakkautettu, eikä sitä voi perustaa uudelleen
core-community-founding-requires-ban-permission = Uudelleen perustaminen vaatii porttikielto-oikeuden, ja sinun on oltava jokaista poistettua jäsentä ylempänä
core-community-control-plane-too-deep = Yhteisön hallintatietoja on nyt liikaa luettavaksi kerralla. Uudelleen perustaminen keskeytettiin, jotta kukaan jäsen ei jää jälkeen.
core-community-do-member = Et voi tehdä tätä tälle jäsenelle
core-community-move-them-voice-channel = Siirrä jäsen äänikanavalle
core-community-banned-from-community = Sinulla on porttikielto tähän yhteisöön
core-community-fragment-would-not-open = Yhtä osaa ei voitu avata, ja se voi olla uusin kopio, joten mitään ei kirjoitettu
core-community-no-relay-we-write = Mikään releistä, joille kirjoitetaan, ei vastannut lukupyyntöön
core-community-hold-fragments-refusing-rewrite = Osista on luettu { $count } / { $total }. Mitään ei kirjoiteta uudelleen ennen kuin kaikki on luettu
core-community-tombstone-published-but-relays = Merkintä lakkauttamisesta julkaistiin, mutta sitä ei löydy releiltä
core-community-admin-rights-synced-device = Ylläpito-oikeutesi eivät ole vielä synkronoituneet tälle laitteelle. Avaa yhteisö uudelleen ja yritä sitten
core-community-founded-mid-action-epoch = Yhteisö perustettiin uudelleen kesken toiminnon (jakso { $old } → { $new }). Yritä uudelleen
core-community-hold-community-staff-write = Sinulla ei ole yhteisön ylläpidon kirjoitusavainta, joten et voi vielä ylentää ketään ylläpitoon
core-community-held-staff-write-key = Yhteisön ylläpidon kirjoitusavain on vioittunut. Synkronoi uudelleen ennen ylentämistä
core-community-only-community-owner-grant = Vain yhteisön omistaja voi antaa @admin-roolin
core-community-only-community-owner-revoke = Vain yhteisön omistaja voi poistaa @admin-roolin
core-community-managing-roles-needs-manage = Roolien hallintaan tarvitset oikeuden ”Hallitse rooleja”
core-community-role-current-state-could = Roolin nykyisiä tietoja ei voitu hakea. Yritä uudelleen, kun yhteisön hallintatiedot löytyvät releiltä
core-community-holds-most-roles = Yhteisössä voi olla enintään { $max } roolia
core-community-there-no-room-beneath = Roolisi alapuolelle ei mahdu uutta roolia. Järjestä roolit ensin uudelleen
core-community-give-role-permissions-hold = Et voi antaa roolille oikeuksia, joita sinulla ei ole
core-community-only-edit-roles-beneath = Voit muokata vain omaa rooliasi alempia rooleja
core-community-role-channel-changed-once = Roolin kanavaa ei voi vaihtaa luomisen jälkeen
core-community-move-permissions-hold = Et voi siirtää roolia ”{ $role }”, koska sillä on oikeuksia, joita sinulla ei ole
core-community-still-uses-legacy-roster = Yhteisö käyttää yhä vanhaa jäsenluetteloa
core-community-roles-read-try-again = Yhteisön rooleja ei voitu lukea. Yritä uudelleen
core-community-no-room-left-bottom = Pohjalle ei mahdu enää uutta. Järjestä roolit ensin uudelleen
core-community-only-move-roles-beneath = Voit siirtää vain omaa rooliasi alempia rooleja ja vain oman roolisi alapuolelle
core-community-no-room-between-those-roles-move = Roolien väliin ei mahdu uutta. Siirrä ensin viereistä roolia
core-community-moving-there-would-take = Roolin ”{ $role }” siirtäminen tuohon veisi sen jäseniltä, joille et voi antaa sitä
core-community-only-delete-roles-beneath = Voit poistaa vain omaa rooliasi alempia rooleja
core-community-give-everyone-permissions-hold = Et voi antaa kaikille oikeuksia, joita sinulla ei ole
core-community-only-channel-permissions-set = Kanavakohtaisesti voi asettaa vain kanavaoikeuksia
core-community-no-such-channel-category = Kanavaa tai kategoriaa ei ole olemassa
core-community-owner-holds-every-permission = Omistajalla on kaikki oikeudet kaikkialla
core-community-only-set-permissions-hold = Voit asettaa vain oikeuksia, jotka sinulla itselläsi on, ja vain sinua alempana oleville rooleille ja jäsenille
core-community-syncing-swaps-permissions-set = Synkronointi muuttaisi oikeuksia, joita et voi asettaa. Pyydä apua joltakulta, joka voi
core-community-change-who-see-private = Et voi muuttaa, ketkä näkevät tämän yksityisen kanavan, koska sinulla ei itselläsi ole pääsyä sille.
core-community-device-hold-channel-key = Tällä laitteella ei ole kanavan avainta
core-community-active-signer-account = Käytössä oleva allekirjoitussovellus kuuluu eri tilille
core-community-roster-read-whole-no-key-delivered = Jäsenluetteloa ei voitu lukea kokonaan, joten avainta ei toimitettu
core-community-only-owner-moves-community = Vain omistaja voi ottaa uudet roolit käyttöön yhteisössä
core-community-already-uses-new-roles = Yhteisössä ovat jo käytössä uudet roolit
core-community-moves-new-roles-most = Uudet roolit voi ottaa käyttöön vain, jos yhteisössä on enintään { $max } kanavaa
core-community-too-many-roles-carry = Siirrettäviä rooleja on liikaa
core-community-the-control-plane-couldn-t-be = Yhteisön hallintatietoja ei voitu lukea kokonaan, joten mitään ei muutettu
core-community-member-holds-permissions-their = Jäsenellä on oikeuksia, joita sinulla ei ole, joten hänen tekemiään päätöksiä ei voi säilyttää. Pyydä apua joltakulta, jolla on samat oikeudet
core-community-member-decided-more-than = Jäsenen tekemät päätökset eivät mahdu yhteen tietueeseen, joten mitään ei muutettu
core-community-member-earlier-record-being = Jäsenen aiempia tietoja ei saada haettua, joten mitään ei muutettu. Yritä uudelleen hetken päästä
core-community-only-owner-sets-owner = Vain omistaja voi muuttaa omistajan rooleja
core-community-owner-holds-roles-only = Omistajalla voi olla rooleja vain, kun uudet roolit ovat käytössä
core-community-only-change-roles-members = Voit muuttaa vain sinua alempana olevien jäsenten rooleja
core-community-grant-beneath-own-role = Et voi antaa roolia ”{ $role }”, koska se ei ole oman roolisi alapuolella
core-community-remove-beneath-own-role = Et voi ottaa pois roolia ”{ $role }”, koska se ei ole oman roolisi alapuolella
core-community-member-holds-most-roles = Jäsenellä voi olla enintään { $max } roolia
core-community-give-opens-access-someone = Et voi antaa tätä: { $what }. Se avaisi pääsyn kanaville, joille sinulla ei ole pääsyä ({ $channels }). Pyydä jotakuta, jolla on pääsy, tai hanki pääsy ensin itse.
core-community-member-current-grant-could = Jäsenen nykyisiä rooleja ei voitu hakea. Yritä uudelleen, kun yhteisön hallintatiedot löytyvät releiltä
core-community-editing-banlist-needs-ban = Porttikieltojen muokkaaminen vaatii porttikielto-oikeuden
core-community-you-do-not-outrank-a-member = Joku porttikiellon kohteista ei ole sinua alempana
core-community-private-channel-details-sealed = Yksityisen kanavan tiedot on salattu avaimella, jota tällä laitteella ei ole
core-community-history-read-full-try = Yhteisön historiaa ei voitu lukea kokonaan. Yritä uudelleen hetken päästä

core-move-relay-address = { $address } ei ole releen osoite
core-move-community-needs-least-one = Yhteisöllä on oltava vähintään yksi rele
core-move-community-lists-most-relays = Yhteisöllä voi olla enintään { $max } relettä
core-move-answer = { $relay } ei vastannut
core-move-account-changed-during-move = Tili vaihtui siirron aikana
core-move-accept-which-concord-community = { $relay } ei hyväksy tätä: { $what }. Concord-yhteisö tarvitsee sitä, joten mitään ei muutettu. Releen vastaus: { $error }
core-move-rate-limiting-check-relay = Rele rajoitti nopeutta tarkistuksen aikana. Jos rele hukkaa ruuhkassa hyväksymiään viestejä, yhteisön viestejä katoaisi vilkkaina hetkinä.
core-move-said-saved-test-but = { $relay } ilmoitti tallentaneensa testin ({ $what }), mutta sitä ei löydy releeltä, joten mitään ei muutettu.{ $load }
core-move-only-reached-over-device = { $relay } on tavoitettavissa vain verkon { $kind } kautta. Tämä laite ei nyt käytä sitä, joten relettä ei voitu tarkistaa eikä mitään muutettu.
core-move-checking = Tarkistetaan relettä { $relay }
core-move-checking-relays = { $count ->
    [one] Tarkistetaan { $count } rele
   *[other] Tarkistetaan { $count } relettä
}
core-move-copying-message-history-far = Kopioidaan viestihistoriaa ({ $count } tähän mennessä)
core-move-refused-some-message-history = { $relay } ei hyväksynyt osaa viestihistoriasta ({ $error })
core-move-catching-up-anything-posted = Haetaan sillä välin lähetetyt viestit
core-move-channel-histories-read-whole = { $count ->
    [one] { $count } kanavan historiaa ei voitu lukea
   *[other] { $count } kanavan historiaa ei voitu lukea
} kokonaan vanhoilta releiltä, joten uusilta voi puuttua vanhoja viestejä
core-move-reading-community-from-relays = Luetaan yhteisön tietoja sen releiltä
core-move-none-relays-could-read = Yhteisön releistä ei voitu lukea yhtäkään
core-move-read-end = Relettä { $relay } ei voitu lukea loppuun asti
core-move-read-whole = Tietoja ei voitu lukea kokonaan
core-move-community-rules-read-full = Yhteisön sääntöjä ei voitu lukea kokonaan ({ $error }), joten mitään ei muutettu.
core-move-parts-community-history-read = { $count ->
    [one] { $count } osaa
   *[other] { $count } osaa
} yhteisön historiasta ei voitu lukea kokonaan vanhoilta releiltä
core-move-copying-community-structure = Kopioidaan yhteisön rakennetta
core-move-accept-all-community-events = { $relay } ei hyväksynyt kaikkia yhteisön tapahtumia, joten mitään ei muutettu. Releen vastaus: { $error }
core-move-confirming-holds = Varmistetaan, että yhteisö on tallessa: { $relay }
core-move-accepted-community-events-but = { $relay } hyväksyi yhteisön tapahtumat, mutta kaikkia ei löydy releeltä, joten mitään ei muutettu.
core-move-announcing-move = Ilmoitetaan siirrosta
core-move-community-no-longer-held = Yhteisö ei ole enää tällä laitteella
core-move-community-relays-changed-while = Yhteisön releet muuttuivat siirron aikana, joten siirrosta ei ilmoitettu. Yritä uudelleen
core-move-none-current-relays-took = Mikään nykyisistä releistä ei hyväksynyt ilmoitusta. Jäsenet eivät saisi tietää siirrosta, joten mitään ei muutettu ({ $error })
core-move-take-announcement = { $relay } ei hyväksynyt ilmoitusta ({ $error })
core-move-updating-community-list = Päivitetään yhteisölistaasi

core-channel-join-calls-channel = Et voi liittyä puheluihin tällä kanavalla
core-channel-only-channel-writers-post = Vain ne, joilla on kirjoitusoikeus, voivat kirjoittaa tälle kanavalle

core-crypto-account-changed-before-write = Tili vaihtui ennen tallennusta, eikä sen avain ole enää avattuna
core-crypto-decryption-failed-wrong-key = Salausta ei voitu purkaa (väärä avain tai vioittuneet tiedot)
core-crypto-account-key-derivation-from = Tämä tili on suojattu uudemmalla Vectorilla. Päivitä Vector, niin voit avata sen
core-crypto-account-key-derivation-record = Tämän tilin avaintiedot ovat vioittuneet
core-crypto-account-encryption-changed-while = Tilin salaus muuttui avaamisen aikana. Anna PIN-koodi uudelleen
core-crypto-incorrect-password = Väärä salasana
core-crypto-encryption-failed = Salaaminen ei onnistunut: { $error }
core-crypto-file-too-large-encrypt = Tiedosto on liian suuri salattavaksi yhtenä liitteenä (yli 64 Gt)
core-crypto-refusing-download-name-outside = Tiedostoa ei ladattu, koska sen nimi osoittaa latauskansion ulkopuolelle
core-crypto-file-changed-while-being = Tiedosto muuttui kesken lähetyksen. Liitä se uudelleen, jos haluat lähettää sen.

core-delete-account-changed-before-deletion = Tili vaihtui, ennen kuin poisto ehdittiin allekirjoittaa

core-emoji-pack-not-found-any = Pakettia ei löytynyt miltään releeltä
core-emoji-equip-most-packs-remove = Käytössä voi olla enintään { $max } pakettia. Poista yksi, niin voit lisätä toisen.
core-emoji-pack-hold-most-emojis = Paketissa voi olla enintään { $max } emojia.
core-emoji-cannot-delete-pack-own = Et voi poistaa toisen tekemää pakettia
core-emoji-account-swapped-during-reorder = Tili vaihtui kesken järjestämisen, joten se keskeytettiin

core-send-too-large-send-once = Liian suuri lähetettäväksi: koko on salattuna { $size }, ja releet hyväksyvät enintään 64 kt
core-send-read-file = Tiedostoa ei voitu lukea: { $error }
core-send-upload-failed = Lähetys ei onnistunut:
core-send-upload-failed-error = Lähetys ei onnistunut: { $error }
core-send-no-relay-accepted-message = Mikään rele ei ottanut viestiä vastaan.
core-send-failed-send-dm-after = Yksityisviestiä ei saatu lähetettyä { $max } yrityksellä (mikään rele ei ottanut sitä vastaan)
core-send-invalid-npub = Virheellinen npub: { $error }

core-i2p-service-port-i2p-sam = Portissa { $port } oleva palvelu ei ole I2P SAM -silta.
core-i2p-sam-port = SAM { $version } portissa { $port }
core-i2p-not-answering = Ei vastaa
core-i2p-building = Rakennetaan… { $seconds } s
core-i2p-off-i2p-only = Pois (Vain I2P)
core-i2p-no-outproxy-answering = Mikään outproxy ei vastaa
core-i2p-through = Kautta: { $name }
core-i2p-not-used-yet = Ei vielä käytössä
core-i2p-reach-i2p-router-127 = I2P-reitittimeen ei saada yhteyttä osoitteessa 127.0.0.1:{ $port }.
core-i2p-router-open-session = Reititin ei voinut avata istuntoa: { $error }
core-i2p-lost-i2p-session-reconnecting = I2P-istunto katkesi. Yhdistetään uudelleen.
core-i2p-refused-port = Portti { $port } evättiin ({ $code })
core-i2p-busy = Varattu ({ $code })
core-i2p-router-closed-session = Reititin sulki istunnon
core-i2p-router-closed-connection = Reititin katkaisi yhteyden
core-i2p-no-router-answered-port = Mikään reititin ei vastannut portissa { $port }
core-i2p-found-router-sam = Reititin löytyi. SAM { $version }.
core-i2p-no-router-answered-on-this-port = Mikään reititin ei vastannut tässä portissa.
core-i2p-port-sam-bridge = Tämä portti ei ole SAM-silta.
core-i2p-router-asks-sam-username = Reititin pyytää SAM-käyttäjätunnusta ja -salasanaa.
core-i2p-router-turned-down-sam = Reititin ei hyväksynyt SAM-käyttäjätunnusta tai -salasanaa.
core-i2p-router-sam-too-old = Reitittimen SAM-versio on liian vanha. Vector vaatii version 3.2 tai uudemman.
core-i2p-router-speaks-sam-vector = Reititin käyttää SAM-versiota { $version }. Vector vaatii version 3.2 tai uudemman.
core-i2p-looking = Etsitään…
core-i2p-tunnels = Tunnelit
core-i2p-ready = Valmis
core-i2p-waiting = Odotetaan…

core-image-svg-images-supported-use = SVG-kuvia ei tueta; käytä PNG-, JPEG-, GIF- tai WebP-kuvaa
core-image-not-image-vector-read = Vector ei osaa lukea tätä kuvaa (käytä PNG:tä, JPEG:iä, GIFiä tai WebP:tä)
core-image-read-strip-metadata = Tiedostoa ({ $format }) ei voitu lukea metatietojen poistamista varten
core-image-x-too-many-pixels = Kuvan koko on { $width }x{ $height }: liikaa pikseleitä uudelleen pakattavaksi
core-image-brought-under-kb = Kuvaa ei saada pakattua alle rajan ({ $size } kt)
core-image-gif-declares-x-canvas = GIFin koko on { $width }x{ $height }, mutta enimmäiskoko on 4096x4096

core-inbox-i2p-only-their-inbox = Vain I2P on päällä, joten vastaanottajan postilaatikkoreleet eivät ole käytössä.
core-inbox-their-inbox-relays-only = Vastaanottajan postilaatikkoreleet ovat tavoitettavissa vain verkossa { $network }.
core-inbox-none-their-inbox-relays = Vastaanottajan postilaatikkoreleisiin ei saada yhteyttä tässä verkossa.
core-inbox-i2p-only-vector-find = Vain I2P on päällä, joten Vector ei löydä vastaanottajan postilaatikkoreleitä.
core-inbox-vector-find-their-inbox = Vector ei löydä vastaanottajan postilaatikkoreleitä tässä verkossa.

core-app-dms-no-per-message = Yksityisviesteille ei voi asettaa viestikohtaista vanhenemisaikaa
core-app-only-own-author-withdraw = Reaktion voi perua vain sen lisääjä
core-app-empty-image-file = Tyhjä kuvatiedosto
core-app-no-blossom-servers-configured = Blossom-palvelimia ei ole määritetty
core-app-not-vector-invite-link = Ei Vector-kutsulinkki
core-app-community-been-dissolved-invite = Yhteisö on lakkautettu, joten kutsu poistettiin
core-app-npub-hex-pubkey = { $bot } ei ole npub eikä heksamuotoinen julkinen avain
core-app-empty-file = Tyhjä tiedosto
core-app-community-been-dissolved = Yhteisö on lakkautettu
core-app-reacted-message-not-found = Viestiä, johon reagoitiin, ei löydy
core-app-message-not-found-already = Viestiä ei löydy (onko se jo poistettu?)
core-app-no-such-channel-community = Yhteisössä ei ole tällaista kanavaa
core-app-private-channel-no-key = Yksityisellä kanavalla ei ole vielä avainta (odotetaan uutta avainta)
core-app-moderation-tools-require-concord = Moderointityökalut toimivat vain Concord v2 -yhteisöissä
core-app-policies-require-concord-v2 = Käytännöt toimivat vain Concord v2 -yhteisöissä
core-app-policy-exceeds-maximum-document = Käytäntö on liian suuri
core-app-none-relays-answered = Mikään releistäsi ei vastannut
core-app-founding-requires-concord-v2 = Vain Concord v2 -yhteisön voi perustaa uudelleen
core-app-kicking-requires-concord-v2 = Jäseniä voi poistaa vain Concord v2 -yhteisöstä
core-app-pins-only-available-concord = Kiinnitykset toimivat vain Concord v2 -yhteisöissä
core-app-message-not-pinned = Viestiä ei ole kiinnitetty
core-app-pin-carries-no-attachment = Tässä kiinnityksessä ei ole liitettä
core-app-roles-need-concord-v2 = Roolit toimivat vain Concord v2 -yhteisöissä
core-app-new-roles-channel-access = Uusissa rooleissa pääsy kanavalle määritetään kanavan asetuksissa
core-app-needs-concord-v2-community = Tämä toimii vain Concord v2 -yhteisöissä
core-app-rescuing-requires-concord-v2 = Palautus toimii vain Concord v2 -yhteisöissä
core-app-community-image-url-refused = Yhteisön kuvan osoite hylättiin: { $error }
core-app-community-image-too-large = Yhteisön kuva on liian suuri
core-app-community-image-failed-integrity = Yhteisön kuva ei läpäissyt eheystarkistusta
core-app-relay-address = { $relay } ei ole releen osoite
core-app-voice-relay-https-address = { $relay }: äänireleen osoitteen alussa on https://
core-app-most-voice-relays = Enintään { $max } äänirelettä
core-app-join-leave-messages-go = Liittymis- ja poistumisviestit voi ohjata vain keskustelukanavalle
core-app-new-members-start-public = Uudet jäsenet voivat aloittaa vain julkiselta teksti- tai foorumikanavalta
core-app-send-uncompressed-share = { $error }. Jos haluat jakaa tiedoston sellaisenaan, lähetä se pakkaamattomana
core-app-invalid-nsec = Virheellinen nsec: { $error }

core-media-file-changed-while-being = Tiedosto muuttui kesken siirron
core-media-keep-file = Tiedostoa ei voitu tallentaa: { $error }

core-net-only-http-urls-allowed = Vain HTTP(S)-osoitteet ovat sallittuja
core-net-private-internal-ip-addresses = Yksityiset ja sisäiset IP-osoitteet eivät ole sallittuja
core-net-local-hostnames-not-allowed = Paikalliset osoitteet eivät ole sallittuja
core-net-vector-open-local-proxy = Vector ei voinut avata paikallista välityspalvelinta.
core-net-network-changed = Verkko vaihtui.

core-embed-not-post-article-video = Ei viittaa julkaisuun, artikkeliin tai videoon
core-embed-not-found-any-relay = Ei löytynyt miltään releeltä
core-embed-repost-say-what-reposted = Uudelleenjaosta ei käy ilmi, mitä on jaettu
core-embed-reposted-post-wasn-found = Uudelleenjaettua julkaisua ei löytynyt
core-embed-unsupported-nostr-event-kind = Tätä Nostr-tapahtumaa ei tueta (tyyppi { $kind })

core-notify-sent-message = Lähetti viestin
core-notify-sent-you-a-message = Lähetti sinulle viestin
core-notify-new-message = Uusi viesti
core-notify-received-message = Sait viestin

core-pins-pin-up-chats-unpin = Voit kiinnittää enintään { $max } keskustelua. Poista ensin yksi kiinnitys
core-pins-chat-not-pinned = Keskustelua ei ole kiinnitetty

core-profile-relays-one-vector-read = Vector ei osaa lukea releillä olevaa profiiliasi, joten se jätettiin ennalleen
core-profile-find-profile-relays = Profiiliasi ei löytynyt releiltäsi
core-profile-read-profile-from-relays = Profiiliasi ei voitu lukea releiltäsi

core-rail-arranged-newer-version-vector = Sivupalkin järjestys on tehty uudemmalla Vectorin versiolla
core-rail-holds-most-folders = Sivupalkkiin mahtuu enintään { $max } kansiota
core-rail-no-such-folder = Kansiota ei ole olemassa
core-rail-no-such-row = Riviä ei ole olemassa
core-rail-no-such-community = Yhteisöä ei ole olemassa

core-download-file-exceeds-maximum-download = Tiedosto on liian suuri ladattavaksi
core-download-cancelled = Lataus peruttu
core-download-failed-prepare-download = Latausta ei voitu aloittaa
core-download-failed-save-download = Ladattua tiedostoa ei voitu tallentaa

core-expiry-message-already-expired = Viesti on jo vanhentunut

core-signer-network-changed-try-again = Verkko vaihtui. Yritä uudelleen.
core-signer-connected-yet = Allekirjoitussovellukseen ei ole vielä yhteyttä.
core-signer-invalid-bunker-url = Virheellinen bunker-osoite: { $error }

core-start-pinned = Tätä ei voi kiinnittää
core-start-pins-were-arranged-newer = Kiinnitykset on järjestetty uudemmalla Vectorilla. Päivitä Vector, jos haluat muuttaa niitä
core-start-holds-up-pins = Päävalikkoon mahtuu enintään { $max } kiinnitystä

core-sync-archive-full-chats = Arkisto on täynnä ({ $max } keskustelua)
core-sync-still-syncing-settings-try = Asetuksiasi synkronoidaan vielä. Yritä hetken päästä uudelleen
core-sync-list-full-would-no = Lista on täynnä, eikä siihen mahdu enempää

core-tor-exit-timed-out-reaching = Tor-poistumissolmu ei saanut ajoissa yhteyttä palvelimeen.
core-tor-timed-out-building-path = Tor-reitin muodostaminen kesti liian kauan. Yritä uudelleen.
core-tor-server-refused-connection-from = Palvelin ei hyväksynyt yhteyttä Torista.
core-tor-no-tor-exit-allows = Mikään Tor-poistumissolmu ei salli tätä porttia.
core-tor-exit-find-server = Tor-poistumissolmu ei löytänyt palvelinta.
core-tor-exit-reach-server = Tor-poistumissolmu ei saanut yhteyttä palvelimeen.
core-tor-server-closed-connection = Palvelin katkaisi yhteyden.
core-tor-relays-busy-try-again = Tor-releet ovat ruuhkautuneet. Yritä uudelleen.
core-tor-onion-service-found = Onion-palvelua ei löydy.
core-tor-onion-service-online-right = Onion-palvelu ei ole juuri nyt verkossa.
core-tor-reach-onion-service = Onion-palveluun ei saatu yhteyttä.
core-tor-onion-service-answered-incorrectly = Onion-palvelu vastasi virheellisesti.
core-tor-onion-service-needs-key = Onion-palvelu vaatii avaimen, jota Vectorilla ei ole.
core-tor-onion-address-valid = Onion-osoite ei kelpaa.
core-tor-reach-server = Tor ei saanut yhteyttä palvelimeen.
core-tor-needs-data-directories = Torilta puuttuvat sen datakansiot.
core-tor-timed-out-after = Tor ei vastannut { $seconds } sekunnissa.
core-tor-closed-connection = Tor katkaisi yhteyden.
core-tor-program-port-tor = Portissa oleva ohjelma ei ole Tor.
core-tor-refused-vector-connection = Tor ei hyväksynyt Vectorin yhteyttä.
core-tor-answered-incorrectly = Tor vastasi virheellisesti.
core-tor-exit-policy-refused-connection = Tor-poistumissolmun säännöt eivät salli tätä yhteyttä.
core-tor-exit-reach-server-network = Tor-poistumissolmu ei saanut yhteyttä palvelimen verkkoon.
core-tor-onion-service-descriptor-invalid = Onion-palvelun tiedot ovat virheelliset.
core-tor-waiting-tor-port-open = Odotetaan Toria portissa { $port }. Avaa Tor Browser tai käynnistä Tor.
core-tor-waiting-tor-open-tor = Odotetaan Toria. Avaa Tor Browser tai käynnistä Tor.
core-tor-vector-built-without-tor = Tämä Vector on koottu ilman `tor`-ominaisuutta.
core-tor-install-via-brew-install = Asenna se komennolla `brew install obfs4proxy`.
core-tor-install-via-apt-install = Asenna se komennolla `apt install obfs4proxy` (tai jakelusi paketinhallinnalla).
core-tor-download-obfs4proxy-exe-from = Lataa `obfs4proxy.exe` osoitteesta torproject.org ja lisää se PATH-muuttujaan.
core-tor-obfs4-supported-android-yet = Obfs4 ei vielä toimi Androidissa.
core-tor-install-obfs4proxy-platform-add = Asenna omalle alustallesi sopiva `obfs4proxy` ja lisää se PATH-muuttujaan.
core-tor-obfs4-bridges-configured-but = Obfs4-sillat on määritetty, mutta ohjelmaa `obfs4proxy` (tai `lyrebird`) ei löytynyt. { $hint }
core-tor-not-running = Tor ei ole käynnissä

core-transfer-code-look-right-number = Koodi ei näytä oikealta. Siinä on numero ja kolme sanaa, esim. 7-orbit-lemon-stage.
core-transfer-one-code-words-check = ”{ $word }” ei ole koodisana. Tarkista kirjoitusasu.
core-transfer-account-no-key-device = Tällä laitteella ei ole tilin avainta, jonka voisi siirtää
core-transfer-newer-transfer-replaced-one = Uudempi siirto korvasi tämän
core-transfer-no-transfer-running = Siirto ei ole käynnissä
core-transfer-codes-match-check-code = Koodit eivät täsmänneet. Tarkista koodi ja yritä uudelleen.
core-transfer-another-device-tried-use = Toinen laite yritti käyttää samaa koodia, joten siirto keskeytettiin. Aloita alusta uudella koodilla.
core-transfer-both-devices-signed-new = Molemmilla laitteilla on jo kirjauduttu sisään. Valitse uuden laitteen kirjautumisnäytöltä ”Kirjaudu toisen laitteen avulla”.
core-transfer-neither-device-signed-signed = Kummallakaan laitteella ei ole kirjauduttu sisään. Avaa Asetukset laitteella, jolla olet kirjautuneena, ja valitse ”Kirjaudu toisella laitteella”.
core-transfer-other-device-running-different = Toisella laitteella on eri Vectorin versio. Päivitä molemmat ja yritä uudelleen.
core-transfer-declined-other-device = Siirto hylättiin toisella laitteella.
core-transfer-account-arrive-intact-nothing = Tili ei siirtynyt ehjänä, joten mitään ei tallennettu. Yritä uudelleen.
core-transfer-number-entered-wrong-too = Numero annettiin väärin liian monta kertaa. Aloita alusta.
core-transfer-something-went-wrong-between = Laitteiden välillä meni jotain pieleen. Yritä uudelleen.
core-transfer-both-devices-same-side = Molemmat laitteet yrittävät tehdä siirrossa samaa. Toisella pitää olla kirjautuneena, ja toisen pitää olla uusi.
core-transfer-the-number-was-entered-wrong-too = Numero annettiin toisella laitteella väärin liian monta kertaa. Aloita alusta.
core-transfer-other-device-stopped-waiting = Toinen laite ei enää odota. Aloita alusta.
core-transfer-cancelled-other-device = Siirto peruttiin toisella laitteella.
core-transfer-lost-connection-relays-check = Yhteys releisiin katkesi. Tarkista verkkoyhteys ja laitteen kellonaika.
core-transfer-nothing-happened-while-transfer = Mitään ei tapahtunut hetkeen, joten siirto keskeytettiin. Aloita uudelleen, kun olet valmis.
core-transfer-code-expired-start-again = Koodi vanheni. Aloita alusta, niin saat uuden.
core-transfer-reach-relays-check-connection = Releisiin ei saatu yhteyttä. Tarkista verkkoyhteys ja yritä uudelleen.

core-network-valid-server-address = Palvelimen osoite ei kelpaa.
core-network-enter-b32-i2p-address = Anna .b32.i2p-osoite.
core-network-enter-onion-address = Anna .onion-osoite.
core-network-addresses-supported-yet = Osoitetyyppiä { $kind } ei vielä tueta.
core-network-already-running = Verkko on jo käynnissä.
core-network-add-up-8-outproxies = Voit lisätä enintään 8 outproxya.
core-network-enter-name-up-32 = Anna nimi, jossa on enintään 32 merkkiä.
core-network-enter-b32-i2p-i2p = Anna .b32.i2p- tai .i2p-osoite.
core-network-outproxy-already-list = Outproxy on jo listalla.
core-network-keep-one-outproxy-turn = Pidä ainakin yksi outproxy päällä tai ota Vain I2P käyttöön.
core-network-save-applies-until-vector = Tätä ei voitu tallentaa. Asetus on voimassa Vectorin uudelleenkäynnistykseen asti.
core-network-vector-still-connecting = Vector muodostaa vielä yhteyttä.
core-network-still-connecting = Yhteys verkkoon { $network } on vielä kesken.
core-network-cant-reach-tor = Toriin ei saada yhteyttä osoitteessa 127.0.0.1:{ $port }.
core-network-i2p-name-router-address = I2P-nimeä ei ole reitittimen osoitekirjassa. Käytä .b32.i2p-osoitetta.
core-network-i2p-address-online-right = I2P-osoite ei ole juuri nyt verkossa.
core-network-outproxy-reach-server = Outproxy { $name } ei saanut yhteyttä palvelimeen.
core-network-no-outproxy-here-allows = Mikään outproxyista ei salli porttia { $port }.
core-network-timed-out = Aikakatkaistu.
core-network-use-wss-ws-i2p = Osoitteen alussa on oltava wss:// (tai ws://, jos osoite on .i2p tai .onion).
core-network-relay-url-must-include = Releen osoitteesta puuttuu palvelimen nimi
core-network-server-only-reachable-over = Palvelin on tavoitettavissa vain verkon { $network } kautta.
core-network-vector-reach-addresses-yet = Vector ei vielä tue verkon { $network } osoitteita.
core-network-i2p-only-server-off = Vain I2P on päällä, joten palvelin ei ole käytössä.
core-network-i2p-reach-bare-ip = I2P ei voi yhdistää pelkkään IP-osoitteeseen.
core-network-local-addresses-reachable-over = Paikallisiin osoitteisiin ei voi yhdistää I2P:n kautta.
core-network-blocked = Estetty: { $detail }
core-network-inside = Verkossa { $network }
core-network-through-onion-address = Palvelimen onion-osoitteen kautta
core-network-through-i2p-address = Palvelimen I2P-osoitteen kautta
core-network-through-tor = Torin kautta
core-network-through-outproxy = Outproxyn { $name } kautta
core-network-through-an-outproxy = Outproxyn kautta
core-network-build-include = Tässä Vectorin versiossa ei ole tukea verkolle { $network }.
core-network-look-up-i2p-only = Osoitetta ei voi hakea, kun Vain I2P on päällä.
core-network-relay-no-onion-address = Rele ei ilmoita onion-osoitetta.
core-network-relay-no-i2p-address = Rele ei ilmoita I2P-osoitetta.
core-network-relay-onion-address = Rele ilmoittaa onion-osoitteen.
core-network-relay-i2p-address = Rele ilmoittaa I2P-osoitteen.
core-network-checked-serves = Tarkistettu. Osoite kuuluu palvelimelle { $host }.
core-network-address-serve-vector-use = Osoite ei kuulu palvelimelle { $host }. Vector ei käytä sitä.
core-network-connect-check-address = Osoitteen tarkistaminen vaatii yhteyden verkkoon { $network }.
core-network-server-no-onion-address = Palvelimella ei ole vielä onion-osoitetta.
core-network-server-no-i2p-address = Palvelimella ei ole vielä I2P-osoitetta.
core-network-cancelled = Peruttu.

core-wallpaper-image-too-large-mb = Kuva on liian suuri ({ $size } Mt). Taustakuvien enimmäiskoko on { $max } Mt.
core-wallpaper-wallpapers-must-image-files = Taustakuvien on oltava kuvatiedostoja.
core-wallpaper-svg-too-complex-use = SVG-kuva on liian monimutkainen taustakuvaksi.
core-wallpaper-no-wallpaper-preview-publish = Taustakuvaa ei ole valittu. Valitse ensin kuva.
core-wallpaper-upload-failed = Taustakuvan lähetys ei onnistunut: { $error }
core-wallpaper-send-wallpaper-check-relays = Taustakuvaa ei voitu lähettää. Tarkista, että sinun ja keskustelukumppanisi yhteiset releet ovat tavoitettavissa, ja yritä uudelleen. ({ $error })
core-wallpaper-download-failed = Taustakuvan lataus ei onnistunut: { $error }
core-wallpaper-remove-wallpaper-check-relays = Taustakuvaa ei voitu poistaa. Tarkista, että sinun ja keskustelukumppanisi yhteiset releet ovat tavoitettavissa, ja yritä uudelleen. ({ $error })

core-permission-read-clipboard = Leikepöydän lukeminen
core-permission-write-clipboard = Leikepöydälle kirjoittaminen
core-permission-autoplay-media = Median automaattinen toisto
core-permission-screen-capture = Näytön tallennus
core-permission-midi-devices = MIDI-laitteet
core-permission-keep-screen = Näytön pitäminen päällä
core-permission-speaker-selection = Kaiuttimen valinta
core-permission-light-sensor = Valoanturi
core-permission-access-microphone-voice-chat = Käyttää mikrofonia puheluihin tai nauhoittamiseen
core-permission-access-camera-video-calls = Käyttää kameraa videopuheluihin tai kuvaamiseen
core-permission-access-device-location = Käyttää laitteen sijaintia
core-permission-read-text-from-clipboard = Lukee tekstiä leikepöydältä
core-permission-copy-text-clipboard = Kopioi tekstiä leikepöydälle
core-permission-enter-fullscreen-mode = Siirtyy koko näytön tilaan
core-permission-automatically-play-audio-video = Toistaa ääntä ja videota automaattisesti
core-permission-capture-screen-window = Tallentaa näyttöä tai ikkunaa
core-permission-connect-midi-instruments-controllers = Yhdistää MIDI-soittimiin ja -ohjaimiin
core-permission-play-video-floating-window = Toistaa videota kelluvassa ikkunassa
core-permission-prevent-screen-from-sleeping = Estää näyttöä sammumasta
core-permission-choose-which-speaker-use = Valitsee, mistä kaiuttimesta ääni kuuluu
core-permission-detect-device-acceleration-movement = Tunnistaa laitteen kiihtyvyyden ja liikkeen
core-permission-detect-device-rotation-orientation = Tunnistaa laitteen kierron ja asennon
core-permission-access-compass-magnetic-field = Käyttää kompassin ja magneettikentän tietoja
core-permission-detect-ambient-light-levels = Tunnistaa ympäristön valoisuuden
core-permission-connect-bluetooth-devices = Yhdistää Bluetooth-laitteisiin
core-permission-camera = Kamera
core-permission-location = Sijainti
core-permission-fullscreen = Koko näyttö
core-permission-accelerometer = Kiihtyvyysanturi
core-permission-gyroscope = Gyroskooppi
core-permission-magnetometer = Magnetometri
core-permission-bluetooth = Bluetooth

core-miniapp-listing-keeps-app-id = Julkaistun sovelluksen tunnusta ei voi vaihtaa
core-miniapp-only-publisher-edit-listing = Sovelluksen tietoja voi muokata vain sen julkaisija
core-miniapp-realtime-unavailable = Reaaliaikainen yhteys ei ole käytettävissä: { $error }
core-miniapp-not-community-channel = Ei ole yhteisön kanava
core-miniapp-invalid-mini-app = Virheellinen minisovellus: { $error }
core-miniapp-invalid-manifest-too-large = Virheellinen manifesti: liian suuri
core-miniapp-invalid-manifest = Virheellinen manifesti: { $error }
core-search-prepare-failed = Haun valmistelu ei onnistunut: { $error }
core-search-query-failed = Haku ei onnistunut: { $error }
core-signer-not-answering = Allekirjoitussovelluksesi ei vastaa. Tarkista, että se on auki ja verkossa.
core-signer-undecided = Allekirjoitussovelluksesi ei saanut vastausta ajoissa. Hyväksy pyyntö siellä ja yritä uudelleen.
core-signer-relays-unreachable = Yhtään allekirjoitussovelluksesi releistä ei tavoitettu. Tarkista yhteys.
core-signer-declined = Allekirjoitussovelluksesi hylkäsi tämän.
core-signer-dismissed = Allekirjoitussovelluksesi suljettiin ennen kuin se ehti vastata.
core-signer-needs-foreground = Allekirjoitussovelluksesi tarvitsee hyväksyntäsi. Avaa Vector ja yritä uudelleen.
core-signer-missing = Allekirjoitussovellustasi ei ole enää asennettu. Asenna se uudelleen ja yritä sitten uudestaan.
