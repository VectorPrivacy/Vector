### nl: machine-drafted, awaiting review by native speakers.

## Uploading a file to a media server.

core-upload-stalled-accepted-nothing-bytes = Upload vastgelopen: { $server } heeft { $seconds }s lang niets geaccepteerd ({ $sent } van { $total } bytes verzonden)
core-upload-stalled-received-all-bytes = Upload vastgelopen: { $server } heeft alle { $total } bytes ontvangen maar gaf geen antwoord binnen { $seconds }s
core-upload-request-failed = Uploadverzoek mislukt: { $error }
core-upload-no-upload-attempts-were = Er zijn geen uploadpogingen gedaan
core-upload-accepted-upload-but-blob = { $server } heeft de upload geaccepteerd, maar de blob is niet op te halen
core-upload-no-media-server-configured = Er is geen mediaserver ingesteld.
core-upload-accept-files = { $host } accepteert geen { $kind }-bestanden.
core-upload-refused-files-before = { $host } heeft eerder bestanden van { $size } geweigerd.
core-upload-today-upload-allowance-used = Je uploadlimiet van { $limit } voor vandaag op { $host } is op ({ $used } tot nu toe geüpload). Hij wordt om middernacht UTC gereset.
core-upload-today-s-upload-allowance-on-is = Je uploadlimiet voor vandaag op { $host } is op. Hij wordt om middernacht UTC gereset.
core-upload-storage-full-delete-some = Je opslag op { $host } is vol ({ $used } van { $limit }). Verwijder daar enkele bestanden of gebruik een andere server.
core-upload-storage-full = Je opslag op { $host } is vol.
core-upload-allows-files-up-account = { $host } staat voor jouw account bestanden tot { $limit } toe.
core-upload-accept-file-large = { $host } accepteert zo'n groot bestand niet.
core-upload-accept-kind-file = { $host } accepteert dit soort bestand niet.
core-upload-only-takes-uploads-from = { $host } neemt alleen uploads aan van Vector-accounts die de server herkent. { $detail }
core-upload-rate-limiting-try-again = { $host } beperkt je aantal verzoeken; probeer het over { $seconds }s opnieuw.
core-upload-is-rate-limiting-you-try-again = { $host } beperkt je aantal verzoeken; probeer het zo opnieuw.
core-upload-out-space = { $host } heeft geen ruimte meer.
core-upload-blocked-file = { $host } heeft dit bestand geblokkeerd.
core-upload-vector-checking-time-relays = Vector controleert de tijd bij je relays; probeer het zo opnieuw.
core-upload-turn-decentralised-clock-settings = Zet Gedecentraliseerde klok aan in Instellingen, of stel de klok van dit apparaat in op automatisch bijwerken.
core-upload-rejected-upload-signature-timestamp = { $host } heeft de tijdstempel van de uploadhandtekening geweigerd — de klok van dit apparaat loopt mogelijk verkeerd.
core-upload-rejected-upload-authorization = { $host } heeft de uploadautorisatie geweigerd ({ $detail }).
core-upload-hit-internal-error = { $host } had een interne fout.
core-upload-refused-vector-upload-signature = { $host } heeft de uploadhandtekening van Vector geweigerd ({ $detail }).
core-upload-having-trouble-http = { $host } heeft problemen (HTTP { $status }).
core-upload-request-failed-short = Uploadverzoek mislukt
core-upload-cancelled = Upload geannuleerd
core-upload-stalled = Upload vastgelopen
core-upload-stopped-accepting-file-mid = { $host } stopte halverwege met het accepteren van het bestand.
core-upload-could-not-reached = { $host } is niet bereikbaar.
core-upload-altered-file-instead-storing = { $host } heeft het bestand gewijzigd in plaats van het op te slaan.
core-upload-no-media-server-is-configured-add = Er is geen mediaserver ingesteld. Voeg er een toe via Instellingen → Netwerk.
core-upload-no-media-server-accepted = Geen enkele mediaserver heeft het bestand geaccepteerd:
core-upload-i2p-only-media-servers = Alleen I2P staat aan, dus je mediaservers zijn uit.
core-upload-take-uploads-from-account = { $host } neemt geen uploads van dit account aan.
core-upload-allows-files-up = { $host } staat bestanden tot { $bytes } toe.
core-upload-invalid-server-url = Ongeldige server-URL: { $error }
core-upload-clock-slow = { $host } meldt dat de klok van dit apparaat ongeveer { $span } achterloopt. { $hint }
core-upload-clock-fast = { $host } meldt dat de klok van dit apparaat ongeveer { $span } voorloopt. { $hint }
core-span-seconds = { $count ->
    [one] { $count } seconde
   *[other] { $count } seconden
}
core-span-minutes = { $count ->
    [one] { $count } minuut
   *[other] { $count } minuten
}
core-span-hours = { $count ->
    [one] { $count } uur
   *[other] { $count } uur
}
core-span-days = { $count ->
    [one] { $count } dag
   *[other] { $count } dagen
}

## Adding a media server.

core-media-server-url-cannot-empty = De URL mag niet leeg zijn
core-media-server-url-must-use-https = De URL moet https:// of http:// gebruiken
core-media-server-url-must-include-host = De URL moet een host bevatten
core-media-server-invalid-url = Ongeldige URL: { $error }

## Reacting to a message.

core-reaction-message-reached-reaction-limit = Dit bericht heeft de reactielimiet bereikt
core-reaction-used-all-new-reactions = Je hebt al je nieuwe reacties op dit bericht gebruikt

## One-to-one calls.

core-call-calls-not-available = Bellen is niet beschikbaar
core-call-voice-available-platform-yet = Spraak is nog niet beschikbaar op dit platform
core-call-not-available-platform = Niet beschikbaar op dit platform
core-call-not-valid-npub = Geen geldige npub
core-call-leave-voice-channel-first = Verlaat eerst het spraakkanaal
core-call-already-call = Je zit al in een gesprek
core-call-no-incoming-call-accept = Geen inkomend gesprek om op te nemen
core-call-no-call = Geen gesprek
core-call-they-cannot-receive-video = Deze persoon kan geen video ontvangen
core-call-screen-recording-off-vector = Schermopname is uitgeschakeld voor Vector in de Systeeminstellingen

## Voice channels in a community.

core-voice-not-call = Niet in dit gesprek
core-voice-unavailable = Spraak niet beschikbaar: { $error }
core-voice-end-call-first = Beëindig eerst je gesprek
core-voice-channel = Dat is geen spraakkanaal
core-voice-channel-key-hasn-arrived = De sleutel van dit kanaal is nog niet aangekomen
core-voice-connect-channel = Je kunt geen verbinding maken met dit kanaal
core-voice-share-video-channel = Je kunt in dit kanaal geen video delen
core-voice-not-in-that-call = Niet in dat gesprek
core-voice-moderator-muted-call = Een moderator heeft je gedempt in dit gesprek
core-voice-moderator-deafened-call = Een moderator heeft je geluid uitgeschakeld in dit gesprek
core-voice-video-ready-call-yet = Video is nog niet klaar in dit gesprek
core-voice-they-share-video-here = Deze persoon kan hier geen video delen
core-voice-no-such-channel = Zo'n kanaal bestaat niet

## Moderation policies a community can start from: names, descriptions, examples and settings.

core-preset-one-message = { $count ->
    [one] { $count } treffer
   *[other] { $count } treffers
} in één bericht
core-preset-window = { $count ->
    [one] { $count } treffer
   *[other] { $count } treffers
} in het tijdvenster
core-preset-trips = Slaat aan bij { $thresholds }.
core-preset-list-matched-whole-words = { $count ->
    [one] { $count } woord
   *[other] { $count } woorden
} op de lijst, op hele woorden vergeleken tenzij je ze tussen * zet.
core-preset-link-domains = Linkdomeinen
core-preset-blocked-subdomains-included = { $count ->
    [one] { $count } domein
   *[other] { $count } domeinen
} geblokkeerd, inclusief subdomeinen.
core-preset-same-message-repeated = Hetzelfde bericht herhaald
core-preset-one-account-posting-same = Eén account dat steeds hetzelfde plaatst binnen { $minutes ->
    [one] { $minutes } minuut
   *[other] { $minutes } minuten
}. Hoofdletters, leestekens en cijfers tellen niet mee, dus ze aanpassen helpt niet.
core-preset-one-account-posting-the-same-thing = Eén account dat steeds hetzelfde plaatst. Hoofdletters, leestekens en cijfers tellen niet mee, dus ze aanpassen helpt niet.
core-preset-posting-too-fast = Te snel posten
core-preset-one-account-messages-counted = Berichten van één account, geteld over elke { $seconds ->
    [one] { $seconds } seconde
   *[other] { $seconds } seconden
}, wat ze ook zeggen.
core-preset-mass-tagging = Massaal taggen
core-preset-how-many-distinct-people = Hoeveel VERSCHILLENDE mensen één bericht noemt. Dezelfde persoon meerdere keren taggen telt één keer.
core-preset-many-accounts-one-line = Veel accounts, één zin
core-preset-more-separate-accounts-posting = { $count } of meer afzonderlijke accounts die tegelijk dezelfde zin plaatsen. Het patroon van een raid.
core-preset-join-flood = Toestroom van nieuwe leden
core-preset-more-joins-within-minutes = { $count } of meer nieuwe leden binnen { $minutes ->
    [one] { $minutes } minuut
   *[other] { $minutes } minuten
}.
core-preset-new-account = Nieuw account
core-preset-joined-less-than-hours = Minder dan { $hours ->
    [one] { $hours } uur
   *[other] { $hours } uur
} geleden toegetreden.
core-preset-barely-posted = Bijna niets gepost
core-preset-posted-most = Heeft hooguit { $count ->
    [one] { $count } bericht
   *[other] { $count } berichten
} geplaatst.
core-preset-someone-posts-word-from = Iemand plaatst een woord van je lijst.
core-preset-words-catch = Woorden om te vangen
core-preset-one-per-line-use = Eén per regel. Gebruik *woord* om ook binnen langere woorden te zoeken.
core-preset-someone-posts-link-domain = Iemand plaatst een link naar een domein op je lijst.
core-preset-domains-block = Domeinen om te blokkeren
core-preset-one-per-line-matches = Eén per regel. Komt overeen met het domein en zijn subdomeinen.
core-preset-one-account-posting-same-thing-over-over = Eén account dat steeds hetzelfde plaatst binnen een half uur. Hoofdletters, leestekens en cijfers tellen niet mee, dus ze aanpassen helpt niet.
core-preset-one-message-naming-crowd = Eén bericht dat een menigte noemt. Er worden verschillende mensen geteld, dus twintig pings naar één persoon is één persoon — vervelend, maar geen raid.
core-preset-one-account-posting-faster = Eén account dat sneller post dan iemand redelijkerwijs typt, wat er ook staat. Vangt een spammer die zijn tekst net genoeg varieert om er steeds anders uit te zien.
core-preset-over-how-many-seconds = Over hoeveel seconden
core-preset-span-counts-within-10 = Het tijdvenster waarbinnen wordt geteld. 10 vangt een uitbarsting; 60 vangt een aanhoudende vloed.
core-preset-separate-accounts-posting-same = Afzonderlijke accounts die tegelijk dezelfde zin plaatsen. Het patroon van een raid.
core-preset-vector-defaults = Standaard van Vector
core-preset-raid-detection-running-here = Raid-detectie, die hier al draait. Open het om elke regel te lezen, of sla je eigen versie op.
core-preset-swarm-fresh-accounts-posting = Een zwerm nieuwe accounts die één zin plaatst
core-preset-built-anti-raid-policy = Een ingebouwd anti-raidbeleid: ontdekt raids proactief en waarschuwt je met een lijst van verdachten voor snelle afhandeling.
core-preset-what-these-rules-do = Wat deze regels doen
core-preset-every-rule-runs-here = Elke regel die hier draait, op volgorde.
core-preset-how-much-takes-trip = Hoeveel er nodig is om een regel te laten aanslaan, en hoe zeker het resultaat is.
core-preset-scam-links = Oplichtingslinks
core-preset-blocks-link-shorteners-redirectors = Blokkeert linkverkorters en doorverwijzers waarachter oplichters zich verschuilen.
core-preset-claim-airdrop-bit-ly = Claim je airdrop op bit.ly/…
core-preset-only-catches-shorteners-bundled = Vangt alleen de verkorters op de meegeleverde lijst, plus elk domein dat je toevoegt.
core-preset-also-block-these-domains = Blokkeer ook deze domeinen
core-preset-one-per-line-bundled = Eén per regel. De meegeleverde lijst met verkorters is altijd inbegrepen.
core-preset-never-flag-these-domains = Deze domeinen nooit markeren
core-preset-own-links-docs-anything = Je eigen links, documenten, alles wat je vertrouwt.
core-preset-no-spam = Geen spam
core-preset-same-message-over-over = Steeds hetzelfde bericht, van één account of van meerdere.
core-preset-same-pitch-twelve-times = Dezelfde pitch, twaalf keer
core-preset-counts-shapes-not-words = Telt patronen, geen woorden: hoofdletters, leestekens of cijfers aanpassen helpt een spammer niet.
core-preset-word-filter = Woordfilter
core-preset-any-list-words-choose = Elke lijst woorden die je kiest, met uitzonderingen per kanaal.
core-preset-spoilers-slurs-scam-phrase = Spoilers, scheldwoorden of een oplichtingszin
core-preset-whole-words-default-filtering = Standaard hele woorden, dus filteren op "art" laat "start" met rust.
core-preset-allowed-these-channels = Toegestaan in deze kanalen
core-preset-filter-ignores-these-channels = Het filter negeert deze kanalen volledig.
core-preset-mass-tagging-name = Massaal taggen
core-preset-one-message-names-crowd = Eén bericht dat een menigte noemt in plaats van een persoon.
core-preset-post-tagging-twelve-people = Een bericht dat twaalf mensen tegelijk tagt
core-preset-counts-distinct-people-per = Telt verschillende mensen per bericht: één persoon twintig keer pingen telt als één, want dat is het ook.
core-preset-announcement-channels-where-tagging = Aankondigingskanalen waar iedereen taggen juist de bedoeling is.
core-preset-rate-limit = Snelheidslimiet
core-preset-too-many-messages-too = Te veel berichten te snel van één account, wat ze ook zeggen.
core-preset-twelve-messages-ten-seconds = Twaalf berichten in tien seconden
core-preset-counts-messages-not-content = Telt berichten, geen inhoud: een snelle typer in een druk kanaal kan het laten aanslaan, dus bekijk eerst een voorbeeld voordat je het inschakelt.
core-preset-start-from-scratch = Helemaal opnieuw beginnen
core-preset-empty-policy-name-add = Een leeg beleid. Geef het een naam, voeg de regels toe die je wilt en bekijk een voorbeeld voordat iets draait.
core-preset-whatever-community-actually-needs = Wat deze community echt nodig heeft
core-preset-policy-no-rules-catches = Een beleid zonder regels vangt niets, en het voorbeeld zal je dat laten zien.
core-preset-policy-name = Naam van het beleid
core-preset-what-will-see-list = Wat je in de lijst ziet.
core-preset-add-many-like-any = Voeg er zoveel toe als je wilt. Elk daarvan kan op zichzelf een overtreding vaststellen.
core-preset-these-channels-ignored-entirely = Deze kanalen worden volledig genegeerd.
core-preset-new-policy = Nieuw beleid
core-preset-words = Woorden
core-preset-patterns = Patronen
core-preset-rules = Regels
core-preset-expressions = { $count ->
    [one] { $count } expressie
   *[other] { $count } expressies
} vergeleken met elk bericht.
core-preset-hits = { $count ->
    [one] { $count } treffer
   *[other] { $count } treffers
}
core-preset-then = { $first }, daarna { $next }

## Why a moderation policy flagged a member, in its preview.

core-policy-posted-same-message-other = Plaatste hetzelfde bericht als { $count } { $count ->
    [one] ander lid
   *[other] andere leden
} — “{ $quoted }”
core-policy-joined-burst = Toegetreden in een golf van { $count }
core-policy-barely-posted = Heeft bijna niets gepost
core-policy-repeated-one-message-times = Herhaalde één bericht { $count ->
    [one] één keer
   *[other] { $count } keer
}
core-policy-posted-flagged-link = Plaatste { $count ->
    [one] { $count } gemarkeerde link
   *[other] { $count } gemarkeerde links
}
core-policy-posted-flagged-link-s = Plaatste { $count ->
    [one] { $count } gemarkeerde link
   *[other] { $count } gemarkeerde links
}: { $domains }
core-policy-used-time = Gebruikte { $name } { $count ->
    [one] (één keer)
   *[other] ({ $count } keer)
}
core-policy-matched-rule = Kwam overeen met regel { $rule }
core-policy-long-standing-member = Al lang lid
core-policy-sent-messages = Stuurde { $count ->
    [one] { $count } bericht
   *[other] { $count } berichten
} in { $seconds }s

## Why the raid check suspects a member, or clears one.

core-raid-community-owner = Eigenaar van de community
core-raid-holds-role = Heeft een rol
core-raid-posted-same-message-other = Plaatste hetzelfde bericht als { $count } { $count ->
    [one] ander lid
   *[other] andere leden
}
core-raid-joined-last-24h = Toegetreden in de afgelopen 24 uur
core-raid-never-posted = Heeft nooit iets gepost
core-raid-only-message = Slechts { $count ->
    [one] { $count } bericht
   *[other] { $count } berichten
}
core-raid-repeats-one-message = Herhaalt één bericht
core-raid-long-standing-active-member = Al lang actief lid
core-raid-varied-conversation-history = Gevarieerde gespreksgeschiedenis

## Communities: permissions, roles, channels, invites and moderation.

core-community-svg-supported-community-icons = SVG wordt niet ondersteund voor communityiconen of -banners
core-community-relay-stopped-answering = De relay antwoordt niet meer
core-community-still-connecting-wait-moment = { $network } is nog aan het verbinden. Wacht even en probeer het opnieuw.
core-community-none-community-relays-reachable = Geen van de relays van deze community is bereikbaar via { $network }.
core-community-no-relay-accepted-event = Geen enkele relay heeft het event geaccepteerd
core-community-no-relay-accepted-the-event-within = Geen enkele relay heeft het event binnen { $seconds }s geaccepteerd
core-community-only-community-staff-hold = Alleen het team van de community heeft de schrijfsleutel van deze community; vraag een beheerder om je promotie opnieuw te sturen
core-community-already-invite-link-labeled = Je hebt al een uitnodigingslink met het label “{ $label }”. Kies een ander label.
core-community-needs-permission = { $action } vereist de machtiging { $permission }
core-community-category-needs-name = Een categorie heeft een naam nodig
core-community-holds-most-categories = Een community kan maximaal { $max } categorieën hebben
core-community-no-room-another-category = Geen ruimte voor nog een categorie
core-community-no-room-between-those = Geen ruimte tussen die categorieën
core-community-no-room-between-those-channels = Geen ruimte tussen die kanalen
core-community-category-sets-own-permissions = Deze categorie stelt eigen machtigingen in, dus een kanaal erin vereist Rollen beheren om ze te wijzigen
core-community-duplicate-private-channel-read = Je kunt geen privékanaal dupliceren dat je niet kunt lezen
core-community-channel-permissions-set-above = Dit kanaal heeft machtigingen die boven je rollen zijn ingesteld, dus alleen iemand boven jou kan het dupliceren
core-community-channel-made-but-not = Het kanaal is gemaakt, maar niet alles is erheen gekopieerd: { $error }
core-community-no-room-order-these = Geen ruimte om deze te ordenen
core-community-making-channel-private-needs = Een kanaal privé maken vereist dat de community de nieuwe rollen gebruikt
core-community-only-edit-private-channel = Je kunt alleen een privékanaal bewerken dat je kunt lezen
core-community-channel-public-every-member = Het kanaal is openbaar: elk lid kan het al lezen
core-community-channel-is-public-every-member-already = Het kanaal is openbaar — elk lid kan het al lezen
core-community-not-authorized-manage-channel = Niet bevoegd om de toegang tot dit kanaal te beheren
core-community-channel-no-permission-less = Het kanaal heeft geen toegangsrol zonder machtigingen om toe te kennen
core-community-channel-public-there-no = Het kanaal is openbaar — er is geen toegang om in te trekken
core-community-owner-supreme-cannot-removed = De eigenaar staat boven alles en kan niet worden verwijderd
core-community-channel-access-role-not = De toegangsrol van dit kanaal is nog niet verwerkt — probeer opnieuw zodra de controlelaag hem aanlevert
core-community-we-hold-no-key = We hebben geen sleutel voor dit kanaal, dus we kunnen hem niet roteren
core-community-roster-read-whole-no = De ledenlijst kon niet volledig worden gelezen, dus er is nog geen kanaal geroteerd
core-community-the-roster-couldn-t-be-read = De ledenlijst kon niet volledig worden gelezen, dus er is nog geen kanaal geroteerd; opnieuw proberen bij de volgende synchronisatie
core-community-too-many-invite-links = Te veel uitnodigingslinks om te synchroniseren: trek er eerst enkele in of laat ze verlopen
core-community-private-channel-key-not = De sleutel van dit privékanaal is nog niet aangekomen
core-community-copy-invite-list-read = Een kopie van je uitnodigingslijst kon niet worden gelezen, dus hij wordt niet overschreven: { $error }
core-community-channel-pins-sealed-under = De vastgezette berichten van dit kanaal zijn verzegeld met een sleutel die je niet hebt; vastzetten zou ze wissen
core-community-channel-already-holds-pins = Dit kanaal heeft al { $max } vastgezette berichten; maak eerst een bericht los
core-community-message-not-found-device = Bericht niet gevonden in de geschiedenis van dit apparaat
core-community-message-wrap-no-longer = De verpakking van het bericht wordt niet meer aangeboden door de relays van deze community
core-community-message-from-key-epoch = Dat bericht komt uit een sleutel-epoch die dit apparaat niet meer heeft
core-community-message-seal-form-cannot = De zegelvorm van dit bericht kan niet worden vastgezet
core-community-message-proof-did-not = Het bewijs van dit bericht kon niet worden geverifieerd
core-community-message-from-root-epoch = Dat bericht komt uit een root-epoch die dit apparaat niet meer heeft
core-community-no-invite-list-found = Geen uitnodigingslijst gevonden om uit in te trekken
core-community-control-plane-read-whole = De controlelaag kon niet volledig worden gelezen
core-community-invite-expired = Deze uitnodiging is verlopen
core-community-invite-link-been-revoked = Deze uitnodigingslink is ingetrokken
core-community-invite-bundle-not-found = Uitnodigingsbundel niet gevonden op relays
core-community-timed-out-here-until = Je hebt hier een time-out tot { $time }
core-community-not-authorized-kick-member = Niet bevoegd om dit lid uit de community te zetten
core-community-only-time-out-members = Je kunt alleen een time-out geven aan leden onder je, met de machtiging Leden een time-out geven
core-community-nickname-hold-line-breaks = Een bijnaam mag geen regeleinden of stuurtekens bevatten
core-community-nickname-most-characters = Een bijnaam mag maximaal { $max } tekens bevatten
core-community-change-nickname-here = Je kunt je bijnaam hier niet wijzigen
core-community-only-change-nicknames-members = Je kunt alleen de bijnamen wijzigen van leden onder je, met de machtiging Bijnamen beheren
core-community-do-not-outrank-member = Je staat niet boven dit lid
core-community-rescuing-stranded-members-requires = Gestrande leden redden vereist roteerbevoegdheid (eigenaar of BAN)
core-community-rescue-requires-split-community = Redden vereist een gesplitste community (geen controlesleutel aanwezig)
core-community-dissolved-accepts-no-new = Deze community is opgeheven — er zijn geen nieuwe moderatieacties meer mogelijk
core-community-hide-message-channel = Je kunt dat bericht in dit kanaal niet verbergen
core-community-only-owner-dissolve-community = Alleen de eigenaar kan een community opheffen
core-community-been-dissolved-cannot-founded = Deze community is opgeheven; ze kan niet opnieuw worden gesticht
core-community-founding-requires-ban-permission = Opnieuw stichten vereist de machtiging Leden bannen en dat je boven elk verwijderd lid staat
core-community-control-plane-too-deep = De controlelaag van de community is nu te diep om volledig te lezen; opnieuw stichten is gestopt zodat geen lid achterblijft.
core-community-do-member = Dat kun je dit lid niet aandoen
core-community-move-them-voice-channel = Verplaats ze naar een spraakkanaal
core-community-banned-from-community = Je bent gebannen uit deze community
core-community-fragment-would-not-open = Een fragment ging niet open en het is mogelijk de nieuwste kopie — schrijven geweigerd
core-community-no-relay-we-write = Geen enkele relay waarnaar we schrijven beantwoordde de leesvraag
core-community-hold-fragments-refusing-rewrite = Ik heb { $count } van { $total } fragmenten — herschrijven geweigerd van een set die we niet volledig hebben gelezen
core-community-tombstone-published-but-relays = De grafsteen is gepubliceerd maar staat niet op de relays
core-community-admin-rights-synced-device = Je beheerdersmachtigingen zijn nog niet gesynchroniseerd op dit apparaat — heropen de community en probeer opnieuw
core-community-founded-mid-action-epoch = De community is tijdens de actie opnieuw gesticht (epoch { $old } -> { $new }); probeer opnieuw
core-community-hold-community-staff-write = Je hebt de schrijfsleutel van het team van deze community niet, dus je kunt nog niemand tot het team promoveren
core-community-held-staff-write-key = De opgeslagen schrijfsleutel van het team van deze community is beschadigd; synchroniseer opnieuw voordat je promoveert
core-community-only-community-owner-grant = Alleen de eigenaar van de community kan @admin toekennen
core-community-only-community-owner-revoke = Alleen de eigenaar van de community kan @admin intrekken
core-community-managing-roles-needs-manage = Rollen beheren vereist de machtiging Rollen beheren
core-community-role-current-state-could = De huidige status van deze rol kon niet worden opgehaald; probeer opnieuw zodra relays de controlelaag aanleveren
core-community-holds-most-roles = Een community kan maximaal { $max } rollen hebben
core-community-there-no-room-beneath = Er is geen ruimte onder je rol voor een nieuwe; orden eerst de rollen opnieuw
core-community-give-role-permissions-hold = Je kunt een rol geen machtigingen geven die je zelf niet hebt
core-community-only-edit-roles-beneath = Je kunt alleen rollen onder je eigen rol bewerken
core-community-role-channel-changed-once = Het kanaal van een rol kan na het aanmaken niet meer worden gewijzigd
core-community-move-permissions-hold = Je kunt "{ $role }" niet verplaatsen: de rol heeft machtigingen die je zelf niet hebt
core-community-still-uses-legacy-roster = Deze community gebruikt nog de oude ledenlijst
core-community-roles-read-try-again = De rollen van de community konden niet worden gelezen; probeer opnieuw
core-community-no-room-left-bottom = Geen ruimte meer onderaan; orden eerst de rollen opnieuw
core-community-only-move-roles-beneath = Je kunt alleen rollen onder je eigen rol verplaatsen, naar een plek onder je eigen rol
core-community-no-room-between-those-roles-move = Geen ruimte tussen die rollen; verplaats eerst een buurrol
core-community-moving-there-would-take = Als je "{ $role }" daarheen verplaatst, ontnem je de rol aan leden aan wie jij hem niet kunt geven
core-community-only-delete-roles-beneath = Je kunt alleen rollen onder je eigen rol verwijderen
core-community-give-everyone-permissions-hold = Je kunt iedereen geen machtigingen geven die je zelf niet hebt
core-community-only-channel-permissions-set = Alleen kanaalmachtigingen kunnen per kanaal worden ingesteld
core-community-no-such-channel-category = Zo'n kanaal of zo'n categorie bestaat niet
core-community-owner-holds-every-permission = De eigenaar heeft overal alle machtigingen
core-community-only-set-permissions-hold = Je kunt alleen machtigingen instellen die je zelf hebt, voor rollen en leden onder je
core-community-syncing-swaps-permissions-set = Synchroniseren wisselt machtigingen om die je niet kunt instellen; vraag iemand die dat wel kan
core-community-change-who-see-private = Je kunt niet wijzigen wie dit privékanaal kan zien: je hebt er zelf geen toegang toe.
core-community-device-hold-channel-key = Dit apparaat heeft de sleutel van dat kanaal niet
core-community-active-signer-account = De actieve ondertekenaar is niet dit account
core-community-roster-read-whole-no-key-delivered = De ledenlijst kon niet volledig worden gelezen; er is geen sleutel bezorgd
core-community-only-owner-moves-community = Alleen de eigenaar kan een community naar de nieuwe rollen verplaatsen
core-community-already-uses-new-roles = Deze community gebruikt de nieuwe rollen al
core-community-moves-new-roles-most = Een community kan met maximaal { $max } kanalen naar de nieuwe rollen worden verplaatst
core-community-too-many-roles-carry = Te veel rollen om over te nemen
core-community-the-control-plane-couldn-t-be = De controlelaag kon niet volledig worden gelezen; er is niets gewijzigd
core-community-member-holds-permissions-their = Dit lid heeft machtigingen die jij niet hebt, dus de beslissingen ervan kunnen niet worden bewaard; vraag iemand die ze wel heeft
core-community-member-decided-more-than = Dit lid heeft meer beslist dan één record kan bevatten; er is niets gewijzigd
core-community-member-earlier-record-being = Het eerdere record van dit lid wordt niet aangeleverd; er is niets gewijzigd, probeer het zo opnieuw
core-community-only-owner-sets-owner = Alleen de eigenaar stelt de rollen van de eigenaar in
core-community-owner-holds-roles-only = De eigenaar heeft alleen rollen in de nieuwe rollen
core-community-only-change-roles-members = Je kunt alleen de rollen van leden onder je wijzigen
core-community-grant-beneath-own-role = Je kunt "{ $role }" niet toekennen: de rol staat niet onder je eigen rol
core-community-remove-beneath-own-role = Je kunt "{ $role }" niet verwijderen: de rol staat niet onder je eigen rol
core-community-member-holds-most-roles = Een lid kan maximaal { $max } rollen hebben
core-community-give-opens-access-someone = Je kunt { $what } niet geven: het geeft toegang tot { $channels } waar je zelf geen toegang toe hebt. Iemand met toegang moet dat doen, of krijg eerst toegang.
core-community-member-current-grant-could = De huidige toekenning van dit lid kon niet worden opgehaald; probeer opnieuw zodra relays de controlelaag aanleveren
core-community-editing-banlist-needs-ban = De banlijst bewerken vereist de machtiging Leden bannen
core-community-you-do-not-outrank-a-member = Je staat niet boven een lid op wie deze ban gericht is
core-community-private-channel-details-sealed = De gegevens van dit privékanaal zijn verzegeld met een sleutel die dit apparaat mist
core-community-history-read-full-try = De geschiedenis van deze community kon niet volledig worden gelezen; probeer het zo opnieuw

## Moving a community to new relays, step by step.

core-move-relay-address = { $address } is geen relayadres
core-move-community-needs-least-one = Een community heeft minstens één relay nodig
core-move-community-lists-most-relays = Een community kan maximaal { $max } relays vermelden
core-move-answer = { $relay } antwoordde niet
core-move-account-changed-during-move = Het account is tijdens de verhuizing veranderd
core-move-accept-which-concord-community = { $relay } accepteert { $what } niet, wat een Concord-community nodig heeft, dus er is niets gewijzigd. Antwoord: { $error }
core-move-rate-limiting-check-relay = De controle werd beperkt, en een relay die onder druk accepteert wat hij daarna laat vallen, zou berichten van deze community kwijtraken als het druk is.
core-move-said-saved-test-but = { $relay } meldde een test-{ $what } op te hebben geslagen maar levert hem niet terug, dus er is niets gewijzigd.{ $load }
core-move-only-reached-over-device = { $relay } is alleen bereikbaar via { $kind }, en dit apparaat gebruikt { $kind } nu niet, dus de controle kon niet worden uitgevoerd en er is niets gewijzigd.
core-move-checking = { $relay } controleren
core-move-checking-relays = { $count ->
    [one] { $count } relay controleren
   *[other] { $count } relays controleren
}
core-move-copying-message-history-far = Berichtgeschiedenis kopiëren (tot nu toe { $count })
core-move-refused-some-message-history = { $relay } weigerde een deel van de berichtgeschiedenis ({ $error })
core-move-catching-up-anything-posted = Intussen geplaatste berichten bijwerken
core-move-channel-histories-read-whole = { $count ->
    [one] { $count } kanaalgeschiedenis
   *[other] { $count } kanaalgeschiedenissen
} kon niet volledig van de oude relays worden gelezen, dus sommige oude berichten ontbreken mogelijk op de nieuwe
core-move-reading-community-from-relays = De community lezen van haar relays
core-move-none-relays-could-read = Geen van haar relays kon worden gelezen
core-move-read-end = { $relay } kon niet tot het einde worden gelezen
core-move-read-whole = Het kon niet volledig worden gelezen
core-move-community-rules-read-full = De regels van deze community konden niet volledig worden gelezen ({ $error }), dus er is niets gewijzigd.
core-move-parts-community-history-read = { $count ->
    [one] { $count } deel
   *[other] { $count } delen
} van de geschiedenis van de community kon niet volledig van de oude relays worden gelezen
core-move-copying-community-structure = De structuur van de community kopiëren
core-move-accept-all-community-events = { $relay } accepteerde niet alle events van de community, dus er is niets gewijzigd. Antwoord: { $error }
core-move-confirming-holds = Bevestigen dat { $relay } alles heeft
core-move-accepted-community-events-but = { $relay } accepteerde de events van de community maar levert ze niet allemaal terug, dus er is niets gewijzigd.
core-move-announcing-move = De verhuizing aankondigen
core-move-community-no-longer-held = Deze community wordt niet meer bewaard
core-move-community-relays-changed-while = De relays van de community zijn veranderd tijdens deze verhuizing, dus er is niets aangekondigd; probeer opnieuw
core-move-none-current-relays-took = Geen van de huidige relays nam de aankondiging aan, dus leden konden de verhuizing niet te weten komen en er is niets gewijzigd ({ $error })
core-move-take-announcement = { $relay } nam de aankondiging niet aan ({ $error })
core-move-updating-community-list = Je communitylijst bijwerken

## Posting in a community channel.

core-channel-join-calls-channel = Je kunt niet deelnemen aan gesprekken in dit kanaal
core-channel-only-channel-writers-post = Alleen schrijvers van dit kanaal kunnen hier posten

## Unlocking and encrypting your data.

core-crypto-account-changed-before-write = Het account is veranderd vóór dit schrijven; de sleutel is niet meer ontgrendeld
core-crypto-decryption-failed-wrong-key = Ontsleutelen mislukt (verkeerde sleutel of beschadigde gegevens)
core-crypto-account-key-derivation-from = De sleutelafleiding van dit account komt van een nieuwere Vector; werk bij om te ontgrendelen
core-crypto-account-key-derivation-record = Het sleutelafleidingsrecord van dit account is beschadigd
core-crypto-account-encryption-changed-while = De versleuteling van dit account is veranderd tijdens het ontgrendelen; voer je pincode opnieuw in
core-crypto-incorrect-password = Onjuist wachtwoord
core-crypto-encryption-failed = Versleutelen mislukt: { $error }
core-crypto-file-too-large-encrypt = Bestand te groot om als één bijlage te versleutelen (meer dan 64 GiB)
core-crypto-refusing-download-name-outside = Een downloadnaam buiten de downloadmap wordt geweigerd
core-crypto-file-changed-while-being = Het bestand is gewijzigd tijdens het verzenden. Voeg het opnieuw toe om het te versturen.

## Deleting messages.

core-delete-account-changed-before-deletion = Het account is veranderd voordat het verwijderen werd ondertekend

## Emoji packs.

core-emoji-pack-not-found-any = Pakket niet gevonden op een relay
core-emoji-equip-most-packs-remove = Je kunt maximaal { $max } pakketten gebruiken. Verwijder er een om een ander toe te voegen.
core-emoji-pack-hold-most-emojis = Een pakket kan maximaal { $max } emoji bevatten.
core-emoji-cannot-delete-pack-own = Je kunt geen pakket verwijderen dat niet van jou is
core-emoji-account-swapped-during-reorder = Account gewisseld tijdens het herschikken — afgebroken

## Sending messages and files.

core-send-too-large-send-once = Te groot om te versturen: { $size } na versleuteling, relays accepteren maximaal 64 KB
core-send-read-file = Kon het bestand niet lezen: { $error }
core-send-upload-failed = Upload mislukt:
core-send-upload-failed-error = Upload mislukt: { $error }
core-send-no-relay-accepted-message = Geen enkele relay heeft het bericht geaccepteerd.
core-send-failed-send-dm-after = Privébericht versturen mislukt na { $max } pogingen (geen enkele relay accepteerde de gift-wrap)
core-send-invalid-npub = Ongeldige npub: { $error }

## I2P: the router, its SAM bridge and outproxies.

core-i2p-service-port-i2p-sam = De service op poort { $port } is geen I2P SAM-bridge.
core-i2p-sam-port = SAM { $version } op poort { $port }
core-i2p-not-answering = Antwoordt niet
core-i2p-building = Bezig met bouwen… { $seconds }s
core-i2p-off-i2p-only = Uit (alleen I2P)
core-i2p-no-outproxy-answering = Geen outproxy die antwoordt
core-i2p-through = Via { $name }
core-i2p-not-used-yet = Nog niet gebruikt
core-i2p-reach-i2p-router-127 = Kan je I2P-router niet bereiken op 127.0.0.1:{ $port }.
core-i2p-router-open-session = Je router kon geen sessie openen: { $error }
core-i2p-lost-i2p-session-reconnecting = De I2P-sessie is verloren. Opnieuw verbinden.
core-i2p-refused-port = Poort { $port } geweigerd ({ $code })
core-i2p-busy = Bezet ({ $code })
core-i2p-router-closed-session = De router heeft de sessie gesloten
core-i2p-router-closed-connection = De router heeft de verbinding gesloten
core-i2p-no-router-answered-port = Geen router antwoordde op poort { $port }
core-i2p-found-router-sam = Router gevonden. SAM { $version }.
core-i2p-no-router-answered-on-this-port = Geen router antwoordde op deze poort.
core-i2p-port-sam-bridge = Deze poort is geen SAM-bridge.
core-i2p-router-asks-sam-username = Je router vraagt om een SAM-gebruikersnaam en -wachtwoord.
core-i2p-router-turned-down-sam = Je router heeft de SAM-gebruikersnaam of het wachtwoord afgewezen.
core-i2p-router-sam-too-old = De SAM van je router is te oud. Vector heeft 3.2 of nieuwer nodig.
core-i2p-router-speaks-sam-vector = Je router spreekt SAM { $version }. Vector heeft 3.2 of nieuwer nodig.
core-i2p-looking = Zoeken…
core-i2p-tunnels = Tunnels
core-i2p-ready = Klaar
core-i2p-waiting = Wachten…

## Preparing an image to send.

core-image-svg-images-supported-use = SVG-afbeeldingen worden niet ondersteund; gebruik PNG, JPEG, GIF of WebP
core-image-not-image-vector-read = Geen afbeelding die Vector kan lezen (PNG, JPEG, GIF of WebP)
core-image-read-strip-metadata = Deze { $format } kon niet worden gelezen om de metagegevens te verwijderen
core-image-x-too-many-pixels = Deze afbeelding is { $width }x{ $height }: te veel pixels om opnieuw te coderen
core-image-brought-under-kb = Deze afbeelding kan niet onder { $size } KB worden gebracht
core-image-gif-declares-x-canvas = Deze GIF geeft een canvas van { $width }x{ $height } aan; maximaal 4096x4096

## Finding where to deliver a direct message.

core-inbox-i2p-only-their-inbox = Alleen I2P staat aan, dus hun inbox-relays zijn uit.
core-inbox-their-inbox-relays-only = Hun inbox-relays zijn alleen bereikbaar via { $network }.
core-inbox-none-their-inbox-relays = Geen van hun inbox-relays is bereikbaar op dit netwerk.
core-inbox-i2p-only-vector-find = Alleen I2P staat aan, dus Vector kan hun inbox-relays niet vinden.
core-inbox-vector-find-their-inbox = Vector kan hun inbox-relays niet vinden op dit netwerk.

## Communities, files and messages.

core-app-dms-no-per-message = Privéberichten hebben geen vervaltijd per bericht
core-app-only-own-author-withdraw = Alleen de eigen auteur kan een reactie intrekken
core-app-empty-image-file = Leeg afbeeldingsbestand
core-app-no-blossom-servers-configured = Geen Blossom-servers ingesteld
core-app-not-vector-invite-link = Geen Vector-uitnodigingslink
core-app-community-been-dissolved-invite = Deze community is opgeheven — de uitnodiging is verwijderd
core-app-npub-hex-pubkey = { $bot } is geen npub of hex-pubkey
core-app-empty-file = Leeg bestand
core-app-community-been-dissolved = Deze community is opgeheven
core-app-reacted-message-not-found = Bericht waarop is gereageerd niet gevonden
core-app-message-not-found-already = Bericht niet gevonden (al verwijderd?)
core-app-no-such-channel-community = Zo'n kanaal bestaat niet in deze community
core-app-private-channel-no-key = Dit privékanaal heeft nog geen sleutel (wacht op nieuwe sleutel)
core-app-moderation-tools-require-concord = Moderatietools vereisen een Concord v2-community
core-app-policies-require-concord-v2 = Beleid vereist een Concord v2-community
core-app-policy-exceeds-maximum-document = Het beleid overschrijdt de maximale documentgrootte
core-app-none-relays-answered = Geen van je relays antwoordde
core-app-founding-requires-concord-v2 = Opnieuw stichten vereist een Concord v2-community
core-app-kicking-requires-concord-v2 = Uit de community zetten vereist een Concord v2-community
core-app-pins-only-available-concord = Vastzetten is alleen beschikbaar in Concord v2-communities
core-app-message-not-pinned = Dat bericht is niet vastgezet
core-app-pin-carries-no-attachment = Dit vastgezette bericht heeft geen bijlage
core-app-roles-need-concord-v2 = Rollen vereisen een Concord v2-community
core-app-new-roles-channel-access = Bij de nieuwe rollen wordt de kanaaltoegang op het kanaal ingesteld
core-app-needs-concord-v2-community = Dit vereist een Concord v2-community
core-app-rescuing-requires-concord-v2 = Redden vereist een Concord v2-community
core-app-community-image-url-refused = De URL van de communityafbeelding is geweigerd: { $error }
core-app-community-image-too-large = Community-afbeelding te groot
core-app-community-image-failed-integrity = De communityafbeelding is niet door de integriteitscontrole gekomen
core-app-relay-address = { $relay } is geen relayadres
core-app-voice-relay-https-address = { $relay }: een spraakrelay is een https://-adres
core-app-most-voice-relays = Maximaal { $max } spraakrelays
core-app-join-leave-messages-go = Berichten over toetreden en vertrekken gaan naar een chatkanaal
core-app-new-members-start-public = Nieuwe leden beginnen in een openbaar tekst- of forumkanaal
core-app-send-uncompressed-share = { $error }; verstuur het ongecomprimeerd om het te delen zoals het is
core-app-invalid-nsec = Ongeldige nsec: { $error }

## Files kept on this device.

core-media-file-changed-while-being = Het bestand is gewijzigd tijdens het binnenhalen
core-media-keep-file = Kon het bestand niet bewaren: { $error }

## Web addresses Vector refuses to visit.

core-net-only-http-urls-allowed = Alleen HTTP(S)-URL's zijn toegestaan
core-net-private-internal-ip-addresses = Privé-/interne IP-adressen zijn niet toegestaan
core-net-local-hostnames-not-allowed = Lokale hostnamen zijn niet toegestaan
core-net-vector-open-local-proxy = Vector kon zijn lokale proxy niet openen.
core-net-network-changed = Het netwerk is veranderd.

## Previews of Nostr posts in a message.

core-embed-not-post-article-video = Geen verwijzing naar een bericht, artikel of video
core-embed-not-found-any-relay = Niet gevonden op een relay
core-embed-repost-say-what-reposted = Deze repost vermeldt niet wat is gereposted
core-embed-reposted-post-wasn-found = Het gereposte bericht is niet gevonden
core-embed-unsupported-nostr-event-kind = Niet-ondersteund Nostr-event (kind { $kind })

## Notifications when a message preview is hidden.

core-notify-sent-message = Heeft een bericht gestuurd
core-notify-sent-you-a-message = Heeft je een bericht gestuurd
core-notify-new-message = Nieuw bericht
core-notify-received-message = Je hebt een bericht ontvangen

## Pinned chats.

core-pins-pin-up-chats-unpin = Je kunt maximaal { $max } chats vastzetten — maak er eerst een los
core-pins-chat-not-pinned = Die chat is niet vastgezet

## Your profile.

core-profile-relays-one-vector-read = Je profiel op de relays is niet in een formaat dat Vector kan lezen, dus het is ongewijzigd gelaten
core-profile-find-profile-relays = Kon je profiel niet vinden op je relays
core-profile-read-profile-from-relays = Kon je profiel niet lezen van je relays

## The community rail and its folders.

core-rail-arranged-newer-version-vector = Deze balk is ingedeeld door een nieuwere versie van Vector
core-rail-holds-most-folders = Een balk kan maximaal { $max } mappen bevatten
core-rail-no-such-folder = Zo'n map bestaat niet
core-rail-no-such-row = Zo'n rij bestaat niet
core-rail-no-such-community = Zo'n community bestaat niet

## Downloading files.

core-download-file-exceeds-maximum-download = Het bestand overschrijdt de maximale downloadgrootte
core-download-cancelled = Download geannuleerd
core-download-failed-prepare-download = Voorbereiden van de download mislukt
core-download-failed-save-download = Opslaan van de download mislukt

## Disappearing messages.

core-expiry-message-already-expired = Dat bericht is al verlopen

## Remote signers.

core-signer-network-changed-try-again = Het netwerk is veranderd. Probeer het opnieuw.
core-signer-connected-yet = Je ondertekenaar is nog niet verbonden.
core-signer-invalid-bunker-url = Ongeldige bunker-URL: { $error }

## Start menu pins.

core-start-pinned = Dat kan niet worden vastgezet
core-start-pins-were-arranged-newer = Je vastgezette items zijn ingedeeld door een nieuwere Vector; werk bij om ze te wijzigen
core-start-holds-up-pins = Start bevat maximaal { $max } vastgezette items

## Settings synced between your devices.

core-sync-archive-full-chats = Het archief is vol ({ $max } chats)
core-sync-still-syncing-settings-try = Je instellingen worden nog gesynchroniseerd, probeer het zo opnieuw
core-sync-list-full-would-no = Deze lijst is vol: hij past niet meer in één event

## Tor: connecting, bridges and onion services.

core-tor-exit-timed-out-reaching = De Tor-exit kreeg een time-out bij het bereiken van deze server.
core-tor-timed-out-building-path = Tor kreeg een time-out bij het bouwen van een pad. Probeer het opnieuw.
core-tor-server-refused-connection-from = Deze server heeft de verbinding vanuit Tor geweigerd.
core-tor-no-tor-exit-allows = Geen enkele Tor-exit staat deze poort toe.
core-tor-exit-find-server = De Tor-exit kon deze server niet vinden.
core-tor-exit-reach-server = De Tor-exit kon deze server niet bereiken.
core-tor-server-closed-connection = Deze server heeft de verbinding gesloten.
core-tor-relays-busy-try-again = Tor-relays zijn druk bezet. Probeer het opnieuw.
core-tor-onion-service-found = Deze onion-service kan niet worden gevonden.
core-tor-onion-service-online-right = Deze onion-service is nu niet online.
core-tor-reach-onion-service = Kon deze onion-service niet bereiken.
core-tor-onion-service-answered-incorrectly = Deze onion-service antwoordde onjuist.
core-tor-onion-service-needs-key = Deze onion-service heeft een sleutel nodig die Vector niet heeft.
core-tor-onion-address-valid = Dat onion-adres is niet geldig.
core-tor-reach-server = Tor kon deze server niet bereiken.
core-tor-needs-data-directories = Tor heeft zijn gegevensmappen nodig.
core-tor-timed-out-after = Tor kreeg een time-out na { $seconds }s.
core-tor-closed-connection = Tor heeft de verbinding gesloten.
core-tor-program-port-tor = Het programma op deze poort is geen Tor.
core-tor-refused-vector-connection = Tor heeft de verbinding van Vector geweigerd.
core-tor-answered-incorrectly = Tor antwoordde onjuist.
core-tor-exit-policy-refused-connection = Het exitbeleid van Tor heeft deze verbinding geweigerd.
core-tor-exit-reach-server-network = De Tor-exit kon het netwerk van deze server niet bereiken.
core-tor-onion-service-descriptor-invalid = De descriptor van deze onion-service is ongeldig.
core-tor-waiting-tor-port-open = Wachten op Tor op poort { $port }. Open Tor Browser of start tor.
core-tor-waiting-tor-open-tor = Wachten op Tor. Open Tor Browser of start tor.
core-tor-vector-built-without-tor = Vector is gebouwd zonder de `tor`-feature.
core-tor-install-via-brew-install = Installeer via `brew install obfs4proxy`.
core-tor-install-via-apt-install = Installeer via `apt install obfs4proxy` (of de pakketbeheerder van je distro).
core-tor-download-obfs4proxy-exe-from = Download `obfs4proxy.exe` van torproject.org en voeg het toe aan PATH.
core-tor-obfs4-supported-android-yet = Obfs4 wordt nog niet ondersteund op Android.
core-tor-install-obfs4proxy-platform-add = Installeer `obfs4proxy` voor je platform en voeg het toe aan PATH.
core-tor-obfs4-bridges-configured-but = Obfs4-bridges zijn ingesteld maar `obfs4proxy` (of `lyrebird`) is niet gevonden. { $hint }
core-tor-not-running = Tor draait niet

## Moving your account to another device.

core-transfer-code-look-right-number = Die code ziet er niet goed uit. Het is een getal en drie woorden, zoals 7-orbit-lemon-stage.
core-transfer-one-code-words-check = "{ $word }" is geen van de codewoorden. Controleer de spelling.
core-transfer-account-no-key-device = Dit account heeft geen sleutel op dit apparaat om te verplaatsen
core-transfer-newer-transfer-replaced-one = Een nieuwere overdracht heeft deze vervangen
core-transfer-no-transfer-running = Er loopt geen overdracht
core-transfer-codes-match-check-code = De codes kwamen niet overeen. Controleer de code en probeer het opnieuw.
core-transfer-another-device-tried-use = Een ander apparaat probeerde deze code te gebruiken, dus de overdracht is gestopt. Begin opnieuw met een nieuwe code.
core-transfer-both-devices-signed-new = Beide apparaten zijn ingelogd. Kies op het nieuwe apparaat op het inlogscherm Inloggen met een ander apparaat.
core-transfer-neither-device-signed-signed = Geen van beide apparaten is ingelogd. Open op je ingelogde apparaat Instellingen en kies Inloggen op een ander apparaat.
core-transfer-other-device-running-different = Het andere apparaat draait een andere versie van Vector. Werk beide bij en probeer het opnieuw.
core-transfer-declined-other-device = De overdracht is geweigerd op je andere apparaat.
core-transfer-account-arrive-intact-nothing = Het account is niet intact aangekomen, dus er is niets opgeslagen. Probeer het opnieuw.
core-transfer-number-entered-wrong-too = Het getal is te vaak verkeerd ingevoerd. Begin opnieuw.
core-transfer-something-went-wrong-between = Er ging iets mis tussen de apparaten. Probeer het opnieuw.
core-transfer-both-devices-same-side = Beide apparaten staan aan dezelfde kant van de overdracht. Het ene moet ingelogd zijn en het andere nieuw.
core-transfer-the-number-was-entered-wrong-too = Het getal is te vaak verkeerd ingevoerd op je andere apparaat. Begin opnieuw.
core-transfer-other-device-stopped-waiting = Je andere apparaat wacht niet meer. Begin opnieuw.
core-transfer-cancelled-other-device = De overdracht is geannuleerd op je andere apparaat.
core-transfer-lost-connection-relays-check = De verbinding met de relays is verbroken. Controleer je verbinding en of de klok van het apparaat klopt.
core-transfer-nothing-happened-while-transfer = Er gebeurde een tijd niets, dus de overdracht is gestopt. Begin opnieuw wanneer je klaar bent.
core-transfer-code-expired-start-again = De code is verlopen. Begin opnieuw voor een nieuwe.
core-transfer-reach-relays-check-connection = Kon de relays niet bereiken. Controleer je verbinding en probeer het opnieuw.

## How Vector connects: networks, addresses and their status.

core-network-valid-server-address = Dat is geen geldig serveradres.
core-network-enter-b32-i2p-address = Voer een .b32.i2p-adres in.
core-network-enter-onion-address = Voer een .onion-adres in.
core-network-addresses-supported-yet = { $kind }-adressen worden nog niet ondersteund.
core-network-already-running = Er draait al een netwerk.
core-network-add-up-8-outproxies = Je kunt maximaal 8 outproxy's toevoegen.
core-network-enter-name-up-32 = Voer een naam van maximaal 32 tekens in.
core-network-enter-b32-i2p-i2p = Voer een .b32.i2p- of .i2p-adres in.
core-network-outproxy-already-list = Deze outproxy staat al in de lijst.
core-network-keep-one-outproxy-turn = Laat één outproxy aan staan, of zet Alleen I2P aan.
core-network-save-applies-until-vector = Kon dit niet opslaan. Het geldt tot Vector opnieuw start.
core-network-i2p-address = I2P-adres
core-network-vector-still-connecting = Vector is nog aan het verbinden.
core-network-still-connecting = { $network } is nog aan het verbinden.
core-network-cant-reach-tor = Kan Tor niet bereiken op 127.0.0.1:{ $port }.
core-network-i2p-name-router-address = Deze I2P-naam staat niet in het adresboek van je router. Gebruik het .b32.i2p-adres.
core-network-i2p-address-online-right = Dit I2P-adres is nu niet online.
core-network-outproxy-reach-server = De outproxy { $name } kon deze server niet bereiken.
core-network-no-outproxy-here-allows = Geen enkele outproxy hier staat poort { $port } toe.
core-network-timed-out = Time-out.
core-network-use-wss-ws-i2p = Gebruik wss://, of ws:// voor een .i2p- of .onion-adres.
core-network-relay-url-must-include = De relay-URL moet een host bevatten
core-network-server-only-reachable-over = Deze server is alleen bereikbaar via { $network }.
core-network-vector-reach-addresses-yet = Vector kan { $network }-adressen nog niet bereiken.
core-network-i2p-only-server-off = Alleen I2P staat aan, dus deze server is uit.
core-network-i2p-reach-bare-ip = I2P kan een kaal IP-adres niet bereiken.
core-network-local-addresses-reachable-over = Lokale adressen zijn niet bereikbaar via I2P.
core-network-blocked = Geblokkeerd: { $detail }
core-network-inside = Binnen { $network }
core-network-through = Via zijn { $address }
core-network-through-tor = Via Tor
core-network-through-outproxy = Via de outproxy { $name }
core-network-through-an-outproxy = Via een outproxy
core-network-build-include = Deze versie bevat { $network } niet.
core-network-look-up-i2p-only = Kan het niet opzoeken in de modus Alleen I2P.
core-network-relay-list = Deze relay vermeldt geen { $noun }.
core-network-relay-lists = Deze relay vermeldt een { $noun }.
core-network-checked-serves = Gecontroleerd. Hij serveert { $host }.
core-network-address-serve-vector-use = Dit adres serveert { $host } niet. Vector gebruikt het niet.
core-network-connect-check-address = Maak verbinding met { $network } om dit adres te controleren.
core-network-server-no-yet = Deze server heeft nog geen { $address }.
core-network-cancelled = Geannuleerd.

## Chat wallpapers.

core-wallpaper-image-too-large-mb = De afbeelding is te groot ({ $size } MB). Achtergronden zijn maximaal { $max } MB.
core-wallpaper-wallpapers-must-image-files = Achtergronden moeten afbeeldingsbestanden zijn.
core-wallpaper-svg-too-complex-use = Die SVG is te complex om als achtergrond te gebruiken.
core-wallpaper-no-wallpaper-preview-publish = Geen achtergrondvoorbeeld om te publiceren. Kies eerst een afbeelding.
core-wallpaper-upload-failed = Uploaden van achtergrond mislukt: { $error }
core-wallpaper-send-wallpaper-check-relays = Kon de achtergrond niet versturen. Controleer of de relays die jij en je contact delen bereikbaar zijn en probeer het opnieuw. ({ $error })
core-wallpaper-download-failed = Downloaden van achtergrond mislukt: { $error }
core-wallpaper-remove-wallpaper-check-relays = Kon de achtergrond niet verwijderen. Controleer of de relays die jij en je contact delen bereikbaar zijn en probeer het opnieuw. ({ $error })

## What a Mini App may ask for.

core-permission-read-clipboard = Klembord lezen
core-permission-write-clipboard = Klembord schrijven
core-permission-autoplay-media = Media automatisch afspelen
core-permission-screen-capture = Schermopname
core-permission-midi-devices = MIDI-apparaten
core-permission-keep-screen = Scherm aan houden
core-permission-speaker-selection = Luidsprekerkeuze
core-permission-light-sensor = Lichtsensor
core-permission-access-microphone-voice-chat = Toegang tot je microfoon voor spraakchat of opnemen
core-permission-access-camera-video-calls = Toegang tot je camera voor videogesprekken of foto's
core-permission-access-device-location = Toegang tot de locatie van je apparaat
core-permission-read-text-from-clipboard = Tekst van je klembord lezen
core-permission-copy-text-clipboard = Tekst naar je klembord kopiëren
core-permission-enter-fullscreen-mode = Naar volledig scherm gaan
core-permission-automatically-play-audio-video = Audio en video automatisch afspelen
core-permission-capture-screen-window = Je scherm of venster vastleggen
core-permission-connect-midi-instruments-controllers = Verbinden met MIDI-instrumenten en -controllers
core-permission-play-video-floating-window = Video afspelen in een zwevend venster
core-permission-prevent-screen-from-sleeping = Voorkomen dat je scherm in slaap valt
core-permission-choose-which-speaker-use = Kiezen welke luidspreker voor audio wordt gebruikt
core-permission-detect-device-acceleration-movement = Versnelling en beweging van het apparaat detecteren
core-permission-detect-device-rotation-orientation = Rotatie en oriëntatie van het apparaat detecteren
core-permission-access-compass-magnetic-field = Toegang tot kompas- en magneetveldgegevens
core-permission-detect-ambient-light-levels = Omgevingslicht detecteren
core-permission-connect-bluetooth-devices = Verbinden met Bluetooth-apparaten
core-permission-camera = Camera
core-permission-location = Locatie
core-permission-fullscreen = Volledig scherm
core-permission-accelerometer = Versnellingsmeter
core-permission-gyroscope = Gyroscoop
core-permission-magnetometer = Magnetometer
core-permission-bluetooth = Bluetooth

## Mini Apps.

core-miniapp-listing-keeps-app-id = Een vermelding behoudt zijn App-ID
core-miniapp-only-publisher-edit-listing = Alleen de uitgever kan deze vermelding bewerken
core-miniapp-realtime-unavailable = Realtime niet beschikbaar: { $error }
core-miniapp-not-community-channel = Geen community-kanaal
core-miniapp-invalid-mini-app = Ongeldige mini-app: { $error }
core-miniapp-invalid-manifest-too-large = Ongeldig manifest: te groot
core-miniapp-invalid-manifest = Ongeldig manifest: { $error }
core-search-prepare-failed = Zoekopdracht voorbereiden mislukt: { $error }
core-search-query-failed = Zoekopdracht uitvoeren mislukt: { $error }
