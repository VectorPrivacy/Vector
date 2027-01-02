### ro: machine-drafted, awaiting review by native speakers.

core-upload-stalled-accepted-nothing-bytes = Încărcarea s-a blocat: { $server } nu a acceptat nimic timp de { $seconds } s ({ $sent } din { $total } de octeți trimiși)

core-upload-stalled-received-all-bytes = Încărcarea s-a blocat: { $server } a primit toți cei { $total } de octeți, dar nu a răspuns în { $seconds } s

core-upload-request-failed = Încărcarea a eșuat: { $error }

core-upload-no-upload-attempts-were = Nu s-a făcut nicio încercare de încărcare

core-upload-accepted-upload-but-blob = { $server } a acceptat încărcarea, dar fișierul nu mai poate fi descărcat

core-upload-no-media-server-configured = Nu este configurat niciun server media.

core-upload-accept-files = { $host } nu acceptă fișiere de tip { $kind }.

core-upload-refused-files-before = { $host } a refuzat anterior fișiere de { $size }.

core-upload-today-upload-allowance-used = Ai atins limita de încărcare de azi pe { $host } ({ $used } din { $limit }). Se reînnoiește la miezul nopții (UTC).

core-upload-today-s-upload-allowance-on-is = Ai atins limita de încărcare de azi pe { $host }. Se reînnoiește la miezul nopții (UTC).

core-upload-storage-full-delete-some = Spațiul tău pe { $host } e plin ({ $used } din { $limit }). Șterge câteva fișiere de acolo sau folosește alt server.

core-upload-storage-full = Spațiul tău pe { $host } e plin.

core-upload-allows-files-up-account = { $host } permite fișiere de până la { $limit } pentru contul tău.

core-upload-accept-file-large = { $host } nu acceptă un fișier atât de mare.

core-upload-accept-kind-file = { $host } nu acceptă acest tip de fișier.

core-upload-only-takes-uploads-from = { $host } acceptă încărcări doar de la conturi Vector pe care le cunoaște deja. { $detail }

core-upload-rate-limiting-try-again = Prea multe cereri către { $host }; încearcă din nou în { $seconds } s.

core-upload-is-rate-limiting-you-try-again = Prea multe cereri către { $host }; încearcă din nou în curând.

core-upload-out-space = { $host } nu mai are spațiu.

core-upload-blocked-file = { $host } a blocat acest fișier.

core-upload-vector-checking-time-relays = Vector verifică ora cu releele tale; încearcă din nou într-o clipă.

core-upload-turn-decentralised-clock-settings = Activează Ceasul descentralizat în Setări sau setează ceasul acestui dispozitiv să se actualizeze automat.

core-upload-rejected-upload-signature-timestamp = { $host } a respins încărcarea din cauza orei: ceasul acestui dispozitiv poate fi greșit.

core-upload-rejected-upload-authorization = { $host } nu a autorizat încărcarea ({ $detail }).

core-upload-hit-internal-error = { $host } a întâmpinat o eroare internă.

core-upload-refused-vector-upload-signature = { $host } a refuzat semnătura de încărcare a Vector ({ $detail }).

core-upload-having-trouble-http = { $host } are probleme (HTTP { $status }).

core-upload-request-failed-short = Încărcarea a eșuat

core-upload-cancelled = Încărcarea a fost anulată

core-upload-stalled = Încărcarea s-a blocat

core-upload-stopped-accepting-file-mid = { $host } a încetat să mai accepte fișierul la jumătate.

core-upload-could-not-reached = { $host } nu a putut fi contactat.

core-upload-altered-file-instead-storing = { $host } a modificat fișierul în loc să-l păstreze așa cum era.

core-upload-no-media-server-is-configured-add = Nu este configurat niciun server media. Adaugă unul în Setări → Rețea.

core-upload-no-media-server-accepted = Niciun server media nu a acceptat fișierul:

core-upload-i2p-only-media-servers = Modul Doar I2P este activ, deci serverele tale media sunt oprite.

core-upload-take-uploads-from-account = { $host } nu acceptă încărcări de la acest cont.

core-upload-allows-files-up = { $host } permite fișiere de până la { $bytes }.

core-upload-invalid-server-url = URL de server nevalid: { $error }

core-upload-clock-slow = Potrivit { $host }, ceasul acestui dispozitiv este în urmă cu aproximativ { $span }. { $hint }

core-upload-clock-fast = Potrivit { $host }, ceasul acestui dispozitiv este înainte cu aproximativ { $span }. { $hint }

core-span-seconds = { $count ->
    [one] { $count } secundă
    [few] { $count } secunde
   *[other] { $count } de secunde
}

core-span-minutes = { $count ->
    [one] { $count } minut
    [few] { $count } minute
   *[other] { $count } de minute
}

core-span-hours = { $count ->
    [one] { $count } oră
    [few] { $count } ore
   *[other] { $count } de ore
}

core-span-days = { $count ->
    [one] { $count } zi
    [few] { $count } zile
   *[other] { $count } de zile
}

core-media-server-url-cannot-empty = URL-ul nu poate fi gol

core-media-server-url-must-use-https = URL-ul trebuie să folosească https:// sau http://

core-media-server-url-must-include-host = Din URL lipsește numele serverului

core-media-server-invalid-url = URL nevalid: { $error }

core-reaction-message-reached-reaction-limit = Acest mesaj a atins limita de reacții

core-reaction-used-all-new-reactions = Ai folosit toate reacțiile noi permise pe acest mesaj

core-call-calls-not-available = Apelurile nu sunt disponibile

core-call-voice-available-platform-yet = Vocea nu este încă disponibilă pe această platformă

core-call-not-available-platform = Indisponibil pe această platformă

core-call-not-valid-npub = Acest npub nu este valid

core-call-leave-voice-channel-first = Ieși mai întâi din canalul vocal

core-call-already-call = Ești deja într-un apel

core-call-no-incoming-call-accept = Niciun apel primit

core-call-no-call = Niciun apel

core-call-they-cannot-receive-video = Persoana nu poate primi video
core-call-their-vector-cannot-play = Aplicația Vector a celeilalte persoane nu îți poate reda videoclipul. O versiune mai nouă poate.

core-call-screen-recording-off-vector = Înregistrarea ecranului este dezactivată pentru Vector în Setările sistemului

core-voice-not-call = Nu ești în acest apel

core-voice-unavailable = Voce indisponibilă: { $error }

core-voice-end-call-first = Încheie mai întâi apelul

core-voice-channel = Acesta nu este un canal vocal

core-voice-channel-key-hasn-arrived = Cheia acestui canal nu a ajuns încă

core-voice-connect-channel = Nu te poți conecta la acest canal

core-voice-share-video-channel = Nu poți partaja video în acest canal

core-voice-not-in-that-call = Nu ești în acel apel

core-voice-moderator-muted-call = Un moderator ți-a oprit microfonul în acest apel

core-voice-moderator-deafened-call = Un moderator ți-a oprit sunetul în acest apel

core-voice-video-ready-call-yet = Video nu este încă gata în acest apel

core-voice-they-share-video-here = Persoana nu poate partaja video aici

core-voice-no-such-channel = Canalul nu există

core-preset-one-message = { $count ->
    [one] { $count } potrivire
    [few] { $count } potriviri
   *[other] { $count } de potriviri
} într-un mesaj

core-preset-window = { $count ->
    [one] { $count } potrivire
    [few] { $count } potriviri
   *[other] { $count } de potriviri
} în interval

core-preset-trips = Se declanșează la { $thresholds }.

core-preset-list-matched-whole-words = { $count ->
    [one] { $count } cuvânt pe listă. Contează doar ca un cuvânt întreg, dacă nu îl pui între *.
    [few] { $count } cuvinte pe listă. Contează doar ca un cuvânt întreg, dacă nu le pui între *.
   *[other] { $count } de cuvinte pe listă. Contează doar ca un cuvânt întreg, dacă nu le pui între *.
}

core-preset-link-domains = Domenii de linkuri

core-preset-blocked-subdomains-included = { $count ->
    [one] { $count } domeniu blocat
    [few] { $count } domenii blocate
   *[other] { $count } de domenii blocate
}, inclusiv subdomeniile.

core-preset-same-message-repeated = Același mesaj repetat

core-preset-one-account-posting-same = Un cont care postează același lucru în mod repetat în { $minutes ->
    [one] { $minutes } minut
    [few] { $minutes } minute
   *[other] { $minutes } de minute
}. Majusculele, punctuația și cifrele sunt ignorate, deci schimbarea lor nu ajută.

core-preset-one-account-posting-the-same-thing = Un cont care postează același lucru în mod repetat. Majusculele, punctuația și cifrele sunt ignorate, deci schimbarea lor nu ajută.

core-preset-posting-too-fast = Postare prea rapidă

core-preset-one-account-messages-counted = Mesajele unui cont numărate pe orice interval de { $seconds ->
    [one] { $seconds } secundă
    [few] { $seconds } secunde
   *[other] { $seconds } de secunde
}, indiferent ce spun.

core-preset-mass-tagging = Mențiuni în masă

core-preset-how-many-distinct-people = Câte persoane DIFERITE menționează un mesaj. Aceeași persoană menționată de mai multe ori se numără o dată.

core-preset-many-accounts-one-line = Multe conturi, același mesaj

core-preset-more-separate-accounts-posting = { $count } sau mai multe conturi diferite postează același mesaj în același timp. Așa arată un raid.

core-preset-join-flood = Val de intrări

core-preset-more-joins-within-minutes = { $count } sau mai multe intrări în { $minutes ->
    [one] { $minutes } minut
    [few] { $minutes } minute
   *[other] { $minutes } de minute
}.

core-preset-new-account = Cont nou

core-preset-joined-less-than-hours = S-a alăturat acum mai puțin de { $hours ->
    [one] { $hours } oră
    [few] { $hours } ore
   *[other] { $hours } de ore
}.

core-preset-barely-posted = Aproape fără postări

core-preset-posted-most = A postat cel mult { $count ->
    [one] { $count } mesaj
    [few] { $count } mesaje
   *[other] { $count } de mesaje
}.

core-preset-someone-posts-word-from = Cineva postează un cuvânt din lista ta.

core-preset-words-catch = Cuvinte de detectat

core-preset-one-per-line-use = Unul pe rând. Folosește *cuvânt* ca să fie găsit și în cuvinte mai lungi.

core-preset-someone-posts-link-domain = Cineva postează un link către un domeniu din lista ta.

core-preset-domains-block = Domenii de blocat

core-preset-one-per-line-matches = Unul pe rând. Se aplică și subdomeniilor.

core-preset-one-account-posting-same-thing-over-over = Un cont care postează același lucru în mod repetat în jumătate de oră. Majusculele, punctuația și cifrele sunt ignorate, deci schimbarea lor nu ajută.

core-preset-one-message-naming-crowd = Un mesaj care menționează o mulțime de oameni. Numără persoane diferite, deci douăzeci de mențiuni ale aceleiași persoane înseamnă o persoană: enervant, dar nu e raid.

core-preset-one-account-posting-faster = Un cont care postează mai repede decât poate scrie cineva, indiferent ce spune. Prinde spammerii care schimbă textul doar cât să pară diferit de fiecare dată.

core-preset-over-how-many-seconds = Pe câte secunde

core-preset-span-counts-within-10 = Intervalul în care numără. Cu 10 prinde o rafală; cu 60, un val susținut.

core-preset-separate-accounts-posting-same = Conturi diferite postează același mesaj în același timp. Așa arată un raid.

core-preset-vector-defaults = Regulile Vector

core-preset-raid-detection-running-here = Detectarea raidurilor, deja activă aici. Deschide-o ca să vezi toate regulile sau salvează propria versiune.

core-preset-swarm-fresh-accounts-posting = Un roi de conturi noi care postează același mesaj

core-preset-built-anti-raid-policy = O politică anti-raid integrată: detectează raidurile din fașă și te anunță cu o listă de suspecți, ca să poți interveni repede.

core-preset-what-these-rules-do = Ce fac aceste reguli

core-preset-every-rule-runs-here = Toate regulile active aici, în ordine.

core-preset-how-much-takes-trip = Cât e nevoie ca o regulă să se declanșeze și cât de sigur e rezultatul.

core-preset-scam-links = Linkuri înșelătoare

core-preset-blocks-link-shorteners-redirectors = Blochează linkurile scurtate și redirecționările în spatele cărora se ascund înșelătoriile.

core-preset-claim-airdrop-bit-ly = Ia-ți airdrop-ul de la bit.ly/…

core-preset-only-catches-shorteners-bundled = Prinde doar serviciile de scurtare din lista inclusă, plus domeniile adăugate de tine.

core-preset-also-block-these-domains = Blochează și aceste domenii

core-preset-one-per-line-bundled = Unul pe rând. Lista inclusă cu servicii de scurtare se aplică mereu.

core-preset-never-flag-these-domains = Nu marca niciodată aceste domenii

core-preset-own-links-docs-anything = Linkurile tale, documentația, orice site în care ai încredere.

core-preset-no-spam = Fără spam

core-preset-same-message-over-over = Același mesaj în mod repetat, de la un cont sau de la mai multe.

core-preset-same-pitch-twelve-times = Aceeași reclamă, de douăsprezece ori

core-preset-counts-shapes-not-words = Se uită la formă, nu la cuvinte: schimbarea majusculelor, a punctuației sau a cifrelor nu-i ajută pe spammeri.

core-preset-word-filter = Filtru de cuvinte

core-preset-any-list-words-choose = Orice listă de cuvinte alegi tu, cu excepții pentru anumite canale.

core-preset-spoilers-slurs-scam-phrase = Spoilere, insulte sau o frază de înșelătorie

core-preset-whole-words-default-filtering = Implicit doar cuvinte întregi: filtrarea lui „arte” nu afectează „carte”.

core-preset-allowed-these-channels = Permis în aceste canale

core-preset-filter-ignores-these-channels = Filtrul ignoră complet aceste canale.

core-preset-mass-tagging-name = Mențiuni în masă

core-preset-one-message-names-crowd = Un mesaj care menționează o mulțime, nu o persoană.

core-preset-post-tagging-twelve-people = Un mesaj care menționează douăsprezece persoane deodată

core-preset-counts-distinct-people-per = Numără persoane diferite pe mesaj: aceeași persoană menționată de douăzeci de ori se numără o dată.

core-preset-announcement-channels-where-tagging = Canale de anunțuri, unde tocmai asta e ideea: să menționezi pe toată lumea.

core-preset-rate-limit = Limită de mesaje

core-preset-too-many-messages-too = Prea multe mesaje prea repede de la un cont, indiferent ce spun.

core-preset-twelve-messages-ten-seconds = Douăsprezece mesaje în zece secunde

core-preset-counts-messages-not-content = Numără mesaje, nu conținut: cineva care scrie repede într-un canal animat o poate declanșa, deci previzualizează înainte de activare.

core-preset-start-from-scratch = Începe de la zero

core-preset-empty-policy-name-add = O politică goală. Dă-i un nume, adaugă regulile dorite și uită-te la previzualizare înainte să o pornești.

core-preset-whatever-community-actually-needs = Orice are nevoie cu adevărat această comunitate

core-preset-policy-no-rules-catches = O politică fără reguli nu prinde nimic, iar previzualizarea îți va arăta asta.

core-preset-policy-name = Numele politicii

core-preset-what-will-see-list = Ce vei vedea în listă.

core-preset-add-many-like-any = Adaugă câte vrei. E de ajuns să se declanșeze una.

core-preset-these-channels-ignored-entirely = Aceste canale sunt ignorate complet.

core-preset-new-policy = Politică nouă

core-preset-words = Cuvinte

core-preset-patterns = Tipare

core-preset-rules = Reguli

core-preset-expressions = { $count ->
    [one] { $count } expresie
    [few] { $count } expresii
   *[other] { $count } de expresii
} comparate cu fiecare mesaj.

core-preset-hits = { $count ->
    [one] { $count } potrivire
    [few] { $count } potriviri
   *[other] { $count } de potriviri
}

core-preset-then = { $first }, apoi { $next }

core-policy-posted-same-message-other = A postat același mesaj ca { $count ->
    [one] alt membru
    [few] alți { $count } membri
   *[other] alți { $count } de membri
}: „{ $quoted }”

core-policy-joined-burst = A intrat într-un val de { $count }

core-policy-barely-posted = Aproape că nu a postat

core-policy-repeated-one-message-times = A repetat un mesaj { $count ->
    [one] o dată
    [few] de { $count } ori
   *[other] de { $count } de ori
}

core-policy-posted-flagged-link = A postat { $count ->
    [one] { $count } link marcat
    [few] { $count } linkuri marcate
   *[other] { $count } de linkuri marcate
}

core-policy-posted-flagged-link-s = A postat { $count ->
    [one] { $count } link marcat
    [few] { $count } linkuri marcate
   *[other] { $count } de linkuri marcate
}: { $domains }

core-policy-used-time = A folosit { $name } { $count ->
    [one] (o dată)
    [few] (de { $count } ori)
   *[other] (de { $count } de ori)
}

core-policy-matched-rule = S-a potrivit cu regula { $rule }

core-policy-long-standing-member = Membru vechi

core-policy-sent-messages = A trimis { $count ->
    [one] { $count } mesaj
    [few] { $count } mesaje
   *[other] { $count } de mesaje
} în { $seconds } s

core-raid-community-owner = Proprietarul comunității

core-raid-holds-role = Are un rol

core-raid-posted-same-message-other = A postat același mesaj ca { $count ->
    [one] alt membru
    [few] alți { $count } membri
   *[other] alți { $count } de membri
}

core-raid-joined-last-24h = Membru de mai puțin de 24 h

core-raid-never-posted = Nu a postat niciodată

core-raid-only-message = Doar { $count ->
    [one] { $count } mesaj
    [few] { $count } mesaje
   *[other] { $count } de mesaje
}

core-raid-repeats-one-message = Repetă un singur mesaj

core-raid-long-standing-active-member = Membru vechi și activ

core-raid-varied-conversation-history = Conversații variate

core-community-svg-supported-community-icons = SVG nu este acceptat pentru pictogramele sau bannerele comunităților

core-community-relay-stopped-answering = Releul a încetat să răspundă

core-community-still-connecting-wait-moment = { $network } încă se conectează. Așteaptă o clipă și încearcă din nou.

core-community-none-community-relays-reachable = Nu se poate ajunge la niciun releu al acestei comunități prin { $network }.

core-community-no-relay-accepted-event = Niciun releu nu a acceptat evenimentul

core-community-no-relay-accepted-the-event-within = Niciun releu nu a acceptat evenimentul în { $seconds } s

core-community-only-community-staff-hold = Doar echipa are cheia de scriere a acestei comunități; cere unui administrator să-ți dea din nou rolul

core-community-already-invite-link-labeled = Ai deja un link de invitație cu eticheta „{ $label }”. Alege altă etichetă.

core-community-needs-permission = { $action } necesită permisiunea { $permission }

core-community-category-needs-name = Categoria are nevoie de un nume

core-community-holds-most-categories = O comunitate poate avea cel mult { $max } categorii

core-community-no-room-another-category = Nu mai este loc pentru încă o categorie

core-community-no-room-between-those = Nu este loc între acele categorii

core-community-no-room-between-those-channels = Nu este loc între acele canale

core-community-category-sets-own-permissions = Această categorie are propriile permisiuni, deci ca să pui un canal în ea ai nevoie de Gestionează rolurile

core-community-duplicate-private-channel-read = Nu poți duplica un canal privat pe care nu îl poți citi

core-community-channel-permissions-set-above = Acest canal are permisiuni peste nivelul rolurilor tale, deci doar cineva aflat deasupra ta îl poate duplica

core-community-channel-made-but-not = Canalul a fost creat, dar nu s-a putut copia totul: { $error }

core-community-no-room-order-these = Nu este loc pentru această ordine

core-community-making-channel-private-needs = Pentru a face un canal privat, comunitatea trebuie să folosească noile roluri

core-community-only-edit-private-channel = Poți edita doar un canal privat pe care îl poți citi
core-community-turn-view-channel-back = Activează din nou „Vezi canalul” pentru toți înainte de a face public acest canal

core-community-channel-public-every-member = Canalul este public: fiecare membru îl citește deja

core-community-channel-is-public-every-member-already = Canalul este public: fiecare membru îl citește deja

core-community-not-authorized-manage-channel = Nu ai permisiunea să gestionezi accesul la acest canal

core-community-channel-no-permission-less = Acest canal nu are un rol care să dea doar acces

core-community-channel-public-there-no = Canalul este public: nu există acces de retras

core-community-owner-supreme-cannot-removed = Proprietarul nu poate fi dat afară

core-community-channel-access-role-not = Rolul de acces al acestui canal nu a ajuns încă; încearcă din nou după ce releele îl trimit

core-community-we-hold-no-key = Nu avem cheia acestui canal, deci nu o putem reînnoi

core-community-roster-read-whole-no = Lista completă de membri nu a putut fi citită, deci nu s-a reînnoit încă cheia niciunui canal

core-community-the-roster-couldn-t-be-read = Lista completă de membri nu a putut fi citită, deci nu s-a reînnoit încă cheia niciunui canal; se reîncearcă la următoarea sincronizare

core-community-too-many-invite-links = Sunt prea multe linkuri de invitație de sincronizat: revocă din ele sau așteaptă să expire

core-community-private-channel-key-not = Cheia acestui canal privat nu a ajuns încă

core-community-copy-invite-list-read = O copie a listei tale de invitații nu a putut fi citită, deci nu va fi suprascrisă: { $error }

core-community-channel-pins-sealed-under = Mesajele fixate ale acestui canal sunt criptate cu o cheie pe care nu o ai; dacă fixezi unul, celelalte se șterg

core-community-channel-already-holds-pins = Acest canal are deja { $max } mesaje fixate; anulează mai întâi fixarea unuia
core-dm-already-holds-pins = Conversația are deja { $max } mesaje fixate. Anulează mai întâi fixarea unuia.

core-community-message-not-found-device = Mesajul nu a fost găsit în istoricul acestui dispozitiv

core-community-message-wrap-no-longer = Releele acestei comunități nu mai păstrează originalul acestui mesaj

core-community-message-from-key-epoch = Acel mesaj folosește o cheie veche pe care acest dispozitiv nu o mai are

core-community-message-seal-form-cannot = Mesajele de acest tip nu pot fi fixate

core-community-message-proof-did-not = Autenticitatea acestui mesaj nu a putut fi verificată

core-community-message-from-root-epoch = Acel mesaj folosește o cheie veche a comunității, pe care acest dispozitiv nu o mai are

core-community-no-invite-list-found = Nu s-a găsit nicio invitație de revocat

core-community-control-plane-read-whole = Configurația comunității nu a putut fi citită complet

core-community-invite-expired = Această invitație a expirat

core-community-invite-link-been-revoked = Acest link de invitație a fost revocat

core-community-invite-bundle-not-found = Invitația nu a fost găsită pe relee

core-community-timed-out-here-until = Ești suspendat temporar aici până la: { $time }

core-community-not-authorized-kick-member = Nu ai permisiunea să dai afară acest membru

core-community-only-time-out-members = Poți suspenda temporar doar membri aflați sub tine, cu permisiunea „Suspendă temporar membri”

core-community-nickname-hold-line-breaks = O poreclă nu poate conține întreruperi de rând sau caractere de control

core-community-nickname-most-characters = O poreclă poate avea cel mult { $max } caractere

core-community-change-nickname-here = Nu îți poți schimba porecla aici

core-community-only-change-nicknames-members = Poți schimba doar porecla membrilor aflați sub tine, cu permisiunea „Gestionează poreclele”

core-community-do-not-outrank-member = Nu ești deasupra acestui membru

core-community-rescuing-stranded-members-requires = Ca să recuperezi membrii rămași în urmă trebuie să poți reînnoi cheile (proprietar sau permisiunea de a da ban)

core-community-rescue-requires-split-community = Această comunitate nu are nevoie de recuperare (lipsește cheia de control)

core-community-dissolved-accepts-no-new = Această comunitate a fost desființată și nu mai acceptă acțiuni de moderare

core-community-hide-message-channel = Nu poți ascunde acel mesaj în acest canal
core-community-hide-system-channel = Nu poți ascunde mesajele de sistem din acest canal

core-community-only-owner-dissolve-community = Doar proprietarul poate desființa o comunitate

core-community-been-dissolved-cannot-founded = Această comunitate a fost desființată; cheile ei nu mai pot fi reînnoite

core-community-founding-requires-ban-permission = Ca să reînnoiești cheile comunității ai nevoie de permisiunea de a da ban și să fii deasupra tuturor membrilor dați afară

core-community-control-plane-too-deep = Configurația comunității nu poate fi citită complet acum; reînnoirea cheilor s-a oprit ca să nu rămână nimeni pe dinafară.

core-community-do-member = Nu poți face asta acestui membru

core-community-move-them-voice-channel = Mută într-un canal vocal

core-community-banned-from-community = Ai ban în această comunitate

core-community-fragment-would-not-open = Un fragment nu s-a deschis și ar putea fi cea mai nouă copie: nu se scrie nimic

core-community-no-relay-we-write = Niciunul dintre releele pe care scriem nu a răspuns

core-community-hold-fragments-refusing-rewrite = Avem doar { $count } din { $total } fragmente; nu se rescrie nimic până nu le avem pe toate

core-community-tombstone-published-but-relays = Anunțul de desființare a fost publicat, dar nu apare pe relee

core-community-admin-rights-synced-device = Drepturile tale de administrator nu sunt încă sincronizate pe acest dispozitiv: redeschide comunitatea și reîncearcă

core-community-founded-mid-action-epoch = Cheile comunității s-au reînnoit în timpul acțiunii (epoca { $old } -> { $new }); încearcă din nou

core-community-hold-community-staff-write = Nu ai cheia de scriere a echipei acestei comunități, deci nu poți numi încă pe nimeni în echipă

core-community-held-staff-write-key = Cheia de scriere a echipei păstrată aici este coruptă; resincronizează înainte de a numi pe cineva

core-community-only-community-owner-grant = Doar proprietarul comunității poate da @admin

core-community-only-community-owner-revoke = Doar proprietarul comunității poate retrage @admin

core-community-managing-roles-needs-manage = Pentru gestionarea rolurilor este nevoie de permisiunea „Gestionează rolurile”

core-community-role-current-state-could = Starea curentă a acestui rol nu a putut fi preluată; încearcă din nou când răspund releele

core-community-holds-most-roles = O comunitate poate avea cel mult { $max } roluri

core-community-there-no-room-beneath = Nu este loc sub rolul tău pentru unul nou; reordonează mai întâi rolurile

core-community-give-role-permissions-hold = Nu poți da unui rol permisiuni pe care nu le ai

core-community-only-edit-roles-beneath = Poți edita doar roluri aflate sub al tău

core-community-role-channel-changed-once = Canalul unui rol nu poate fi schimbat după creare

core-community-move-permissions-hold = Nu poți muta „{ $role }”: are permisiuni pe care nu le ai

core-community-still-uses-legacy-roster = Această comunitate folosește încă sistemul vechi de roluri

core-community-roles-read-try-again = Rolurile comunității nu au putut fi citite; încearcă din nou

core-community-no-room-left-bottom = Nu mai este loc jos; reordonează mai întâi rolurile

core-community-only-move-roles-beneath = Poți muta doar roluri aflate sub al tău, într-un loc aflat sub al tău

core-community-no-room-between-those-roles-move = Nu este loc între acele roluri; mută mai întâi un vecin

core-community-moving-there-would-take = Dacă muți „{ $role }” acolo, l-ar pierde membri cărora nu li-l poți da

core-community-only-delete-roles-beneath = Poți șterge doar roluri aflate sub al tău

core-community-give-everyone-permissions-hold = Nu poți da tuturor permisiuni pe care nu le ai

core-community-only-channel-permissions-set = Doar permisiunile de canal pot fi setate pe canal

core-community-no-such-channel-category = Canalul sau categoria nu există

core-community-owner-holds-every-permission = Proprietarul are toate permisiunile, peste tot

core-community-only-set-permissions-hold = Poți seta doar permisiuni pe care le ai, pentru roluri și membri aflați sub tine

core-community-syncing-swaps-permissions-set = Sincronizarea ar schimba permisiuni pe care nu le poți seta; cere cuiva care poate

core-community-change-who-see-private = Nu poți schimba cine vede acest canal privat, pentru că nici tu nu ai acces la el.

core-community-device-hold-channel-key = Acest dispozitiv nu are cheia acelui canal

core-community-active-signer-account = Semnatarul activ aparține altui cont

core-community-roster-read-whole-no-key-delivered = Lista completă de membri nu a putut fi citită; nu s-a livrat nicio cheie

core-community-only-owner-moves-community = Doar proprietarul poate trece comunitatea la noile roluri

core-community-already-uses-new-roles = Această comunitate folosește deja noile roluri

core-community-moves-new-roles-most = Ca să treacă la noile roluri, comunitatea poate avea cel mult { $max } canale

core-community-too-many-roles-carry = Prea multe roluri de transferat

core-community-the-control-plane-couldn-t-be = Configurația comunității nu a putut fi citită complet; nu s-a schimbat nimic

core-community-member-holds-permissions-their = Acest membru are permisiuni pe care tu nu le ai, deci deciziile lui nu pot fi păstrate; cere cuiva care le are

core-community-member-decided-more-than = Acest membru a luat mai multe decizii decât încap într-o înregistrare; nu s-a schimbat nimic

core-community-member-earlier-record-being = Releele nu returnează înregistrarea anterioară a acestui membru; nu s-a schimbat nimic, încearcă din nou în curând

core-community-only-owner-sets-owner = Doar proprietarul setează rolurile proprietarului

core-community-owner-holds-roles-only = Proprietarul poate avea roluri doar dacă comunitatea folosește noile roluri

core-community-only-change-roles-members = Poți schimba doar rolurile membrilor aflați sub tine

core-community-grant-beneath-own-role = Nu poți da „{ $role }”: nu se află sub rolul tău

core-community-remove-beneath-own-role = Nu poți scoate „{ $role }”: nu se află sub rolul tău

core-community-member-holds-most-roles = Un membru poate avea cel mult { $max } roluri

core-community-give-opens-access-someone = Nu poți da { $what }: ar deschide { $channels }, la care nu ai acces. Cere cuiva cu acces sau obține-l mai întâi tu.

core-community-member-current-grant-could = Rolurile actuale ale acestui membru nu au putut fi preluate; încearcă din nou când răspund releele

core-community-editing-banlist-needs-ban = Ca să editezi lista de banuri ai nevoie de permisiunea de a da ban

core-community-you-do-not-outrank-a-member = Nu ești deasupra unuia dintre membrii cărora vrei să le dai ban

core-community-private-channel-details-sealed = Detaliile acestui canal privat sunt criptate cu o cheie pe care acest dispozitiv nu o are

core-community-history-read-full-try = Istoricul acestei comunități nu a putut fi citit integral; încearcă din nou într-o clipă

core-move-relay-address = { $address } nu este o adresă de releu

core-move-community-needs-least-one = O comunitate are nevoie de cel puțin un releu

core-move-community-lists-most-relays = O comunitate poate avea cel mult { $max } relee

core-move-answer = { $relay } nu a răspuns

core-move-account-changed-during-move = Contul s-a schimbat în timpul mutării

core-move-accept-which-concord-community = { $relay } nu acceptă { $what }, indispensabil într-o comunitate Concord, deci nu s-a schimbat nimic. Răspuns: { $error }

core-move-rate-limiting-check-relay = Limita cererile verificării, iar un releu care pierde ce acceptă când e aglomerat ar pierde mesaje din această comunitate tocmai în momentele active.

core-move-said-saved-test-but = { $relay } a spus că a salvat un test ({ $what }), dar nu îl returnează, deci nu s-a schimbat nimic.{ $load }

core-move-only-reached-over-device = La { $relay } se poate ajunge doar prin { $kind }, iar acest dispozitiv nu folosește { $kind } acum, deci nu a putut fi verificat și nu s-a schimbat nimic.

core-move-checking = Se verifică { $relay }

core-move-checking-relays = Se verifică { $count ->
    [one] { $count } releu
    [few] { $count } relee
   *[other] { $count } de relee
}

core-move-copying-message-history-far = Se copiază istoricul mesajelor ({ $count } până acum)

core-move-refused-some-message-history = { $relay } a refuzat o parte din istoricul mesajelor ({ $error })

core-move-catching-up-anything-posted = Se recuperează tot ce s-a postat între timp

core-move-channel-histories-read-whole = { $count ->
    [one] Istoricul unui canal ({ $count }) nu a putut fi citit integral
    [few] Istoricul a { $count } canale nu a putut fi citit integral
   *[other] Istoricul a { $count } de canale nu a putut fi citit integral
} de pe releele vechi, deci unele mesaje vechi pot lipsi de pe cele noi

core-move-reading-community-from-relays = Se citește comunitatea de pe relee

core-move-none-relays-could-read = Niciunul dintre releele ei nu a putut fi citit

core-move-read-end = { $relay } nu a putut fi citit până la capăt

core-move-read-whole = Nu a putut fi citit integral

core-move-community-rules-read-full = Regulile acestei comunități nu au putut fi citite integral ({ $error }), deci nu s-a schimbat nimic.

core-move-parts-community-history-read = { $count ->
    [one] O parte ({ $count }) din istoricul comunității nu a putut fi citită
    [few] { $count } părți din istoricul comunității nu au putut fi citite
   *[other] { $count } de părți din istoricul comunității nu au putut fi citite
} integral de pe releele ei vechi

core-move-copying-community-structure = Se copiază structura comunității

core-move-accept-all-community-events = { $relay } nu a acceptat toate evenimentele comunității, deci nu s-a schimbat nimic. Răspuns: { $error }

core-move-confirming-holds = Se confirmă că { $relay } are tot

core-move-accepted-community-events-but = { $relay } a acceptat evenimentele comunității, dar nu le returnează pe toate, deci nu s-a schimbat nimic.

core-move-announcing-move = Se anunță mutarea

core-move-community-no-longer-held = Nu mai ai această comunitate pe acest dispozitiv

core-move-community-relays-changed-while = Releele comunității s-au schimbat în timpul acestei mutări, deci nimic nu a fost anunțat; încearcă din nou

core-move-none-current-relays-took = Niciunul dintre releele curente nu a acceptat anunțul, deci membrii nu ar afla de mutare; nu s-a schimbat nimic ({ $error })

core-move-take-announcement = { $relay } nu a acceptat anunțul ({ $error })

core-move-updating-community-list = Se actualizează lista ta de comunități

core-channel-join-calls-channel = Nu te poți alătura apelurilor din acest canal

core-channel-only-channel-writers-post = Aici pot posta doar cei care au voie să scrie în acest canal

core-crypto-account-changed-before-write = Contul s-a schimbat înainte de această salvare; cheia lui nu mai este deblocată

core-crypto-decryption-failed-wrong-key = Decriptarea a eșuat (cheie greșită sau date corupte)

core-crypto-account-key-derivation-from = Cheia acestui cont a fost creată de o versiune mai nouă de Vector; actualizează ca să-l deblochezi

core-crypto-account-key-derivation-record = Datele de deblocare ale acestui cont sunt deteriorate

core-crypto-account-encryption-changed-while = Criptarea acestui cont s-a schimbat în timpul deblocării; introdu din nou PIN-ul

core-crypto-incorrect-password = Parolă incorectă

core-crypto-encryption-failed = Criptarea a eșuat: { $error }

core-crypto-file-too-large-encrypt = Fișier prea mare pentru a fi criptat ca un singur atașament (peste 64 GiB)

core-crypto-refusing-download-name-outside = A fost refuzat un nume de fișier care indica în afara folderului de descărcări

core-crypto-file-changed-while-being = Fișierul s-a schimbat în timpul trimiterii. Atașează-l din nou pentru a-l trimite.

core-delete-account-changed-before-deletion = Contul s-a schimbat înainte ca ștergerea să fie semnată

core-emoji-pack-not-found-any = Pachetul nu a fost găsit pe niciun releu

core-emoji-equip-most-packs-remove = Poți activa cel mult { $max } pachete. Elimină unul pentru a adăuga altul.

core-emoji-pack-hold-most-emojis = Un pachet poate conține cel mult { $max } emoji-uri.

core-emoji-cannot-delete-pack-own = Nu poți șterge un pachet care nu îți aparține

core-emoji-account-swapped-during-reorder = Contul s-a schimbat în timpul reordonării: anulat

core-send-too-large-send-once = Prea mare pentru a fi trimis: { $size } după criptare; releele acceptă cel mult 64 KB

core-send-read-file = Fișierul nu a putut fi citit: { $error }

core-send-upload-failed = Încărcarea a eșuat:

core-send-upload-failed-error = Încărcarea a eșuat: { $error }

core-send-no-relay-accepted-message = Niciun releu nu a acceptat mesajul.

core-send-failed-send-dm-after = Mesajul direct nu a putut fi trimis după { $max } încercări (niciun releu nu l-a acceptat)

core-send-invalid-npub = npub nevalid: { $error }

core-i2p-service-port-i2p-sam = Serviciul de pe portul { $port } nu este o punte I2P SAM.

core-i2p-sam-port = SAM { $version } pe portul { $port }

core-i2p-not-answering = Nu răspunde

core-i2p-building = Se construiește… { $seconds } s

core-i2p-off-i2p-only = Oprit (Doar I2P)

core-i2p-no-outproxy-answering = Niciun outproxy nu răspunde

core-i2p-through = Prin { $name }

core-i2p-not-used-yet = Încă nefolosit

core-i2p-reach-i2p-router-127 = Routerul tău I2P nu a fost găsit la 127.0.0.1:{ $port }.

core-i2p-router-open-session = Routerul tău nu a putut deschide o sesiune: { $error }

core-i2p-lost-i2p-session-reconnecting = Sesiunea I2P a fost pierdută. Se reconectează.

core-i2p-refused-port = Port { $port } refuzat ({ $code })

core-i2p-busy = Ocupat ({ $code })

core-i2p-router-closed-session = Routerul a închis sesiunea

core-i2p-router-closed-connection = Routerul a închis conexiunea

core-i2p-no-router-answered-port = Niciun router nu a răspuns pe portul { $port }

core-i2p-found-router-sam = Router găsit. SAM { $version }.

core-i2p-no-router-answered-on-this-port = Niciun router nu a răspuns pe acest port.

core-i2p-port-sam-bridge = Acest port nu este o punte SAM.

core-i2p-router-asks-sam-username = Routerul tău cere un nume de utilizator și o parolă SAM.

core-i2p-router-turned-down-sam = Routerul tău a respins numele de utilizator sau parola SAM.

core-i2p-router-sam-too-old = SAM-ul routerului tău este prea vechi. Vector are nevoie de 3.2 sau mai nou.

core-i2p-router-speaks-sam-vector = Routerul tău folosește SAM { $version }. Vector are nevoie de 3.2 sau mai nou.

core-i2p-looking = Se caută…

core-i2p-tunnels = Tuneluri

core-i2p-ready = Gata

core-i2p-waiting = Se așteaptă…

core-image-svg-images-supported-use = Imaginile SVG nu sunt acceptate; folosește PNG, JPEG, GIF sau WebP

core-image-not-image-vector-read = Nu este o imagine pe care Vector o poate citi (PNG, JPEG, GIF sau WebP)

core-image-read-strip-metadata = Acest { $format } nu a putut fi citit pentru a-i elimina metadatele

core-image-x-too-many-pixels = Această imagine este { $width }x{ $height }: prea mulți pixeli pentru recodare

core-image-brought-under-kb = Această imagine nu poate fi redusă sub { $size } KB

core-image-gif-declares-x-canvas = Acest GIF are { $width }x{ $height }; maximum este 4096x4096

core-inbox-i2p-only-their-inbox = Modul Doar I2P este activ, deci releele sale de mesaje primite sunt oprite.

core-inbox-their-inbox-relays-only = La releele sale de mesaje primite se poate ajunge doar prin { $network }.

core-inbox-none-their-inbox-relays = Nu se poate ajunge la niciunul dintre releele sale de mesaje primite în această rețea.

core-inbox-i2p-only-vector-find = Modul Doar I2P este activ, deci Vector nu poate găsi releele sale de mesaje primite.

core-inbox-vector-find-their-inbox = Vector nu poate găsi releele sale de mesaje primite în această rețea.

core-app-dms-no-per-message = Mesajele directe nu pot expira individual

core-app-only-own-author-withdraw = O reacție poate fi retrasă doar de cine a pus-o

core-app-empty-image-file = Fișier de imagine gol

core-app-no-blossom-servers-configured = Niciun server Blossom configurat

core-app-not-vector-invite-link = Nu este un link de invitație Vector

core-app-community-been-dissolved-invite = Această comunitate a fost desființată și invitația a fost ștearsă

core-app-npub-hex-pubkey = { $bot } nu este nici npub, nici cheie publică hex

core-app-empty-file = Fișier gol

core-app-community-been-dissolved = Această comunitate a fost desființată

core-app-reacted-message-not-found = Mesajul la care ai reacționat nu a fost găsit

core-app-message-not-found-already = Mesajul nu a fost găsit (poate a fost deja șters)

core-app-no-such-channel-community = Canalul nu există în această comunitate

core-app-private-channel-no-key = Acest canal privat nu are încă o cheie (se așteaptă cea nouă)

core-app-moderation-tools-require-concord = Instrumentele de moderare necesită o comunitate Concord v2

core-app-policies-require-concord-v2 = Politicile necesită o comunitate Concord v2

core-app-policy-exceeds-maximum-document = Politica este prea mare

core-app-none-relays-answered = Niciunul dintre releele tale nu a răspuns

core-app-founding-requires-concord-v2 = Pentru reînnoirea cheilor e nevoie de o comunitate Concord v2

core-app-kicking-requires-concord-v2 = Ca să dai pe cineva afară e nevoie de o comunitate Concord v2

core-app-pins-only-available-concord = Mesajele fixate sunt disponibile doar în comunitățile Concord v2

core-app-message-not-pinned = Acel mesaj nu este fixat

core-app-pin-carries-no-attachment = Acest mesaj fixat nu are atașamente

core-app-roles-need-concord-v2 = Rolurile necesită o comunitate Concord v2

core-app-new-roles-channel-access = Cu noile roluri, accesul se setează chiar pe canal

core-app-needs-concord-v2-community = Aceasta necesită o comunitate Concord v2

core-app-rescuing-requires-concord-v2 = Pentru recuperarea membrilor e nevoie de o comunitate Concord v2

core-app-community-image-url-refused = URL-ul imaginii comunității a fost refuzat: { $error }

core-app-community-image-too-large = Imaginea comunității este prea mare

core-app-community-image-failed-integrity = Imaginea comunității este deteriorată sau a fost modificată

core-app-relay-address = { $relay } nu este o adresă de releu

core-app-voice-relay-https-address = { $relay }: un releu vocal este o adresă https://

core-app-most-voice-relays = Cel mult { $max } relee vocale

core-app-join-leave-messages-go = Mesajele de alăturare și părăsire merg într-un canal de conversație

core-app-new-members-start-public = Membrii noi încep într-un canal public de text sau forum

core-app-send-uncompressed-share = { $error }; trimite-l necomprimat ca să-l partajezi așa cum e

core-app-invalid-nsec = nsec nevalid: { $error }

core-media-file-changed-while-being = Fișierul s-a schimbat în timp ce era mutat

core-media-keep-file = Fișierul nu a putut fi păstrat: { $error }

core-net-only-http-urls-allowed = Sunt permise doar URL-uri HTTP(S)

core-net-private-internal-ip-addresses = Adresele IP private/interne nu sunt permise

core-net-local-hostnames-not-allowed = Numele de server locale nu sunt permise

core-net-vector-open-local-proxy = Vector nu a putut deschide proxy-ul său local.

core-net-network-changed = Rețeaua s-a schimbat.

core-embed-not-post-article-video = Nu este o referință la o postare, un articol sau un video

core-embed-not-found-any-relay = Nu a fost găsit pe niciun releu

core-embed-repost-say-what-reposted = Această repostare nu spune ce a repostat

core-embed-reposted-post-wasn-found = Postarea repostată nu a fost găsită

core-embed-unsupported-nostr-event-kind = Eveniment Nostr neacceptat (tip { $kind })

core-notify-sent-message = A trimis un mesaj

core-notify-sent-you-a-message = Ți-a trimis un mesaj

core-notify-new-message = Mesaj nou

core-notify-received-message = Ai primit un mesaj

core-pins-pin-up-chats-unpin = Poți fixa până la { $max } conversații; anulează mai întâi fixarea uneia

core-pins-chat-not-pinned = Acea conversație nu este fixată

core-profile-relays-one-vector-read = Vector nu poate citi profilul tău de pe relee, așa că l-a lăsat cum era

core-profile-find-profile-relays = Profilul tău nu a putut fi găsit pe releele tale

core-profile-read-profile-from-relays = Profilul tău nu a putut fi citit de pe releele tale

core-rail-arranged-newer-version-vector = Această bară a fost aranjată de o versiune mai nouă de Vector

core-rail-holds-most-folders = O bară poate conține cel mult { $max } foldere

core-rail-no-such-folder = Folderul nu există

core-rail-no-such-row = Rândul nu există

core-rail-no-such-community = Comunitatea nu există

core-download-file-exceeds-maximum-download = Fișierul depășește dimensiunea maximă de descărcare

core-download-cancelled = Descărcarea a fost anulată

core-download-failed-prepare-download = Descărcarea nu a putut fi pregătită

core-download-failed-save-download = Descărcarea nu a putut fi salvată

core-expiry-message-already-expired = Acel mesaj a expirat deja

core-signer-network-changed-try-again = Rețeaua s-a schimbat. Încearcă din nou.

core-signer-connected-yet = Semnatarul tău nu este încă conectat.

core-signer-invalid-bunker-url = URL bunker nevalid: { $error }

core-start-pinned = Aceasta nu poate fi fixată

core-start-pins-were-arranged-newer = Elementele tale fixate au fost aranjate de un Vector mai nou; actualizează pentru a le schimba

core-start-holds-up-pins = Start poate conține până la { $max } elemente fixate

core-sync-archive-full-chats = Arhiva este plină ({ $max } conversații)

core-sync-still-syncing-settings-try = Încă se sincronizează setările tale, încearcă din nou într-o clipă

core-sync-list-full-would-no = Această listă este plină

core-tor-exit-timed-out-reaching = Nodul de ieșire Tor a avut nevoie de prea mult timp ca să ajungă la acest server.

core-tor-timed-out-building-path = Tor a avut nevoie de prea mult timp ca să creeze un circuit. Încearcă din nou.

core-tor-server-refused-connection-from = Acest server a refuzat conexiunea de la Tor.

core-tor-no-tor-exit-allows = Niciun nod de ieșire Tor nu permite acest port.

core-tor-exit-find-server = Nodul de ieșire Tor nu a găsit acest server.

core-tor-exit-reach-server = Nodul de ieșire Tor nu a putut ajunge la acest server.

core-tor-server-closed-connection = Acest server a închis conexiunea.

core-tor-relays-busy-try-again = Releele Tor sunt ocupate. Încearcă din nou.

core-tor-onion-service-found = Acest serviciu onion nu poate fi găsit.

core-tor-onion-service-online-right = Acest serviciu onion nu este online acum.

core-tor-reach-onion-service = Nu s-a putut ajunge la acest serviciu onion.

core-tor-onion-service-answered-incorrectly = Acest serviciu onion a răspuns incorect.

core-tor-onion-service-needs-key = Acest serviciu onion are nevoie de o cheie pe care Vector nu o are.

core-tor-onion-address-valid = Acea adresă onion nu este validă.

core-tor-reach-server = Tor nu a putut ajunge la acest server.

core-tor-needs-data-directories = Tor are nevoie de directoarele sale de date.

core-tor-timed-out-after = Tor nu a răspuns în { $seconds } s.

core-tor-closed-connection = Tor a închis conexiunea.

core-tor-program-port-tor = Programul de pe acest port nu este Tor.

core-tor-refused-vector-connection = Tor a refuzat conexiunea Vector.

core-tor-answered-incorrectly = Tor a răspuns incorect.

core-tor-exit-policy-refused-connection = Politica de ieșire a Tor a refuzat această conexiune.

core-tor-exit-reach-server-network = Nodul de ieșire Tor nu a putut ajunge la rețeaua acestui server.

core-tor-onion-service-descriptor-invalid = Descriptorul acestui serviciu onion este nevalid.

core-tor-waiting-tor-port-open = Se așteaptă Tor pe portul { $port }. Deschide Tor Browser sau pornește tor.

core-tor-waiting-tor-open-tor = Se așteaptă Tor. Deschide Tor Browser sau pornește tor.

core-tor-vector-built-without-tor = Vector a fost compilat fără funcția `tor`.

core-tor-install-via-brew-install = Instalează prin `brew install obfs4proxy`.

core-tor-install-via-apt-install = Instalează prin `apt install obfs4proxy` (sau managerul de pachete al distribuției tale).

core-tor-download-obfs4proxy-exe-from = Descarcă `obfs4proxy.exe` de pe torproject.org și adaugă-l în PATH.

core-tor-obfs4-supported-android-yet = Obfs4 nu este încă acceptat pe Android.

core-tor-install-obfs4proxy-platform-add = Instalează `obfs4proxy` pentru platforma ta și adaugă-l în PATH.

core-tor-obfs4-bridges-configured-but = Punți obfs4 configurate, dar `obfs4proxy` (sau `lyrebird`) nu a fost găsit. { $hint }

core-tor-not-running = Tor nu rulează

core-transfer-code-look-right-number = Codul nu pare corect. Este un număr și trei cuvinte, ca 7-orbit-lemon-stage.

core-transfer-one-code-words-check = „{ $word }” nu este unul dintre cuvintele codului. Verifică ortografia.

core-transfer-account-no-key-device = Acest cont nu are pe acest dispozitiv nicio cheie de transferat

core-transfer-newer-transfer-replaced-one = Un transfer mai nou l-a înlocuit pe acesta

core-transfer-no-transfer-running = Nu există niciun transfer în curs

core-transfer-codes-match-check-code = Codurile nu s-au potrivit. Verifică codul și încearcă din nou.

core-transfer-another-device-tried-use = Alt dispozitiv a încercat să folosească acest cod, deci transferul s-a oprit. Începe din nou cu un cod nou.

core-transfer-both-devices-signed-new = Ambele dispozitive sunt deja conectate la un cont. Pe dispozitivul nou, alege Conectează-te cu alt dispozitiv pe ecranul de conectare.

core-transfer-neither-device-signed-signed = Niciunul dintre dispozitive nu este conectat la un cont. Pe cel pe care îl folosești deja, deschide Setări și alege Conectează-te pe alt dispozitiv.

core-transfer-other-device-running-different = Celălalt dispozitiv folosește o altă versiune de Vector. Actualizează-le pe ambele și încearcă din nou.

core-transfer-declined-other-device = Transferul a fost refuzat pe celălalt dispozitiv.

core-transfer-account-arrive-intact-nothing = Contul nu a ajuns complet, deci nu s-a salvat nimic. Încearcă din nou.

core-transfer-number-entered-wrong-too = Numărul a fost introdus greșit de prea multe ori. Ia-o de la capăt.

core-transfer-something-went-wrong-between = Ceva nu a mers bine între dispozitive. Încearcă din nou.

core-transfer-both-devices-same-side = Ambele dispozitive fac același lucru. Unul trebuie să fie deja conectat la cont, iar celălalt să fie cel nou.

core-transfer-the-number-was-entered-wrong-too = Numărul a fost introdus greșit de prea multe ori pe celălalt dispozitiv. Începe din nou.

core-transfer-other-device-stopped-waiting = Celălalt dispozitiv a încetat să mai aștepte. Începe din nou.

core-transfer-cancelled-other-device = Transferul a fost anulat pe celălalt dispozitiv.

core-transfer-lost-connection-relays-check = S-a pierdut conexiunea la relee. Verifică conexiunea și dacă ceasul dispozitivului este corect.

core-transfer-nothing-happened-while-transfer = Nu s-a întâmplat nimic o vreme, deci transferul s-a oprit. Începe din nou când vrei.

core-transfer-code-expired-start-again = Codul a expirat. Începe din nou pentru unul nou.

core-transfer-reach-relays-check-connection = Releele nu au putut fi contactate. Verifică conexiunea și încearcă din nou.

core-network-valid-server-address = Aceasta nu este o adresă de server validă.

core-network-enter-b32-i2p-address = Introdu o adresă .b32.i2p.

core-network-enter-onion-address = Introdu o adresă .onion.

core-network-addresses-supported-yet = Adresele { $kind } nu sunt încă acceptate.

core-network-already-running = O rețea este deja activă.

core-network-add-up-8-outproxies = Poți adăuga până la 8 outproxy-uri.

core-network-enter-name-up-32 = Introdu un nume de cel mult 32 de caractere.

core-network-enter-b32-i2p-i2p = Introdu o adresă .b32.i2p sau .i2p.

core-network-outproxy-already-list = Acest outproxy este deja în listă.

core-network-keep-one-outproxy-turn = Păstrează un outproxy activ sau activează Doar I2P.

core-network-save-applies-until-vector = Nu s-a putut salva. Se aplică până la repornirea Vector.


core-network-vector-still-connecting = Vector încă se conectează.

core-network-still-connecting = { $network } încă se conectează.

core-network-cant-reach-tor = Nu pot ajunge la Tor la 127.0.0.1:{ $port }.

core-network-i2p-name-router-address = Acest nume I2P nu se află în agenda de adrese a routerului tău. Folosește adresa lui .b32.i2p.

core-network-i2p-address-online-right = Această adresă I2P nu este online acum.

core-network-outproxy-reach-server = Outproxy-ul { $name } nu a putut ajunge la acest server.

core-network-no-outproxy-here-allows = Niciun outproxy de aici nu permite portul { $port }.

core-network-timed-out = Timp expirat.

core-network-use-wss-ws-i2p = Folosește wss:// sau ws:// pentru o adresă .i2p sau .onion.

core-network-relay-url-must-include = Din URL-ul releului lipsește numele serverului

core-network-server-only-reachable-over = La acest server se poate ajunge doar prin { $network }.

core-network-vector-reach-addresses-yet = Vector nu poate încă ajunge la adrese { $network }.

core-network-i2p-only-server-off = Modul Doar I2P este activ, deci acest server este oprit.

core-network-i2p-reach-bare-ip = I2P nu poate ajunge la o adresă IP.

core-network-local-addresses-reachable-over = La adresele locale nu se poate ajunge prin I2P.

core-network-blocked = Blocat: { $detail }

core-network-inside = În { $network }

core-network-through-onion-address = Prin adresa sa onion
core-network-through-i2p-address = Prin adresa sa I2P

core-network-through-tor = Prin Tor

core-network-through-outproxy = Prin outproxy-ul { $name }

core-network-through-an-outproxy = Printr-un outproxy

core-network-build-include = Această versiune nu include { $network }.

core-network-look-up-i2p-only = Nu poate fi căutat în modul Doar I2P.

core-network-relay-no-onion-address = Acest releu nu indică o adresă onion.
core-network-relay-no-i2p-address = Acest releu nu indică o adresă I2P.

core-network-relay-onion-address = Acest releu indică o adresă onion.
core-network-relay-i2p-address = Acest releu indică o adresă I2P.

core-network-checked-serves = Verificat. Duce la { $host }.

core-network-address-serve-vector-use = Această adresă nu duce la { $host }. Vector nu o va folosi.

core-network-connect-check-address = Conectează-te la { $network } pentru a verifica această adresă.

core-network-server-no-onion-address = Acest server nu are încă o adresă onion.
core-network-server-no-i2p-address = Acest server nu are încă o adresă I2P.

core-network-cancelled = Anulat.

core-wallpaper-image-too-large-mb = Imaginea este prea mare ({ $size } MB). Limita pentru fundaluri este { $max } MB.

core-wallpaper-wallpapers-must-image-files = Fundalurile trebuie să fie fișiere de imagine.

core-wallpaper-svg-too-complex-use = Acel SVG este prea complex pentru a fi folosit ca fundal.

core-wallpaper-no-wallpaper-preview-publish = Nu există previzualizare de fundal de publicat. Alege mai întâi o imagine.

core-wallpaper-upload-failed = Încărcarea fundalului a eșuat: { $error }

core-wallpaper-send-wallpaper-check-relays = Fundalul nu a putut fi trimis. Verifică dacă releele pe care le ai în comun cu contactul tău sunt accesibile, apoi încearcă din nou. ({ $error })

core-wallpaper-download-failed = Descărcarea fundalului a eșuat: { $error }

core-wallpaper-remove-wallpaper-check-relays = Fundalul nu a putut fi eliminat. Verifică dacă releele pe care le ai în comun cu contactul tău sunt accesibile, apoi încearcă din nou. ({ $error })

core-permission-read-clipboard = Citire din clipboard

core-permission-write-clipboard = Scriere în clipboard

core-permission-autoplay-media = Redare automată

core-permission-screen-capture = Captură de ecran

core-permission-midi-devices = Dispozitive MIDI

core-permission-keep-screen = Menținere ecran aprins

core-permission-speaker-selection = Alegerea difuzorului

core-permission-light-sensor = Senzor de lumină

core-permission-access-microphone-voice-chat = Acces la microfon pentru conversații vocale sau înregistrare

core-permission-access-camera-video-calls = Acces la cameră pentru apeluri video sau fotografii

core-permission-access-device-location = Acces la locația dispozitivului

core-permission-read-text-from-clipboard = Citirea textului din clipboard

core-permission-copy-text-clipboard = Copierea textului în clipboard

core-permission-enter-fullscreen-mode = Trecerea pe ecran complet

core-permission-automatically-play-audio-video = Redarea automată a sunetului și a videoclipurilor

core-permission-capture-screen-window = Capturarea ecranului sau a unei ferestre

core-permission-connect-midi-instruments-controllers = Conectarea la instrumente și controlere MIDI

core-permission-play-video-floating-window = Redarea videoclipurilor într-o fereastră flotantă

core-permission-prevent-screen-from-sleeping = Împiedicarea stingerii ecranului

core-permission-choose-which-speaker-use = Alegerea difuzorului folosit pentru sunet

core-permission-detect-device-acceleration-movement = Detectarea accelerației și a mișcării dispozitivului

core-permission-detect-device-rotation-orientation = Detectarea rotației și a orientării dispozitivului

core-permission-access-compass-magnetic-field = Acces la datele busolei și ale câmpului magnetic

core-permission-detect-ambient-light-levels = Detectarea nivelului de lumină din jur

core-permission-connect-bluetooth-devices = Conectarea la dispozitive Bluetooth

core-permission-camera = Cameră

core-permission-location = Locație

core-permission-fullscreen = Ecran complet

core-permission-accelerometer = Accelerometru

core-permission-gyroscope = Giroscop

core-permission-magnetometer = Magnetometru

core-permission-bluetooth = Bluetooth

core-miniapp-listing-keeps-app-id = Pagina unei aplicații își păstrează ID-ul

core-miniapp-only-publisher-edit-listing = Doar cine a publicat-o poate edita această pagină

core-miniapp-realtime-unavailable = Timp real indisponibil: { $error }

core-miniapp-not-community-channel = Nu este un canal de comunitate

core-miniapp-invalid-mini-app = Mini App nevalid: { $error }

core-miniapp-invalid-manifest-too-large = Manifest nevalid: prea mare

core-miniapp-invalid-manifest = Manifest nevalid: { $error }

core-search-prepare-failed = Interogarea de căutare nu a putut fi pregătită: { $error }

core-search-query-failed = Interogarea de căutare nu a putut fi rulată: { $error }
core-signer-not-answering = Semnatarul tău nu răspunde. Verifică dacă e deschis și online.
core-signer-undecided = Semnatarul tău n-a primit un răspuns la timp. Aprobă cererea acolo, apoi încearcă din nou.
core-signer-relays-unreachable = Niciunul dintre releurile semnatarului nu a putut fi contactat. Verifică-ți conexiunea.
core-signer-declined = Semnatarul tău a refuzat.
core-signer-dismissed = Semnatarul a fost închis înainte să răspundă.
core-signer-needs-foreground = Semnatarul tău are nevoie de aprobarea ta. Deschide Vector și încearcă din nou.
core-signer-missing = Aplicația de semnare nu mai e instalată. Reinstaleaz-o, apoi încearcă din nou.
