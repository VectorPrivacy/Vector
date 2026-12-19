### ro: machine-drafted, awaiting review by native speakers.

core-upload-stalled-accepted-nothing-bytes = Încărcare blocată: { $server } nu a acceptat nimic timp de { $seconds } s ({ $sent } din { $total } de octeți trimiși)

core-upload-stalled-received-all-bytes = Încărcare blocată: { $server } a primit toți cei { $total } de octeți, dar nu a răspuns în { $seconds } s

core-upload-request-failed = Cererea de încărcare a eșuat: { $error }

core-upload-no-upload-attempts-were = Nu s-a făcut nicio încercare de încărcare

core-upload-accepted-upload-but-blob = { $server } a acceptat încărcarea, dar blob-ul nu poate fi recuperat

core-upload-no-media-server-configured = Nu este configurat niciun server media.

core-upload-accept-files = { $host } nu acceptă fișiere de tip { $kind }.

core-upload-refused-files-before = { $host } a refuzat anterior fișiere de { $size }.

core-upload-today-upload-allowance-used = Limita de încărcare de azi de { $limit } pe { $host } a fost epuizată ({ $used } încărcați până acum). Se resetează la miezul nopții UTC.

core-upload-today-s-upload-allowance-on-is = Limita de încărcare de azi pe { $host } a fost epuizată. Se resetează la miezul nopții UTC.

core-upload-storage-full-delete-some = Stocarea ta pe { $host } este plină ({ $used } din { $limit }). Șterge câteva fișiere de acolo sau folosește alt server.

core-upload-storage-full = Stocarea ta pe { $host } este plină.

core-upload-allows-files-up-account = { $host } permite fișiere de până la { $limit } pentru contul tău.

core-upload-accept-file-large = { $host } nu acceptă un fișier atât de mare.

core-upload-accept-kind-file = { $host } nu acceptă acest tip de fișier.

core-upload-only-takes-uploads-from = { $host } acceptă încărcări doar de la conturi Vector pe care le recunoaște. { $detail }

core-upload-rate-limiting-try-again = { $host } te limitează; încearcă din nou în { $seconds } s.

core-upload-is-rate-limiting-you-try-again = { $host } te limitează; încearcă din nou în curând.

core-upload-out-space = { $host } nu mai are spațiu.

core-upload-blocked-file = { $host } a blocat acest fișier.

core-upload-vector-checking-time-relays = Vector verifică ora cu releele tale; încearcă din nou într-o clipă.

core-upload-turn-decentralised-clock-settings = Activează Ceasul descentralizat în Setări sau setează ceasul acestui dispozitiv să se actualizeze automat.

core-upload-rejected-upload-signature-timestamp = { $host } a respins marcajul de timp al semnăturii de încărcare — ceasul acestui dispozitiv poate fi greșit.

core-upload-rejected-upload-authorization = { $host } a respins autorizarea încărcării ({ $detail }).

core-upload-hit-internal-error = { $host } a întâmpinat o eroare internă.

core-upload-refused-vector-upload-signature = { $host } a refuzat semnătura de încărcare a Vector ({ $detail }).

core-upload-having-trouble-http = { $host } are probleme (HTTP { $status }).

core-upload-request-failed-short = Cererea de încărcare a eșuat

core-upload-cancelled = Încărcare anulată

core-upload-stalled = Încărcare blocată

core-upload-stopped-accepting-file-mid = { $host } a încetat să accepte fișierul la mijloc.

core-upload-could-not-reached = { $host } nu a putut fi contactat.

core-upload-altered-file-instead-storing = { $host } a modificat fișierul în loc să-l stocheze.

core-upload-no-media-server-is-configured-add = Nu este configurat niciun server media. Adaugă unul în Setări → Rețea.

core-upload-no-media-server-accepted = Niciun server media nu a acceptat fișierul:

core-upload-i2p-only-media-servers = Modul Doar I2P este activ, deci serverele tale media sunt oprite.

core-upload-take-uploads-from-account = { $host } nu acceptă încărcări de la acest cont.

core-upload-allows-files-up = { $host } permite fișiere de până la { $bytes }.

core-upload-invalid-server-url = URL de server nevalid: { $error }

core-upload-clock-slow = { $host } spune că ceasul acestui dispozitiv rămâne în urmă cu aproximativ { $span }. { $hint }

core-upload-clock-fast = { $host } spune că ceasul acestui dispozitiv este înainte cu aproximativ { $span }. { $hint }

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

core-media-server-url-must-include-host = URL-ul trebuie să includă o gazdă

core-media-server-invalid-url = URL nevalid: { $error }

core-reaction-message-reached-reaction-limit = Acest mesaj a atins limita de reacții

core-reaction-used-all-new-reactions = Ai folosit toate reacțiile noi pe acest mesaj

core-call-calls-not-available = Apelurile nu sunt disponibile

core-call-voice-available-platform-yet = Vocea nu este încă disponibilă pe această platformă

core-call-not-available-platform = Indisponibil pe această platformă

core-call-not-valid-npub = Nu este un npub valid

core-call-leave-voice-channel-first = Părăsește mai întâi canalul vocal

core-call-already-call = Ești deja într-un apel

core-call-no-incoming-call-accept = Niciun apel primit de acceptat

core-call-no-call = Niciun apel

core-call-they-cannot-receive-video = Nu pot primi video

core-call-screen-recording-off-vector = Înregistrarea ecranului este dezactivată pentru Vector în Setările sistemului

core-voice-not-call = Nu ești în acest apel

core-voice-unavailable = Voce indisponibilă: { $error }

core-voice-end-call-first = Încheie mai întâi apelul

core-voice-channel = Acesta nu este un canal vocal

core-voice-channel-key-hasn-arrived = Cheia acestui canal nu a ajuns încă

core-voice-connect-channel = Nu te poți conecta la acest canal

core-voice-share-video-channel = Nu poți partaja video în acest canal

core-voice-not-in-that-call = Nu ești în acel apel

core-voice-moderator-muted-call = Un moderator ți-a dezactivat sunetul în acest apel

core-voice-moderator-deafened-call = Un moderator ți-a oprit auzul în acest apel

core-voice-video-ready-call-yet = Video nu este încă gata în acest apel

core-voice-they-share-video-here = Nu pot partaja video aici

core-voice-no-such-channel = Canalul nu există

core-preset-one-message = { $count ->
    [one] { $count} potrivire
    [few] { $count } potriviri
   *[other] { $count } de potriviri
} într-un mesaj

core-preset-window = { $count ->
    [one] { $count } potrivire
    [few] { $count } potriviri
   *[other] { $count } de potriviri
} în fereastră

core-preset-trips = Se declanșează la { $thresholds }.

core-preset-list-matched-whole-words = { $count ->
    [one] { $count } cuvânt
    [few] { $count } cuvinte
   *[other] { $count } de cuvinte
} pe listă, potrivite ca cuvinte întregi, dacă nu le pui între *.

core-preset-link-domains = Domenii de linkuri

core-preset-blocked-subdomains-included = { $count ->
    [one] { $count } domeniu
    [few] { $count } domenii
   *[other] { $count } de domenii
} blocate, subdomeniile incluse.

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

core-preset-mass-tagging = Etichetare în masă

core-preset-how-many-distinct-people = Câte persoane DISTINCTE numește un mesaj. Etichetarea repetată a aceleiași persoane se numără o dată.

core-preset-many-accounts-one-line = Multe conturi, o singură linie

core-preset-more-separate-accounts-posting = { $count } sau mai multe conturi separate care postează aceeași linie în același timp. Forma unui raid.

core-preset-join-flood = Aflux de alăturări

core-preset-more-joins-within-minutes = { $count } sau mai multe alăturări în { $minutes ->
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

core-preset-words-catch = Cuvinte de prins

core-preset-one-per-line-use = Unul pe linie. Folosește *cuvânt* pentru a potrivi în interiorul cuvintelor mai lungi.

core-preset-someone-posts-link-domain = Cineva postează un link către un domeniu din lista ta.

core-preset-domains-block = Domenii de blocat

core-preset-one-per-line-matches = Unul pe linie. Se potrivește cu domeniul și subdomeniile lui.

core-preset-one-account-posting-same-thing-over-over = Un cont care postează același lucru în mod repetat în jumătate de oră. Majusculele, punctuația și cifrele sunt ignorate, deci schimbarea lor nu ajută.

core-preset-one-message-naming-crowd = Un mesaj care numește o mulțime. Numără persoane distincte, deci douăzeci de ping-uri către o persoană înseamnă o persoană — enervant, dar nu un raid.

core-preset-one-account-posting-faster = Un cont care postează mai repede decât scrie în mod rezonabil o persoană, indiferent ce spune. Prinde un spammer care își variază textul exact cât să pară diferit de fiecare dată.

core-preset-over-how-many-seconds = Pe câte secunde

core-preset-span-counts-within-10 = Intervalul în care se numără. 10 prinde un val scurt; 60 prinde un aflux susținut.

core-preset-separate-accounts-posting-same = Conturi separate care postează aceeași linie în același timp. Forma unui raid.

core-preset-vector-defaults = Valorile implicite Vector

core-preset-raid-detection-running-here = Detectarea raidurilor, deja activă aici. Deschide-o pentru a citi fiecare regulă sau salvează propria versiune.

core-preset-swarm-fresh-accounts-posting = Un roi de conturi noi care postează o singură linie

core-preset-built-anti-raid-policy = O politică anti-raid încorporată: detectează raidurile proactiv și te alertează cu o listă de suspecți pentru intervenție rapidă.

core-preset-what-these-rules-do = Ce fac aceste reguli

core-preset-every-rule-runs-here = Fiecare regulă care rulează aici, în ordine.

core-preset-how-much-takes-trip = Cât este nevoie pentru a declanșa o regulă și cât de sigur este rezultatul.

core-preset-scam-links = Linkuri de înșelăciune

core-preset-blocks-link-shorteners-redirectors = Blochează scurtătoarele de linkuri și redirecționările în spatele cărora se ascund înșelătoriile.

core-preset-claim-airdrop-bit-ly = Revendică-ți airdrop-ul la bit.ly/…

core-preset-only-catches-shorteners-bundled = Prinde doar scurtătoarele din lista inclusă, plus orice domeniu adaugi.

core-preset-also-block-these-domains = Blochează și aceste domenii

core-preset-one-per-line-bundled = Unul pe linie. Lista de scurtătoare inclusă este mereu luată în calcul.

core-preset-never-flag-these-domains = Nu marca niciodată aceste domenii

core-preset-own-links-docs-anything = Linkurile tale, documentația, orice în care ai încredere.

core-preset-no-spam = Fără spam

core-preset-same-message-over-over = Același mesaj în mod repetat, de la un cont sau de la mai multe.

core-preset-same-pitch-twelve-times = Aceeași reclamă, de douăsprezece ori

core-preset-counts-shapes-not-words = Numără forme, nu cuvinte: schimbarea majusculelor, a punctuației sau a cifrelor nu îl ajută pe spammer.

core-preset-word-filter = Filtru de cuvinte

core-preset-any-list-words-choose = Orice listă de cuvinte alegi, cu excepții pe canal.

core-preset-spoilers-slurs-scam-phrase = Spoilere, insulte sau o frază de înșelătorie

core-preset-whole-words-default-filtering = Implicit cuvinte întregi, deci filtrarea lui „art” nu atinge „start”.

core-preset-allowed-these-channels = Permis în aceste canale

core-preset-filter-ignores-these-channels = Filtrul ignoră complet aceste canale.

core-preset-mass-tagging-name = Etichetare în masă

core-preset-one-message-names-crowd = Un mesaj care numește o mulțime, nu o persoană.

core-preset-post-tagging-twelve-people = O postare care etichetează douăsprezece persoane odată

core-preset-counts-distinct-people-per = Numără persoane distincte pe mesaj: a pinga o persoană de douăzeci de ori se numără ca una, pentru că așa e.

core-preset-announcement-channels-where-tagging = Canale de anunțuri unde etichetarea tuturor este scopul.

core-preset-rate-limit = Limită de frecvență

core-preset-too-many-messages-too = Prea multe mesaje prea repede de la un cont, indiferent ce spun.

core-preset-twelve-messages-ten-seconds = Douăsprezece mesaje în zece secunde

core-preset-counts-messages-not-content = Numără mesaje, nu conținut: cineva care scrie repede într-un canal animat o poate declanșa, deci previzualizează înainte de activare.

core-preset-start-from-scratch = Începe de la zero

core-preset-empty-policy-name-add = O politică goală. Dă-i un nume, adaugă regulile dorite și previzualizează înainte să ruleze ceva.

core-preset-whatever-community-actually-needs = Orice are cu adevărat nevoie această comunitate

core-preset-policy-no-rules-catches = O politică fără reguli nu prinde nimic, iar previzualizarea îți va spune asta.

core-preset-policy-name = Numele politicii

core-preset-what-will-see-list = Ce vei vedea în listă.

core-preset-add-many-like-any = Adaugă câte vrei. Oricare dintre ele poate condamna de una singură.

core-preset-these-channels-ignored-entirely = Aceste canale sunt ignorate complet.

core-preset-new-policy = Politică nouă

core-preset-words = Cuvinte

core-preset-patterns = Tipare

core-preset-rules = Reguli

core-preset-expressions = { $count ->
    [one] { $count } expresie
    [few] { $count } expresii
   *[other] { $count } de expresii
} potrivite cu fiecare mesaj.

core-preset-hits = { $count ->
    [one] { $count } potrivire
    [few] { $count } potriviri
   *[other] { $count } de potriviri
}

core-preset-then = { $first }, apoi { $next }

core-policy-posted-same-message-other = A postat același mesaj ca alți { $count } { $count ->
    [one] membru
    [few] membri
   *[other] membri
} — „{ $quoted }”

core-policy-joined-burst = S-a alăturat într-un val de { $count }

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

core-policy-matched-rule = A corespuns regulii { $rule }

core-policy-long-standing-member = Membru de lungă durată

core-policy-sent-messages = A trimis { $count ->
    [one] { $count } mesaj
    [few] { $count } mesaje
   *[other] { $count } de mesaje
} în { $seconds } s

core-raid-community-owner = Proprietarul comunității

core-raid-holds-role = Are un rol

core-raid-posted-same-message-other = A postat același mesaj ca alți { $count } { $count ->
    [one] membru
    [few] membri
   *[other] membri
}

core-raid-joined-last-24h = S-a alăturat în ultimele 24 h

core-raid-never-posted = Nu a postat niciodată

core-raid-only-message = Doar { $count ->
    [one] { $count } mesaj
    [few] { $count } mesaje
   *[other] { $count } de mesaje
}

core-raid-repeats-one-message = Repetă un singur mesaj

core-raid-long-standing-active-member = Membru activ de lungă durată

core-raid-varied-conversation-history = Istoric variat de conversații

core-community-svg-supported-community-icons = SVG nu este acceptat pentru pictogramele sau bannerele comunităților

core-community-relay-stopped-answering = Releul a încetat să răspundă

core-community-still-connecting-wait-moment = { $network } încă se conectează. Așteaptă o clipă și încearcă din nou.

core-community-none-community-relays-reachable = Niciunul dintre releele acestei comunități nu poate fi atins prin { $network }.

core-community-no-relay-accepted-event = Niciun releu nu a acceptat evenimentul

core-community-no-relay-accepted-the-event-within = Niciun releu nu a acceptat evenimentul în { $seconds } s

core-community-only-community-staff-hold = Doar personalul comunității deține cheia de scriere a acestei comunități; cere unui administrator să retrimită promovarea ta

core-community-already-invite-link-labeled = Ai deja un link de invitație cu eticheta „{ $label }”. Alege altă etichetă.

core-community-needs-permission = { $action } necesită permisiunea { $permission }

core-community-category-needs-name = O categorie are nevoie de un nume

core-community-holds-most-categories = O comunitate poate avea cel mult { $max } categorii

core-community-no-room-another-category = Nu mai este loc pentru încă o categorie

core-community-no-room-between-those = Nu este loc între acele categorii

core-community-no-room-between-those-channels = Nu este loc între acele canale

core-community-category-sets-own-permissions = Această categorie își setează propriile permisiuni, deci un canal din ea primește permisiunea „Gestionează rolurile” peste ele

core-community-duplicate-private-channel-read = Nu poți duplica un canal privat pe care nu îl poți citi

core-community-channel-permissions-set-above = Acest canal are permisiuni setate deasupra rolurilor tale, deci doar cineva aflat deasupra ta îl poate duplica

core-community-channel-made-but-not = Canalul a fost creat, dar nu tot a fost copiat pe el: { $error }

core-community-no-room-order-these = Nu este loc pentru a ordona acestea

core-community-making-channel-private-needs = Pentru a face un canal privat, comunitatea trebuie să folosească noile roluri

core-community-only-edit-private-channel = Poți edita doar un canal privat pe care îl poți citi

core-community-channel-public-every-member = Canalul este public: fiecare membru îl citește deja

core-community-channel-is-public-every-member-already = Canalul este public — fiecare membru îl citește deja

core-community-not-authorized-manage-channel = Nu ești autorizat să gestionezi accesul la acest canal

core-community-channel-no-permission-less = Canalul nu are un rol de acces fără permisiuni de acordat

core-community-channel-public-there-no = Canalul este public — nu există acces de revocat

core-community-owner-supreme-cannot-removed = Proprietarul este suprem și nu poate fi eliminat

core-community-channel-access-role-not = Rolul de acces al acestui canal nu a fost încă integrat — reîncearcă după ce planul de control îl servește

core-community-we-hold-no-key = Nu deținem nicio cheie pentru acest canal, deci nu îl putem roti

core-community-roster-read-whole-no = Lista de membri nu a putut fi citită integral, deci niciun canal nu a fost rotit încă

core-community-the-roster-couldn-t-be-read = Lista de membri nu a putut fi citită integral, deci niciun canal nu a fost rotit încă; se reîncearcă la următoarea urmărire

core-community-too-many-invite-links = Prea multe linkuri de invitație de sincronizat: revocă mai întâi câteva sau lasă-le să expire

core-community-private-channel-key-not = Cheia acestui canal privat nu a ajuns încă

core-community-copy-invite-list-read = O copie a listei tale de invitații nu a putut fi citită, deci nu este suprascrisă: { $error }

core-community-channel-pins-sealed-under = Mesajele fixate ale acestui canal sunt sigilate sub o cheie pe care nu o deții; fixarea le-ar șterge

core-community-channel-already-holds-pins = Acest canal conține deja { $max } mesaje fixate; anulează mai întâi fixarea unuia

core-community-message-not-found-device = Mesajul nu a fost găsit în istoricul acestui dispozitiv

core-community-message-wrap-no-longer = Învelișul mesajului nu mai este servit de releele acestei comunități

core-community-message-from-key-epoch = Acel mesaj provine dintr-o epocă de chei pe care acest dispozitiv nu o mai deține

core-community-message-seal-form-cannot = Forma de sigiliu a acestui mesaj nu poate fi fixată

core-community-message-proof-did-not = Dovada acestui mesaj nu a fost verificată

core-community-message-from-root-epoch = Acel mesaj provine dintr-o epocă rădăcină pe care acest dispozitiv nu o mai deține

core-community-no-invite-list-found = Nu s-a găsit nicio listă de invitații din care să se revoce

core-community-control-plane-read-whole = Planul de control nu a putut fi citit integral

core-community-invite-expired = Această invitație a expirat

core-community-invite-link-been-revoked = Acest link de invitație a fost revocat

core-community-invite-bundle-not-found = Pachetul de invitație nu a fost găsit pe relee

core-community-timed-out-here-until = Ești suspendat temporar aici până la { $time }

core-community-not-authorized-kick-member = Nu ești autorizat să elimini acest membru

core-community-only-time-out-members = Poți suspenda temporar doar membri aflați sub tine, cu permisiunea „Suspendă temporar membri”

core-community-nickname-hold-line-breaks = O poreclă nu poate conține întreruperi de rând sau caractere de control

core-community-nickname-most-characters = O poreclă are cel mult { $max } de caractere

core-community-change-nickname-here = Nu îți poți schimba porecla aici

core-community-only-change-nicknames-members = Poți schimba doar porecla membrilor aflați sub tine, cu permisiunea „Gestionează poreclele”

core-community-do-not-outrank-member = Nu ai un rang mai înalt decât acest membru

core-community-rescuing-stranded-members-requires = Salvarea membrilor rămași în urmă necesită autoritate de rotire (proprietar sau BAN)

core-community-rescue-requires-split-community = Salvarea necesită o comunitate divizată (nicio cheie publică de control deținută)

core-community-dissolved-accepts-no-new = Această comunitate este desființată — nu acceptă acțiuni noi de moderare

core-community-hide-message-channel = Nu poți ascunde acel mesaj în acest canal

core-community-only-owner-dissolve-community = Doar proprietarul poate desființa o comunitate

core-community-been-dissolved-cannot-founded = Această comunitate a fost desființată; nu poate fi refondată

core-community-founding-requires-ban-permission = Refondarea necesită permisiunea BAN și un rang mai înalt decât al fiecărui membru eliminat

core-community-control-plane-too-deep = Planul de control al comunității este prea adânc pentru a fi citit integral acum; refondarea s-a oprit pentru ca niciun membru să nu rămână în urmă.

core-community-do-member = Nu poți face asta acestui membru

core-community-move-them-voice-channel = Mută-l într-un canal vocal

core-community-banned-from-community = Ești interzis în această comunitate

core-community-fragment-would-not-open = Un fragment nu s-a putut deschide și poate fi cea mai nouă copie — se refuză scrierea

core-community-no-relay-we-write = Niciun releu pe care scriem nu a răspuns la citire

core-community-hold-fragments-refusing-rewrite = Se dețin { $count } din { $total } fragmente — se refuză rescrierea unui set pe care nu l-am citit complet

core-community-tombstone-published-but-relays = Piatra funerară a fost publicată, dar nu se află pe relee

core-community-admin-rights-synced-device = Drepturile tale de administrator nu sunt încă sincronizate pe acest dispozitiv — redeschide comunitatea și reîncearcă

core-community-founded-mid-action-epoch = Comunitatea s-a refondat în timpul acțiunii (epoca { $old } -> { $new }); reîncearcă

core-community-hold-community-staff-write = Nu deții cheia de scriere a personalului acestei comunități, deci nu poți promova încă în personal

core-community-held-staff-write-key = Cheia de scriere a personalului acestei comunități este coruptă; resincronizează înainte de promovare

core-community-only-community-owner-grant = Doar proprietarul comunității poate acorda @admin

core-community-only-community-owner-revoke = Doar proprietarul comunității poate revoca @admin

core-community-managing-roles-needs-manage = Gestionarea rolurilor necesită permisiunea „Gestionează rolurile”

core-community-role-current-state-could = Starea curentă a acestui rol nu a putut fi preluată; încearcă din nou după ce releele servesc planul de control

core-community-holds-most-roles = O comunitate poate avea cel mult { $max } roluri

core-community-there-no-room-beneath = Nu este loc sub rolul tău pentru unul nou; reordonează mai întâi rolurile

core-community-give-role-permissions-hold = Nu poți da unui rol permisiuni pe care nu le deții

core-community-only-edit-roles-beneath = Poți edita doar roluri aflate sub al tău

core-community-role-channel-changed-once = Canalul unui rol nu poate fi schimbat după creare

core-community-move-permissions-hold = Nu poți muta „{ $role }”: are permisiuni pe care nu le deții

core-community-still-uses-legacy-roster = Această comunitate folosește încă lista veche de membri

core-community-roles-read-try-again = Rolurile comunității nu au putut fi citite; încearcă din nou

core-community-no-room-left-bottom = Nu mai este loc jos; reordonează mai întâi rolurile

core-community-only-move-roles-beneath = Poți muta doar roluri aflate sub al tău, într-un loc aflat sub al tău

core-community-no-room-between-those-roles-move = Nu este loc între acele roluri; mută mai întâi un vecin

core-community-moving-there-would-take = Mutarea lui „{ $role }” acolo i-ar lua-o membrilor cărora nu o poți da

core-community-only-delete-roles-beneath = Poți șterge doar roluri aflate sub al tău

core-community-give-everyone-permissions-hold = Nu poți da tuturor permisiuni pe care nu le deții

core-community-only-channel-permissions-set = Doar permisiunile de canal pot fi setate pe canal

core-community-no-such-channel-category = Nu există un astfel de canal sau categorie

core-community-owner-holds-every-permission = Proprietarul deține fiecare permisiune peste tot

core-community-only-set-permissions-hold = Poți seta doar permisiuni pe care le deții, pentru roluri și membri aflați sub tine

core-community-syncing-swaps-permissions-set = Sincronizarea schimbă permisiuni pe care nu le poți seta; cere unei persoane care poate

core-community-change-who-see-private = Nu poți schimba cine vede acest canal privat: nu ai tu însuți acces la el.

core-community-device-hold-channel-key = Acest dispozitiv nu deține cheia acelui canal

core-community-active-signer-account = Semnatarul activ nu este acest cont

core-community-roster-read-whole-no-key-delivered = Lista de membri nu a putut fi citită integral; nicio cheie nu a fost livrată

core-community-only-owner-moves-community = Doar proprietarul mută o comunitate la noile roluri

core-community-already-uses-new-roles = Această comunitate folosește deja noile roluri

core-community-moves-new-roles-most = O comunitate trece la noile roluri cu cel mult { $max } canale

core-community-too-many-roles-carry = Prea multe roluri de transferat

core-community-the-control-plane-couldn-t-be = Planul de control nu a putut fi citit integral; nimic nu a fost modificat

core-community-member-holds-permissions-their = Acest membru deține permisiuni pe care tu nu le ai, deci deciziile lui nu pot fi păstrate; cere unei persoane care le deține

core-community-member-decided-more-than = Acest membru a decis mai mult decât poate păstra o înregistrare; nimic nu a fost modificat

core-community-member-earlier-record-being = Înregistrarea anterioară a acestui membru nu este servită; nimic nu a fost modificat, încearcă din nou în curând

core-community-only-owner-sets-owner = Doar proprietarul setează rolurile proprietarului

core-community-owner-holds-roles-only = Proprietarul deține roluri doar în noile roluri

core-community-only-change-roles-members = Poți schimba doar rolurile membrilor aflați sub tine

core-community-grant-beneath-own-role = Nu poți acorda „{ $role }”: nu se află sub rolul tău

core-community-remove-beneath-own-role = Nu poți elimina „{ $role }”: nu se află sub rolul tău

core-community-member-holds-most-roles = Un membru poate avea cel mult { $max } roluri

core-community-give-opens-access-someone = Nu poți da { $what }: deschide { $channels } la care nu ai acces. O persoană cu acces trebuie să o facă sau obține mai întâi acces.

core-community-member-current-grant-could = Acordarea curentă a acestui membru nu a putut fi preluată; încearcă din nou după ce releele servesc planul de control

core-community-editing-banlist-needs-ban = Editarea listei de interziceri necesită permisiunea BAN

core-community-you-do-not-outrank-a-member = Nu ai un rang mai înalt decât un membru vizat de această interzicere

core-community-private-channel-details-sealed = Detaliile acestui canal privat sunt sigilate sub o cheie pe care acest dispozitiv nu o are

core-community-history-read-full-try = Istoricul acestei comunități nu a putut fi citit integral; încearcă din nou într-o clipă

core-move-relay-address = { $address } nu este o adresă de releu

core-move-community-needs-least-one = O comunitate are nevoie de cel puțin un releu

core-move-community-lists-most-relays = O comunitate poate lista cel mult { $max } relee

core-move-answer = { $relay } nu a răspuns

core-move-account-changed-during-move = Contul s-a schimbat în timpul mutării

core-move-accept-which-concord-community = { $relay } nu acceptă { $what }, de care o comunitate Concord are nevoie, deci nimic nu a fost modificat. A spus: { $error }

core-move-rate-limiting-check-relay = A limitat frecvența verificării, iar un releu care pierde ce acceptă sub sarcină ar pierde postările acestei comunități când e aglomerat.

core-move-said-saved-test-but = { $relay } a spus că a salvat un test { $what }, dar nu îl servește înapoi, deci nimic nu a fost modificat.{ $load }

core-move-only-reached-over-device = { $relay } poate fi atins doar prin { $kind }, iar acest dispozitiv nu folosește { $kind } acum, deci nu a putut fi verificat și nimic nu a fost modificat.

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
} de pe releele vechi, deci unele postări vechi pot lipsi de pe cele noi

core-move-reading-community-from-relays = Se citește comunitatea de pe relee

core-move-none-relays-could-read = Niciunul dintre releele ei nu a putut fi citit

core-move-read-end = { $relay } nu a putut fi citit până la capăt

core-move-read-whole = Nu a putut fi citit integral

core-move-community-rules-read-full = Regulile acestei comunități nu au putut fi citite integral ({ $error }), deci nimic nu a fost modificat.

core-move-parts-community-history-read = { $count ->
    [one] O parte ({ $count }) din istoricul comunității nu a putut fi citită
    [few] { $count } părți din istoricul comunității nu au putut fi citite
   *[other] { $count } de părți din istoricul comunității nu au putut fi citite
} integral de pe releele ei vechi

core-move-copying-community-structure = Se copiază structura comunității

core-move-accept-all-community-events = { $relay } nu a acceptat toate evenimentele comunității, deci nimic nu a fost modificat. A spus: { $error }

core-move-confirming-holds = Se confirmă că { $relay } le deține

core-move-accepted-community-events-but = { $relay } a acceptat evenimentele comunității, dar nu le servește pe toate înapoi, deci nimic nu a fost modificat.

core-move-announcing-move = Se anunță mutarea

core-move-community-no-longer-held = Această comunitate nu mai este deținută

core-move-community-relays-changed-while = Releele comunității s-au schimbat în timpul acestei mutări, deci nimic nu a fost anunțat; încearcă din nou

core-move-none-current-relays-took = Niciunul dintre releele curente nu a preluat anunțul, deci membrii nu au putut afla de mutare și nimic nu a fost modificat ({ $error })

core-move-take-announcement = { $relay } nu a preluat anunțul ({ $error })

core-move-updating-community-list = Se actualizează lista ta de comunități

core-channel-join-calls-channel = Nu te poți alătura apelurilor din acest canal

core-channel-only-channel-writers-post = Doar scriitorii acestui canal pot posta aici

core-crypto-account-changed-before-write = Contul s-a schimbat înainte de această scriere; cheia lui nu mai este deblocată

core-crypto-decryption-failed-wrong-key = Decriptarea a eșuat (cheie greșită sau date corupte)

core-crypto-account-key-derivation-from = Derivarea cheii acestui cont provine dintr-un Vector mai nou; actualizează pentru a-l debloca

core-crypto-account-key-derivation-record = Înregistrarea de derivare a cheii acestui cont este deteriorată

core-crypto-account-encryption-changed-while = Criptarea acestui cont s-a schimbat în timpul deblocării; introdu din nou PIN-ul

core-crypto-incorrect-password = Parolă incorectă

core-crypto-encryption-failed = Criptarea a eșuat: { $error }

core-crypto-file-too-large-encrypt = Fișier prea mare pentru a fi criptat ca un singur atașament (peste 64 GiB)

core-crypto-refusing-download-name-outside = Se refuză un nume de descărcare în afara dosarului de descărcări

core-crypto-file-changed-while-being = Fișierul s-a schimbat în timpul trimiterii. Atașează-l din nou pentru a-l trimite.

core-delete-account-changed-before-deletion = Contul s-a schimbat înainte ca ștergerea să fie semnată

core-emoji-pack-not-found-any = Pachetul nu a fost găsit pe niciun releu

core-emoji-equip-most-packs-remove = Poți activa cel mult { $max } pachete. Elimină unul pentru a adăuga altul.

core-emoji-pack-hold-most-emojis = Un pachet poate conține cel mult { $max } de emoji-uri.

core-emoji-cannot-delete-pack-own = Nu poți șterge un pachet care nu îți aparține

core-emoji-account-swapped-during-reorder = Contul s-a schimbat în timpul reordonării — anulat

core-send-too-large-send-once = Prea mare pentru a fi trimis: { $size } după criptare, releele acceptă cel mult 64 KB

core-send-read-file = Fișierul nu a putut fi citit: { $error }

core-send-upload-failed = Încărcarea a eșuat:

core-send-upload-failed-error = Încărcarea a eșuat: { $error }

core-send-no-relay-accepted-message = Niciun releu nu a acceptat mesajul.

core-send-failed-send-dm-after = Mesajul direct nu a putut fi trimis după { $max } încercări (niciun releu nu a acceptat gift-wrap-ul)

core-send-invalid-npub = npub nevalid: { $error }

core-i2p-service-port-i2p-sam = Serviciul de pe portul { $port } nu este o punte I2P SAM.

core-i2p-sam-port = SAM { $version } pe portul { $port }

core-i2p-not-answering = Nu răspunde

core-i2p-building = Se construiește… { $seconds } s

core-i2p-off-i2p-only = Oprit (Doar I2P)

core-i2p-no-outproxy-answering = Niciun outproxy nu răspunde

core-i2p-through = Prin { $name }

core-i2p-not-used-yet = Încă nefolosit

core-i2p-reach-i2p-router-127 = Nu pot atinge routerul tău I2P la 127.0.0.1:{ $port }.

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

core-image-gif-declares-x-canvas = Acest GIF declară o pânză de { $width }x{ $height }; maximum 4096x4096

core-inbox-i2p-only-their-inbox = Modul Doar I2P este activ, deci releele lor de inbox sunt oprite.

core-inbox-their-inbox-relays-only = Releele lor de inbox pot fi atinse doar prin { $network }.

core-inbox-none-their-inbox-relays = Niciunul dintre releele lor de inbox nu poate fi atins pe această rețea.

core-inbox-i2p-only-vector-find = Modul Doar I2P este activ, deci Vector nu poate găsi releele lor de inbox.

core-inbox-vector-find-their-inbox = Vector nu poate găsi releele lor de inbox pe această rețea.

core-app-dms-no-per-message = Mesajele directe nu au expirare per mesaj

core-app-only-own-author-withdraw = Doar autorul unei reacții o poate retrage

core-app-empty-image-file = Fișier de imagine gol

core-app-no-blossom-servers-configured = Niciun server Blossom configurat

core-app-not-vector-invite-link = Nu este un link de invitație Vector

core-app-community-been-dissolved-invite = Această comunitate a fost desființată — invitația a fost eliminată

core-app-npub-hex-pubkey = { $bot } nu este un npub sau o cheie publică hex

core-app-empty-file = Fișier gol

core-app-community-been-dissolved = Această comunitate a fost desființată

core-app-reacted-message-not-found = Mesajul la care s-a reacționat nu a fost găsit

core-app-message-not-found-already = Mesajul nu a fost găsit (poate a fost deja șters?)

core-app-no-such-channel-community = Nu există un astfel de canal în această comunitate

core-app-private-channel-no-key = Acest canal privat nu are încă o cheie (se așteaptă livrarea noii chei)

core-app-moderation-tools-require-concord = Instrumentele de moderare necesită o comunitate Concord v2

core-app-policies-require-concord-v2 = Politicile necesită o comunitate Concord v2

core-app-policy-exceeds-maximum-document = Politica depășește dimensiunea maximă a documentului

core-app-none-relays-answered = Niciunul dintre releele tale nu a răspuns

core-app-founding-requires-concord-v2 = Refondarea necesită o comunitate Concord v2

core-app-kicking-requires-concord-v2 = Eliminarea necesită o comunitate Concord v2

core-app-pins-only-available-concord = Mesajele fixate sunt disponibile doar în comunitățile Concord v2

core-app-message-not-pinned = Acel mesaj nu este fixat

core-app-pin-carries-no-attachment = Această fixare nu conține niciun atașament

core-app-roles-need-concord-v2 = Rolurile necesită o comunitate Concord v2

core-app-new-roles-channel-access = La noile roluri, accesul la canal se setează pe canal

core-app-needs-concord-v2-community = Aceasta necesită o comunitate Concord v2

core-app-rescuing-requires-concord-v2 = Salvarea necesită o comunitate Concord v2

core-app-community-image-url-refused = URL-ul imaginii comunității a fost refuzat: { $error }

core-app-community-image-too-large = Imaginea comunității este prea mare

core-app-community-image-failed-integrity = Imaginea comunității a eșuat la verificarea integrității

core-app-relay-address = { $relay } nu este o adresă de releu

core-app-voice-relay-https-address = { $relay }: un releu vocal este o adresă https://

core-app-most-voice-relays = Cel mult { $max } relee vocale

core-app-join-leave-messages-go = Mesajele de alăturare și părăsire merg într-un canal de conversație

core-app-new-members-start-public = Membrii noi încep într-un canal public de text sau forum

core-app-send-uncompressed-share = { $error }; trimite-l necomprimat pentru a-l distribui așa cum este

core-app-invalid-nsec = nsec nevalid: { $error }

core-media-file-changed-while-being = Fișierul s-a schimbat în timp ce era mutat

core-media-keep-file = Fișierul nu a putut fi păstrat: { $error }

core-net-only-http-urls-allowed = Sunt permise doar URL-uri HTTP(S)

core-net-private-internal-ip-addresses = Adresele IP private/interne nu sunt permise

core-net-local-hostnames-not-allowed = Numele de gazdă locale nu sunt permise

core-net-vector-open-local-proxy = Vector nu a putut deschide proxy-ul său local.

core-net-network-changed = Rețeaua s-a schimbat.

core-embed-not-post-article-video = Nu este o referință la o postare, un articol sau un video

core-embed-not-found-any-relay = Nu a fost găsit pe niciun releu

core-embed-repost-say-what-reposted = Această redistribuire nu spune ce a redistribuit

core-embed-reposted-post-wasn-found = Postarea redistribuită nu a fost găsită

core-embed-unsupported-nostr-event-kind = Eveniment Nostr neacceptat (tip { $kind })

core-notify-sent-message = A trimis un mesaj

core-notify-sent-you-a-message = ți-a trimis un mesaj

core-notify-new-message = Mesaj nou

core-notify-received-message = Ai primit un mesaj

core-pins-pin-up-chats-unpin = Poți fixa până la { $max } conversații — anulează mai întâi fixarea uneia

core-pins-chat-not-pinned = Acea conversație nu este fixată

core-profile-relays-one-vector-read = Profilul tău de pe relee nu este unul pe care Vector îl poate citi, deci a fost lăsat așa cum este

core-profile-find-profile-relays = Profilul tău nu a putut fi găsit pe releele tale

core-profile-read-profile-from-relays = Profilul tău nu a putut fi citit de pe releele tale

core-rail-arranged-newer-version-vector = Această bară a fost aranjată de o versiune mai nouă de Vector

core-rail-holds-most-folders = O bară poate conține cel mult { $max } dosare

core-rail-no-such-folder = Nu există un astfel de dosar

core-rail-no-such-row = Nu există un astfel de rând

core-rail-no-such-community = Nu există o astfel de comunitate

core-download-file-exceeds-maximum-download = Fișierul depășește dimensiunea maximă de descărcare

core-download-cancelled = Descărcare anulată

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

core-sync-list-full-would-no = Această listă este plină: nu ar mai încăpea într-un singur eveniment

core-tor-exit-timed-out-reaching = Ieșirea Tor a expirat în timp ce încerca să ajungă la acest server.

core-tor-timed-out-building-path = Tor a expirat la construirea unei căi. Încearcă din nou.

core-tor-server-refused-connection-from = Acest server a refuzat conexiunea de la Tor.

core-tor-no-tor-exit-allows = Nicio ieșire Tor nu permite acest port.

core-tor-exit-find-server = Ieșirea Tor nu a putut găsi acest server.

core-tor-exit-reach-server = Ieșirea Tor nu a putut ajunge la acest server.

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

core-tor-timed-out-after = Tor a expirat după { $seconds } s.

core-tor-closed-connection = Tor a închis conexiunea.

core-tor-program-port-tor = Programul de pe acest port nu este Tor.

core-tor-refused-vector-connection = Tor a refuzat conexiunea Vector.

core-tor-answered-incorrectly = Tor a răspuns incorect.

core-tor-exit-policy-refused-connection = Politica de ieșire a Tor a refuzat această conexiune.

core-tor-exit-reach-server-network = Ieșirea Tor nu a putut ajunge la rețeaua acestui server.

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

core-transfer-account-no-key-device = Acest cont nu are nicio cheie pe acest dispozitiv de mutat

core-transfer-newer-transfer-replaced-one = Un transfer mai nou l-a înlocuit pe acesta

core-transfer-no-transfer-running = Niciun transfer nu rulează

core-transfer-codes-match-check-code = Codurile nu s-au potrivit. Verifică codul și încearcă din nou.

core-transfer-another-device-tried-use = Alt dispozitiv a încercat să folosească acest cod, deci transferul s-a oprit. Începe din nou cu un cod nou.

core-transfer-both-devices-signed-new = Ambele dispozitive sunt autentificate. Pe dispozitivul nou, alege Conectează-te cu alt dispozitiv pe ecranul de autentificare.

core-transfer-neither-device-signed-signed = Niciun dispozitiv nu este autentificat. Pe dispozitivul tău autentificat, deschide Setări și alege Conectează-te pe alt dispozitiv.

core-transfer-other-device-running-different = Celălalt dispozitiv rulează o altă versiune de Vector. Actualizează-le pe ambele și încearcă din nou.

core-transfer-declined-other-device = Transferul a fost refuzat pe celălalt dispozitiv.

core-transfer-account-arrive-intact-nothing = Contul nu a ajuns intact, deci nimic nu a fost salvat. Încearcă din nou.

core-transfer-number-entered-wrong-too = Numărul a fost introdus greșit de prea multe ori. Începe din nou.

core-transfer-something-went-wrong-between = Ceva nu a mers bine între dispozitive. Încearcă din nou.

core-transfer-both-devices-same-side = Ambele dispozitive sunt de aceeași parte a transferului. Unul trebuie să fie autentificat, iar celălalt nou.

core-transfer-the-number-was-entered-wrong-too = Numărul a fost introdus greșit de prea multe ori pe celălalt dispozitiv. Începe din nou.

core-transfer-other-device-stopped-waiting = Celălalt dispozitiv a încetat să mai aștepte. Începe din nou.

core-transfer-cancelled-other-device = Transferul a fost anulat pe celălalt dispozitiv.

core-transfer-lost-connection-relays-check = S-a pierdut conexiunea la relee. Verifică conexiunea și dacă ceasul dispozitivului este corect.

core-transfer-nothing-happened-while-transfer = Nu s-a întâmplat nimic o vreme, deci transferul s-a oprit. Începe din nou când ești gata.

core-transfer-code-expired-start-again = Codul a expirat. Începe din nou pentru unul nou.

core-transfer-reach-relays-check-connection = Releele nu au putut fi contactate. Verifică conexiunea și încearcă din nou.

core-network-valid-server-address = Aceasta nu este o adresă de server validă.

core-network-enter-b32-i2p-address = Introdu o adresă .b32.i2p.

core-network-enter-onion-address = Introdu o adresă .onion.

core-network-addresses-supported-yet = Adresele { $kind } nu sunt încă acceptate.

core-network-already-running = O rețea rulează deja.

core-network-add-up-8-outproxies = Poți adăuga până la 8 outproxy-uri.

core-network-enter-name-up-32 = Introdu un nume de cel mult 32 de caractere.

core-network-enter-b32-i2p-i2p = Introdu o adresă .b32.i2p sau .i2p.

core-network-outproxy-already-list = Acest outproxy este deja în listă.

core-network-keep-one-outproxy-turn = Păstrează un outproxy activ sau activează Doar I2P.

core-network-save-applies-until-vector = Nu s-a putut salva. Se aplică până la repornirea Vector.

core-network-i2p-address = adresă I2P

core-network-vector-still-connecting = Vector încă se conectează.

core-network-still-connecting = { $network } încă se conectează.

core-network-cant-reach-tor = Nu pot ajunge la Tor la 127.0.0.1:{ $port }.

core-network-i2p-name-router-address = Acest nume I2P nu se află în agenda de adrese a routerului tău. Folosește adresa lui .b32.i2p.

core-network-i2p-address-online-right = Această adresă I2P nu este online acum.

core-network-outproxy-reach-server = Outproxy-ul { $name } nu a putut ajunge la acest server.

core-network-no-outproxy-here-allows = Niciun outproxy de aici nu permite portul { $port }.

core-network-timed-out = Timp expirat.

core-network-use-wss-ws-i2p = Folosește wss:// sau ws:// pentru o adresă .i2p sau .onion.

core-network-relay-url-must-include = URL-ul releului trebuie să includă o gazdă

core-network-server-only-reachable-over = Acest server poate fi atins doar prin { $network }.

core-network-vector-reach-addresses-yet = Vector nu poate încă ajunge la adrese { $network }.

core-network-i2p-only-server-off = Modul Doar I2P este activ, deci acest server este oprit.

core-network-i2p-reach-bare-ip = I2P nu poate ajunge la o adresă IP simplă.

core-network-local-addresses-reachable-over = Adresele locale nu pot fi atinse prin I2P.

core-network-blocked = Blocat: { $detail }

core-network-inside = În interiorul { $network }

core-network-through = Prin { $address }

core-network-through-tor = Prin Tor

core-network-through-outproxy = Prin outproxy-ul { $name }

core-network-through-an-outproxy = Printr-un outproxy

core-network-build-include = Această versiune nu include { $network }.

core-network-look-up-i2p-only = Nu poate fi căutat în modul Doar I2P.

core-network-relay-list = Acest releu nu listează { $noun }.

core-network-relay-lists = Acest releu listează { $noun }.

core-network-checked-serves = Verificat. Servește { $host }.

core-network-address-serve-vector-use = Această adresă nu servește { $host }. Vector nu o va folosi.

core-network-connect-check-address = Conectează-te la { $network } pentru a verifica această adresă.

core-network-server-no-yet = Acest server nu are încă { $address }.

core-network-cancelled = Anulat.

core-wallpaper-image-too-large-mb = Imaginea este prea mare ({ $size } MB). Fundalurile au maximum { $max } MB.

core-wallpaper-wallpapers-must-image-files = Fundalurile trebuie să fie fișiere de imagine.

core-wallpaper-svg-too-complex-use = Acel SVG este prea complex pentru a fi folosit ca fundal.

core-wallpaper-no-wallpaper-preview-publish = Nu există previzualizare de fundal de publicat. Alege mai întâi o imagine.

core-wallpaper-upload-failed = Încărcarea fundalului a eșuat: { $error }

core-wallpaper-send-wallpaper-check-relays = Fundalul nu a putut fi trimis. Verifică dacă releele pe care le împărtășești cu contactul tău sunt accesibile, apoi încearcă din nou. ({ $error })

core-wallpaper-download-failed = Descărcarea fundalului a eșuat: { $error }

core-wallpaper-remove-wallpaper-check-relays = Fundalul nu a putut fi eliminat. Verifică dacă releele pe care le împărtășești cu contactul tău sunt accesibile, apoi încearcă din nou. ({ $error })

core-permission-read-clipboard = Citire clipboard

core-permission-write-clipboard = Scriere clipboard

core-permission-autoplay-media = Redare automată media

core-permission-screen-capture = Captură de ecran

core-permission-midi-devices = Dispozitive MIDI

core-permission-keep-screen = Păstrează ecranul aprins

core-permission-speaker-selection = Selectarea difuzorului

core-permission-light-sensor = Senzor de lumină

core-permission-access-microphone-voice-chat = Acces la microfon pentru conversații vocale sau înregistrare

core-permission-access-camera-video-calls = Acces la cameră pentru apeluri video sau fotografii

core-permission-access-device-location = Acces la locația dispozitivului

core-permission-read-text-from-clipboard = Citește text din clipboard

core-permission-copy-text-clipboard = Copiază text în clipboard

core-permission-enter-fullscreen-mode = Intră în modul ecran complet

core-permission-automatically-play-audio-video = Redă automat audio și video

core-permission-capture-screen-window = Capturează ecranul sau fereastra

core-permission-connect-midi-instruments-controllers = Conectează-te la instrumente și controlere MIDI

core-permission-play-video-floating-window = Redă video într-o fereastră flotantă

core-permission-prevent-screen-from-sleeping = Împiedică intrarea ecranului în repaus

core-permission-choose-which-speaker-use = Alege ce difuzor să fie folosit pentru audio

core-permission-detect-device-acceleration-movement = Detectează accelerația și mișcarea dispozitivului

core-permission-detect-device-rotation-orientation = Detectează rotația și orientarea dispozitivului

core-permission-access-compass-magnetic-field = Acces la date despre busolă și câmp magnetic

core-permission-detect-ambient-light-levels = Detectează nivelurile de lumină ambientală

core-permission-connect-bluetooth-devices = Conectează-te la dispozitive Bluetooth

core-permission-camera = Cameră

core-permission-location = Locație

core-permission-fullscreen = Ecran complet

core-permission-accelerometer = Accelerometru

core-permission-gyroscope = Giroscop

core-permission-magnetometer = Magnetometru

core-permission-bluetooth = Bluetooth

core-miniapp-listing-keeps-app-id = O listare își păstrează ID-ul aplicației

core-miniapp-only-publisher-edit-listing = Doar editorul acesteia poate edita această listare

core-miniapp-realtime-unavailable = Timp real indisponibil: { $error }

core-miniapp-not-community-channel = Nu este un canal de comunitate

core-miniapp-invalid-mini-app = Mini App nevalid: { $error }

core-miniapp-invalid-manifest-too-large = Manifest nevalid: prea mare

core-miniapp-invalid-manifest = Manifest nevalid: { $error }

core-search-prepare-failed = Interogarea de căutare nu a putut fi pregătită: { $error }

core-search-query-failed = Interogarea de căutare nu a putut fi rulată: { $error }
