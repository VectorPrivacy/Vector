core-upload-stalled-accepted-nothing-bytes = Lähetys juuttui: { $server } ei ottanut vastaan mitään { $seconds } s aikana ({ $sent } / { $total } tavua lähetetty)
core-upload-stalled-received-all-bytes = Lähetys juuttui: { $server } sai kaikki { $total } tavua, mutta ei vastannut { $seconds } s aikana
core-upload-request-failed = Lähetyspyyntö epäonnistui: { $error }
core-upload-no-upload-attempts-were = Lähetysyrityksiä ei tehty
core-upload-accepted-upload-but-blob = { $server } hyväksyi lähetyksen, mutta tiedostoa ei voi noutaa
core-upload-no-media-server-configured = Mediapalvelinta ei ole määritetty.
core-upload-accept-files = { $host } ei hyväksy tiedostoja, joiden tyyppi on { $kind }.
core-upload-refused-files-before = { $host } on aiemmin kieltäytynyt tiedostoista, joiden koko on { $size }.
core-upload-today-upload-allowance-used = Tämän päivän lähetyskiintiö ({ $limit }) palvelimella { $host } on käytetty ({ $used } lähetetty tähän mennessä). Se nollautuu UTC-ajan keskiyöllä.
core-upload-today-s-upload-allowance-on-is = Tämän päivän lähetyskiintiö palvelimella { $host } on käytetty. Se nollautuu UTC-ajan keskiyöllä.
core-upload-storage-full-delete-some = Tallennustilasi palvelimella { $host } on täynnä ({ $used } / { $limit }). Poista siellä joitakin tiedostoja tai käytä toista palvelinta.
core-upload-storage-full = Tallennustilasi palvelimella { $host } on täynnä.
core-upload-allows-files-up-account = { $host } sallii tilillesi enintään { $limit } kokoiset tiedostot.
core-upload-accept-file-large = { $host } ei ota vastaan näin suurta tiedostoa.
core-upload-accept-kind-file = { $host } ei hyväksy tämän tyyppistä tiedostoa.
core-upload-only-takes-uploads-from = { $host } ottaa vastaan lähetyksiä vain tunnistamiltaan Vector-tileiltä. { $detail }
core-upload-rate-limiting-try-again = { $host } rajoittaa pyyntöjäsi; yritä uudelleen { $seconds } s kuluttua.
core-upload-is-rate-limiting-you-try-again = { $host } rajoittaa pyyntöjäsi; yritä uudelleen hetken kuluttua.
core-upload-out-space = Palvelimen { $host } tila on loppu.
core-upload-blocked-file = { $host } on estänyt tämän tiedoston.
core-upload-vector-checking-time-relays = Vector tarkistaa aikaa releidesi kanssa; yritä hetken kuluttua uudelleen.
core-upload-turn-decentralised-clock-settings = Kytke Hajautettu kello päälle Asetuksissa tai aseta tämän laitteen kello päivittymään automaattisesti.
core-upload-rejected-upload-signature-timestamp = { $host } hylkäsi lähetyksen allekirjoituksen aikaleiman: tämän laitteen kello voi olla väärässä.
core-upload-rejected-upload-authorization = { $host } hylkäsi lähetyksen valtuutuksen ({ $detail }).
core-upload-hit-internal-error = { $host } kohtasi sisäisen virheen.
core-upload-refused-vector-upload-signature = { $host } hylkäsi Vectorin lähetysallekirjoituksen ({ $detail }).
core-upload-having-trouble-http = { $host } kärsii ongelmista (HTTP { $status }).
core-upload-request-failed-short = Lähetyspyyntö epäonnistui
core-upload-cancelled = Lähetys peruttu
core-upload-stalled = Lähetys juuttui
core-upload-stopped-accepting-file-mid = { $host } lakkasi ottamasta tiedostoa vastaan kesken kaiken.
core-upload-could-not-reached = Palvelinta { $host } ei tavoitettu.
core-upload-altered-file-instead-storing = { $host } muutti tiedostoa sen tallentamisen sijaan.
core-upload-no-media-server-is-configured-add = Mediapalvelinta ei ole määritetty. Lisää sellainen kohdassa Asetukset → Verkko.
core-upload-no-media-server-accepted = Mikään mediapalvelin ei hyväksynyt tiedostoa:
core-upload-i2p-only-media-servers = Vain I2P on päällä, joten mediapalvelimesi ovat pois käytöstä.
core-upload-take-uploads-from-account = { $host } ei ota vastaan lähetyksiä tältä tililtä.
core-upload-allows-files-up = { $host } sallii enintään { $bytes } kokoiset tiedostot.
core-upload-invalid-server-url = Virheellinen palvelimen URL: { $error }
core-upload-clock-slow = { $host } ilmoittaa, että tämän laitteen kello on noin { $span } jäljessä. { $hint }
core-upload-clock-fast = { $host } ilmoittaa, että tämän laitteen kello on noin { $span } edellä. { $hint }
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

core-media-server-url-cannot-empty = URL ei voi olla tyhjä
core-media-server-url-must-use-https = URL:n on käytettävä https://- tai http://-alkua
core-media-server-url-must-include-host = URL:ssä on oltava isäntä
core-media-server-invalid-url = Virheellinen URL: { $error }

core-reaction-message-reached-reaction-limit = Tämä viesti on saavuttanut reaktiorajansa
core-reaction-used-all-new-reactions = Olet käyttänyt kaikki uudet reaktiosi tähän viestiin

core-call-calls-not-available = Puhelut eivät ole käytettävissä
core-call-voice-available-platform-yet = Ääni ei ole vielä käytettävissä tällä alustalla
core-call-not-available-platform = Ei käytettävissä tällä alustalla
core-call-not-valid-npub = Ei kelvollinen npub
core-call-leave-voice-channel-first = Poistu ensin äänikanavalta
core-call-already-call = Olet jo puhelussa
core-call-no-incoming-call-accept = Ei saapuvaa puhelua vastattavaksi
core-call-no-call = Ei puhelua
core-call-they-cannot-receive-video = He eivät voi vastaanottaa videota
core-call-screen-recording-off-vector = Näytön tallennus on pois päältä Vectorilta Järjestelmäasetuksissa

core-voice-not-call = Et ole tässä puhelussa
core-voice-unavailable = Ääni ei ole käytettävissä: { $error }
core-voice-end-call-first = Lopeta ensin puhelusi
core-voice-channel = Tämä ei ole äänikanava
core-voice-channel-key-hasn-arrived = Tämän kanavan avain ei ole vielä saapunut
core-voice-connect-channel = Et voi yhdistää tälle kanavalle
core-voice-share-video-channel = Et voi jakaa videota tällä kanavalla
core-voice-not-in-that-call = Et ole siinä puhelussa
core-voice-moderator-muted-call = Moderaattori mykisti sinut tässä puhelussa
core-voice-moderator-deafened-call = Moderaattori mykisti kuulokkeesi tässä puhelussa
core-voice-video-ready-call-yet = Video ei ole vielä valmis tässä puhelussa
core-voice-they-share-video-here = He eivät voi jakaa videota täällä
core-voice-no-such-channel = Kanavaa ei ole

core-preset-one-message = { $count ->
    [one] { $count } osuma
   *[other] { $count } osumaa
} yhdessä viestissä
core-preset-window = { $count ->
    [one] { $count } osuma
   *[other] { $count } osumaa
} ikkunassa
core-preset-trips = Laukeaa kohdassa: { $thresholds }.
core-preset-list-matched-whole-words = { $count ->
    [one] { $count } sana
   *[other] { $count } sanaa
} listalla, täsmätään kokonaisina sanoina, ellet kääri niitä *-merkeillä.
core-preset-link-domains = Linkkien verkkotunnukset
core-preset-blocked-subdomains-included = { $count ->
    [one] { $count } verkkotunnus
   *[other] { $count } verkkotunnusta
} estetty, aliverkkotunnukset mukaan lukien.
core-preset-same-message-repeated = Sama viesti toistuu
core-preset-one-account-posting-same = Yksi tili lähettää samaa asiaa yhä uudelleen { $minutes ->
    [one] { $minutes } minuutin
   *[other] { $minutes } minuutin
} sisällä. Isot ja pienet kirjaimet, välimerkit ja numerot ohitetaan, joten niiden muuttaminen ei auta.
core-preset-one-account-posting-the-same-thing = Yksi tili lähettää samaa asiaa yhä uudelleen. Isot ja pienet kirjaimet, välimerkit ja numerot ohitetaan, joten niiden muuttaminen ei auta.
core-preset-posting-too-fast = Viestittelyä liian nopeasti
core-preset-one-account-messages-counted = Yhden tilin viestit lasketaan minkä tahansa { $seconds ->
    [one] { $seconds } sekunnin
   *[other] { $seconds } sekunnin
} jaksolla sisällöstä riippumatta.
core-preset-mass-tagging = Massamainitseminen
core-preset-how-many-distinct-people = Kuinka monta ERI henkilöä yksi viesti nimeää. Saman henkilön mainitseminen toistuvasti lasketaan kerran.
core-preset-many-accounts-one-line = Monta tiliä, yksi rivi
core-preset-more-separate-accounts-posting = { $count } tai useampi erillinen tili lähettää saman rivin samaan aikaan. Ryöstön tunnusmerkki.
core-preset-join-flood = Liittymisryöppy
core-preset-more-joins-within-minutes = { $count } tai useampi liittyminen { $minutes ->
    [one] { $minutes } minuutin
   *[other] { $minutes } minuutin
} sisällä.
core-preset-new-account = Uusi tili
core-preset-joined-less-than-hours = Liittynyt alle { $hours ->
    [one] { $hours } tunti
   *[other] { $hours } tuntia
} sitten.
core-preset-barely-posted = Tuskin viestinyt
core-preset-posted-most = On lähettänyt enintään { $count ->
    [one] { $count } viestin
   *[other] { $count } viestiä
}.
core-preset-someone-posts-word-from = Joku lähettää sanan listaltasi.
core-preset-words-catch = Sanat, jotka napataan
core-preset-one-per-line-use = Yksi per rivi. Käytä *sana* täsmätäksesi pidempien sanojen sisältä.
core-preset-someone-posts-link-domain = Joku lähettää linkin listallasi olevaan verkkotunnukseen.
core-preset-domains-block = Estettävät verkkotunnukset
core-preset-one-per-line-matches = Yksi per rivi. Täsmää verkkotunnukseen ja sen aliverkkotunnuksiin.
core-preset-one-account-posting-same-thing-over-over = Yksi tili lähettää samaa asiaa yhä uudelleen puolen tunnin sisällä. Isot ja pienet kirjaimet, välimerkit ja numerot ohitetaan, joten niiden muuttaminen ei auta.
core-preset-one-message-naming-crowd = Yksi viesti mainitsee joukon. Laskee eri henkilöt, joten kaksikymmentä mainintaa yhdelle henkilölle on yksi henkilö: ärsyttävää, mutta ei ryöstö.
core-preset-one-account-posting-faster = Yksi tili lähettää nopeammin kuin ihminen kohtuudella kirjoittaa, sanoi hän mitä tahansa. Nappaa roskapostittajan, joka vaihtelee tekstiään juuri sen verran, että se näyttää joka kerta erilaiselta.
core-preset-over-how-many-seconds = Kuinka monen sekunnin aikana
core-preset-span-counts-within-10 = Jakso, jonka sisällä lasketaan. 10 nappaa purskeen; 60 nappaa jatkuvan tulvan.
core-preset-separate-accounts-posting-same = Erilliset tilit lähettävät saman rivin samaan aikaan. Ryöstön tunnusmerkki.
core-preset-vector-defaults = Vectorin oletukset
core-preset-raid-detection-running-here = Ryöstöjen tunnistus, joka on jo käynnissä täällä. Avaa se lukeaksesi jokaisen säännön tai tallenna oma versiosi.
core-preset-swarm-fresh-accounts-posting = Parvi uusia tilejä lähettää yhden rivin
core-preset-built-anti-raid-policy = Sisäänrakennettu ryöstönvastainen käytäntö: tunnistaa ryöstöt ennakoivasti ja hälyttää sinulle epäiltyjen listan nopeaa käsittelyä varten.
core-preset-what-these-rules-do = Mitä nämä säännöt tekevät
core-preset-every-rule-runs-here = Jokainen täällä toimiva sääntö järjestyksessä.
core-preset-how-much-takes-trip = Kuinka paljon sääntö vaatii laukeamiseen ja kuinka varma tulos on.
core-preset-scam-links = Huijauslinkit
core-preset-blocks-link-shorteners-redirectors = Estää linkinlyhentimet ja uudelleenohjaukset, joiden taakse huijaukset piiloutuvat.
core-preset-claim-airdrop-bit-ly = Lunasta airdropisi osoitteessa bit.ly/…
core-preset-only-catches-shorteners-bundled = Nappaa vain mukana tulevan listan lyhentimet sekä lisäämäsi verkkotunnukset.
core-preset-also-block-these-domains = Estä myös nämä verkkotunnukset
core-preset-one-per-line-bundled = Yksi per rivi. Mukana tuleva lyhentimien lista on aina mukana.
core-preset-never-flag-these-domains = Älä koskaan merkitse näitä verkkotunnuksia
core-preset-own-links-docs-anything = Omat linkkisi, dokumentit, kaikki mihin luotat.
core-preset-no-spam = Ei roskapostia
core-preset-same-message-over-over = Sama viesti yhä uudelleen, yhdeltä tai usealta tililtä.
core-preset-same-pitch-twelve-times = Sama myyntipuhe kaksitoista kertaa
core-preset-counts-shapes-not-words = Laskee muotoja, ei sanoja: isojen ja pienten kirjainten, välimerkkien tai numeroiden vaihtaminen ei auta roskapostittajaa.
core-preset-word-filter = Sanasuodatin
core-preset-any-list-words-choose = Mikä tahansa valitsemasi sanalista, kanavakohtaisin poikkeuksin.
core-preset-spoilers-slurs-scam-phrase = Juonipaljastukset, solvaukset tai huijausfraasi
core-preset-whole-words-default-filtering = Oletuksena kokonaiset sanat, joten sanan "art" suodatus jättää sanan "start" rauhaan.
core-preset-allowed-these-channels = Sallittu näillä kanavilla
core-preset-filter-ignores-these-channels = Suodatin ohittaa nämä kanavat kokonaan.
core-preset-mass-tagging-name = Massamainitseminen
core-preset-one-message-names-crowd = Yksi viesti, joka mainitsee joukon yksittäisen henkilön sijaan.
core-preset-post-tagging-twelve-people = Viesti, joka mainitsee kaksitoista henkilöä kerralla
core-preset-counts-distinct-people-per = Laskee eri henkilöt viestiä kohti: yhden henkilön mainitseminen kaksikymmentä kertaa lasketaan yhdeksi, koska se on yksi.
core-preset-announcement-channels-where-tagging = Ilmoituskanavat, joilla kaikkien mainitseminen on koko pointti.
core-preset-rate-limit = Nopeusraja
core-preset-too-many-messages-too = Liian monta viestiä liian nopeasti yhdeltä tililtä, sanoi hän mitä tahansa.
core-preset-twelve-messages-ten-seconds = Kaksitoista viestiä kymmenessä sekunnissa
core-preset-counts-messages-not-content = Laskee viestejä, ei sisältöä: nopea kirjoittaja vilkkaalla kanavalla voi laukaista sen, joten esikatsele ennen käyttöönottoa.
core-preset-start-from-scratch = Aloita alusta
core-preset-empty-policy-name-add = Tyhjä käytäntö. Nimeä se, lisää haluamasi säännöt ja esikatsele ennen kuin mitään ajetaan.
core-preset-whatever-community-actually-needs = Mitä tämä yhteisö oikeasti tarvitseekaan
core-preset-policy-no-rules-catches = Käytäntö ilman sääntöjä ei nappaa mitään, ja esikatselu kertoo sen sinulle.
core-preset-policy-name = Käytännön nimi
core-preset-what-will-see-list = Se, mitä näet listassa.
core-preset-add-many-like-any = Lisää niin monta kuin haluat. Mikä tahansa niistä voi yksinään langettaa tuomion.
core-preset-these-channels-ignored-entirely = Nämä kanavat ohitetaan kokonaan.
core-preset-new-policy = Uusi käytäntö
core-preset-words = Sanat
core-preset-patterns = Mallit
core-preset-rules = Säännöt
core-preset-expressions = { $count ->
    [one] { $count } lauseke
   *[other] { $count } lauseketta
} täsmätään jokaiseen viestiin.
core-preset-hits = { $count ->
    [one] { $count } osuma
   *[other] { $count } osumaa
}
core-preset-then = { $first }, sitten { $next }

core-policy-posted-same-message-other = Lähetti saman viestin kuin { $count } { $count ->
    [one] toinen jäsen
   *[other] muuta jäsentä
} — “{ $quoted }”
core-policy-joined-burst = Liittyi { $count } liittyjän purskeessa
core-policy-barely-posted = On tuskin viestinyt
core-policy-repeated-one-message-times = Toisti yhtä viestiä { $count ->
    [one] kerran
   *[other] { $count } kertaa
}
core-policy-posted-flagged-link = Lähetti { $count ->
    [one] { $count } merkityn linkin
   *[other] { $count } merkittyä linkkiä
}
core-policy-posted-flagged-link-s = Lähetti { $count ->
    [one] { $count } merkityn linkin
   *[other] { $count } merkittyä linkkiä
}: { $domains }
core-policy-used-time = Käytetty: { $name } { $count ->
    [one] (kerran)
   *[other] ({ $count } kertaa)
}
core-policy-matched-rule = Täsmäsi sääntöön: { $rule }
core-policy-long-standing-member = Pitkäaikainen jäsen
core-policy-sent-messages = Lähetti { $count ->
    [one] { $count } viestin
   *[other] { $count } viestiä
} { $seconds } s aikana

core-raid-community-owner = Yhteisön omistaja
core-raid-holds-role = Kantaa roolia
core-raid-posted-same-message-other = Lähetti saman viestin kuin { $count } { $count ->
    [one] toinen jäsen
   *[other] muuta jäsentä
}
core-raid-joined-last-24h = Liittyi viimeisen 24 tunnin aikana
core-raid-never-posted = Ei ole koskaan viestinyt
core-raid-only-message = Vain { $count ->
    [one] { $count } viesti
   *[other] { $count } viestiä
}
core-raid-repeats-one-message = Toistaa yhtä viestiä
core-raid-long-standing-active-member = Pitkäaikainen, aktiivinen jäsen
core-raid-varied-conversation-history = Monipuolinen keskusteluhistoria

core-community-svg-supported-community-icons = SVG ei ole tuettu yhteisön kuvakkeissa tai bannereissa
core-community-relay-stopped-answering = Rele lakkasi vastaamasta
core-community-still-connecting-wait-moment = Verkko { $network } on yhä yhdistämässä. Odota hetki ja yritä uudelleen.
core-community-none-community-relays-reachable = Mikään tämän yhteisön rele ei ole tavoitettavissa verkossa { $network }.
core-community-no-relay-accepted-event = Mikään rele ei hyväksynyt tapahtumaa
core-community-no-relay-accepted-the-event-within = Mikään rele ei hyväksynyt tapahtumaa { $seconds } s aikana
core-community-only-community-staff-hold = Vain yhteisön henkilökunnalla on tämän yhteisön kirjoitusavain; pyydä ylläpitäjää lähettämään ylennyksesi uudelleen
core-community-already-invite-link-labeled = Sinulla on jo kutsulinkki nimeltä “{ $label }”. Valitse toinen nimi.
core-community-needs-permission = { $action } vaatii oikeuden: { $permission }
core-community-category-needs-name = Kategorialla on oltava nimi
core-community-holds-most-categories = Yhteisössä voi olla enintään { $max } kategoriaa
core-community-no-room-another-category = Toiselle kategorialle ei ole tilaa
core-community-no-room-between-those = Näiden kategorioiden väliin ei ole tilaa
core-community-no-room-between-those-channels = Näiden kanavien väliin ei ole tilaa
core-community-category-sets-own-permissions = Tämä kategoria asettaa omat oikeutensa, joten sen kanava tarvitsee oikeuden Hallitse rooleja niiden hallintaan
core-community-duplicate-private-channel-read = Et voi kopioida yksityistä kanavaa, jota et voi lukea
core-community-channel-permissions-set-above = Tämän kanavan oikeudet on asetettu roolejasi ylemmäs, joten vain sinua ylempänä oleva voi kopioida sen
core-community-channel-made-but-not = Kanava luotiin, mutta kaikkea ei kopioitu siihen: { $error }
core-community-no-room-order-these = Näiden järjestämiseen ei ole tilaa
core-community-making-channel-private-needs = Kanavan tekeminen yksityiseksi vaatii, että yhteisö käyttää uusia rooleja
core-community-only-edit-private-channel = Voit muokata vain yksityistä kanavaa, jonka voit lukea
core-community-channel-public-every-member = Kanava on julkinen: jokainen jäsen jo lukee sitä
core-community-channel-is-public-every-member-already = Kanava on julkinen — jokainen jäsen jo lukee sitä
core-community-not-authorized-manage-channel = Ei oikeutta hallita tämän kanavan pääsyä
core-community-channel-no-permission-less = Kanavalla ei ole oikeudetonta pääsyroolia myönnettäväksi
core-community-channel-public-there-no = Kanava on julkinen — peruttavaa pääsyä ei ole
core-community-owner-supreme-cannot-removed = Omistaja on ylin, eikä häntä voi poistaa
core-community-channel-access-role-not = Tämän kanavan pääsyroolia ei ole vielä käsitelty — yritä uudelleen, kun ohjaustaso tarjoaa sen
core-community-we-hold-no-key = Meillä ei ole tämän kanavan avainta, joten emme voi kierrättää sitä
core-community-roster-read-whole-no = Jäsenluetteloa ei voitu lukea kokonaan, joten yhtäkään kanavaa ei ole vielä kierrätetty
core-community-the-roster-couldn-t-be-read = Jäsenluetteloa ei voitu lukea kokonaan, joten yhtäkään kanavaa ei ole vielä kierrätetty; yritetään uudelleen seuraavassa seurannassa
core-community-too-many-invite-links = Liian monta kutsulinkkiä synkronoitavaksi: peruuta joitakin tai anna niiden vanhentua ensin
core-community-private-channel-key-not = Tämän yksityisen kanavan avain ei ole vielä saapunut
core-community-copy-invite-list-read = Kutsulistasi kopiota ei voitu lukea, joten sen päälle ei kirjoiteta: { $error }
core-community-channel-pins-sealed-under = Tämän kanavan kiinnitykset on sinetöity avaimella, jota sinulla ei ole; kiinnittäminen poistaisi ne
core-community-channel-already-holds-pins = Tällä kanavalla on jo { $max } kiinnitystä; poista ensin yksi
core-community-message-not-found-device = Viestiä ei löytynyt tämän laitteen historiasta
core-community-message-wrap-no-longer = Tämän yhteisön releet eivät enää tarjoa viestin kääreä
core-community-message-from-key-epoch = Viesti on avainepookista, jota tällä laitteella ei enää ole
core-community-message-seal-form-cannot = Tämän viestin sinettimuotoa ei voi kiinnittää
core-community-message-proof-did-not = Tämän viestin todistetta ei voitu vahvistaa
core-community-message-from-root-epoch = Viesti on juuriepookista, jota tällä laitteella ei enää ole
core-community-no-invite-list-found = Kutsulistaa, josta peruuttaa, ei löytynyt
core-community-control-plane-read-whole = Ohjaustasoa ei voitu lukea kokonaan
core-community-invite-expired = Tämä kutsu on vanhentunut
core-community-invite-link-been-revoked = Tämä kutsulinkki on peruttu
core-community-invite-bundle-not-found = Kutsupakettia ei löytynyt releiltä
core-community-timed-out-here-until = Olet jäähyllä täällä, kunnes { $time }
core-community-not-authorized-kick-member = Ei oikeutta poistaa tätä jäsentä yhteisöstä
core-community-only-time-out-members = Voit antaa jäähyn vain sinua alempana oleville jäsenille oikeudella Anna jäsenille jäähy
core-community-nickname-hold-line-breaks = Lempinimessä ei voi olla rivinvaihtoja tai ohjausmerkkejä
core-community-nickname-most-characters = Lempinimi on enintään { $max } merkkiä
core-community-change-nickname-here = Et voi vaihtaa lempinimeäsi täällä
core-community-only-change-nicknames-members = Voit vaihtaa vain sinua alempana olevien jäsenten lempinimiä oikeudella Hallitse lempinimiä
core-community-do-not-outrank-member = Et ole tämän jäsenen yläpuolella
core-community-rescuing-stranded-members-requires = Jumiin jääneiden jäsenten pelastaminen vaatii kierrätysoikeuden (omistaja tai porttikielto-oikeus)
core-community-rescue-requires-split-community = Pelastaminen vaatii jaetun yhteisön (ohjausavainta ei ole hallussa)
core-community-dissolved-accepts-no-new = Tämä yhteisö on purettu — se ei hyväksy uusia moderointitoimia
core-community-hide-message-channel = Et voi piilottaa tuota viestiä tällä kanavalla
core-community-only-owner-dissolve-community = Vain omistaja voi purkaa yhteisön
core-community-been-dissolved-cannot-founded = Tämä yhteisö on purettu; sitä ei voi perustaa uudelleen
core-community-founding-requires-ban-permission = Uudelleenperustaminen vaatii porttikielto-oikeuden ja sen, että olet jokaisen poistetun jäsenen yläpuolella
core-community-control-plane-too-deep = Yhteisön ohjaustaso on tällä hetkellä liian syvä luettavaksi kokonaan; uudelleenperustaminen pysäytettiin, jottei yhtään jäsentä jää jälkeen.
core-community-do-member = Et voi tehdä tuota tälle jäsenelle
core-community-move-them-voice-channel = Siirrä heidät äänikanavalle
core-community-banned-from-community = Sinulla on porttikielto tähän yhteisöön
core-community-fragment-would-not-open = Fragmentti ei auennut, ja se voi olla uusin kopio — kirjoittamisesta kieltäydytään
core-community-no-relay-we-write = Mikään rele, johon kirjoitamme, ei vastannut lukupyyntöön
core-community-hold-fragments-refusing-rewrite = Hallussa { $count } / { $total } fragmenttia — kieltäydytään kirjoittamasta uudelleen sarjaa, jota emme ole lukeneet kokonaan
core-community-tombstone-published-but-relays = Hautakivi julkaistiin, mutta sitä ei ole releillä
core-community-admin-rights-synced-device = Ylläpito-oikeuksiasi ei ole vielä synkronoitu tällä laitteella — avaa yhteisö uudelleen ja yritä uudelleen
core-community-founded-mid-action-epoch = Yhteisö perustettiin uudelleen kesken toiminnon (epookki { $old } -> { $new }); yritä uudelleen
core-community-hold-community-staff-write = Sinulla ei ole tämän yhteisön henkilökunnan kirjoitusavainta, joten et voi vielä ylentää henkilökunnaksi
core-community-held-staff-write-key = Tämän yhteisön henkilökunnan kirjoitusavain on vioittunut; synkronoi uudelleen ennen ylentämistä
core-community-only-community-owner-grant = Vain yhteisön omistaja voi myöntää @admin-roolin
core-community-only-community-owner-revoke = Vain yhteisön omistaja voi peruuttaa @admin-roolin
core-community-managing-roles-needs-manage = Roolien hallinta vaatii oikeuden Hallitse rooleja
core-community-role-current-state-could = Tämän roolin nykyistä tilaa ei voitu hakea; yritä uudelleen, kun releet tarjoavat ohjaustason
core-community-holds-most-roles = Yhteisössä voi olla enintään { $max } roolia
core-community-there-no-room-beneath = Roolisi alapuolella ei ole tilaa uudelle; järjestä roolit ensin uudelleen
core-community-give-role-permissions-hold = Et voi antaa roolille oikeuksia, joita sinulla ei ole
core-community-only-edit-roles-beneath = Voit muokata vain omiesi alapuolella olevia rooleja
core-community-role-channel-changed-once = Roolin kanavaa ei voi vaihtaa sen luomisen jälkeen
core-community-move-permissions-hold = Et voi siirtää roolia "{ $role }": sillä on oikeuksia, joita sinulla ei ole
core-community-still-uses-legacy-roster = Tämä yhteisö käyttää yhä vanhaa jäsenluetteloa
core-community-roles-read-try-again = Yhteisön rooleja ei voitu lukea; yritä uudelleen
core-community-no-room-left-bottom = Alareunassa ei ole enää tilaa; järjestä roolit ensin uudelleen
core-community-only-move-roles-beneath = Voit siirtää vain omiesi alapuolella olevia rooleja, paikkaan omiesi alapuolella
core-community-no-room-between-those-roles-move = Näiden roolien väliin ei ole tilaa; siirrä ensin naapuria
core-community-moving-there-would-take = Roolin "{ $role }" siirtäminen sinne veisi sen jäseniltä, joille et voi sitä antaa
core-community-only-delete-roles-beneath = Voit poistaa vain omiesi alapuolella olevia rooleja
core-community-give-everyone-permissions-hold = Et voi antaa kaikille oikeuksia, joita sinulla ei ole
core-community-only-channel-permissions-set = Kanavakohtaisesti voi asettaa vain kanavaoikeuksia
core-community-no-such-channel-category = Kanavaa tai kategoriaa ei ole
core-community-owner-holds-every-permission = Omistajalla on kaikki oikeudet kaikkialla
core-community-only-set-permissions-hold = Voit asettaa vain oikeuksia, jotka sinulla on, rooleille ja jäsenille, jotka ovat sinun alapuolellasi
core-community-syncing-swaps-permissions-set = Synkronointi vaihtaisi oikeuksia, joita et voi asettaa; pyydä jotakuta, joka voi
core-community-change-who-see-private = Et voi muuttaa, kuka näkee tämän yksityisen kanavan: sinulla ei itselläsi ole siihen pääsyä.
core-community-device-hold-channel-key = Tällä laitteella ei ole tuon kanavan avainta
core-community-active-signer-account = Aktiivinen allekirjoittaja ei ole tämä tili
core-community-roster-read-whole-no-key-delivered = Jäsenluetteloa ei voitu lukea kokonaan; avainta ei toimitettu
core-community-only-owner-moves-community = Vain omistaja voi siirtää yhteisön uusiin rooleihin
core-community-already-uses-new-roles = Tämä yhteisö käyttää jo uusia rooleja
core-community-moves-new-roles-most = Yhteisön voi siirtää uusiin rooleihin, kun kanavia on enintään { $max }
core-community-too-many-roles-carry = Liian monta roolia siirrettäväksi
core-community-the-control-plane-couldn-t-be = Ohjaustasoa ei voitu lukea kokonaan; mitään ei muutettu
core-community-member-holds-permissions-their = Tällä jäsenellä on oikeuksia, joita sinulla ei ole, joten hänen päätöksiään ei voi säilyttää; pyydä jotakuta, jolla ne ovat
core-community-member-decided-more-than = Tämä jäsen päätti enemmän kuin yksi tietue voi säilyttää; mitään ei muutettu
core-community-member-earlier-record-being = Tämän jäsenen aiempaa tietuetta ei tarjota; mitään ei muutettu, yritä hetken kuluttua uudelleen
core-community-only-owner-sets-owner = Vain omistaja voi asettaa omistajan roolit
core-community-owner-holds-roles-only = Omistajalla on rooleja vain uusissa rooleissa
core-community-only-change-roles-members = Voit muuttaa vain sinun alapuolellasi olevien jäsenten rooleja
core-community-grant-beneath-own-role = Et voi myöntää roolia "{ $role }": se ei ole oman roolisi alapuolella
core-community-remove-beneath-own-role = Et voi poistaa roolia "{ $role }": se ei ole oman roolisi alapuolella
core-community-member-holds-most-roles = Jäsenellä voi olla enintään { $max } roolia
core-community-give-opens-access-someone = Et voi antaa: { $what }. Se avaisi pääsyn kanaviin: { $channels }, joihin sinulla ei ole pääsyä. Jonkun, jolla on pääsy, on tehtävä se, tai hanki ensin pääsy.
core-community-member-current-grant-could = Tämän jäsenen nykyistä myöntöä ei voitu hakea; yritä uudelleen, kun releet tarjoavat ohjaustason
core-community-editing-banlist-needs-ban = Porttikieltolistan muokkaaminen vaatii porttikielto-oikeuden
core-community-you-do-not-outrank-a-member = Et ole tämän porttikiellon kohteena olevan jäsenen yläpuolella
core-community-private-channel-details-sealed = Tämän yksityisen kanavan tiedot on sinetöity avaimella, jota tällä laitteella ei ole
core-community-history-read-full-try = Tämän yhteisön historiaa ei voitu lukea kokonaan; yritä hetken kuluttua uudelleen

core-move-relay-address = { $address } ei ole releen osoite
core-move-community-needs-least-one = Yhteisöllä on oltava vähintään yksi rele
core-move-community-lists-most-relays = Yhteisö voi listata enintään { $max } relettä
core-move-answer = { $relay } ei vastannut
core-move-account-changed-during-move = Tili vaihtui siirron aikana
core-move-accept-which-concord-community = { $relay } ei hyväksy tyyppiä { $what }, jota Concord-yhteisö tarvitsee, joten mitään ei muutettu. Se vastasi: { $error }
core-move-rate-limiting-check-relay = Se rajoitti tarkistusta, ja rele, joka pudottaa hyväksymänsä kuormituksen alla, menettäisi tämän yhteisön viestit sen ollessa kiireinen.
core-move-said-saved-test-but = { $relay } sanoi tallentaneensa testin { $what }, mutta ei tarjoa sitä takaisin, joten mitään ei muutettu.{ $load }
core-move-only-reached-over-device = { $relay } on tavoitettavissa vain verkon { $kind } kautta, eikä tämä laite käytä nyt verkkoa { $kind }, joten sitä ei voitu tarkistaa ja mitään ei muutettu.
core-move-checking = Tarkistetaan: { $relay }
core-move-checking-relays = Tarkistetaan { $count ->
    [one] { $count } relettä
   *[other] { $count } relettä
}
core-move-copying-message-history-far = Kopioidaan viestihistoriaa ({ $count } tähän mennessä)
core-move-refused-some-message-history = { $relay } kieltäytyi osasta viestihistoriaa ({ $error })
core-move-catching-up-anything-posted = Haetaan sillä välin lähetetyt
core-move-channel-histories-read-whole = { $count ->
    [one] { $count } kanavan historiaa
   *[other] { $count } kanavan historiaa
} ei voitu lukea kokonaan vanhoilta releiltä, joten joitakin vanhoja viestejä voi puuttua uusilta
core-move-reading-community-from-relays = Luetaan yhteisöä sen releiltä
core-move-none-relays-could-read = Yhtäkään sen releistä ei voitu lukea
core-move-read-end = Relettä { $relay } ei voitu lukea loppuun asti
core-move-read-whole = Sitä ei voitu lukea kokonaan
core-move-community-rules-read-full = Tämän yhteisön sääntöjä ei voitu lukea kokonaan ({ $error }), joten mitään ei muutettu.
core-move-parts-community-history-read = { $count ->
    [one] { $count } osaa
   *[other] { $count } osaa
} yhteisön historiasta ei voitu lukea kokonaan sen vanhoilta releiltä
core-move-copying-community-structure = Kopioidaan yhteisön rakennetta
core-move-accept-all-community-events = { $relay } ei hyväksynyt kaikkia yhteisön tapahtumia, joten mitään ei muutettu. Se vastasi: { $error }
core-move-confirming-holds = Varmistetaan, että { $relay } säilyttää sen
core-move-accepted-community-events-but = { $relay } hyväksyi yhteisön tapahtumat, mutta ei tarjoa niitä kaikkia takaisin, joten mitään ei muutettu.
core-move-announcing-move = Ilmoitetaan siirrosta
core-move-community-no-longer-held = Tätä yhteisöä ei enää ole hallussa
core-move-community-relays-changed-while = Yhteisön releet muuttuivat siirron aikana, joten mitään ei ilmoitettu; yritä uudelleen
core-move-none-current-relays-took = Yksikään nykyisistä releistä ei ottanut ilmoitusta vastaan, joten jäsenet eivät voisi saada tietää siirrosta eikä mitään muutettu ({ $error })
core-move-take-announcement = { $relay } ei ottanut ilmoitusta vastaan ({ $error })
core-move-updating-community-list = Päivitetään yhteisölistaasi

core-channel-join-calls-channel = Et voi liittyä puheluihin tällä kanavalla
core-channel-only-channel-writers-post = Vain tämän kanavan kirjoittajat voivat lähettää tänne

core-crypto-account-changed-before-write = Tili vaihtui ennen tätä kirjoitusta; sen avainta ei enää ole avattu
core-crypto-decryption-failed-wrong-key = Salauksen purku epäonnistui (väärä avain tai vioittuneet tiedot)
core-crypto-account-key-derivation-from = Tämän tilin avainjohdos on uudemmasta Vectorista; päivitä avataksesi sen
core-crypto-account-key-derivation-record = Tämän tilin avainjohdostietue on vioittunut
core-crypto-account-encryption-changed-while = Tämän tilin salaus muuttui avaamisen aikana; anna PIN-koodisi uudelleen
core-crypto-incorrect-password = Väärä salasana
core-crypto-encryption-failed = Salaus epäonnistui: { $error }
core-crypto-file-too-large-encrypt = Tiedosto on liian suuri salattavaksi yhtenä liitteenä (yli 64 GiB)
core-crypto-refusing-download-name-outside = Kieltäydytään lataamasta nimellä, joka osoittaa latauskansion ulkopuolelle
core-crypto-file-changed-while-being = Tiedosto muuttui lähetyksen aikana. Liitä se uudelleen lähettääksesi sen.

core-delete-account-changed-before-deletion = Tili vaihtui ennen kuin poisto allekirjoitettiin

core-emoji-pack-not-found-any = Pakettia ei löytynyt miltään releeltä
core-emoji-equip-most-packs-remove = Voit ottaa käyttöön enintään { $max } pakettia. Poista yksi lisätäksesi toisen.
core-emoji-pack-hold-most-emojis = Paketissa voi olla enintään { $max } emojia.
core-emoji-cannot-delete-pack-own = Et voi poistaa pakettia, jota et omista
core-emoji-account-swapped-during-reorder = Tili vaihtui järjestämisen aikana — keskeytetty

core-send-too-large-send-once = Liian suuri lähetettäväksi: { $size } salattuna, releet ottavat vastaan enintään 64 kt
core-send-read-file = Tiedostoa ei voitu lukea: { $error }
core-send-upload-failed = Lähetys epäonnistui:
core-send-upload-failed-error = Lähetys epäonnistui: { $error }
core-send-no-relay-accepted-message = Mikään rele ei hyväksynyt viestiä.
core-send-failed-send-dm-after = Yksityisviestin lähetys epäonnistui { $max } yrityksen jälkeen (mikään rele ei hyväksynyt lahjakääreä)
core-send-invalid-npub = Virheellinen npub: { $error }

core-i2p-service-port-i2p-sam = Portissa { $port } oleva palvelu ei ole I2P SAM -silta.
core-i2p-sam-port = SAM { $version } portissa { $port }
core-i2p-not-answering = Ei vastaa
core-i2p-building = Rakennetaan… { $seconds } s
core-i2p-off-i2p-only = Pois (Vain I2P)
core-i2p-no-outproxy-answering = Yksikään outproxy ei vastaa
core-i2p-through = Kautta: { $name }
core-i2p-not-used-yet = Ei vielä käytetty
core-i2p-reach-i2p-router-127 = I2P-reititintäsi ei tavoiteta osoitteessa 127.0.0.1:{ $port }.
core-i2p-router-open-session = Reitittimesi ei voinut avata istuntoa: { $error }
core-i2p-lost-i2p-session-reconnecting = I2P-istunto katkesi. Yhdistetään uudelleen.
core-i2p-refused-port = Portti { $port } hylättiin ({ $code })
core-i2p-busy = Varattu ({ $code })
core-i2p-router-closed-session = Reititin sulki istunnon
core-i2p-router-closed-connection = Reititin sulki yhteyden
core-i2p-no-router-answered-port = Portissa { $port } ei vastannut yksikään reititin
core-i2p-found-router-sam = Reititin löytyi. SAM { $version }.
core-i2p-no-router-answered-on-this-port = Tässä portissa ei vastannut yksikään reititin.
core-i2p-port-sam-bridge = Tämä portti ei ole SAM-silta.
core-i2p-router-asks-sam-username = Reitittimesi pyytää SAM-käyttäjätunnusta ja salasanaa.
core-i2p-router-turned-down-sam = Reitittimesi hylkäsi SAM-käyttäjätunnuksen tai salasanan.
core-i2p-router-sam-too-old = Reitittimesi SAM on liian vanha. Vector vaatii version 3.2 tai uudemman.
core-i2p-router-speaks-sam-vector = Reitittimesi puhuu SAM-versiota { $version }. Vector vaatii version 3.2 tai uudemman.
core-i2p-looking = Etsitään…
core-i2p-tunnels = Tunnelit
core-i2p-ready = Valmis
core-i2p-waiting = Odotetaan…

core-image-svg-images-supported-use = SVG-kuvia ei tueta; käytä PNG-, JPEG-, GIF- tai WebP-kuvaa
core-image-not-image-vector-read = Ei kuva, jonka Vector osaa lukea (PNG, JPEG, GIF tai WebP)
core-image-read-strip-metadata = Tätä tiedostoa ({ $format }) ei voitu lukea metatietojen poistamiseksi
core-image-x-too-many-pixels = Kuva on { $width }x{ $height }: liian monta pikseliä koodattavaksi uudelleen
core-image-brought-under-kb = Tätä kuvaa ei voi pienentää alle { $size } kt:n
core-image-gif-declares-x-canvas = Tämä GIF ilmoittaa kankaaksi { $width }x{ $height }; enintään 4096x4096

core-inbox-i2p-only-their-inbox = Vain I2P on päällä, joten heidän saapuneiden releensä ovat pois käytöstä.
core-inbox-their-inbox-relays-only = Heidän saapuneiden releensä ovat tavoitettavissa vain verkon { $network } kautta.
core-inbox-none-their-inbox-relays = Mikään heidän saapuneiden releistään ei ole tavoitettavissa tässä verkossa.
core-inbox-i2p-only-vector-find = Vain I2P on päällä, joten Vector ei löydä heidän saapuneiden relettään.
core-inbox-vector-find-their-inbox = Vector ei löydä heidän saapuneiden relettään tässä verkossa.

core-app-dms-no-per-message = Yksityisviesteillä ei ole viestikohtaista vanhenemista
core-app-only-own-author-withdraw = Vain reaktion oma kirjoittaja voi perua sen
core-app-empty-image-file = Tyhjä kuvatiedosto
core-app-no-blossom-servers-configured = Blossom-palvelimia ei ole määritetty
core-app-not-vector-invite-link = Ei Vector-kutsulinkki
core-app-community-been-dissolved-invite = Tämä yhteisö on purettu — kutsu poistettiin
core-app-npub-hex-pubkey = { $bot } ei ole npub eikä heksamuotoinen julkinen avain
core-app-empty-file = Tyhjä tiedosto
core-app-community-been-dissolved = Tämä yhteisö on purettu
core-app-reacted-message-not-found = Viestiä, johon reagoitiin, ei löytynyt
core-app-message-not-found-already = Viestiä ei löytynyt (onko se jo poistettu?)
core-app-no-such-channel-community = Tässä yhteisössä ei ole tuollaista kanavaa
core-app-private-channel-no-key = Tällä yksityisellä kanavalla ei ole vielä avainta (odotetaan uuden avaimen toimitusta)
core-app-moderation-tools-require-concord = Moderointityökalut vaativat Concord v2 -yhteisön
core-app-policies-require-concord-v2 = Käytännöt vaativat Concord v2 -yhteisön
core-app-policy-exceeds-maximum-document = Käytäntö ylittää asiakirjan enimmäiskoon
core-app-none-relays-answered = Mikään releistäsi ei vastannut
core-app-founding-requires-concord-v2 = Uudelleenperustaminen vaatii Concord v2 -yhteisön
core-app-kicking-requires-concord-v2 = Yhteisöstä poistaminen vaatii Concord v2 -yhteisön
core-app-pins-only-available-concord = Kiinnitykset ovat käytettävissä vain Concord v2 -yhteisöissä
core-app-message-not-pinned = Tuota viestiä ei ole kiinnitetty
core-app-pin-carries-no-attachment = Tässä kiinnityksessä ei ole liitettä
core-app-roles-need-concord-v2 = Roolit vaativat Concord v2 -yhteisön
core-app-new-roles-channel-access = Uusissa rooleissa kanavan pääsy asetetaan kanavalla
core-app-needs-concord-v2-community = Tämä vaatii Concord v2 -yhteisön
core-app-rescuing-requires-concord-v2 = Pelastaminen vaatii Concord v2 -yhteisön
core-app-community-image-url-refused = Yhteisön kuvan URL hylättiin: { $error }
core-app-community-image-too-large = Yhteisön kuva on liian suuri
core-app-community-image-failed-integrity = Yhteisön kuva ei läpäissyt eheystarkistusta
core-app-relay-address = { $relay } ei ole releen osoite
core-app-voice-relay-https-address = { $relay }: äänirele on https://-osoite
core-app-most-voice-relays = Enintään { $max } äänirelettä
core-app-join-leave-messages-go = Liittymis- ja poistumisviestit menevät keskustelukanavalle
core-app-new-members-start-public = Uudet jäsenet aloittavat julkisella teksti- tai foorumikanavalla
core-app-send-uncompressed-share = { $error }; lähetä se pakkaamattomana jakaaksesi sen sellaisenaan
core-app-invalid-nsec = Virheellinen nsec: { $error }

core-media-file-changed-while-being = Tiedosto muuttui sitä siirrettäessä
core-media-keep-file = Tiedostoa ei voitu säilyttää: { $error }

core-net-only-http-urls-allowed = Vain HTTP(S)-URL-osoitteet sallitaan
core-net-private-internal-ip-addresses = Yksityisiä tai sisäisiä IP-osoitteita ei sallita
core-net-local-hostnames-not-allowed = Paikallisia isäntänimiä ei sallita
core-net-vector-open-local-proxy = Vector ei voinut avata paikallista välityspalvelintaan.
core-net-network-changed = Verkko vaihtui.

core-embed-not-post-article-video = Ei viittaus julkaisuun, artikkeliin tai videoon
core-embed-not-found-any-relay = Ei löytynyt miltään releeltä
core-embed-repost-say-what-reposted = Tämä uudelleenjako ei kerro, mitä se jakoi uudelleen
core-embed-reposted-post-wasn-found = Uudelleenjaettua julkaisua ei löytynyt
core-embed-unsupported-nostr-event-kind = Ei-tuettu Nostr-tapahtuma (tyyppi { $kind })

core-notify-sent-message = Lähetti viestin
core-notify-sent-you-a-message = Lähetti sinulle viestin
core-notify-new-message = Uusi viesti
core-notify-received-message = Sait viestin

core-pins-pin-up-chats-unpin = Voit kiinnittää enintään { $max } keskustelua — poista ensin yksi kiinnitys
core-pins-chat-not-pinned = Tuota keskustelua ei ole kiinnitetty

core-profile-relays-one-vector-read = Releillä oleva profiilisi ei ole sellainen, jonka Vector osaa lukea, joten se jätettiin ennalleen
core-profile-find-profile-relays = Profiiliasi ei löytynyt releiltäsi
core-profile-read-profile-from-relays = Profiiliasi ei voitu lukea releiltäsi

core-rail-arranged-newer-version-vector = Tämän palkin on järjestänyt Vectorin uudempi versio
core-rail-holds-most-folders = Palkissa voi olla enintään { $max } kansiota
core-rail-no-such-folder = Kansiota ei ole
core-rail-no-such-row = Riviä ei ole
core-rail-no-such-community = Yhteisöä ei ole

core-download-file-exceeds-maximum-download = Tiedosto ylittää latauksen enimmäiskoon
core-download-cancelled = Lataus peruttu
core-download-failed-prepare-download = Latauksen valmistelu epäonnistui
core-download-failed-save-download = Latauksen tallennus epäonnistui

core-expiry-message-already-expired = Tuo viesti on jo vanhentunut

core-signer-network-changed-try-again = Verkko vaihtui. Yritä uudelleen.
core-signer-connected-yet = Allekirjoittajasi ei ole vielä yhdistetty.
core-signer-invalid-bunker-url = Virheellinen bunker-URL: { $error }

core-start-pinned = Tuota ei voi kiinnittää
core-start-pins-were-arranged-newer = Kiinnityksesi on järjestänyt uudempi Vector; päivitä muuttaaksesi niitä
core-start-holds-up-pins = Päävalikkoon mahtuu enintään { $max } kiinnitystä

core-sync-archive-full-chats = Arkisto on täynnä ({ $max } keskustelua)
core-sync-still-syncing-settings-try = Asetuksiasi synkronoidaan vielä, yritä hetken kuluttua uudelleen
core-sync-list-full-would-no = Tämä lista on täynnä: se ei enää mahtuisi yhteen tapahtumaan

core-tor-exit-timed-out-reaching = Tor-poistumissolmun aikakatkaisu yritettäessä tavoittaa tätä palvelinta.
core-tor-timed-out-building-path = Torin polun rakentaminen aikakatkaistiin. Yritä uudelleen.
core-tor-server-refused-connection-from = Tämä palvelin hylkäsi yhteyden Torista.
core-tor-no-tor-exit-allows = Mikään Tor-poistumissolmu ei salli tätä porttia.
core-tor-exit-find-server = Tor-poistumissolmu ei löytänyt tätä palvelinta.
core-tor-exit-reach-server = Tor-poistumissolmu ei tavoittanut tätä palvelinta.
core-tor-server-closed-connection = Tämä palvelin sulki yhteyden.
core-tor-relays-busy-try-again = Tor-releet ovat kiireisiä. Yritä uudelleen.
core-tor-onion-service-found = Tätä onion-palvelua ei löydy.
core-tor-onion-service-online-right = Tämä onion-palvelu ei ole juuri nyt verkossa.
core-tor-reach-onion-service = Tätä onion-palvelua ei tavoitettu.
core-tor-onion-service-answered-incorrectly = Tämä onion-palvelu vastasi virheellisesti.
core-tor-onion-service-needs-key = Tämä onion-palvelu tarvitsee avaimen, jota Vectorilla ei ole.
core-tor-onion-address-valid = Tuo onion-osoite ei kelpaa.
core-tor-reach-server = Tor ei tavoittanut tätä palvelinta.
core-tor-needs-data-directories = Tor tarvitsee tietohakemistonsa.
core-tor-timed-out-after = Tor aikakatkaistiin { $seconds } s jälkeen.
core-tor-closed-connection = Tor sulki yhteyden.
core-tor-program-port-tor = Tässä portissa oleva ohjelma ei ole Tor.
core-tor-refused-vector-connection = Tor hylkäsi Vectorin yhteyden.
core-tor-answered-incorrectly = Tor vastasi virheellisesti.
core-tor-exit-policy-refused-connection = Torin poistumiskäytäntö hylkäsi tämän yhteyden.
core-tor-exit-reach-server-network = Tor-poistumissolmu ei tavoittanut tämän palvelimen verkkoa.
core-tor-onion-service-descriptor-invalid = Tämän onion-palvelun kuvaaja on virheellinen.
core-tor-waiting-tor-port-open = Odotetaan Toria portissa { $port }. Avaa Tor Browser tai käynnistä tor.
core-tor-waiting-tor-open-tor = Odotetaan Toria. Avaa Tor Browser tai käynnistä tor.
core-tor-vector-built-without-tor = Vector on rakennettu ilman `tor`-ominaisuutta.
core-tor-install-via-brew-install = Asenna komennolla `brew install obfs4proxy`.
core-tor-install-via-apt-install = Asenna komennolla `apt install obfs4proxy` (tai jakelusi paketinhallinnalla).
core-tor-download-obfs4proxy-exe-from = Lataa `obfs4proxy.exe` osoitteesta torproject.org ja lisää se PATH-muuttujaan.
core-tor-obfs4-supported-android-yet = Obfs4:ää ei vielä tueta Androidilla.
core-tor-install-obfs4proxy-platform-add = Asenna `obfs4proxy` alustallesi ja lisää se PATH-muuttujaan.
core-tor-obfs4-bridges-configured-but = Obfs4-siltoja on määritetty, mutta `obfs4proxy`-ohjelmaa (tai `lyrebird`) ei löytynyt. { $hint }
core-tor-not-running = Tor ei ole käynnissä

core-transfer-code-look-right-number = Tuo koodi ei näytä oikealta. Se on numero ja kolme sanaa, kuten 7-orbit-lemon-stage.
core-transfer-one-code-words-check = "{ $word }" ei ole yksi koodin sanoista. Tarkista kirjoitusasu.
core-transfer-account-no-key-device = Tällä tilillä ei ole tällä laitteella siirrettävää avainta
core-transfer-newer-transfer-replaced-one = Uudempi siirto korvasi tämän
core-transfer-no-transfer-running = Mitään siirtoa ei ole käynnissä
core-transfer-codes-match-check-code = Koodit eivät täsmänneet. Tarkista koodi ja yritä uudelleen.
core-transfer-another-device-tried-use = Toinen laite yritti käyttää tätä koodia, joten siirto pysähtyi. Aloita alusta uudella koodilla.
core-transfer-both-devices-signed-new = Molemmat laitteet ovat kirjautuneina. Valitse uudella laitteella kirjautumisnäytöltä Kirjaudu toisella laitteella.
core-transfer-neither-device-signed-signed = Kumpikaan laite ei ole kirjautuneena. Avaa kirjautuneella laitteellasi Asetukset ja valitse Kirjaudu sisään toisella laitteella.
core-transfer-other-device-running-different = Toisella laitteella on Vectorin eri versio. Päivitä molemmat ja yritä uudelleen.
core-transfer-declined-other-device = Siirto hylättiin toisella laitteellasi.
core-transfer-account-arrive-intact-nothing = Tili ei saapunut ehjänä, joten mitään ei tallennettu. Yritä uudelleen.
core-transfer-number-entered-wrong-too = Numero syötettiin väärin liian monta kertaa. Aloita alusta.
core-transfer-something-went-wrong-between = Laitteiden välillä meni jokin pieleen. Yritä uudelleen.
core-transfer-both-devices-same-side = Molemmat laitteet ovat siirron samalla puolella. Toisen on oltava kirjautunut ja toisen uusi.
core-transfer-the-number-was-entered-wrong-too = Numero syötettiin väärin liian monta kertaa toisella laitteellasi. Aloita alusta.
core-transfer-other-device-stopped-waiting = Toinen laitteesi lakkasi odottamasta. Aloita alusta.
core-transfer-cancelled-other-device = Siirto peruttiin toisella laitteellasi.
core-transfer-lost-connection-relays-check = Yhteys releisiin katkesi. Tarkista yhteytesi ja että laitteen kello on oikein.
core-transfer-nothing-happened-while-transfer = Hetkeen ei tapahtunut mitään, joten siirto pysähtyi. Aloita alusta, kun olet valmis.
core-transfer-code-expired-start-again = Koodi vanheni. Aloita alusta saadaksesi uuden.
core-transfer-reach-relays-check-connection = Releitä ei tavoitettu. Tarkista yhteytesi ja yritä uudelleen.

core-network-valid-server-address = Tuo ei ole kelvollinen palvelimen osoite.
core-network-enter-b32-i2p-address = Anna .b32.i2p-osoite.
core-network-enter-onion-address = Anna .onion-osoite.
core-network-addresses-supported-yet = Osoitteita tyyppiä { $kind } ei vielä tueta.
core-network-already-running = Verkko on jo käynnissä.
core-network-add-up-8-outproxies = Voit lisätä enintään 8 outproxya.
core-network-enter-name-up-32 = Anna enintään 32 merkin nimi.
core-network-enter-b32-i2p-i2p = Anna .b32.i2p- tai .i2p-osoite.
core-network-outproxy-already-list = Tämä outproxy on jo listalla.
core-network-keep-one-outproxy-turn = Pidä yksi outproxy päällä tai kytke Vain I2P päälle.
core-network-save-applies-until-vector = Tätä ei voitu tallentaa. Se on voimassa, kunnes Vector käynnistyy uudelleen.
core-network-i2p-address = I2P-osoite
core-network-vector-still-connecting = Vector yhdistää vielä.
core-network-still-connecting = Verkko { $network } yhdistää vielä.
core-network-cant-reach-tor = Toria ei tavoiteta osoitteessa 127.0.0.1:{ $port }.
core-network-i2p-name-router-address = Tämä I2P-nimi ei ole reitittimesi osoitekirjassa. Käytä sen .b32.i2p-osoitetta.
core-network-i2p-address-online-right = Tämä I2P-osoite ei ole juuri nyt verkossa.
core-network-outproxy-reach-server = Outproxy { $name } ei tavoittanut tätä palvelinta.
core-network-no-outproxy-here-allows = Mikään outproxy ei salli porttia { $port }.
core-network-timed-out = Aikakatkaisu.
core-network-use-wss-ws-i2p = Käytä wss://-alkua tai ws://-alkua .i2p- tai .onion-osoitteelle.
core-network-relay-url-must-include = Releen URL-osoitteessa on oltava isäntä
core-network-server-only-reachable-over = Tämä palvelin on tavoitettavissa vain verkon { $network } kautta.
core-network-vector-reach-addresses-yet = Vector ei vielä tavoita osoitteita verkossa { $network }.
core-network-i2p-only-server-off = Vain I2P on päällä, joten tämä palvelin on pois käytöstä.
core-network-i2p-reach-bare-ip = I2P ei tavoita pelkkää IP-osoitetta.
core-network-local-addresses-reachable-over = Paikallisia osoitteita ei voi tavoittaa I2P:n kautta.
core-network-blocked = Estetty: { $detail }
core-network-inside = Verkon sisällä: { $network }
core-network-through = Osoitteen kautta: { $address }
core-network-through-tor = Torin kautta
core-network-through-outproxy = Outproxyn kautta: { $name }
core-network-through-an-outproxy = Outproxyn kautta
core-network-build-include = Tämä versio ei sisällä verkkoa { $network }.
core-network-look-up-i2p-only = Hakua ei voi tehdä Vain I2P -tilassa.
core-network-relay-list = Tämä rele ei listaa osoitetta: { $noun }.
core-network-relay-lists = Tämä rele listaa osoitteen: { $noun }.
core-network-checked-serves = Tarkistettu. Se palvelee osoitetta { $host }.
core-network-address-serve-vector-use = Tämä osoite ei palvele osoitetta { $host }. Vector ei käytä sitä.
core-network-connect-check-address = Yhdistä verkkoon { $network } tarkistaaksesi tämän osoitteen.
core-network-server-no-yet = Tällä palvelimella ei ole vielä osoitetta: { $address }.
core-network-cancelled = Peruttu.

core-wallpaper-image-too-large-mb = Kuva on liian suuri ({ $size } Mt). Taustakuvien enimmäiskoko on { $max } Mt.
core-wallpaper-wallpapers-must-image-files = Taustakuvien on oltava kuvatiedostoja.
core-wallpaper-svg-too-complex-use = Tuo SVG on liian monimutkainen taustakuvaksi.
core-wallpaper-no-wallpaper-preview-publish = Julkaistavaa taustakuvan esikatselua ei ole. Valitse ensin kuva.
core-wallpaper-upload-failed = Taustakuvan lähetys epäonnistui: { $error }
core-wallpaper-send-wallpaper-check-relays = Taustakuvaa ei voitu lähettää. Tarkista, että releet, jotka sinä ja yhteyshenkilösi jaatte, ovat tavoitettavissa, ja yritä sitten uudelleen. ({ $error })
core-wallpaper-download-failed = Taustakuvan lataus epäonnistui: { $error }
core-wallpaper-remove-wallpaper-check-relays = Taustakuvaa ei voitu poistaa. Tarkista, että releet, jotka sinä ja yhteyshenkilösi jaatte, ovat tavoitettavissa, ja yritä sitten uudelleen. ({ $error })

core-permission-read-clipboard = Lue leikepöytä
core-permission-write-clipboard = Kirjoita leikepöydälle
core-permission-autoplay-media = Toista media automaattisesti
core-permission-screen-capture = Näytön tallennus
core-permission-midi-devices = MIDI-laitteet
core-permission-keep-screen = Pidä näyttö päällä
core-permission-speaker-selection = Kaiuttimen valinta
core-permission-light-sensor = Valoanturi
core-permission-access-microphone-voice-chat = Käytä mikrofoniasi ääniviestintään tai tallennukseen
core-permission-access-camera-video-calls = Käytä kameraasi videopuheluihin tai kuviin
core-permission-access-device-location = Käytä laitteesi sijaintia
core-permission-read-text-from-clipboard = Lue tekstiä leikepöydältäsi
core-permission-copy-text-clipboard = Kopioi tekstiä leikepöydällesi
core-permission-enter-fullscreen-mode = Siirry koko näytön tilaan
core-permission-automatically-play-audio-video = Toista ääni ja video automaattisesti
core-permission-capture-screen-window = Tallenna näyttösi tai ikkunasi
core-permission-connect-midi-instruments-controllers = Yhdistä MIDI-soittimiin ja -ohjaimiin
core-permission-play-video-floating-window = Toista video kelluvassa ikkunassa
core-permission-prevent-screen-from-sleeping = Estä näyttöäsi menemästä lepotilaan
core-permission-choose-which-speaker-use = Valitse, mitä kaiutinta äänelle käytetään
core-permission-detect-device-acceleration-movement = Tunnista laitteen kiihtyvyys ja liike
core-permission-detect-device-rotation-orientation = Tunnista laitteen kierto ja suunta
core-permission-access-compass-magnetic-field = Käytä kompassin ja magneettikentän tietoja
core-permission-detect-ambient-light-levels = Tunnista ympäristön valon taso
core-permission-connect-bluetooth-devices = Yhdistä Bluetooth-laitteisiin
core-permission-camera = Kamera
core-permission-location = Sijainti
core-permission-fullscreen = Koko näyttö
core-permission-accelerometer = Kiihtyvyysanturi
core-permission-gyroscope = Gyroskooppi
core-permission-magnetometer = Magnetometri
core-permission-bluetooth = Bluetooth

core-miniapp-listing-keeps-app-id = Luettelomerkintä säilyttää App ID:nsä
core-miniapp-only-publisher-edit-listing = Vain sen julkaisija voi muokata tätä luettelomerkintää
core-miniapp-realtime-unavailable = Reaaliaika ei ole käytettävissä: { $error }
core-miniapp-not-community-channel = Ei yhteisön kanava
core-miniapp-invalid-mini-app = Virheellinen Mini App: { $error }
core-miniapp-invalid-manifest-too-large = Virheellinen manifesti: liian suuri
core-miniapp-invalid-manifest = Virheellinen manifesti: { $error }
core-search-prepare-failed = Hakukyselyn valmistelu epäonnistui: { $error }
core-search-query-failed = Hakukyselyn suoritus epäonnistui: { $error }
