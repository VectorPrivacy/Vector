### eo: machine-drafted, awaiting review by native speakers.

core-upload-stalled-accepted-nothing-bytes = Alŝuto haltis: { $server } akceptis nenion dum { $seconds } s (senditaj: { $sent } el { $total } bajtoj)

core-upload-stalled-received-all-bytes = Alŝuto haltis: { $server } ricevis ĉiujn { $total } bajtojn, sed ne respondis dum { $seconds } s

core-upload-request-failed = La alŝuta peto malsukcesis: { $error }

core-upload-no-upload-attempts-were = Okazis neniu provo alŝuti la dosieron

core-upload-accepted-upload-but-blob = { $server } akceptis la alŝuton, sed la dosiero ne troveblas tie

core-upload-no-media-server-configured = Neniu aŭdvida servilo estas agordita.

core-upload-accept-files = { $host } ne akceptas dosierojn de la speco { $kind }.

core-upload-refused-files-before = { $host } jam antaŭe rifuzis dosierojn de { $size }.

core-upload-today-upload-allowance-used = Vi atingis la hodiaŭan alŝutlimon de { $host }: { $limit } (jam alŝutita: { $used }). Ĝi renoviĝos je noktomezo laŭ UTC.

core-upload-today-s-upload-allowance-on-is = Vi atingis la hodiaŭan alŝutlimon de { $host }. Ĝi renoviĝos je noktomezo laŭ UTC.

core-upload-storage-full-delete-some = Via spaco ĉe { $host } estas plena ({ $used } el { $limit }). Forigu tie kelkajn dosierojn aŭ uzu alian servilon.

core-upload-storage-full = Via spaco ĉe { $host } estas plena.

core-upload-allows-files-up-account = { $host } permesas al via konto dosierojn ĝis { $limit }.

core-upload-accept-file-large = { $host } ne akceptas tiel grandan dosieron.

core-upload-accept-kind-file = { $host } ne akceptas ĉi tian dosieron.

core-upload-only-takes-uploads-from = { $host } akceptas dosierojn nur de Vector-kontoj, kiujn ĝi konas. { $detail }

core-upload-rate-limiting-try-again = { $host } ricevis tro da petoj de vi; provu denove post { $seconds } s.

core-upload-is-rate-limiting-you-try-again = { $host } ricevis tro da petoj de vi; provu denove post iom da tempo.

core-upload-out-space = { $host } ne plu havas liberan spacon.

core-upload-blocked-file = { $host } blokis ĉi tiun dosieron.

core-upload-vector-checking-time-relays = Vector kontrolas la horon ĉe viaj relajsoj; provu denove post momento.

core-upload-turn-decentralised-clock-settings = Ŝaltu “Malcentra horloĝo” en Agordoj, aŭ agordu la horloĝon de ĉi tiu aparato por aŭtomata ĝisdatigo.

core-upload-rejected-upload-signature-timestamp = { $host } rifuzis la horon en la subskribo de la alŝuto. Eble la horloĝo de ĉi tiu aparato malĝustas.

core-upload-rejected-upload-authorization = { $host } rifuzis la rajtigon de la alŝuto ({ $detail }).

core-upload-hit-internal-error = Ĉe { $host } okazis interna eraro.

core-upload-refused-vector-upload-signature = { $host } rifuzis la alŝutan subskribon de Vector ({ $detail }).

core-upload-having-trouble-http = { $host } havas problemojn (HTTP { $status }).

core-upload-request-failed-short = La alŝuta peto malsukcesis

core-upload-cancelled = Alŝuto nuligita

core-upload-stalled = Alŝuto haltis

core-upload-stopped-accepting-file-mid = { $host } ĉesis akcepti la dosieron meze de la alŝuto.

core-upload-could-not-reached = Ne eblis atingi { $host }.

core-upload-altered-file-instead-storing = { $host } ŝanĝis la dosieron anstataŭ konservi ĝin senŝanĝe.

core-upload-no-media-server-is-configured-add = Neniu aŭdvida servilo estas agordita. Aldonu iun en Agordoj → Reto.

core-upload-no-media-server-accepted = Neniu aŭdvida servilo akceptis la dosieron:

core-upload-i2p-only-media-servers = “Nur I2P” estas ŝaltita, do viaj aŭdvidaj serviloj estas malŝaltitaj.

core-upload-take-uploads-from-account = { $host } ne akceptas dosierojn de ĉi tiu konto.

core-upload-allows-files-up = { $host } permesas dosierojn ĝis { $bytes }.

core-upload-invalid-server-url = Nevalida adreso de servilo: { $error }

core-upload-clock-slow = Laŭ { $host }, la horloĝo de ĉi tiu aparato malfruas je ĉirkaŭ { $span }. { $hint }

core-upload-clock-fast = Laŭ { $host }, la horloĝo de ĉi tiu aparato fruas je ĉirkaŭ { $span }. { $hint }

core-span-seconds = { $count ->
    [one] { $count } sekundo
   *[other] { $count } sekundoj
}

core-span-minutes = { $count ->
    [one] { $count } minuto
   *[other] { $count } minutoj
}

core-span-hours = { $count ->
    [one] { $count } horo
   *[other] { $count } horoj
}

core-span-days = { $count ->
    [one] { $count } tago
   *[other] { $count } tagoj
}

core-media-server-url-cannot-empty = Entajpu adreson

core-media-server-url-must-use-https = La adreso devas komenciĝi per https:// aŭ http://

core-media-server-url-must-include-host = En la adreso mankas la nomo de la servilo

core-media-server-invalid-url = Nevalida adreso: { $error }

core-reaction-message-reached-reaction-limit = Ĉi tiu mesaĝo ne povas havi pli da reagoj

core-reaction-used-all-new-reactions = Vi ne povas aldoni pli da novaj reagoj al ĉi tiu mesaĝo

core-call-calls-not-available = Vokoj ne disponeblas

core-call-voice-available-platform-yet = Voĉo ankoraŭ ne disponeblas en ĉi tiu sistemo

core-call-not-available-platform = Ne disponeblas en ĉi tiu sistemo

core-call-not-valid-npub = Nevalida npub

core-call-leave-voice-channel-first = Unue forlasu la voĉkanalon

core-call-already-call = Vi jam estas en voko

core-call-no-incoming-call-accept = Neniu voko por akcepti

core-call-no-call = Neniu voko

core-call-they-cannot-receive-video = Via kontakto ne povas ricevi videon

core-call-their-vector-cannot-play = La versio de Vector ĉe via kontakto ne povas montri vian videon. Pli nova versio povas.

core-call-screen-recording-off-vector = Ekranregistrado estas malŝaltita por Vector en la sistemaj agordoj

core-voice-not-call = Vi ne estas en ĉi tiu voko

core-voice-unavailable = Voĉo ne disponeblas: { $error }

core-voice-end-call-first = Unue finu vian vokon

core-voice-channel = Tio ne estas voĉkanalo

core-voice-channel-key-hasn-arrived = La ŝlosilo de ĉi tiu kanalo ankoraŭ ne alvenis

core-voice-connect-channel = Vi ne rajtas konektiĝi al ĉi tiu kanalo

core-voice-share-video-channel = Vi ne rajtas montri videon en ĉi tiu kanalo

core-voice-not-in-that-call = Vi ne estas en tiu voko

core-voice-moderator-muted-call = Moderiganto silentigis vin en ĉi tiu voko

core-voice-moderator-deafened-call = Moderiganto surdigis vin en ĉi tiu voko

core-voice-video-ready-call-yet = La video ankoraŭ ne pretas en ĉi tiu voko

core-voice-they-share-video-here = Tiu membro ne rajtas montri videon ĉi tie

core-voice-no-such-channel = Tia kanalo ne ekzistas

core-preset-one-message = { $count ->
    [one] { $count } trafo
   *[other] { $count } trafoj
} en unu mesaĝo

core-preset-window = { $count ->
    [one] { $count } trafo
   *[other] { $count } trafoj
} ene de la elektita tempo

core-preset-trips = Aktiviĝas ĉe { $thresholds }.

core-preset-list-matched-whole-words = { $count ->
    [one] { $count } vorto en la listo. Ĝi trafas nur kiel tuta vorto, krom se vi metas ĝin inter *.
   *[other] { $count } vortoj en la listo. Ili trafas nur kiel tutaj vortoj, krom se vi metas ilin inter *.
}

core-preset-link-domains = Domajnoj de ligiloj

core-preset-blocked-subdomains-included = { $count ->
    [one] { $count } domajno blokita, kun siaj subdomajnoj.
   *[other] { $count } domajnoj blokitaj, kun siaj subdomajnoj.
}

core-preset-same-message-repeated = Ripetado de la sama mesaĝo

core-preset-one-account-posting-same = Unu konto daŭre sendas la samon ene de { $minutes ->
    [one] { $minutes } minuto
   *[other] { $minutes } minutoj
}. Majuskloj, interpunkcio kaj ciferoj ne gravas, do ŝanĝi ilin ne helpas.

core-preset-one-account-posting-the-same-thing = Unu konto daŭre sendas la samon. Majuskloj, interpunkcio kaj ciferoj ne gravas, do ŝanĝi ilin ne helpas.

core-preset-posting-too-fast = Tro rapida skribado

core-preset-one-account-messages-counted = Kiom da mesaĝoj unu konto sendas ene de { $seconds ->
    [one] { $seconds } sekundo
   *[other] { $seconds } sekundoj
}, sendepende de la enhavo.

core-preset-mass-tagging = Amasa menciado

core-preset-how-many-distinct-people = Kiom da MALSAMAJ homoj estas menciitaj en unu mesaĝo. Plurfoja mencio de la sama homo kalkuliĝas unufoje.

core-preset-many-accounts-one-line = Multaj kontoj, unu mesaĝo

core-preset-more-separate-accounts-posting = { $count } aŭ pli da malsamaj kontoj samtempe sendas la saman mesaĝon. Tiel aspektas invado.

core-preset-join-flood = Amasa aliĝado

core-preset-more-joins-within-minutes = { $count } aŭ pli da aliĝoj ene de { $minutes ->
    [one] { $minutes } minuto
   *[other] { $minutes } minutoj
}.

core-preset-new-account = Nova konto

core-preset-joined-less-than-hours = Aliĝis antaŭ malpli ol { $hours ->
    [one] { $hours } horo
   *[other] { $hours } horoj
}.

core-preset-barely-posted = Apenaŭ skribis

core-preset-posted-most = Sendis maksimume { $count ->
    [one] { $count } mesaĝon
   *[other] { $count } mesaĝojn
}.

core-preset-someone-posts-word-from = Iu skribas vorton el via listo.

core-preset-words-catch = Kaptendaj vortoj

core-preset-one-per-line-use = Unu en ĉiu linio. Skribu *vorto* por trafi ankaŭ ene de pli longaj vortoj.

core-preset-someone-posts-link-domain = Iu sendas ligilon al domajno el via listo.

core-preset-domains-block = Blokendaj domajnoj

core-preset-one-per-line-matches = Unu en ĉiu linio. Trafas la domajnon kaj ĝiajn subdomajnojn.

core-preset-one-account-posting-same-thing-over-over = Unu konto daŭre sendas la samon ene de duonhoro. Majuskloj, interpunkcio kaj ciferoj ne gravas, do ŝanĝi ilin ne helpas.

core-preset-one-message-naming-crowd = Unu mesaĝo mencias amason da homoj. Kalkuliĝas malsamaj homoj, do dudek mencioj de unu homo estas unu homo: ĝene, sed ne invado.

core-preset-one-account-posting-faster = Unu konto sendas pli rapide ol homo normale tajpas, sendepende de la enhavo. Kaptas spamanton, kiu ĉiufoje iomete ŝanĝas la tekston.

core-preset-over-how-many-seconds = Ene de kiom da sekundoj

core-preset-span-counts-within-10 = La tempo, dum kiu kalkuliĝas la mesaĝoj. 10 kaptas mallongan ondon, 60 kaptas daŭran inundon.

core-preset-separate-accounts-posting-same = Malsamaj kontoj samtempe sendas la saman mesaĝon. Tiel aspektas invado.

core-preset-vector-defaults = Normaj reguloj de Vector

core-preset-raid-detection-running-here = Protekto kontraŭ invadoj, jam aktiva ĉi tie. Malfermu ĝin por legi ĉiujn regulojn aŭ konservi propran version.

core-preset-swarm-fresh-accounts-posting = Amaso da novaj kontoj, kiuj sendas unu saman mesaĝon

core-preset-built-anti-raid-policy = Enkonstruita regularo kontraŭ invadoj: ĝi frue rimarkas invadon kaj donas al vi liston de suspektatoj por rapida reago.

core-preset-what-these-rules-do = Kion faras ĉi tiuj reguloj

core-preset-every-rule-runs-here = Ĉiuj reguloj aktivaj ĉi tie, laŭorde.

core-preset-how-much-takes-trip = Kiom necesas por aktivigi regulon kaj kiom certa estas la rezulto.

core-preset-scam-links = Trompaj ligiloj

core-preset-blocks-link-shorteners-redirectors = Blokas mallongigitajn kaj alidirektantajn ligilojn, malantaŭ kiuj kaŝas sin trompoj.

core-preset-claim-airdrop-bit-ly = Ricevu vian senpagan kriptomonon ĉe bit.ly/…

core-preset-only-catches-shorteners-bundled = Kaptas nur la mallongigilojn el la enkonstruita listo kaj la domajnojn, kiujn vi aldonas.

core-preset-also-block-these-domains = Bloki ankaŭ ĉi tiujn domajnojn

core-preset-one-per-line-bundled = Unu en ĉiu linio. La enkonstruita listo de mallongigiloj ĉiam validas.

core-preset-never-flag-these-domains = Neniam marki ĉi tiujn domajnojn

core-preset-own-links-docs-anything = Viaj propraj ligiloj, dokumentoj, ĉio, kion vi fidas.

core-preset-no-spam = Sen spamo

core-preset-same-message-over-over = La sama mesaĝo denove kaj denove, de unu konto aŭ de multaj.

core-preset-same-pitch-twelve-times = La sama reklamo, dek du fojojn

core-preset-counts-shapes-not-words = Rigardas la formon, ne la vortojn: ŝanĝi majusklojn, interpunkcion aŭ ciferojn ne helpas al spamanto.

core-preset-word-filter = Vortfiltrilo

core-preset-any-list-words-choose = Ajna listo de vortoj, kun esceptoj por elektitaj kanaloj.

core-preset-spoilers-slurs-scam-phrase = Intrigmalkaŝoj, insultoj aŭ trompfrazo

core-preset-whole-words-default-filtering = Kutime trafas nur tutajn vortojn: filtri “arto” ne tuŝas “karto”.

core-preset-allowed-these-channels = Permesataj en ĉi tiuj kanaloj

core-preset-filter-ignores-these-channels = La filtrilo tute ignoras ĉi tiujn kanalojn.

core-preset-mass-tagging-name = Amasa menciado

core-preset-one-message-names-crowd = Unu mesaĝo, kiu mencias amason anstataŭ unu homon.

core-preset-post-tagging-twelve-people = Mesaĝo, kiu mencias dek du homojn samtempe

core-preset-counts-distinct-people-per = Kalkulas malsamajn homojn en ĉiu mesaĝo: se vi mencias unu homon dudekfoje, tio estas nur unu.

core-preset-announcement-channels-where-tagging = Kanaloj por anoncoj, kie oni intence mencias ĉiujn.

core-preset-rate-limit = Limo de rapideco

core-preset-too-many-messages-too = Tro da mesaĝoj tro rapide de unu konto, sendepende de la enhavo.

core-preset-twelve-messages-ten-seconds = Dek du mesaĝoj en dek sekundoj

core-preset-counts-messages-not-content = Kalkulas mesaĝojn, ne enhavon: rapida tajpanto en vigla kanalo povas aktivigi ĝin, do provu antaŭ ol ŝalti.

core-preset-start-from-scratch = Komenci de nulo

core-preset-empty-policy-name-add = Malplena regularo. Nomu ĝin, aldonu regulojn kaj provu ĝin, antaŭ ol io ajn ekfunkcias.

core-preset-whatever-community-actually-needs = Kion ajn ĉi tiu komunumo vere bezonas

core-preset-policy-no-rules-catches = Regularo sen reguloj kaptas nenion, kaj la provo diros tion al vi.

core-preset-policy-name = Nomo de la regularo

core-preset-what-will-see-list = Kion vi vidos en la listo.

core-preset-add-many-like-any = Aldonu kiom ajn vi volas. Eĉ unu sola sufiĉas por marki iun.

core-preset-these-channels-ignored-entirely = Ĉi tiuj kanaloj estas tute ignorataj.

core-preset-new-policy = Nova regularo

core-preset-words = Vortoj

core-preset-patterns = Regulaj esprimoj

core-preset-rules = Reguloj

core-preset-expressions = { $count ->
    [one] { $count } esprimo komparata kun ĉiu mesaĝo.
   *[other] { $count } esprimoj komparataj kun ĉiu mesaĝo.
}

core-preset-hits = { $count ->
    [one] { $count } trafo
   *[other] { $count } trafoj
}

core-preset-then = { $first }, poste { $next }

core-policy-posted-same-message-other = Sendis la saman mesaĝon kiel { $count ->
    [one] { $count } alia membro
   *[other] { $count } aliaj membroj
}: “{ $quoted }”

core-policy-joined-burst = Aliĝis en ondo de { $count } samtempaj aliĝoj

core-policy-barely-posted = Apenaŭ skribis

core-policy-repeated-one-message-times = { $count ->
    [one] Ripetis unu mesaĝon unufoje
   *[other] Ripetis unu mesaĝon { $count } fojojn
}

core-policy-posted-flagged-link = Sendis { $count ->
    [one] { $count } markitan ligilon
   *[other] { $count } markitajn ligilojn
}

core-policy-posted-flagged-link-s = Sendis { $count ->
    [one] { $count } markitan ligilon
   *[other] { $count } markitajn ligilojn
}: { $domains }

core-policy-used-time = Uzis “{ $name }” { $count ->
    [one] (unufoje)
   *[other] ({ $count } fojojn)
}

core-policy-matched-rule = Trafis regulon: { $rule }

core-policy-long-standing-member = Longtempa membro

core-policy-sent-messages = Sendis { $count ->
    [one] { $count } mesaĝon
   *[other] { $count } mesaĝojn
} en { $seconds } s

core-raid-community-owner = Posedanto de la komunumo

core-raid-holds-role = Havas rolon

core-raid-posted-same-message-other = Sendis la saman mesaĝon kiel { $count ->
    [one] { $count } alia membro
   *[other] { $count } aliaj membroj
}

core-raid-joined-last-24h = Aliĝis en la lastaj 24 horoj

core-raid-never-posted = Neniam skribis

core-raid-only-message = Nur { $count ->
    [one] { $count } mesaĝo
   *[other] { $count } mesaĝoj
}

core-raid-repeats-one-message = Ripetas unu mesaĝon

core-raid-long-standing-active-member = Longtempa, aktiva membro

core-raid-varied-conversation-history = Skribis diversajn mesaĝojn

core-community-svg-supported-community-icons = SVG ne uzeblas por la bildeto aŭ rubando de komunumo

core-community-relay-stopped-answering = La relajso ĉesis respondi

core-community-still-connecting-wait-moment = { $network } ankoraŭ konektiĝas. Atendu momenton kaj provu denove.

core-community-none-community-relays-reachable = Neniu relajso de ĉi tiu komunumo atingeblas per { $network }.

core-community-no-relay-accepted-event = Neniu relajso akceptis la ŝanĝon

core-community-no-relay-accepted-the-event-within = Neniu relajso akceptis la ŝanĝon ene de { $seconds } s

core-community-only-community-staff-hold = Nur la teamo de la komunumo havas ĝian skriboŝlosilon; petu administranton denove sendi vian promocion

core-community-already-invite-link-labeled = Vi jam havas invitligilon kun la nomo “{ $label }”. Elektu alian nomon.

core-community-needs-permission = Por ĉi tio ({ $action }) necesas la permeso “{ $permission }”

core-community-category-needs-name = Kategorio bezonas nomon

core-community-holds-most-categories = Komunumo povas havi maksimume { $max } kategoriojn

core-community-no-room-another-category = Ne plu estas loko por alia kategorio

core-community-no-room-between-those = Ne estas loko inter tiuj kategorioj

core-community-no-room-between-those-channels = Ne estas loko inter tiuj kanaloj

core-community-category-sets-own-permissions = Ĉi tiu kategorio havas proprajn permesojn, do por krei kanalon en ĝi vi bezonas tie la permeson “Administri rolojn”

core-community-duplicate-private-channel-read = Vi ne povas duobligi privatan kanalon, kiun vi ne povas legi

core-community-channel-permissions-set-above = Ĉi tiu kanalo havas permesojn super viaj roloj, do nur iu super vi povas duobligi ĝin

core-community-channel-made-but-not = La kanalo estas kreita, sed ne ĉio kopiiĝis al ĝi: { $error }

core-community-no-room-order-these = Ne estas loko por tia ordo

core-community-making-channel-private-needs = Por fari kanalon privata, la komunumo devas uzi la novajn rolojn

core-community-only-edit-private-channel = Vi povas redakti nur privatajn kanalojn, kiujn vi povas legi
core-community-turn-view-channel-back = Reŝaltu “Vidi kanalon” por ĉiuj antaŭ ol publikigi ĉi tiun kanalon

core-community-channel-public-every-member = La kanalo estas publika: ĉiu membro jam povas legi ĝin

core-community-channel-is-public-every-member-already = La kanalo estas publika: ĉiu membro jam povas legi ĝin

core-community-not-authorized-manage-channel = Vi ne rajtas administri la aliron al ĉi tiu kanalo

core-community-channel-no-permission-less = La kanalo ne havas simplan alirrolon, kiun oni povus doni

core-community-channel-public-there-no = La kanalo estas publika, do ne eblas forpreni aliron

core-community-owner-supreme-cannot-removed = La posedanton de la komunumo neniu povas forigi

core-community-channel-access-role-not = La alirrolo de ĉi tiu kanalo ankoraŭ ne alvenis; provu denove post iom da tempo

core-community-we-hold-no-key = Vi ne havas la ŝlosilon de ĉi tiu kanalo, do ne eblas renovigi ĝin

core-community-roster-read-whole-no = Ne eblis legi la tutan liston de membroj kaj roloj, do ankoraŭ neniu kanalo ricevis novan ŝlosilon

core-community-the-roster-couldn-t-be-read = Ne eblis legi la tutan liston de membroj kaj roloj, do ankoraŭ neniu kanalo ricevis novan ŝlosilon; Vector baldaŭ provos denove

core-community-too-many-invite-links = Estas tro da invitligiloj por sinkronigi: unue nuligu kelkajn aŭ lasu ilin eksvalidiĝi

core-community-private-channel-key-not = La ŝlosilo de ĉi tiu privata kanalo ankoraŭ ne alvenis

core-community-copy-invite-list-read = Ne eblis legi unu kopion de via listo de invitoj, do ĝi ne estas anstataŭigita: { $error }

core-community-channel-pins-sealed-under = La alpinglitaj mesaĝoj de ĉi tiu kanalo estas ĉifritaj per ŝlosilo, kiun vi ne havas; nova alpinglo forigus ilin

core-community-channel-already-holds-pins = Ĉi tiu kanalo jam havas { $max } alpinglitajn mesaĝojn; unue malalpinglu iun
core-dm-already-holds-pins = Ĉi tiu babilo jam havas { $max } alpinglitajn mesaĝojn. Unue malalpinglu iun.

core-community-message-not-found-device = La mesaĝo ne troviĝas en ĉi tiu aparato

core-community-message-wrap-no-longer = La relajsoj de ĉi tiu komunumo ne plu havas la mesaĝon

core-community-message-from-key-epoch = La mesaĝo uzas malnovan ŝlosilon, kiun ĉi tiu aparato ne plu havas

core-community-message-seal-form-cannot = Mesaĝon de ĉi tiu speco ne eblas alpingli

core-community-message-proof-did-not = Ne eblis konfirmi, ke ĉi tiu mesaĝo estas aŭtenta

core-community-message-from-root-epoch = La mesaĝo uzas malnovan ŝlosilon de la komunumo, kiun ĉi tiu aparato ne plu havas

core-community-no-invite-list-found = Neniu listo de invitoj troviĝis, do estas nenio por nuligi

core-community-control-plane-read-whole = Ne eblis tute legi la administrajn datumojn de la komunumo

core-community-invite-expired = Ĉi tiu invito eksvalidiĝis

core-community-invite-link-been-revoked = Ĉi tiu invitligilo estas nuligita

core-community-invite-bundle-not-found = La relajsoj ne havas ĉi tiun inviton

core-community-timed-out-here-until = Vi ne povas skribi ĉi tie ĝis { $time }

core-community-not-authorized-kick-member = Vi ne rajtas forpeli ĉi tiun membron

core-community-only-time-out-members = Vi povas portempe silentigi nur membrojn sub vi, kaj nur kun la permeso “Portempe silentigi membrojn”

core-community-nickname-hold-line-breaks = Kromnomo ne povas enhavi linisaltojn aŭ stirsignojn

core-community-nickname-most-characters = Kromnomo povas havi maksimume { $max } signojn

core-community-change-nickname-here = Vi ne rajtas ŝanĝi vian kromnomon ĉi tie

core-community-only-change-nicknames-members = Vi povas ŝanĝi nur la kromnomojn de membroj sub vi, kaj nur kun la permeso “Administri kromnomojn”

core-community-do-not-outrank-member = Via rolo ne estas super tiu de ĉi tiu membro

core-community-rescuing-stranded-members-requires = Nur la posedanto aŭ iu kun la permeso “Forbari membrojn” povas revenigi membrojn, kiuj perdis la kontakton

core-community-rescue-requires-split-community = Revenigi membrojn eblas nur, kiam la komunumo disiĝis

core-community-dissolved-accepts-no-new = Ĉi tiu komunumo estas malfondita, do ne plu eblas moderigi ĝin

core-community-hide-message-channel = Vi ne rajtas kaŝi tiun mesaĝon en ĉi tiu kanalo

core-community-hide-system-channel = Vi ne rajtas kaŝi sistemajn mesaĝojn en ĉi tiu kanalo

core-community-only-owner-dissolve-community = Nur la posedanto povas malfondi komunumon

core-community-been-dissolved-cannot-founded = Ĉi tiu komunumo estas malfondita; ne eblas refondi ĝin

core-community-founding-requires-ban-permission = Por refondi la komunumon vi bezonas la permeson “Forbari membrojn” kaj rolon super tiuj de ĉiuj forigotaj membroj

core-community-control-plane-too-deep = La administraj datumoj de la komunumo nun estas tro ampleksaj por tralegi ilin; la refondo haltis, por ke neniu membro perdiĝu.

core-community-do-member = Vi ne rajtas fari tion al ĉi tiu membro

core-community-move-them-voice-channel = Movu la membron al voĉkanalo

core-community-banned-from-community = Vi estas forbarita el ĉi tiu komunumo

core-community-fragment-would-not-open = Unu parto de la datumoj ne malfermeblas, kaj eble ĝi estas la plej nova kopio. Nenio estas konservita.

core-community-no-relay-we-write = Neniu el la relajsoj, al kiuj vi skribas, respondis

core-community-hold-fragments-refusing-rewrite = Nur { $count } el { $total } partoj legeblas. Nenio estas ŝanĝita, por ke nenio perdiĝu.

core-community-tombstone-published-but-relays = La malfondo estas sendita, sed ĝi ankoraŭ ne aperas ĉe la relajsoj

core-community-admin-rights-synced-device = Viaj administraj rajtoj ankoraŭ ne sinkroniĝis en ĉi tiu aparato. Remalfermu la komunumon kaj provu denove.

core-community-founded-mid-action-epoch = La komunumo intertempe refondiĝis (epoko { $old } → { $new }); provu denove

core-community-hold-community-staff-write = Vi ne havas la teaman skriboŝlosilon de ĉi tiu komunumo, do vi ankoraŭ ne povas aldoni iun al la teamo

core-community-held-staff-write-key = La teama skriboŝlosilo de ĉi tiu komunumo estas difektita; resinkronigu antaŭ ol aldoni iun al la teamo

core-community-only-community-owner-grant = Nur la posedanto de la komunumo povas doni @admin

core-community-only-community-owner-revoke = Nur la posedanto de la komunumo povas forpreni @admin

core-community-managing-roles-needs-manage = Por administri rolojn vi bezonas la permeson “Administri rolojn”

core-community-role-current-state-could = Ne eblis ricevi la nunan staton de ĉi tiu rolo; provu denove, kiam la relajsoj respondos

core-community-holds-most-roles = Komunumo povas havi maksimume { $max } rolojn

core-community-there-no-room-beneath = Ne estas loko por nova rolo sub la via; unue reordigu la rolojn

core-community-give-role-permissions-hold = Vi ne povas doni al rolo permesojn, kiujn vi mem ne havas

core-community-only-edit-roles-beneath = Vi povas redakti nur rolojn sub la via

core-community-role-channel-changed-once = Post la kreo de rolo ne eblas ŝanĝi ĝian kanalon

core-community-move-permissions-hold = Vi ne povas movi “{ $role }”: ĝi havas permesojn, kiujn vi ne havas

core-community-still-uses-legacy-roster = Ĉi tiu komunumo ankoraŭ uzas la malnovan sistemon de roloj

core-community-roles-read-try-again = Ne eblis legi la rolojn de la komunumo; provu denove

core-community-no-room-left-bottom = Ne plu estas loko malsupre; unue reordigu la rolojn

core-community-only-move-roles-beneath = Vi povas movi nur rolojn sub la via, kaj nur al loko sub la via

core-community-no-room-between-those-roles-move = Ne estas loko inter tiuj roloj; unue movu najbaran rolon

core-community-moving-there-would-take = Se vi movos “{ $role }” tien, ĝin perdos membroj, al kiuj vi ne povas redoni ĝin

core-community-only-delete-roles-beneath = Vi povas forigi nur rolojn sub la via

core-community-give-everyone-permissions-hold = Vi ne povas doni al ĉiuj permesojn, kiujn vi mem ne havas

core-community-only-channel-permissions-set = Por unuopa kanalo eblas agordi nur kanalajn permesojn

core-community-no-such-channel-category = Tia kanalo aŭ kategorio ne ekzistas

core-community-owner-holds-every-permission = La posedanto ĉie havas ĉiujn permesojn

core-community-only-set-permissions-hold = Vi povas agordi nur permesojn, kiujn vi mem havas, por roloj kaj membroj sub vi

core-community-syncing-swaps-permissions-set = La sinkronigo ŝanĝus permesojn, kiujn vi ne rajtas agordi; petu iun, kiu rajtas

core-community-change-who-see-private = Vi ne povas ŝanĝi, kiu vidas ĉi tiun privatan kanalon: vi mem ne havas aliron al ĝi.

core-community-device-hold-channel-key = Ĉi tiu aparato ne havas la ŝlosilon de tiu kanalo

core-community-active-signer-account = La nuna subskribilo ne apartenas al ĉi tiu konto

core-community-roster-read-whole-no-key-delivered = Ne eblis legi la tutan liston de membroj kaj roloj; neniu ŝlosilo estas sendita

core-community-only-owner-moves-community = Nur la posedanto povas ŝanĝi komunumon al la novaj roloj

core-community-already-uses-new-roles = Ĉi tiu komunumo jam uzas la novajn rolojn

core-community-moves-new-roles-most = Por ŝanĝi al la novaj roloj, komunumo povas havi maksimume { $max } kanalojn

core-community-too-many-roles-carry = Estas tro da roloj por transpreni

core-community-the-control-plane-couldn-t-be = Ne eblis tute legi la administrajn datumojn de la komunumo; nenio ŝanĝiĝis

core-community-member-holds-permissions-their = Ĉi tiu membro havas permesojn, kiujn vi ne havas, do vi ne povas konservi ties decidojn; petu iun, kiu havas ilin

core-community-member-decided-more-than = Ĉi tiu membro faris pli da decidoj, ol eblas konservi en unu listo; nenio ŝanĝiĝis

core-community-member-earlier-record-being = La relajsoj nun ne donas la pli fruajn decidojn de ĉi tiu membro; nenio ŝanĝiĝis, provu denove post iom da tempo

core-community-only-owner-sets-owner = La rolojn de la posedanto povas ŝanĝi nur la posedanto mem

core-community-owner-holds-roles-only = La posedanto povas havi rolojn nur en la nova sistemo de roloj

core-community-only-change-roles-members = Vi povas ŝanĝi nur la rolojn de membroj sub vi

core-community-grant-beneath-own-role = Vi ne povas doni “{ $role }”: ĝi ne estas sub via propra rolo

core-community-remove-beneath-own-role = Vi ne povas forpreni “{ $role }”: ĝi ne estas sub via propra rolo

core-community-member-holds-most-roles = Membro povas havi maksimume { $max } rolojn

core-community-give-opens-access-someone = Vi ne povas doni ĉi tion ({ $what }), ĉar ĝi malfermas kanalojn, al kiuj vi mem ne havas aliron ({ $channels }). Petu iun kun aliro, aŭ unue mem ricevu aliron.

core-community-member-current-grant-could = Ne eblis ricevi la nunajn rolojn de ĉi tiu membro; provu denove, kiam la relajsoj respondos

core-community-editing-banlist-needs-ban = Por ŝanĝi la liston de forbaritoj vi bezonas la permeson “Forbari membrojn”

core-community-you-do-not-outrank-a-member = Via rolo ne estas super tiu de iu, kiun vi volas forbari

core-community-private-channel-details-sealed = La detaloj de ĉi tiu privata kanalo estas ĉifritaj per ŝlosilo, kiu mankas en ĉi tiu aparato

core-community-history-read-full-try = Ne eblis tute legi la historion de ĉi tiu komunumo; provu denove post momento

core-move-relay-address = { $address } ne estas adreso de relajso

core-move-community-needs-least-one = Komunumo bezonas almenaŭ unu relajson

core-move-community-lists-most-relays = Komunumo povas havi maksimume { $max } relajsojn

core-move-answer = { $relay } ne respondis

core-move-account-changed-during-move = La konto ŝanĝiĝis dum la translokigo

core-move-accept-which-concord-community = { $relay } ne akceptas ion, kion komunumo bezonas ({ $what }), do nenio ŝanĝiĝis. Ĝia respondo: { $error }

core-move-rate-limiting-check-relay = Dum la kontrolo ĝi limigis la nombron de petoj. Relajso, kiu sub ŝarĝo forĵetas jam akceptitajn mesaĝojn, perdus mesaĝojn de ĉi tiu komunumo en viglaj momentoj.

core-move-said-saved-test-but = { $relay } diris, ke ĝi konservis testaĵon ({ $what }), sed ne redonas ĝin, do nenio ŝanĝiĝis.{ $load }

core-move-only-reached-over-device = { $relay } atingeblas nur per { $kind }, kiun ĉi tiu aparato nun ne uzas. Tial ne eblis kontroli ĝin, kaj nenio ŝanĝiĝis.

core-move-checking = Kontrolado de { $relay }

core-move-checking-relays = Kontrolado de { $count ->
    [one] { $count } relajso
   *[other] { $count } relajsoj
}

core-move-copying-message-history-far = Kopiado de malnovaj mesaĝoj (ĝis nun: { $count })

core-move-refused-some-message-history = { $relay } rifuzis kelkajn malnovajn mesaĝojn ({ $error })

core-move-catching-up-anything-posted = Kopiado de mesaĝoj senditaj intertempe

core-move-channel-histories-read-whole = Ne eblis legi la plenan historion de { $count ->
    [one] { $count } kanalo
   *[other] { $count } kanaloj
} ĉe la malnovaj relajsoj, do kelkaj malnovaj mesaĝoj eble mankos ĉe la novaj

core-move-reading-community-from-relays = Legado de la komunumo ĉe ĝiaj relajsoj

core-move-none-relays-could-read = Neniun el ĝiaj relajsoj eblis legi

core-move-read-end = Ne eblis legi ĝisfine de { $relay }

core-move-read-whole = Ne eblis tute legi ĝin

core-move-community-rules-read-full = Ne eblis tute legi la regulojn de ĉi tiu komunumo ({ $error }), do nenio ŝanĝiĝis.

core-move-parts-community-history-read = Ne eblis tute legi { $count ->
    [one] { $count } parton
   *[other] { $count } partojn
} de la historio de la komunumo ĉe ĝiaj malnovaj relajsoj

core-move-copying-community-structure = Kopiado de la strukturo de la komunumo

core-move-accept-all-community-events = { $relay } ne akceptis ĉiujn datumojn de la komunumo, do nenio ŝanĝiĝis. Ĝia respondo: { $error }

core-move-confirming-holds = Kontrolado, ĉu { $relay } havas ĉion

core-move-accepted-community-events-but = { $relay } akceptis la datumojn de la komunumo, sed ne redonas ĉiujn, do nenio ŝanĝiĝis.

core-move-announcing-move = Anoncado de la translokigo

core-move-community-no-longer-held = Vi ne plu estas en ĉi tiu komunumo

core-move-community-relays-changed-while = La relajsoj de la komunumo ŝanĝiĝis dum la translokigo, do nenio estas anoncita; provu denove

core-move-none-current-relays-took = Neniu el la nunaj relajsoj akceptis la anoncon, do la membroj ne povus ekscii pri la translokigo. Nenio ŝanĝiĝis ({ $error })

core-move-take-announcement = { $relay } ne akceptis la anoncon ({ $error })

core-move-updating-community-list = Ĝisdatigo de via listo de komunumoj

core-channel-join-calls-channel = Vi ne rajtas aliĝi al vokoj en ĉi tiu kanalo

core-channel-only-channel-writers-post = Vi ne rajtas skribi en ĉi tiu kanalo

core-crypto-account-changed-before-write = La konto ŝanĝiĝis antaŭ la konservo; ĝia ŝlosilo ne plu estas malŝlosita

core-crypto-decryption-failed-wrong-key = Ne eblis malĉifri (malĝusta ŝlosilo aŭ difektitaj datumoj)

core-crypto-account-key-derivation-from = La protekto de ĉi tiu konto venas de pli nova Vector; ĝisdatigu por malŝlosi ĝin

core-crypto-account-key-derivation-record = La ŝlosildatumoj de ĉi tiu konto estas difektitaj

core-crypto-account-encryption-changed-while = La ĉifrado de ĉi tiu konto ŝanĝiĝis dum la malŝloso; entajpu vian PIN denove

core-crypto-incorrect-password = Malĝusta pasvorto

core-crypto-encryption-failed = Ne eblis ĉifri: { $error }

core-crypto-file-too-large-encrypt = La dosiero estas tro granda por unu aldonaĵo (pli ol 64 GiB)

core-crypto-refusing-download-name-outside = Rifuzita: la dosiernomo kondukas ekster la elŝutan dosierujon

core-crypto-file-changed-while-being = La dosiero ŝanĝiĝis dum la sendado. Aldonu ĝin denove por sendi ĝin.

core-delete-account-changed-before-deletion = La konto ŝanĝiĝis antaŭ ol la forigo estis subskribita

core-emoji-pack-not-found-any = Neniu relajso havas la emoĝiaron

core-emoji-equip-most-packs-remove = Vi povas uzi maksimume { $max } emoĝiarojn. Forigu unu por aldoni alian.

core-emoji-pack-hold-most-emojis = Emoĝiaro povas enhavi maksimume { $max } emoĝiojn.

core-emoji-cannot-delete-pack-own = Vi ne povas forigi emoĝiaron, kiu ne estas via

core-emoji-account-swapped-during-reorder = La konto ŝanĝiĝis dum la reordigo, do ĝi estas nuligita

core-send-too-large-send-once = Tro granda por sendi: post ĉifrado { $size }, sed relajsoj akceptas maksimume 64 KB

core-send-read-file = Ne eblis legi la dosieron: { $error }

core-send-upload-failed = Ne eblis alŝuti:

core-send-upload-failed-error = Ne eblis alŝuti: { $error }

core-send-no-relay-accepted-message = Neniu relajso akceptis la mesaĝon.

core-send-failed-send-dm-after = Ne eblis sendi la mesaĝon post { $max } provoj (neniu relajso akceptis ĝin)

core-send-invalid-npub = Nevalida npub: { $error }

core-i2p-service-port-i2p-sam = La servo ĉe la pordo { $port } ne estas SAM-ponto de I2P.

core-i2p-sam-port = SAM { $version } ĉe la pordo { $port }

core-i2p-not-answering = Ne respondas

core-i2p-building = Konstruado… { $seconds } s

core-i2p-off-i2p-only = Malŝaltita (Nur I2P)

core-i2p-no-outproxy-answering = Neniu elira prokurilo respondas

core-i2p-through = Per { $name }

core-i2p-not-used-yet = Ankoraŭ ne uzita

core-i2p-reach-i2p-router-127 = Ne eblas atingi vian I2P-enkursigilon ĉe 127.0.0.1:{ $port }.

core-i2p-router-open-session = Via enkursigilo ne povis malfermi seancon: { $error }

core-i2p-lost-i2p-session-reconnecting = La I2P-seanco perdiĝis. Rekonektado.

core-i2p-refused-port = Rifuzis la pordon { $port } ({ $code })

core-i2p-busy = Okupita ({ $code })

core-i2p-router-closed-session = La enkursigilo fermis la seancon

core-i2p-router-closed-connection = La enkursigilo fermis la konekton

core-i2p-no-router-answered-port = Neniu enkursigilo respondis ĉe la pordo { $port }

core-i2p-found-router-sam = Enkursigilo trovita. SAM { $version }.

core-i2p-no-router-answered-on-this-port = Neniu enkursigilo respondis ĉe ĉi tiu pordo.

core-i2p-port-sam-bridge = Ĉe ĉi tiu pordo ne estas SAM-ponto.

core-i2p-router-asks-sam-username = Via enkursigilo petas uzantnomon kaj pasvorton por SAM.

core-i2p-router-turned-down-sam = Via enkursigilo rifuzis la uzantnomon aŭ pasvorton por SAM.

core-i2p-router-sam-too-old = La SAM de via enkursigilo estas tro malnova. Vector bezonas version 3.2 aŭ pli novan.

core-i2p-router-speaks-sam-vector = Via enkursigilo uzas SAM { $version }. Vector bezonas version 3.2 aŭ pli novan.

core-i2p-looking = Serĉado…

core-i2p-tunnels = Tuneloj

core-i2p-ready = Preta

core-i2p-waiting = Atendado…

core-image-svg-images-supported-use = SVG-bildoj ne uzeblas; uzu PNG, JPEG, GIF aŭ WebP

core-image-not-image-vector-read = Vector ne povas legi ĉi tiun bildon (uzeblas PNG, JPEG, GIF kaj WebP)

core-image-read-strip-metadata = Ne eblis legi ĉi tiun bildon ({ $format }) por forigi ĝiajn metadatumojn

core-image-x-too-many-pixels = Ĉi tiu bildo havas { $width }x{ $height } rastrumerojn: tro multe por rekodi ĝin

core-image-brought-under-kb = Ne eblas malgrandigi ĉi tiun bildon sub { $size } KB

core-image-gif-declares-x-canvas = Ĉi tiu GIF havas grandon de { $width }x{ $height }; la maksimumo estas 4096x4096

core-inbox-i2p-only-their-inbox = “Nur I2P” estas ŝaltita, do la ricevaj relajsoj de via kontakto estas malŝaltitaj.

core-inbox-their-inbox-relays-only = La ricevaj relajsoj de via kontakto atingeblas nur per { $network }.

core-inbox-none-their-inbox-relays = Neniu riceva relajso de via kontakto atingeblas per ĉi tiu reto.

core-inbox-i2p-only-vector-find = “Nur I2P” estas ŝaltita, do Vector ne povas trovi la ricevajn relajsojn de via kontakto.

core-inbox-vector-find-their-inbox = Vector ne povas trovi la ricevajn relajsojn de via kontakto per ĉi tiu reto.

core-app-dms-no-per-message = Por unuopa rekta mesaĝo ne eblas agordi apartan tempon ĝis memforigo

core-app-only-own-author-withdraw = Vi povas forigi nur viajn proprajn reagojn

core-app-empty-image-file = La bilddosiero estas malplena

core-app-no-blossom-servers-configured = Neniu Blossom-servilo estas agordita

core-app-not-vector-invite-link = Tio ne estas invitligilo de Vector

core-app-community-been-dissolved-invite = Ĉi tiu komunumo estas malfondita, do la invito estas forigita

core-app-npub-hex-pubkey = { $bot } ne estas npub nek deksesuma publika ŝlosilo

core-app-empty-file = La dosiero estas malplena

core-app-community-been-dissolved = Ĉi tiu komunumo estas malfondita

core-app-reacted-message-not-found = La mesaĝo, al kiu vi reagis, ne troviĝis

core-app-message-not-found-already = La mesaĝo ne troviĝis (eble jam forigita)

core-app-no-such-channel-community = Tia kanalo ne ekzistas en ĉi tiu komunumo

core-app-private-channel-no-key = Ĉi tiu privata kanalo ankoraŭ ne havas ŝlosilon (nova ŝlosilo estas survoje)

core-app-moderation-tools-require-concord = La moderigiloj funkcias nur en komunumoj de Concord v2

core-app-policies-require-concord-v2 = Regularoj funkcias nur en komunumoj de Concord v2

core-app-policy-exceeds-maximum-document = La regularo superas la maksimuman grandon

core-app-none-relays-answered = Neniu el viaj relajsoj respondis

core-app-founding-requires-concord-v2 = Refondi eblas nur komunumojn de Concord v2

core-app-kicking-requires-concord-v2 = Forpeli membrojn eblas nur en komunumoj de Concord v2

core-app-pins-only-available-concord = Alpingli eblas nur en komunumoj de Concord v2

core-app-message-not-pinned = Tiu mesaĝo ne estas alpinglita

core-app-pin-carries-no-attachment = Ĉi tiu alpinglita mesaĝo ne havas aldonaĵon

core-app-roles-need-concord-v2 = Roloj funkcias nur en komunumoj de Concord v2

core-app-new-roles-channel-access = Kun la novaj roloj, la aliron oni agordas en la kanalo mem

core-app-needs-concord-v2-community = Tio funkcias nur en komunumoj de Concord v2

core-app-rescuing-requires-concord-v2 = Revenigi membrojn eblas nur en komunumoj de Concord v2

core-app-community-image-url-refused = La adreso de la komunuma bildo estas rifuzita: { $error }

core-app-community-image-too-large = La bildo de la komunumo estas tro granda

core-app-community-image-failed-integrity = La bildo de la komunumo estas difektita aŭ ŝanĝita

core-app-relay-address = { $relay } ne estas adreso de relajso

core-app-voice-relay-https-address = { $relay }: la adreso de voĉa relajso devas komenciĝi per https://

core-app-most-voice-relays = Maksimume { $max } voĉaj relajsoj

core-app-join-leave-messages-go = Mesaĝoj pri aliĝoj kaj foriroj povas aperi nur en tekstkanalo

core-app-new-members-start-public = Novaj membroj devas komenci en publika tekstkanalo aŭ forumo

core-app-send-uncompressed-share = { $error }; por sendi ĝin senŝanĝe, sendu ĝin nedensigita

core-app-invalid-nsec = Nevalida nsec: { $error }

core-media-file-changed-while-being = La dosiero ŝanĝiĝis dum la translokigo

core-media-keep-file = Ne eblis konservi la dosieron: { $error }

core-net-only-http-urls-allowed = Nur HTTP(S)-adresoj estas permesataj

core-net-private-internal-ip-addresses = Privataj kaj internaj IP-adresoj ne estas permesataj

core-net-local-hostnames-not-allowed = Lokaj servilnomoj ne estas permesataj

core-net-vector-open-local-proxy = Vector ne povis malfermi sian lokan prokurilon.

core-net-network-changed = La reto ŝanĝiĝis.

core-embed-not-post-article-video = Tio ne kondukas al afiŝo, artikolo aŭ video

core-embed-not-found-any-relay = Neniu relajso havas ĝin

core-embed-repost-say-what-reposted = Ĉi tiu diskonigo ne indikas, kion ĝi diskonigas

core-embed-reposted-post-wasn-found = La diskonigita afiŝo ne troviĝis

core-embed-unsupported-nostr-event-kind = Nekonata Nostr-enhavo (speco { $kind })

core-notify-sent-message = Sendis mesaĝon

core-notify-sent-you-a-message = Sendis al vi mesaĝon

core-notify-new-message = Nova mesaĝo

core-notify-received-message = Vi ricevis mesaĝon

core-pins-pin-up-chats-unpin = Vi povas alpingli maksimume { $max } babilojn; unue malalpinglu iun

core-pins-chat-not-pinned = Tiu babilo ne estas alpinglita

core-profile-relays-one-vector-read = Vector ne povas legi vian profilon ĉe la relajsoj, do ĝi restis senŝanĝa

core-profile-find-profile-relays = Via profilo ne troviĝis ĉe viaj relajsoj

core-profile-read-profile-from-relays = Ne eblis legi vian profilon ĉe viaj relajsoj

core-rail-arranged-newer-version-vector = La kolumnon de komunumoj aranĝis pli nova versio de Vector

core-rail-holds-most-folders = La kolumno de komunumoj povas havi maksimume { $max } dosierujojn

core-rail-no-such-folder = Tia dosierujo ne ekzistas

core-rail-no-such-row = Tia ero ne ekzistas

core-rail-no-such-community = Tia komunumo ne ekzistas

core-download-file-exceeds-maximum-download = La dosiero superas la maksimuman grandon por elŝuto

core-download-cancelled = Elŝuto nuligita

core-download-failed-prepare-download = Ne eblis prepari la elŝuton

core-download-failed-save-download = Ne eblis konservi la elŝuton

core-expiry-message-already-expired = Tiu mesaĝo jam memforiĝis

core-signer-network-changed-try-again = La reto ŝanĝiĝis. Provu denove.

core-signer-connected-yet = Via subskribilo ankoraŭ ne konektiĝis.

core-signer-invalid-bunker-url = Nevalida bunker-adreso: { $error }

core-start-pinned = Tion ne eblas alpingli

core-start-pins-were-arranged-newer = Viajn alpinglaĵojn aranĝis pli nova Vector; ĝisdatigu por ŝanĝi ilin

core-start-holds-up-pins = La ĉefa menuo povas havi maksimume { $max } alpinglaĵojn

core-sync-archive-full-chats = La arkivo estas plena ({ $max } babiloj)

core-sync-still-syncing-settings-try = Viaj agordoj ankoraŭ sinkroniĝas; provu denove post momento

core-sync-list-full-would-no = Ĉi tiu listo estas plena: se ĝi estus pli longa, ne plu eblus sinkronigi ĝin

core-tor-exit-timed-out-reaching = La Tor-elirejo tro longe ne ricevis respondon de ĉi tiu servilo.

core-tor-timed-out-building-path = Tor ne sukcesis ĝustatempe konstrui vojon. Provu denove.

core-tor-server-refused-connection-from = Ĉi tiu servilo rifuzis la konekton el Tor.

core-tor-no-tor-exit-allows = Neniu Tor-elirejo permesas ĉi tiun pordon.

core-tor-exit-find-server = La Tor-elirejo ne trovis ĉi tiun servilon.

core-tor-exit-reach-server = La Tor-elirejo ne povis atingi ĉi tiun servilon.

core-tor-server-closed-connection = Ĉi tiu servilo fermis la konekton.

core-tor-relays-busy-try-again = La relajsoj de Tor estas okupitaj. Provu denove.

core-tor-onion-service-found = Ĉi tiu onion-servo ne troveblas.

core-tor-onion-service-online-right = Ĉi tiu onion-servo nun estas eksterreta.

core-tor-reach-onion-service = Ne eblis atingi ĉi tiun onion-servon.

core-tor-onion-service-answered-incorrectly = Ĉi tiu onion-servo respondis malĝuste.

core-tor-onion-service-needs-key = Ĉi tiu onion-servo postulas ŝlosilon, kiun Vector ne havas.

core-tor-onion-address-valid = Tiu onion-adreso ne estas valida.

core-tor-reach-server = Tor ne povis atingi ĉi tiun servilon.

core-tor-needs-data-directories = Tor bezonas siajn datumdosierujojn.

core-tor-timed-out-after = Tor ne respondis ene de { $seconds } s.

core-tor-closed-connection = Tor fermis la konekton.

core-tor-program-port-tor = La programo ĉe ĉi tiu pordo ne estas Tor.

core-tor-refused-vector-connection = Tor rifuzis la konekton de Vector.

core-tor-answered-incorrectly = Tor respondis malĝuste.

core-tor-exit-policy-refused-connection = La Tor-elirejo ne permesas ĉi tiun konekton.

core-tor-exit-reach-server-network = La Tor-elirejo ne povis atingi la reton de ĉi tiu servilo.

core-tor-onion-service-descriptor-invalid = La priskribaj datumoj de ĉi tiu onion-servo ne estas validaj.

core-tor-waiting-tor-port-open = Atendado de Tor ĉe la pordo { $port }. Malfermu Tor Browser aŭ lanĉu tor.

core-tor-waiting-tor-open-tor = Atendado de Tor. Malfermu Tor Browser aŭ lanĉu tor.

core-tor-vector-built-without-tor = Ĉi tiu versio de Vector ne enhavas Tor.

core-tor-install-via-brew-install = Instalu ĝin per `brew install obfs4proxy`.

core-tor-install-via-apt-install = Instalu ĝin per `apt install obfs4proxy` (aŭ per la pakaĵmastrumilo de via sistemo).

core-tor-download-obfs4proxy-exe-from = Elŝutu `obfs4proxy.exe` de torproject.org kaj aldonu ĝin al PATH.

core-tor-obfs4-supported-android-yet = Obfs4 ankoraŭ ne funkcias en Android.

core-tor-install-obfs4proxy-platform-add = Instalu `obfs4proxy` por via sistemo kaj aldonu ĝin al PATH.

core-tor-obfs4-bridges-configured-but = Obfs4-pontoj estas agorditaj, sed `obfs4proxy` (aŭ `lyrebird`) ne troviĝis. { $hint }

core-tor-not-running = Tor ne funkcias

core-transfer-code-look-right-number = Tiu kodo ŝajnas malĝusta. Ĝi estas nombro kaj tri vortoj, ekzemple 7-orbit-lemon-stage.

core-transfer-one-code-words-check = “{ $word }” ne estas unu el la kodvortoj. Kontrolu la literumadon.

core-transfer-account-no-key-device = Ĉi tiu konto ne havas en ĉi tiu aparato ŝlosilon por transigi

core-transfer-newer-transfer-replaced-one = Pli nova transigo anstataŭis ĉi tiun

core-transfer-no-transfer-running = Neniu transigo okazas nun

core-transfer-codes-match-check-code = La kodoj ne kongruas. Kontrolu la kodon kaj provu denove.

core-transfer-another-device-tried-use = Alia aparato provis uzi ĉi tiun kodon, do la transigo haltis. Rekomencu per nova kodo.

core-transfer-both-devices-signed-new = Vi jam ensalutis en ambaŭ aparatoj. En la nova aparato, elektu “Ensaluti per alia aparato” sur la ensaluta ekrano.

core-transfer-neither-device-signed-signed = Vi ensalutis en neniu el la aparatoj. En la aparato kun via konto, malfermu Agordojn kaj elektu “Ensaluti en alia aparato”.

core-transfer-other-device-running-different = La alia aparato havas alian version de Vector. Ĝisdatigu ambaŭ kaj provu denove.

core-transfer-declined-other-device = La transigo estas rifuzita en via alia aparato.

core-transfer-account-arrive-intact-nothing = La konto alvenis difektita, do nenio estas konservita. Provu denove.

core-transfer-number-entered-wrong-too = La nombro estis tro ofte malĝuste entajpita. Rekomencu.

core-transfer-something-went-wrong-between = Io misfunkciis inter la aparatoj. Provu denove.

core-transfer-both-devices-same-side = Ambaŭ aparatoj estas ĉe la sama flanko de la transigo. Unu devas jam havi la konton, kaj la alia devas esti nova.

core-transfer-the-number-was-entered-wrong-too = La nombro estis tro ofte malĝuste entajpita en via alia aparato. Rekomencu.

core-transfer-other-device-stopped-waiting = Via alia aparato ĉesis atendi. Rekomencu.

core-transfer-cancelled-other-device = La transigo estas nuligita en via alia aparato.

core-transfer-lost-connection-relays-check = La konekto al la relajsoj perdiĝis. Kontrolu vian konekton kaj ĉu la horloĝo de la aparato ĝustas.

core-transfer-nothing-happened-while-transfer = Dum iom da tempo okazis nenio, do la transigo haltis. Rekomencu, kiam vi pretas.

core-transfer-code-expired-start-again = La kodo eksvalidiĝis. Rekomencu por ricevi novan.

core-transfer-reach-relays-check-connection = Ne eblis atingi la relajsojn. Kontrolu vian konekton kaj provu denove.

core-network-valid-server-address = Tio ne estas valida adreso de servilo.

core-network-enter-b32-i2p-address = Entajpu adreson kun .b32.i2p.

core-network-enter-onion-address = Entajpu adreson kun .onion.

core-network-addresses-supported-yet = Adresoj de { $kind } ankoraŭ ne uzeblas.

core-network-already-running = Alia reto jam funkcias.

core-network-add-up-8-outproxies = Vi povas aldoni maksimume 8 elirajn prokurilojn.

core-network-enter-name-up-32 = Entajpu nomon kun maksimume 32 signoj.

core-network-enter-b32-i2p-i2p = Entajpu adreson kun .b32.i2p aŭ .i2p.

core-network-outproxy-already-list = Ĉi tiu elira prokurilo jam estas en la listo.

core-network-keep-one-outproxy-turn = Lasu almenaŭ unu eliran prokurilon ŝaltita, aŭ ŝaltu “Nur I2P”.

core-network-save-applies-until-vector = Ne eblis konservi ĉi tion. Ĝi validos nur ĝis la relanĉo de Vector.


core-network-vector-still-connecting = Vector ankoraŭ konektiĝas.

core-network-still-connecting = { $network } ankoraŭ konektiĝas.

core-network-cant-reach-tor = Ne eblas atingi Tor ĉe 127.0.0.1:{ $port }.

core-network-i2p-name-router-address = Ĉi tiu I2P-nomo mankas en la adresaro de via enkursigilo. Uzu ĝian adreson kun .b32.i2p.

core-network-i2p-address-online-right = Ĉi tiu I2P-adreso nun estas eksterreta.

core-network-outproxy-reach-server = La elira prokurilo { $name } ne povis atingi ĉi tiun servilon.

core-network-no-outproxy-here-allows = Neniu elira prokurilo ĉi tie permesas la pordon { $port }.

core-network-timed-out = Neniu respondo ĝustatempe.

core-network-use-wss-ws-i2p = Uzu wss://, aŭ ws:// por adreso kun .i2p aŭ .onion.

core-network-relay-url-must-include = En la adreso de la relajso mankas la nomo de la servilo

core-network-server-only-reachable-over = Ĉi tiu servilo atingeblas nur per { $network }.

core-network-vector-reach-addresses-yet = Vector ankoraŭ ne povas atingi adresojn de { $network }.

core-network-i2p-only-server-off = “Nur I2P” estas ŝaltita, do ĉi tiu servilo estas malŝaltita.

core-network-i2p-reach-bare-ip = I2P ne povas atingi nuran IP-adreson.

core-network-local-addresses-reachable-over = Lokaj adresoj ne atingeblas per I2P.

core-network-blocked = Blokita: { $detail }

core-network-inside = Ene de { $network }

core-network-through-onion-address = Per ĝia onion-adreso
core-network-through-i2p-address = Per ĝia I2P-adreso

core-network-through-tor = Per Tor

core-network-through-outproxy = Per la elira prokurilo { $name }

core-network-through-an-outproxy = Per elira prokurilo

core-network-build-include = Ĉi tiu versio ne enhavas subtenon por { $network }.

core-network-look-up-i2p-only = Ne eblas serĉi ĝin, dum “Nur I2P” estas ŝaltita.

core-network-relay-no-onion-address = En la informoj de ĉi tiu relajso mankas onion-adreso.
core-network-relay-no-i2p-address = En la informoj de ĉi tiu relajso mankas I2P-adreso.

core-network-relay-onion-address = En la informoj de ĉi tiu relajso troviĝas onion-adreso.
core-network-relay-i2p-address = En la informoj de ĉi tiu relajso troviĝas I2P-adreso.

core-network-checked-serves = Kontrolita. Ĝi kondukas al { $host }.

core-network-address-serve-vector-use = Ĉi tiu adreso ne kondukas al { $host }. Vector ne uzos ĝin.

core-network-connect-check-address = Konektiĝu al { $network } por kontroli ĉi tiun adreson.

core-network-server-no-onion-address = Al ĉi tiu servilo ankoraŭ mankas onion-adreso.
core-network-server-no-i2p-address = Al ĉi tiu servilo ankoraŭ mankas I2P-adreso.

core-network-cancelled = Nuligita.

core-wallpaper-image-too-large-mb = La bildo estas tro granda ({ $size } MB). Fonbildo povas havi maksimume { $max } MB.

core-wallpaper-wallpapers-must-image-files = Fonbildo devas esti bilddosiero.

core-wallpaper-svg-too-complex-use = Tiu SVG estas tro kompleksa por fonbildo.

core-wallpaper-no-wallpaper-preview-publish = Ankoraŭ neniu fonbildo por sendi. Unue elektu bildon.

core-wallpaper-upload-failed = Ne eblis alŝuti la fonbildon: { $error }

core-wallpaper-send-wallpaper-check-relays = Ne eblis sendi la fonbildon. Kontrolu, ĉu atingeblas la relajsoj komunaj al vi kaj via kontakto, kaj provu denove. ({ $error })

core-wallpaper-download-failed = Ne eblis elŝuti la fonbildon: { $error }

core-wallpaper-remove-wallpaper-check-relays = Ne eblis forigi la fonbildon. Kontrolu, ĉu atingeblas la relajsoj komunaj al vi kaj via kontakto, kaj provu denove. ({ $error })

core-permission-read-clipboard = Legi la tondujon

core-permission-write-clipboard = Kopii al la tondujo

core-permission-autoplay-media = Aŭtomate ludi aŭdvidaĵojn

core-permission-screen-capture = Registri la ekranon

core-permission-midi-devices = MIDI-aparatoj

core-permission-keep-screen = Teni la ekranon ŝaltita

core-permission-speaker-selection = Elekti laŭtparolilon

core-permission-light-sensor = Lumsensilo

core-permission-access-microphone-voice-chat = Uzi vian mikrofonon por voĉbabilado aŭ registrado

core-permission-access-camera-video-calls = Uzi vian kameraon por videovokoj aŭ fotoj

core-permission-access-device-location = Scii, kie troviĝas via aparato

core-permission-read-text-from-clipboard = Legi tekston el via tondujo

core-permission-copy-text-clipboard = Kopii tekston al via tondujo

core-permission-enter-fullscreen-mode = Plenigi la tutan ekranon

core-permission-automatically-play-audio-video = Aŭtomate ludi sonon kaj videon

core-permission-capture-screen-window = Registri vian ekranon aŭ fenestron

core-permission-connect-midi-instruments-controllers = Konektiĝi al MIDI-instrumentoj kaj -regiloj

core-permission-play-video-floating-window = Montri videon en ŝveba fenestro

core-permission-prevent-screen-from-sleeping = Ne lasi vian ekranon malŝaltiĝi

core-permission-choose-which-speaker-use = Elekti, per kiu laŭtparolilo aŭdigi la sonon

core-permission-detect-device-acceleration-movement = Rimarki akcelojn kaj movojn de la aparato

core-permission-detect-device-rotation-orientation = Rimarki turniĝon kaj orientiĝon de la aparato

core-permission-access-compass-magnetic-field = Legi datumojn de la kompaso kaj magneta kampo

core-permission-detect-ambient-light-levels = Mezuri la ĉirkaŭan lumon

core-permission-connect-bluetooth-devices = Konektiĝi al Bluetooth-aparatoj

core-permission-camera = Kamerao

core-permission-location = Loko

core-permission-fullscreen = Plena ekrano

core-permission-accelerometer = Akcelometro

core-permission-gyroscope = Giroskopo

core-permission-magnetometer = Magnetometro

core-permission-bluetooth = Bluetooth

core-miniapp-listing-keeps-app-id = La ID de publikigita aplikaĵo ne ŝanĝeblas

core-miniapp-only-publisher-edit-listing = Nur la publikiginto povas redakti ĉi tiun aplikaĵon en la App Store

core-miniapp-realtime-unavailable = Realtempa konekto ne disponeblas: { $error }

core-miniapp-not-community-channel = Tio ne estas kanalo de komunumo

core-miniapp-invalid-mini-app = Nevalida miniaplikaĵo: { $error }

core-miniapp-invalid-manifest-too-large = Nevalida manifesto: tro granda

core-miniapp-invalid-manifest = Nevalida manifesto: { $error }

core-search-prepare-failed = Ne eblis prepari la serĉon: { $error }

core-search-query-failed = Ne eblis serĉi: { $error }
core-signer-not-answering = Via subskribilo ne respondas. Kontrolu, ĉu ĝi estas malfermita kaj enreta.
core-signer-undecided = Via subskribilo ne ricevis respondon ĝustatempe. Aprobu la peton tie, poste provu denove.
core-signer-relays-unreachable = Neniu relajso de via subskribilo estis atingebla. Kontrolu vian konekton.
core-signer-declined = Via subskribilo rifuzis tion.
core-signer-dismissed = Via subskribilo estis fermita antaŭ ol ĝi respondis.
core-signer-needs-foreground = Via subskribilo bezonas vian aprobon. Malfermu Vector kaj provu denove.
core-signer-missing = Via subskriba aplikaĵo ne plu estas instalita. Reinstalu ĝin, poste provu denove.
