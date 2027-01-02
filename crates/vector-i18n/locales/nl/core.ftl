### nl: machine-drafted, awaiting review by native speakers.

## Uploading a file to a media server.

core-upload-stalled-accepted-nothing-bytes = Upload vastgelopen: { $server } heeft { $seconds } s lang niets aangenomen ({ $sent } van { $total } bytes verstuurd)
core-upload-stalled-received-all-bytes = Upload vastgelopen: { $server } heeft alle { $total } bytes ontvangen, maar gaf na { $seconds } s nog geen antwoord
core-upload-request-failed = Uploaden mislukt: { $error }
core-upload-no-upload-attempts-were = Er is niet geprobeerd te uploaden
core-upload-accepted-upload-but-blob = { $server } heeft de upload geaccepteerd, maar het bestand is niet op te halen
core-upload-no-media-server-configured = Er is geen mediaserver ingesteld.
core-upload-accept-files = { $host } accepteert geen { $kind }-bestanden.
core-upload-refused-files-before = { $host } heeft eerder bestanden van { $size } geweigerd.
core-upload-today-upload-allowance-used = Je uploadlimiet van { $limit } op { $host } is op voor vandaag (tot nu toe { $used } geüpload). Om middernacht UTC begin je weer op nul.
core-upload-today-s-upload-allowance-on-is = Je uploadlimiet op { $host } is op voor vandaag. Om middernacht UTC begin je weer op nul.
core-upload-storage-full-delete-some = Je opslag op { $host } is vol ({ $used } van { $limit }). Verwijder daar enkele bestanden of gebruik een andere server.
core-upload-storage-full = Je opslag op { $host } is vol.
core-upload-allows-files-up-account = Op { $host } mogen bestanden met jouw account maximaal { $limit } zijn.
core-upload-accept-file-large = { $host } accepteert zo'n groot bestand niet.
core-upload-accept-kind-file = { $host } accepteert dit soort bestand niet.
core-upload-only-takes-uploads-from = { $host } accepteert alleen uploads van Vector-accounts die de server kent. { $detail }
core-upload-rate-limiting-try-again = Je stuurt te veel verzoeken naar { $host }. Probeer het over { $seconds } s opnieuw.
core-upload-is-rate-limiting-you-try-again = Je stuurt te veel verzoeken naar { $host }. Probeer het zo opnieuw.
core-upload-out-space = { $host } heeft geen ruimte meer.
core-upload-blocked-file = { $host } heeft dit bestand geblokkeerd.
core-upload-vector-checking-time-relays = Vector controleert de tijd bij je relays. Probeer het zo opnieuw.
core-upload-turn-decentralised-clock-settings = Zet ‘Gedecentraliseerde klok’ aan in de instellingen, of laat dit apparaat de tijd automatisch bijwerken.
core-upload-rejected-upload-signature-timestamp = { $host } accepteert de tijd bij je upload niet. Misschien staat de klok van dit apparaat verkeerd.
core-upload-rejected-upload-authorization = { $host } heeft geen toestemming gegeven voor de upload ({ $detail }).
core-upload-hit-internal-error = Er ging iets mis op { $host }.
core-upload-refused-vector-upload-signature = { $host } accepteert de handtekening van Vector voor deze upload niet ({ $detail }).
core-upload-having-trouble-http = { $host } heeft problemen (HTTP { $status }).
core-upload-request-failed-short = Uploaden mislukt
core-upload-cancelled = Upload geannuleerd
core-upload-stalled = Upload vastgelopen
core-upload-stopped-accepting-file-mid = { $host } is halverwege gestopt met ontvangen.
core-upload-could-not-reached = { $host } is niet bereikbaar.
core-upload-altered-file-instead-storing = { $host } heeft het bestand gewijzigd in plaats van het op te slaan.
core-upload-no-media-server-is-configured-add = Er is geen mediaserver ingesteld. Voeg er een toe via Instellingen → Netwerk.
core-upload-no-media-server-accepted = Geen enkele mediaserver heeft het bestand geaccepteerd:
core-upload-i2p-only-media-servers = ‘Alleen I2P’ staat aan, dus je mediaservers staan uit.
core-upload-take-uploads-from-account = { $host } accepteert geen uploads van dit account.
core-upload-allows-files-up = Op { $host } mogen bestanden maximaal { $bytes } zijn.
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
core-media-server-url-must-include-host = De URL moet een servernaam bevatten
core-media-server-invalid-url = Ongeldige URL: { $error }

## Reacting to a message.

core-reaction-message-reached-reaction-limit = Dit bericht kan geen nieuwe reacties meer krijgen
core-reaction-used-all-new-reactions = Je kunt geen nieuwe reacties meer aan dit bericht toevoegen

## One-to-one calls.

core-call-calls-not-available = Bellen is niet beschikbaar
core-call-voice-available-platform-yet = Bellen werkt nog niet op dit platform
core-call-not-available-platform = Niet beschikbaar op dit platform
core-call-not-valid-npub = Geen geldige npub
core-call-leave-voice-channel-first = Verlaat eerst het spraakkanaal
core-call-already-call = Je zit al in een gesprek
core-call-no-incoming-call-accept = Geen inkomend gesprek om op te nemen
core-call-no-call = Geen gesprek
core-call-they-cannot-receive-video = De ander kan geen video ontvangen
core-call-their-vector-cannot-play = De Vector-versie van de ander kan je video niet afspelen. Met een nieuwere versie lukt dat wel.
core-call-screen-recording-off-vector = Schermopname staat uit voor Vector in Systeeminstellingen

## Voice channels in a community.

core-voice-not-call = Niet in dit gesprek
core-voice-unavailable = Bellen kan nu niet: { $error }
core-voice-end-call-first = Beëindig eerst je gesprek
core-voice-channel = Dat is geen spraakkanaal
core-voice-channel-key-hasn-arrived = De sleutel van dit kanaal is er nog niet
core-voice-connect-channel = Je kunt geen verbinding maken met dit kanaal
core-voice-share-video-channel = Je kunt in dit kanaal geen video delen
core-voice-not-in-that-call = Niet in dat gesprek
core-voice-moderator-muted-call = Een moderator heeft je gedempt in dit gesprek
core-voice-moderator-deafened-call = Een moderator heeft je geluid uitgeschakeld in dit gesprek
core-voice-video-ready-call-yet = Video is nog niet klaar in dit gesprek
core-voice-they-share-video-here = De ander kan hier geen video delen
core-voice-no-such-channel = Dat kanaal bestaat niet

## Moderation policies a community can start from: names, descriptions, examples and settings.

core-preset-one-message = { $count ->
    [one] { $count } treffer
   *[other] { $count } treffers
} in één bericht
core-preset-window = { $count ->
    [one] { $count } treffer
   *[other] { $count } treffers
} binnen de periode
core-preset-trips = Grijpt in bij { $thresholds }.
core-preset-list-matched-whole-words = { $count ->
    [one] { $count } woord op de lijst. Alleen het hele woord telt, tenzij je het tussen * zet.
   *[other] { $count } woorden op de lijst. Alleen hele woorden tellen, tenzij je ze tussen * zet.
}
core-preset-link-domains = Linkdomeinen
core-preset-blocked-subdomains-included = { $count ->
    [one] { $count } domein geblokkeerd, inclusief subdomeinen.
   *[other] { $count } domeinen geblokkeerd, inclusief subdomeinen.
}
core-preset-same-message-repeated = Steeds hetzelfde bericht
core-preset-one-account-posting-same = Eén account dat steeds hetzelfde plaatst binnen { $minutes ->
    [one] { $minutes } minuut
   *[other] { $minutes } minuten
}. Hoofdletters, leestekens en cijfers tellen niet mee, dus ze aanpassen helpt niet.
core-preset-one-account-posting-the-same-thing = Eén account dat steeds hetzelfde plaatst. Hoofdletters, leestekens en cijfers tellen niet mee, dus ze aanpassen helpt niet.
core-preset-posting-too-fast = Te snel achter elkaar
core-preset-one-account-messages-counted = Aantal berichten van één account binnen { $seconds ->
    [one] { $seconds } seconde
   *[other] { $seconds } seconden
}, wat er ook in staat.
core-preset-mass-tagging = Massaal taggen
core-preset-how-many-distinct-people = Hoeveel VERSCHILLENDE mensen er in één bericht worden genoemd. Dezelfde persoon vaker taggen telt als één keer.
core-preset-many-accounts-one-line = Veel accounts, één tekst
core-preset-more-separate-accounts-posting = { $count } of meer accounts plaatsen tegelijk dezelfde tekst. Dat wijst op een raid.
core-preset-join-flood = Golf van nieuwe leden
core-preset-more-joins-within-minutes = { $count } of meer nieuwe leden binnen { $minutes ->
    [one] { $minutes } minuut
   *[other] { $minutes } minuten
}.
core-preset-new-account = Nieuw account
core-preset-joined-less-than-hours = Minder dan { $hours ->
    [one] { $hours } uur
   *[other] { $hours } uur
} lid.
core-preset-barely-posted = Heeft bijna niets geplaatst
core-preset-posted-most = Heeft hooguit { $count ->
    [one] { $count } bericht
   *[other] { $count } berichten
} geplaatst.
core-preset-someone-posts-word-from = Iemand plaatst een woord van je lijst.
core-preset-words-catch = Verboden woorden
core-preset-one-per-line-use = Eén per regel. Met *woord* vind je het ook binnen langere woorden.
core-preset-someone-posts-link-domain = Iemand plaatst een link naar een domein op je lijst.
core-preset-domains-block = Geblokkeerde domeinen
core-preset-one-per-line-matches = Eén per regel. Geldt voor het domein en alle subdomeinen.
core-preset-one-account-posting-same-thing-over-over = Eén account dat steeds hetzelfde plaatst binnen een half uur. Hoofdletters, leestekens en cijfers tellen niet mee, dus ze aanpassen helpt niet.
core-preset-one-message-naming-crowd = Eén bericht waarin een hele groep wordt genoemd. Alleen verschillende mensen tellen: twintig pings naar één persoon is vervelend, maar geen raid.
core-preset-one-account-posting-faster = Eén account dat sneller berichten plaatst dan iemand normaal kan typen, wat er ook in staat. Zo vind je ook spammers die hun tekst steeds net iets veranderen.
core-preset-over-how-many-seconds = Over hoeveel seconden
core-preset-span-counts-within-10 = De periode waarover wordt geteld. Met 10 vind je een korte uitbarsting, met 60 een aanhoudende stroom.
core-preset-separate-accounts-posting-same = Verschillende accounts plaatsen tegelijk dezelfde tekst. Dat wijst op een raid.
core-preset-vector-defaults = Standaard van Vector
core-preset-raid-detection-running-here = Raiddetectie die hier al aanstaat. Open om alle regels te lezen, of sla je eigen versie op.
core-preset-swarm-fresh-accounts-posting = Een zwerm nieuwe accounts plaatst dezelfde tekst
core-preset-built-anti-raid-policy = Ingebouwde bescherming tegen raids: ontdekt ze vroegtijdig en waarschuwt je met een lijst van verdachten, zodat je snel kunt ingrijpen.
core-preset-what-these-rules-do = Wat deze regels doen
core-preset-every-rule-runs-here = Alle regels die hier gelden, op volgorde.
core-preset-how-much-takes-trip = Hoe snel een regel ingrijpt en hoe zeker het resultaat is.
core-preset-scam-links = Phishinglinks
core-preset-blocks-link-shorteners-redirectors = Blokkeert linkverkorters en doorverwijzingen waar oplichters zich achter verschuilen.
core-preset-claim-airdrop-bit-ly = Claim je airdrop op bit.ly/…
core-preset-only-catches-shorteners-bundled = Vindt alleen de verkorters op de meegeleverde lijst en de domeinen die je zelf toevoegt.
core-preset-also-block-these-domains = Ook deze domeinen blokkeren
core-preset-one-per-line-bundled = Eén per regel. De meegeleverde lijst met linkverkorters geldt altijd.
core-preset-never-flag-these-domains = Deze domeinen nooit markeren
core-preset-own-links-docs-anything = Je eigen links, je documentatie, alles wat je vertrouwt.
core-preset-no-spam = Geen spam
core-preset-same-message-over-over = Steeds hetzelfde bericht, van één account of van meerdere.
core-preset-same-pitch-twelve-times = Twaalf keer hetzelfde reclamepraatje
core-preset-counts-shapes-not-words = Kijkt naar patronen, niet naar woorden. Andere hoofdletters, leestekens of cijfers helpen een spammer dus niet.
core-preset-word-filter = Woordfilter
core-preset-any-list-words-choose = Een woordenlijst die je zelf kiest, met uitzonderingen per kanaal.
core-preset-spoilers-slurs-scam-phrase = Spoilers, scheldwoorden of een oplichtingszin
core-preset-whole-words-default-filtering = Let standaard alleen op hele woorden: filter je op ‘kunst’, dan mag ‘kunststof’ gewoon.
core-preset-allowed-these-channels = Toegestaan in deze kanalen
core-preset-filter-ignores-these-channels = Dit filter slaat deze kanalen helemaal over.
core-preset-mass-tagging-name = Massaal taggen
core-preset-one-message-names-crowd = Eén bericht waarin een hele groep wordt genoemd.
core-preset-post-tagging-twelve-people = Een bericht dat twaalf mensen tegelijk tagt
core-preset-counts-distinct-people-per = Telt verschillende mensen per bericht: één persoon twintig keer pingen telt als één.
core-preset-announcement-channels-where-tagging = Aankondigingskanalen waar het juist de bedoeling is om iedereen te taggen.
core-preset-rate-limit = Berichtenlimiet
core-preset-too-many-messages-too = Te veel berichten in korte tijd van één account, wat er ook in staat.
core-preset-twelve-messages-ten-seconds = Twaalf berichten in tien seconden
core-preset-counts-messages-not-content = Telt alleen het aantal berichten. In een druk kanaal kan ook een snelle typer eronder vallen, dus bekijk eerst een voorbeeld.
core-preset-start-from-scratch = Zelf samenstellen
core-preset-empty-policy-name-add = Een leeg filter. Geef het een naam, voeg regels toe en bekijk een voorbeeld voordat je het aanzet.
core-preset-whatever-community-actually-needs = Precies wat deze community nodig heeft
core-preset-policy-no-rules-catches = Een filter zonder regels vindt niets, en dat zie je ook in het voorbeeld.
core-preset-policy-name = Naam van het filter
core-preset-what-will-see-list = Zo zie je het in de lijst staan.
core-preset-add-many-like-any = Voeg er zoveel toe als je wilt. Eén regel is al genoeg om in te grijpen.
core-preset-these-channels-ignored-entirely = Deze kanalen worden helemaal overgeslagen.
core-preset-new-policy = Nieuw filter
core-preset-words = Woorden
core-preset-patterns = Patronen
core-preset-rules = Regels
core-preset-expressions = { $count ->
    [one] Elk bericht wordt vergeleken met { $count } patroon.
   *[other] Elk bericht wordt vergeleken met { $count } patronen.
}
core-preset-hits = { $count ->
    [one] { $count } treffer
   *[other] { $count } treffers
}
core-preset-then = { $first }, daarna { $next }

## Why a moderation policy flagged a member, in its preview.

core-policy-posted-same-message-other = Plaatste hetzelfde bericht als { $count } { $count ->
    [one] ander lid
   *[other] andere leden
}: ‘{ $quoted }’
core-policy-joined-burst = Lid geworden in een golf van { $count }
core-policy-barely-posted = Heeft bijna niets geplaatst
core-policy-repeated-one-message-times = Herhaalde hetzelfde bericht { $count ->
    [one] één keer
   *[other] { $count } keer
}
core-policy-posted-flagged-link = Plaatste { $count ->
    [one] { $count } verdachte link
   *[other] { $count } verdachte links
}
core-policy-posted-flagged-link-s = Plaatste { $count ->
    [one] { $count } verdachte link
   *[other] { $count } verdachte links
}: { $domains }
core-policy-used-time = Gebruikte { $name } { $count ->
    [one] (één keer)
   *[other] ({ $count } keer)
}
core-policy-matched-rule = Valt onder regel { $rule }
core-policy-long-standing-member = Al lang lid
core-policy-sent-messages = Stuurde { $count ->
    [one] { $count } bericht
   *[other] { $count } berichten
} in { $seconds } s

## Why the raid check suspects a member, or clears one.

core-raid-community-owner = Eigenaar van de community
core-raid-holds-role = Heeft een rol
core-raid-posted-same-message-other = Plaatste hetzelfde bericht als { $count } { $count ->
    [one] ander lid
   *[other] andere leden
}
core-raid-joined-last-24h = In de afgelopen 24 uur lid geworden
core-raid-never-posted = Heeft nog nooit iets geplaatst
core-raid-only-message = Maar { $count ->
    [one] { $count } bericht
   *[other] { $count } berichten
}
core-raid-repeats-one-message = Herhaalt steeds hetzelfde bericht
core-raid-long-standing-active-member = Al lang lid en actief
core-raid-varied-conversation-history = Voert gevarieerde gesprekken

## Communities: permissions, roles, channels, invites and moderation.

core-community-svg-supported-community-icons = Een SVG kun je niet als communitypictogram of banner gebruiken
core-community-relay-stopped-answering = De relay reageert niet meer
core-community-still-connecting-wait-moment = { $network } is nog aan het verbinden. Wacht even en probeer het opnieuw.
core-community-none-community-relays-reachable = Geen van de relays van deze community is bereikbaar via { $network }.
core-community-no-relay-accepted-event = Geen enkele relay heeft dit geaccepteerd
core-community-no-relay-accepted-the-event-within = Geen enkele relay heeft dit binnen { $seconds } s geaccepteerd
core-community-only-community-staff-hold = Alleen het team van deze community heeft de sleutel om dit te doen. Vraag een beheerder om je promotie opnieuw te sturen.
core-community-already-invite-link-labeled = Je hebt al een uitnodigingslink met het label ‘{ $label }’. Kies een ander label.
core-community-needs-permission = Voor ‘{ $action }’ heb je de machtiging ‘{ $permission }’ nodig
core-community-category-needs-name = Geef de categorie een naam
core-community-holds-most-categories = Een community kan maximaal { $max } categorieën hebben
core-community-no-room-another-category = Er kan geen categorie meer bij
core-community-no-room-between-those = Er past niets tussen die categorieën
core-community-no-room-between-those-channels = Er past niets tussen die kanalen
core-community-category-sets-own-permissions = Deze categorie heeft eigen machtigingen. Om er een kanaal in te zetten, heb je daar ‘Rollen beheren’ nodig.
core-community-duplicate-private-channel-read = Je kunt een privékanaal alleen dupliceren als je er toegang toe hebt
core-community-channel-permissions-set-above = Dit kanaal heeft machtigingen die boven jouw rollen uitgaan, dus alleen iemand met een hogere rol kan het dupliceren
core-community-channel-made-but-not = Het kanaal is gemaakt, maar niet alles is meegekopieerd: { $error }
core-community-no-room-order-these = Deze volgorde lukt niet
core-community-making-channel-private-needs = Je kunt een kanaal pas privé maken als de community de nieuwe rollen gebruikt
core-community-only-edit-private-channel = Je kunt een privékanaal alleen bewerken als je er toegang toe hebt
core-community-turn-view-channel-back = Zet ‘Kanaal bekijken’ weer aan voor iedereen voordat je dit kanaal openbaar maakt
core-community-channel-public-every-member = Dit kanaal is openbaar: alle leden kunnen het al lezen
core-community-channel-is-public-every-member-already = Dit kanaal is openbaar: alle leden kunnen het al lezen
core-community-not-authorized-manage-channel = Je mag de toegang tot dit kanaal niet beheren
core-community-channel-no-permission-less = Dit kanaal heeft geen rol die alleen toegang geeft
core-community-channel-public-there-no = Dit kanaal is openbaar, dus er is geen toegang om in te trekken
core-community-owner-supreme-cannot-removed = De eigenaar kan niet worden verwijderd
core-community-channel-access-role-not = De toegangsrol van dit kanaal is er nog niet. Probeer het zo opnieuw.
core-community-we-hold-no-key = Je hebt geen sleutel voor dit kanaal, dus je kunt die niet vernieuwen
core-community-roster-read-whole-no = Kan de ledenlijst niet volledig lezen, dus er zijn nog geen kanaalsleutels vernieuwd
core-community-the-roster-couldn-t-be-read = Kan de ledenlijst niet volledig lezen, dus er zijn nog geen kanaalsleutels vernieuwd. Bij de volgende synchronisatie volgt een nieuwe poging.
core-community-too-many-invite-links = Te veel uitnodigingslinks om te synchroniseren. Trek er eerst een paar in of laat ze verlopen.
core-community-private-channel-key-not = De sleutel van dit privékanaal is er nog niet
core-community-copy-invite-list-read = Een kopie van je uitnodigingslijst is niet te lezen en wordt daarom niet overschreven: { $error }
core-community-channel-pins-sealed-under = De vastgezette berichten in dit kanaal zijn versleuteld met een sleutel die jij niet hebt. Als je iets vastzet, gaan ze verloren.
core-community-channel-already-holds-pins = Dit kanaal heeft al { $max } vastgezette berichten. Maak er eerst een los.
core-dm-already-holds-pins = Deze chat heeft al { $max } vastgezette berichten. Maak er eerst een los.
core-community-message-not-found-device = Dit bericht staat niet in de geschiedenis op dit apparaat
core-community-message-wrap-no-longer = Dit bericht staat niet meer op de relays van deze community
core-community-message-from-key-epoch = Dat bericht is versleuteld met een oude sleutel die dit apparaat niet meer heeft
core-community-message-seal-form-cannot = Dit bericht kan niet worden vastgezet
core-community-message-proof-did-not = Kan de echtheid van dit bericht niet controleren
core-community-message-from-root-epoch = Dat bericht is versleuteld met een oude communitysleutel die dit apparaat niet meer heeft
core-community-no-invite-list-found = Geen uitnodigingslijst gevonden om iets uit in te trekken
core-community-control-plane-read-whole = Kan de communitygegevens niet volledig lezen
core-community-invite-expired = Deze uitnodiging is verlopen
core-community-invite-link-been-revoked = Deze uitnodigingslink is ingetrokken
core-community-invite-bundle-not-found = Deze uitnodiging staat niet op de relays
core-community-timed-out-here-until = Je hebt hier een time-out tot { $time }
core-community-not-authorized-kick-member = Je mag dit lid niet uit de community zetten
core-community-only-time-out-members = Je kunt alleen leden met een lagere rol een time-out geven, en alleen met de machtiging ‘Leden een time-out geven’
core-community-nickname-hold-line-breaks = Een bijnaam mag geen regeleinden of speciale stuurtekens bevatten
core-community-nickname-most-characters = Een bijnaam mag maximaal { $max } tekens lang zijn
core-community-change-nickname-here = Je kunt je bijnaam hier niet wijzigen
core-community-only-change-nicknames-members = Je kunt alleen de bijnaam wijzigen van leden met een lagere rol, en alleen met de machtiging ‘Bijnamen beheren’
core-community-do-not-outrank-member = Je rol is niet hoger dan die van dit lid
core-community-rescuing-stranded-members-requires = Alleen de eigenaar of iemand die leden mag bannen, kan achtergebleven leden terughalen
core-community-rescue-requires-split-community = Terughalen kan alleen als de community is gesplitst
core-community-dissolved-accepts-no-new = Deze community is opgeheven, dus modereren kan niet meer
core-community-hide-message-channel = Je kunt dat bericht in dit kanaal niet verbergen
core-community-hide-system-channel = Je kunt systeemberichten in dit kanaal niet verbergen
core-community-only-owner-dissolve-community = Alleen de eigenaar kan een community opheffen
core-community-been-dissolved-cannot-founded = Deze community is opgeheven en kan niet opnieuw worden opgezet
core-community-founding-requires-ban-permission = Om de community opnieuw op te zetten, heb je de machtiging ‘Leden bannen’ nodig en een hogere rol dan alle verwijderde leden
core-community-control-plane-too-deep = De communitygegevens zijn nu te uitgebreid om volledig te lezen. Het opnieuw opzetten is gestopt, zodat er geen leden achterblijven.
core-community-do-member = Je kunt dit niet doen bij dit lid
core-community-move-them-voice-channel = Verplaats dit lid naar een spraakkanaal
core-community-banned-from-community = Je bent gebannen uit deze community
core-community-fragment-would-not-open = Een deel van de gegevens is niet te openen en is misschien juist het nieuwste. Daarom is er niets overschreven.
core-community-no-relay-we-write = Geen van de relays waarop we opslaan, reageerde
core-community-hold-fragments-refusing-rewrite = Er zijn maar { $count } van de { $total } delen gevonden. Daarom is er niets overschreven.
core-community-tombstone-published-but-relays = Het opheffen is verstuurd, maar staat nog niet op de relays
core-community-admin-rights-synced-device = Je beheerdersrechten zijn nog niet gesynchroniseerd op dit apparaat. Open de community opnieuw en probeer het nog eens.
core-community-founded-mid-action-epoch = De community is intussen opnieuw opgezet (versie { $old } -> { $new }). Probeer het opnieuw.
core-community-hold-community-staff-write = Je hebt de teamsleutel van deze community niet, dus je kunt nog niemand tot het team toelaten
core-community-held-staff-write-key = De teamsleutel van deze community is beschadigd. Synchroniseer opnieuw voordat je iemand tot het team toelaat.
core-community-only-community-owner-grant = Alleen de eigenaar van de community kan @admin geven
core-community-only-community-owner-revoke = Alleen de eigenaar van de community kan @admin afnemen
core-community-managing-roles-needs-manage = Om rollen te beheren heb je de machtiging ‘Rollen beheren’ nodig
core-community-role-current-state-could = Kan deze rol nu niet ophalen. Probeer het opnieuw zodra de relays weer reageren.
core-community-holds-most-roles = Een community kan maximaal { $max } rollen hebben
core-community-there-no-room-beneath = Er past geen nieuwe rol meer onder die van jou. Pas eerst de volgorde van de rollen aan.
core-community-give-role-permissions-hold = Je kunt een rol alleen machtigingen geven die je zelf ook hebt
core-community-only-edit-roles-beneath = Je kunt alleen rollen bewerken die lager staan dan die van jou
core-community-role-channel-changed-once = Het kanaal van een rol kun je achteraf niet meer wijzigen
core-community-move-permissions-hold = Je kunt ‘{ $role }’ niet verplaatsen: deze rol heeft machtigingen die je zelf niet hebt
core-community-still-uses-legacy-roster = Deze community gebruikt nog de oude ledenlijst
core-community-roles-read-try-again = Kan de rollen van de community niet lezen. Probeer het opnieuw.
core-community-no-room-left-bottom = Onderaan is geen plek meer. Pas eerst de volgorde van de rollen aan.
core-community-only-move-roles-beneath = Je kunt alleen rollen verplaatsen die lager staan dan die van jou, en ze moeten eronder blijven
core-community-no-room-between-those-roles-move = Er past niets tussen die rollen. Verplaats eerst een van de twee.
core-community-moving-there-would-take = Als je ‘{ $role }’ daarheen verplaatst, raken sommige leden de rol kwijt en kun jij hem niet teruggeven
core-community-only-delete-roles-beneath = Je kunt alleen rollen verwijderen die lager staan dan die van jou
core-community-give-everyone-permissions-hold = Je kunt iedereen alleen machtigingen geven die je zelf ook hebt
core-community-only-channel-permissions-set = Per kanaal kun je alleen kanaalmachtigingen instellen
core-community-no-such-channel-category = Dat kanaal of die categorie bestaat niet
core-community-owner-holds-every-permission = De eigenaar heeft overal alle machtigingen
core-community-only-set-permissions-hold = Je kunt alleen machtigingen instellen die je zelf hebt, en alleen voor rollen en leden die lager staan
core-community-syncing-swaps-permissions-set = Synchroniseren wijzigt machtigingen die jij niet mag instellen. Vraag iemand die dat wel mag.
core-community-change-who-see-private = Je kunt niet wijzigen wie dit privékanaal ziet, want je hebt er zelf geen toegang toe.
core-community-device-hold-channel-key = Dit apparaat heeft de sleutel van dat kanaal niet
core-community-active-signer-account = De actieve ondertekenapp hoort niet bij dit account
core-community-roster-read-whole-no-key-delivered = Kan de ledenlijst niet volledig lezen, dus er zijn geen sleutels verstuurd
core-community-only-owner-moves-community = Alleen de eigenaar kan een community laten overstappen op de nieuwe rollen
core-community-already-uses-new-roles = Deze community gebruikt de nieuwe rollen al
core-community-moves-new-roles-most = Overstappen op de nieuwe rollen kan met maximaal { $max } kanalen
core-community-too-many-roles-carry = Er zijn te veel rollen om over te nemen
core-community-the-control-plane-couldn-t-be = Kan de communitygegevens niet volledig lezen, dus er is niets gewijzigd
core-community-member-holds-permissions-their = Dit lid heeft machtigingen die jij niet hebt, dus eerdere beslissingen kunnen niet behouden blijven. Vraag iemand die ze wel heeft.
core-community-member-decided-more-than = Dit lid heeft te veel beslissingen genomen om te bewaren. Er is niets gewijzigd.
core-community-member-earlier-record-being = De eerdere gegevens van dit lid zijn nu niet beschikbaar. Er is niets gewijzigd, probeer het zo opnieuw.
core-community-only-owner-sets-owner = Alleen de eigenaar bepaalt de rollen van de eigenaar
core-community-owner-holds-roles-only = De eigenaar kan alleen rollen hebben als de community de nieuwe rollen gebruikt
core-community-only-change-roles-members = Je kunt alleen de rollen wijzigen van leden die lager staan dan jij
core-community-grant-beneath-own-role = Je kunt ‘{ $role }’ niet geven: die rol staat niet lager dan die van jou
core-community-remove-beneath-own-role = Je kunt ‘{ $role }’ niet afnemen: die rol staat niet lager dan die van jou
core-community-member-holds-most-roles = Een lid kan maximaal { $max } rollen hebben
core-community-give-opens-access-someone = Je kunt dit niet geven: { $what }. Het geeft toegang tot { $channels }, en daar heb je zelf geen toegang toe. Vraag iemand met toegang, of zorg dat je zelf eerst toegang krijgt.
core-community-member-current-grant-could = Kan de rollen van dit lid nu niet ophalen. Probeer het opnieuw zodra de relays weer reageren.
core-community-editing-banlist-needs-ban = Om de banlijst te bewerken heb je de machtiging ‘Leden bannen’ nodig
core-community-you-do-not-outrank-a-member = Je kunt geen lid bannen met een even hoge of hogere rol
core-community-private-channel-details-sealed = De gegevens van dit privékanaal zijn versleuteld met een sleutel die dit apparaat niet heeft
core-community-history-read-full-try = Kan de geschiedenis van deze community niet volledig lezen. Probeer het zo opnieuw.

## Moving a community to new relays, step by step.

core-move-relay-address = { $address } is geen relayadres
core-move-community-needs-least-one = Een community heeft minstens één relay nodig
core-move-community-lists-most-relays = Een community kan maximaal { $max } relays hebben
core-move-answer = { $relay } reageerde niet
core-move-account-changed-during-move = Het account is tijdens de verhuizing veranderd
core-move-accept-which-concord-community = { $relay } accepteert geen { $what }. Een Concord-community kan niet zonder, dus er is niets gewijzigd. Antwoord van de relay: { $error }
core-move-rate-limiting-check-relay = De relay remde de controle af. Als dat ook op drukke momenten gebeurt, kunnen berichten van deze community verloren gaan.
core-move-said-saved-test-but = { $relay } zegt dat { $what } als test is opgeslagen, maar geeft die niet terug. Er is dus niets gewijzigd.{ $load }
core-move-only-reached-over-device = { $relay } is alleen bereikbaar via { $kind }, en dat gebruikt dit apparaat nu niet. De relay kon dus niet worden gecontroleerd en er is niets gewijzigd.
core-move-checking = { $relay } controleren
core-move-checking-relays = { $count ->
    [one] { $count } relay controleren
   *[other] { $count } relays controleren
}
core-move-copying-message-history-far = Berichtgeschiedenis kopiëren (tot nu toe { $count })
core-move-refused-some-message-history = { $relay } weigerde een deel van de berichtgeschiedenis ({ $error })
core-move-catching-up-anything-posted = Tussentijds geplaatste berichten ophalen
core-move-channel-histories-read-whole = { $count ->
    [one] De geschiedenis van { $count } kanaal kon niet volledig van de oude relays worden gelezen, dus op de nieuwe kunnen oude berichten ontbreken
   *[other] De geschiedenis van { $count } kanalen kon niet volledig van de oude relays worden gelezen, dus op de nieuwe kunnen oude berichten ontbreken
}
core-move-reading-community-from-relays = De community ophalen van de relays
core-move-none-relays-could-read = Geen enkele relay van de community was te lezen
core-move-read-end = { $relay } was niet tot het einde te lezen
core-move-read-whole = Niet alles was te lezen
core-move-community-rules-read-full = Kan de regels van deze community niet volledig lezen ({ $error }), dus er is niets gewijzigd.
core-move-parts-community-history-read = { $count ->
    [one] { $count } deel van de communitygeschiedenis kon niet volledig van de oude relays worden gelezen
   *[other] { $count } delen van de communitygeschiedenis konden niet volledig van de oude relays worden gelezen
}
core-move-copying-community-structure = De indeling van de community kopiëren
core-move-accept-all-community-events = { $relay } accepteerde niet alle gegevens van de community, dus er is niets gewijzigd. Antwoord van de relay: { $error }
core-move-confirming-holds = Controleren of alles op { $relay } staat
core-move-accepted-community-events-but = { $relay } accepteerde de gegevens van de community, maar geeft ze niet allemaal terug. Er is dus niets gewijzigd.
core-move-announcing-move = De verhuizing aankondigen
core-move-community-no-longer-held = Deze community staat niet meer op dit apparaat
core-move-community-relays-changed-while = De relays van de community zijn tijdens de verhuizing gewijzigd, dus er is niets aangekondigd. Probeer het opnieuw.
core-move-none-current-relays-took = Geen van de huidige relays accepteerde de aankondiging. Leden zouden de verhuizing dus missen, en daarom is er niets gewijzigd ({ $error })
core-move-take-announcement = { $relay } accepteerde de aankondiging niet ({ $error })
core-move-updating-community-list = Je communitylijst bijwerken

## Posting in a community channel.

core-channel-join-calls-channel = Je kunt in dit kanaal niet meedoen aan gesprekken
core-channel-only-channel-writers-post = Alleen wie in dit kanaal mag schrijven, kan hier iets plaatsen

## Unlocking and encrypting your data.

core-crypto-account-changed-before-write = Je bent intussen van account gewisseld, dus er is niets opgeslagen
core-crypto-decryption-failed-wrong-key = Ontsleutelen mislukt (verkeerde sleutel of beschadigde gegevens)
core-crypto-account-key-derivation-from = Dit account is beveiligd met een nieuwere versie van Vector. Werk de app bij om te ontgrendelen.
core-crypto-account-key-derivation-record = De sleutelgegevens van dit account zijn beschadigd
core-crypto-account-encryption-changed-while = De versleuteling van dit account is tijdens het ontgrendelen gewijzigd. Voer je pincode opnieuw in.
core-crypto-incorrect-password = Onjuist wachtwoord
core-crypto-encryption-failed = Versleutelen mislukt: { $error }
core-crypto-file-too-large-encrypt = Bestand te groot om als één bijlage te versleutelen (meer dan 64 GiB)
core-crypto-refusing-download-name-outside = Download geweigerd: het bestand wilde zichzelf buiten de downloadmap opslaan
core-crypto-file-changed-while-being = Het bestand is tijdens het versturen gewijzigd. Voeg het opnieuw toe om het te versturen.

## Deleting messages.

core-delete-account-changed-before-deletion = Je bent van account gewisseld voordat het verwijderen klaar was

## Emoji packs.

core-emoji-pack-not-found-any = Het pakket staat op geen enkele relay
core-emoji-equip-most-packs-remove = Je kunt maximaal { $max } pakketten gebruiken. Verwijder er een om een ander toe te voegen.
core-emoji-pack-hold-most-emojis = Een pakket kan maximaal { $max } emoji's bevatten.
core-emoji-cannot-delete-pack-own = Je kunt geen pakket verwijderen dat niet van jou is
core-emoji-account-swapped-during-reorder = Je bent tijdens het sorteren van account gewisseld, dus het is afgebroken

## Sending messages and files.

core-send-too-large-send-once = Te groot om te versturen: versleuteld { $size }, en relays accepteren maximaal 64 KB
core-send-read-file = Kan het bestand niet lezen: { $error }
core-send-upload-failed = Upload mislukt:
core-send-upload-failed-error = Upload mislukt: { $error }
core-send-no-relay-accepted-message = Geen enkele relay heeft het bericht geaccepteerd.
core-send-failed-send-dm-after = Privébericht versturen mislukt na { $max } pogingen (geen enkele relay accepteerde het)
core-send-invalid-npub = Ongeldige npub: { $error }

## I2P: the router, its SAM bridge and outproxies.

core-i2p-service-port-i2p-sam = De service op poort { $port } is geen I2P SAM-bridge.
core-i2p-sam-port = SAM { $version } op poort { $port }
core-i2p-not-answering = Reageert niet
core-i2p-building = Opbouwen… { $seconds } s
core-i2p-off-i2p-only = Uit (alleen I2P)
core-i2p-no-outproxy-answering = Geen outproxy reageert
core-i2p-through = Via { $name }
core-i2p-not-used-yet = Nog niet gebruikt
core-i2p-reach-i2p-router-127 = Kan je I2P-router niet bereiken op 127.0.0.1:{ $port }.
core-i2p-router-open-session = Je router kan geen sessie openen: { $error }
core-i2p-lost-i2p-session-reconnecting = De I2P-sessie is weggevallen. Opnieuw verbinden.
core-i2p-refused-port = Poort { $port } geweigerd ({ $code })
core-i2p-busy = Bezet ({ $code })
core-i2p-router-closed-session = De router heeft de sessie gesloten
core-i2p-router-closed-connection = De router heeft de verbinding gesloten
core-i2p-no-router-answered-port = Er reageert geen router op poort { $port }
core-i2p-found-router-sam = Router gevonden. SAM { $version }.
core-i2p-no-router-answered-on-this-port = Er reageert geen router op deze poort.
core-i2p-port-sam-bridge = Deze poort is geen SAM-bridge.
core-i2p-router-asks-sam-username = Je router vraagt om een SAM-gebruikersnaam en -wachtwoord.
core-i2p-router-turned-down-sam = Je router accepteert de SAM-gebruikersnaam of het SAM-wachtwoord niet.
core-i2p-router-sam-too-old = De SAM van je router is te oud. Vector heeft 3.2 of nieuwer nodig.
core-i2p-router-speaks-sam-vector = Je router gebruikt SAM { $version }. Vector heeft 3.2 of nieuwer nodig.
core-i2p-looking = Zoeken…
core-i2p-tunnels = Tunnels
core-i2p-ready = Klaar
core-i2p-waiting = Wachten…

## Preparing an image to send.

core-image-svg-images-supported-use = SVG-afbeeldingen worden niet ondersteund; gebruik PNG, JPEG, GIF of WebP
core-image-not-image-vector-read = Vector kan deze afbeelding niet lezen (wel PNG, JPEG, GIF of WebP)
core-image-read-strip-metadata = Kan de metagegevens niet verwijderen, want dit { $format }-bestand is niet te lezen
core-image-x-too-many-pixels = Deze afbeelding is { $width }x{ $height }: te veel pixels om te verwerken
core-image-brought-under-kb = Deze afbeelding is niet kleiner te krijgen dan { $size } KB
core-image-gif-declares-x-canvas = Deze GIF is { $width }x{ $height }. Maximaal 4096x4096 is toegestaan.

## Finding where to deliver a direct message.

core-inbox-i2p-only-their-inbox = ‘Alleen I2P’ staat aan, dus de inbox-relays van de ander zijn niet bereikbaar.
core-inbox-their-inbox-relays-only = De inbox-relays van de ander zijn alleen bereikbaar via { $network }.
core-inbox-none-their-inbox-relays = Geen van de inbox-relays van de ander is bereikbaar op dit netwerk.
core-inbox-i2p-only-vector-find = ‘Alleen I2P’ staat aan, dus Vector kan de inbox-relays van de ander niet vinden.
core-inbox-vector-find-their-inbox = Vector kan de inbox-relays van de ander op dit netwerk niet vinden.

## Communities, files and messages.

core-app-dms-no-per-message = Bij privéberichten kun je geen vervaltijd per bericht instellen
core-app-only-own-author-withdraw = Alleen wie de reactie plaatste, kan die intrekken
core-app-empty-image-file = Het afbeeldingsbestand is leeg
core-app-no-blossom-servers-configured = Geen Blossom-servers ingesteld
core-app-not-vector-invite-link = Geen Vector-uitnodigingslink
core-app-community-been-dissolved-invite = Deze community is opgeheven. De uitnodiging is verwijderd.
core-app-npub-hex-pubkey = { $bot } is geen npub of openbare sleutel in hex
core-app-empty-file = Het bestand is leeg
core-app-community-been-dissolved = Deze community is opgeheven
core-app-reacted-message-not-found = Het bericht waarop is gereageerd, is niet gevonden
core-app-message-not-found-already = Bericht niet gevonden (al verwijderd?)
core-app-no-such-channel-community = Dat kanaal bestaat niet in deze community
core-app-private-channel-no-key = De sleutel van dit privékanaal is er nog niet
core-app-moderation-tools-require-concord = Moderatietools werken alleen in een Concord v2-community
core-app-policies-require-concord-v2 = Filters werken alleen in een Concord v2-community
core-app-policy-exceeds-maximum-document = Dit filter is te groot
core-app-none-relays-answered = Geen van je relays reageerde
core-app-founding-requires-concord-v2 = Opnieuw opzetten kan alleen met een Concord v2-community
core-app-kicking-requires-concord-v2 = Leden uit de community zetten kan alleen in een Concord v2-community
core-app-pins-only-available-concord = Berichten vastzetten kan alleen in een Concord v2-community
core-app-message-not-pinned = Dat bericht is niet vastgezet
core-app-pin-carries-no-attachment = Dit vastgezette bericht heeft geen bijlage
core-app-roles-need-concord-v2 = Rollen werken alleen in een Concord v2-community
core-app-new-roles-channel-access = Met de nieuwe rollen stel je de toegang in bij het kanaal zelf
core-app-needs-concord-v2-community = Dit werkt alleen in een Concord v2-community
core-app-rescuing-requires-concord-v2 = Leden terughalen kan alleen in een Concord v2-community
core-app-community-image-url-refused = Kan de afbeelding van de community niet gebruiken: { $error }
core-app-community-image-too-large = Afbeelding van de community is te groot
core-app-community-image-failed-integrity = De afbeelding van de community is beschadigd of gewijzigd
core-app-relay-address = { $relay } is geen relayadres
core-app-voice-relay-https-address = { $relay }: een spraakrelay is een https://-adres
core-app-most-voice-relays = Maximaal { $max } spraakrelays
core-app-join-leave-messages-go = Berichten over komen en gaan horen in een chatkanaal
core-app-new-members-start-public = Nieuwe leden beginnen in een openbaar tekst- of forumkanaal
core-app-send-uncompressed-share = { $error }. Verstuur het zonder compressie om het ongewijzigd te delen.
core-app-invalid-nsec = Ongeldige nsec: { $error }

## Files kept on this device.

core-media-file-changed-while-being = Het bestand is tijdens het overzetten gewijzigd
core-media-keep-file = Kan het bestand niet bewaren: { $error }

## Web addresses Vector refuses to visit.

core-net-only-http-urls-allowed = Alleen HTTP(S)-URL's zijn toegestaan
core-net-private-internal-ip-addresses = Privé-/interne IP-adressen zijn niet toegestaan
core-net-local-hostnames-not-allowed = Lokale servernamen zijn niet toegestaan
core-net-vector-open-local-proxy = Vector kan de lokale proxy niet starten.
core-net-network-changed = Het netwerk is gewijzigd.

## Previews of Nostr posts in a message.

core-embed-not-post-article-video = Geen verwijzing naar een bericht, artikel of video
core-embed-not-found-any-relay = Op geen enkele relay gevonden
core-embed-repost-say-what-reposted = Bij deze repost ontbreekt het oorspronkelijke bericht
core-embed-reposted-post-wasn-found = Het oorspronkelijke bericht is niet gevonden
core-embed-unsupported-nostr-event-kind = Dit type Nostr-bericht wordt niet ondersteund (kind { $kind })

## Notifications when a message preview is hidden.

core-notify-sent-message = Heeft een bericht gestuurd
core-notify-sent-you-a-message = Heeft je een bericht gestuurd
core-notify-new-message = Nieuw bericht
core-notify-received-message = Je hebt een bericht ontvangen

## Pinned chats.

core-pins-pin-up-chats-unpin = Je kunt maximaal { $max } chats vastzetten. Maak er eerst een los.
core-pins-chat-not-pinned = Die chat is niet vastgezet

## Your profile.

core-profile-relays-one-vector-read = Vector kan je profiel op de relays niet lezen en heeft het daarom niet aangepast
core-profile-find-profile-relays = Je profiel is niet gevonden op je relays
core-profile-read-profile-from-relays = Kan je profiel niet lezen van je relays

## The community rail and its folders.

core-rail-arranged-newer-version-vector = Deze zijbalk is ingedeeld met een nieuwere versie van Vector
core-rail-holds-most-folders = De zijbalk kan maximaal { $max } mappen bevatten
core-rail-no-such-folder = Die map bestaat niet
core-rail-no-such-row = Die rij bestaat niet
core-rail-no-such-community = Die community bestaat niet

## Downloading files.

core-download-file-exceeds-maximum-download = Het bestand is te groot om te downloaden
core-download-cancelled = Download geannuleerd
core-download-failed-prepare-download = Download voorbereiden mislukt
core-download-failed-save-download = Download opslaan mislukt

## Disappearing messages.

core-expiry-message-already-expired = Dat bericht is al verlopen

## Remote signers.

core-signer-network-changed-try-again = Het netwerk is gewijzigd. Probeer het opnieuw.
core-signer-connected-yet = Je ondertekenapp is nog niet verbonden.
core-signer-invalid-bunker-url = Ongeldige bunker-URL: { $error }

## Start menu pins.

core-start-pinned = Dat kan niet worden vastgezet
core-start-pins-were-arranged-newer = Wat je hebt vastgezet, is ingedeeld met een nieuwere versie van Vector. Werk de app bij om dit te wijzigen.
core-start-holds-up-pins = In Start passen maximaal { $max } vastgezette items

## Settings synced between your devices.

core-sync-archive-full-chats = Het archief is vol ({ $max } chats)
core-sync-still-syncing-settings-try = Je instellingen worden nog gesynchroniseerd, probeer het zo opnieuw
core-sync-list-full-would-no = Deze lijst is vol

## Tor: connecting, bridges and onion services.

core-tor-exit-timed-out-reaching = De Tor-exit kreeg niet op tijd antwoord van deze server.
core-tor-timed-out-building-path = Tor kon niet op tijd een route opbouwen. Probeer het opnieuw.
core-tor-server-refused-connection-from = Deze server heeft de verbinding vanuit Tor geweigerd.
core-tor-no-tor-exit-allows = Geen enkele Tor-exit staat deze poort toe.
core-tor-exit-find-server = De Tor-exit kan deze server niet vinden.
core-tor-exit-reach-server = De Tor-exit kan deze server niet bereiken.
core-tor-server-closed-connection = Deze server heeft de verbinding gesloten.
core-tor-relays-busy-try-again = De Tor-relays zijn druk. Probeer het opnieuw.
core-tor-onion-service-found = Deze onion-service is niet te vinden.
core-tor-onion-service-online-right = Deze onion-service is nu niet online.
core-tor-reach-onion-service = Kan deze onion-service niet bereiken.
core-tor-onion-service-answered-incorrectly = Deze onion-service gaf een ongeldig antwoord.
core-tor-onion-service-needs-key = Deze onion-service heeft een sleutel nodig die Vector niet heeft.
core-tor-onion-address-valid = Dat onion-adres is ongeldig.
core-tor-reach-server = Tor kan deze server niet bereiken.
core-tor-needs-data-directories = Tor heeft zijn gegevensmappen nodig.
core-tor-timed-out-after = Tor reageerde niet binnen { $seconds } s.
core-tor-closed-connection = Tor heeft de verbinding gesloten.
core-tor-program-port-tor = Het programma op deze poort is geen Tor.
core-tor-refused-vector-connection = Tor heeft de verbinding van Vector geweigerd.
core-tor-answered-incorrectly = Tor gaf een ongeldig antwoord.
core-tor-exit-policy-refused-connection = Tor staat deze verbinding niet toe (exitbeleid).
core-tor-exit-reach-server-network = De Tor-exit kan het netwerk van deze server niet bereiken.
core-tor-onion-service-descriptor-invalid = De gegevens van deze onion-service zijn ongeldig.
core-tor-waiting-tor-port-open = Wachten op Tor op poort { $port }. Open Tor Browser of start tor.
core-tor-waiting-tor-open-tor = Wachten op Tor. Open Tor Browser of start tor.
core-tor-vector-built-without-tor = Deze versie van Vector is gebouwd zonder `tor`.
core-tor-install-via-brew-install = Installeer via `brew install obfs4proxy`.
core-tor-install-via-apt-install = Installeer via `apt install obfs4proxy` (of de pakketbeheerder van je distro).
core-tor-download-obfs4proxy-exe-from = Download `obfs4proxy.exe` van torproject.org en voeg het toe aan PATH.
core-tor-obfs4-supported-android-yet = Obfs4 wordt nog niet ondersteund op Android.
core-tor-install-obfs4proxy-platform-add = Installeer `obfs4proxy` voor je platform en voeg het toe aan PATH.
core-tor-obfs4-bridges-configured-but = Er zijn Obfs4-bridges ingesteld, maar `obfs4proxy` (of `lyrebird`) is niet gevonden. { $hint }
core-tor-not-running = Tor draait niet

## Moving your account to another device.

core-transfer-code-look-right-number = Die code klopt niet. Het moet een getal zijn met drie woorden, zoals 7-orbit-lemon-stage.
core-transfer-one-code-words-check = ‘{ $word }’ is geen geldig codewoord. Controleer de spelling.
core-transfer-account-no-key-device = Dit account heeft geen sleutel op dit apparaat om over te zetten
core-transfer-newer-transfer-replaced-one = Er is een nieuwere overdracht gestart
core-transfer-no-transfer-running = Er loopt geen overdracht
core-transfer-codes-match-check-code = De codes zijn niet gelijk. Controleer de code en probeer het opnieuw.
core-transfer-another-device-tried-use = Een ander apparaat probeerde deze code te gebruiken. Daarom is de overdracht gestopt. Begin opnieuw met een nieuwe code.
core-transfer-both-devices-signed-new = Beide apparaten zijn ingelogd. Kies op het nieuwe apparaat in het inlogscherm ‘Inloggen met een ander apparaat’.
core-transfer-neither-device-signed-signed = Geen van beide apparaten is ingelogd. Open de instellingen op een apparaat waarop je al bent ingelogd en kies ‘Inloggen op een ander apparaat’.
core-transfer-other-device-running-different = Op het andere apparaat staat een andere versie van Vector. Werk beide apparaten bij en probeer het opnieuw.
core-transfer-declined-other-device = De overdracht is op je andere apparaat geweigerd.
core-transfer-account-arrive-intact-nothing = Het account is niet volledig aangekomen, dus er is niets opgeslagen. Probeer het opnieuw.
core-transfer-number-entered-wrong-too = Het getal is te vaak verkeerd ingevoerd. Begin opnieuw.
core-transfer-something-went-wrong-between = Er ging iets mis tussen de apparaten. Probeer het opnieuw.
core-transfer-both-devices-same-side = Je hebt op beide apparaten hetzelfde gekozen. Het ene moet al ingelogd zijn, het andere is het nieuwe.
core-transfer-the-number-was-entered-wrong-too = Het getal is op je andere apparaat te vaak verkeerd ingevoerd. Begin opnieuw.
core-transfer-other-device-stopped-waiting = Je andere apparaat wacht niet meer. Begin opnieuw.
core-transfer-cancelled-other-device = De overdracht is op je andere apparaat geannuleerd.
core-transfer-lost-connection-relays-check = De verbinding met de relays is weggevallen. Controleer je verbinding en of de klok van dit apparaat goed staat.
core-transfer-nothing-happened-while-transfer = Er gebeurde een tijdje niets, dus de overdracht is gestopt. Begin opnieuw als je er klaar voor bent.
core-transfer-code-expired-start-again = De code is verlopen. Begin opnieuw om een nieuwe te krijgen.
core-transfer-reach-relays-check-connection = Kan de relays niet bereiken. Controleer je verbinding en probeer het opnieuw.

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
core-network-keep-one-outproxy-turn = Laat minstens één outproxy aanstaan, of zet ‘Alleen I2P’ aan.
core-network-save-applies-until-vector = Opslaan mislukt. De wijziging geldt tot je Vector opnieuw start.
core-network-vector-still-connecting = Vector is nog aan het verbinden.
core-network-still-connecting = { $network } is nog aan het verbinden.
core-network-cant-reach-tor = Kan Tor niet bereiken op 127.0.0.1:{ $port }.
core-network-i2p-name-router-address = Deze I2P-naam staat niet in het adresboek van je router. Gebruik het .b32.i2p-adres.
core-network-i2p-address-online-right = Dit I2P-adres is nu niet online.
core-network-outproxy-reach-server = De outproxy { $name } kan deze server niet bereiken.
core-network-no-outproxy-here-allows = Geen van deze outproxy's staat poort { $port } toe.
core-network-timed-out = Duurde te lang.
core-network-use-wss-ws-i2p = Gebruik wss://, of ws:// voor een .i2p- of .onion-adres.
core-network-relay-url-must-include = De relay-URL moet een servernaam bevatten
core-network-server-only-reachable-over = Deze server is alleen bereikbaar via { $network }.
core-network-vector-reach-addresses-yet = Vector kan { $network }-adressen nog niet bereiken.
core-network-i2p-only-server-off = ‘Alleen I2P’ staat aan, dus deze server staat uit.
core-network-i2p-reach-bare-ip = Via I2P zijn losse IP-adressen niet bereikbaar.
core-network-local-addresses-reachable-over = Via I2P zijn lokale adressen niet bereikbaar.
core-network-blocked = Geblokkeerd: { $detail }
core-network-inside = Binnen { $network }
core-network-through-onion-address = Via het onion-adres
core-network-through-i2p-address = Via het I2P-adres
core-network-through-tor = Via Tor
core-network-through-outproxy = Via de outproxy { $name }
core-network-through-an-outproxy = Via een outproxy
core-network-build-include = Deze versie van Vector ondersteunt { $network } niet.
core-network-look-up-i2p-only = Opzoeken kan niet als ‘Alleen I2P’ aanstaat.
core-network-relay-no-onion-address = Bij deze relay staat geen onion-adres.
core-network-relay-no-i2p-address = Bij deze relay staat geen I2P-adres.
core-network-relay-onion-address = Bij deze relay staat een onion-adres.
core-network-relay-i2p-address = Bij deze relay staat een I2P-adres.
core-network-checked-serves = Gecontroleerd. Dit adres hoort bij { $host }.
core-network-address-serve-vector-use = Dit adres hoort niet bij { $host }. Vector gebruikt het niet.
core-network-connect-check-address = Maak verbinding met { $network } om dit adres te controleren.
core-network-server-no-onion-address = Deze server heeft nog geen onion-adres.
core-network-server-no-i2p-address = Deze server heeft nog geen I2P-adres.
core-network-cancelled = Geannuleerd.

## Chat wallpapers.

core-wallpaper-image-too-large-mb = De afbeelding is te groot ({ $size } MB). Achtergronden zijn maximaal { $max } MB.
core-wallpaper-wallpapers-must-image-files = Achtergronden moeten afbeeldingsbestanden zijn.
core-wallpaper-svg-too-complex-use = Die SVG is te complex om als achtergrond te gebruiken.
core-wallpaper-no-wallpaper-preview-publish = Er is geen achtergrond om te publiceren. Kies eerst een afbeelding.
core-wallpaper-upload-failed = Achtergrond uploaden mislukt: { $error }
core-wallpaper-send-wallpaper-check-relays = Achtergrond versturen mislukt. Controleer of de relays die jij en je contact delen bereikbaar zijn en probeer het opnieuw. ({ $error })
core-wallpaper-download-failed = Achtergrond downloaden mislukt: { $error }
core-wallpaper-remove-wallpaper-check-relays = Achtergrond verwijderen mislukt. Controleer of de relays die jij en je contact delen bereikbaar zijn en probeer het opnieuw. ({ $error })

## What a Mini App may ask for.

core-permission-read-clipboard = Klembord lezen
core-permission-write-clipboard = Naar klembord schrijven
core-permission-autoplay-media = Media automatisch afspelen
core-permission-screen-capture = Schermopname
core-permission-midi-devices = MIDI-apparaten
core-permission-keep-screen = Scherm aanhouden
core-permission-speaker-selection = Luidspreker kiezen
core-permission-light-sensor = Lichtsensor
core-permission-access-microphone-voice-chat = Je microfoon gebruiken voor spraakchat of opnamen
core-permission-access-camera-video-calls = Je camera gebruiken voor videogesprekken of foto's
core-permission-access-device-location = De locatie van je apparaat opvragen
core-permission-read-text-from-clipboard = Tekst van je klembord lezen
core-permission-copy-text-clipboard = Tekst naar je klembord kopiëren
core-permission-enter-fullscreen-mode = Volledig scherm gebruiken
core-permission-automatically-play-audio-video = Audio en video automatisch afspelen
core-permission-capture-screen-window = Je scherm of venster opnemen
core-permission-connect-midi-instruments-controllers = Verbinden met MIDI-instrumenten en -controllers
core-permission-play-video-floating-window = Video afspelen in een zwevend venster
core-permission-prevent-screen-from-sleeping = Voorkomen dat je scherm uitgaat
core-permission-choose-which-speaker-use = Kiezen via welke luidspreker het geluid klinkt
core-permission-detect-device-acceleration-movement = Versnelling en beweging van het apparaat detecteren
core-permission-detect-device-rotation-orientation = Draaiing en stand van het apparaat detecteren
core-permission-access-compass-magnetic-field = Kompas en magneetveld uitlezen
core-permission-detect-ambient-light-levels = Hoeveelheid omgevingslicht meten
core-permission-connect-bluetooth-devices = Verbinden met Bluetooth-apparaten
core-permission-camera = Camera
core-permission-location = Locatie
core-permission-fullscreen = Volledig scherm
core-permission-accelerometer = Versnellingsmeter
core-permission-gyroscope = Gyroscoop
core-permission-magnetometer = Magnetometer
core-permission-bluetooth = Bluetooth

## Mini Apps.

core-miniapp-listing-keeps-app-id = De app-ID van een vermelding kun je niet wijzigen
core-miniapp-only-publisher-edit-listing = Alleen de uitgever kan deze vermelding bewerken
core-miniapp-realtime-unavailable = Realtimeverbinding niet beschikbaar: { $error }
core-miniapp-not-community-channel = Dit is geen communitykanaal
core-miniapp-invalid-mini-app = Ongeldige mini-app: { $error }
core-miniapp-invalid-manifest-too-large = Ongeldig manifest: te groot
core-miniapp-invalid-manifest = Ongeldig manifest: { $error }
core-search-prepare-failed = Zoeken mislukt: { $error }
core-search-query-failed = Zoeken mislukt: { $error }
core-signer-not-answering = Je ondertekenapp reageert niet. Controleer of de app open en online is.
core-signer-undecided = Je ondertekenapp kreeg niet op tijd antwoord. Keur het verzoek daar goed en probeer het opnieuw.
core-signer-relays-unreachable = Geen van de relays van je ondertekenapp is bereikbaar. Controleer je verbinding.
core-signer-declined = Je ondertekenapp heeft dit geweigerd.
core-signer-dismissed = Je ondertekenapp is gesloten voordat er antwoord kwam.
core-signer-needs-foreground = Je ondertekenapp heeft je goedkeuring nodig. Open Vector en probeer het opnieuw.
core-signer-missing = Je ondertekenapp is niet meer geïnstalleerd. Installeer de app opnieuw en probeer het nog eens.
