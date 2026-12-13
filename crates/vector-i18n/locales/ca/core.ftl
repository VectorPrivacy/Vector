### Text que el motor de Vector escriu per a les persones: errors, estat de la xarxa, polítiques de moderació.
### L’aplicació associa cada línia que rep amb una d’aquestes, de manera que un missatge d’aquí apareix
### allà on abans sortia l’anglès del motor.

## Pujar un fitxer a un servidor multimèdia.

core-upload-stalled-accepted-nothing-bytes = La pujada s’ha encallat: { $server } no ha acceptat res durant { $seconds } s ({ $sent } de { $total } bytes enviats)
core-upload-stalled-received-all-bytes = La pujada s’ha encallat: { $server } ha rebut els { $total } bytes però no ha respost en { $seconds } s
core-upload-request-failed = Ha fallat la sol·licitud de pujada: { $error }
core-upload-no-upload-attempts-were = No s’ha fet cap intent de pujada
core-upload-accepted-upload-but-blob = { $server } ha acceptat la pujada, però el blob no es pot recuperar
core-upload-no-media-server-configured = No hi ha cap servidor multimèdia configurat.
core-upload-accept-files = { $host } no accepta fitxers de tipus { $kind }.
core-upload-refused-files-before = { $host } ja ha rebutjat abans fitxers de { $size }.
core-upload-today-upload-allowance-used = La quota de pujada d’avui de { $limit } a { $host } s’ha esgotat (fins ara has pujat { $used }). Es restableix a mitjanit UTC.
core-upload-today-s-upload-allowance-on-is = La quota de pujada d’avui a { $host } s’ha esgotat. Es restableix a mitjanit UTC.
core-upload-storage-full-delete-some = El teu emmagatzematge a { $host } és ple ({ $used } de { $limit }). Elimina-hi alguns fitxers o fes servir un altre servidor.
core-upload-storage-full = El teu emmagatzematge a { $host } és ple.
core-upload-allows-files-up-account = { $host } permet fitxers de fins a { $limit } per al teu compte.
core-upload-accept-file-large = { $host } no acceptarà un fitxer tan gran.
core-upload-accept-kind-file = { $host } no accepta aquest tipus de fitxer.
core-upload-only-takes-uploads-from = { $host } només accepta pujades de comptes de Vector que reconeix. { $detail }
core-upload-rate-limiting-try-again = { $host } t’està limitant la velocitat; torna-ho a provar d’aquí a { $seconds } s.
core-upload-is-rate-limiting-you-try-again = { $host } t’està limitant la velocitat; torna-ho a provar d’aquí a una estona.
core-upload-out-space = { $host } s’ha quedat sense espai.
core-upload-blocked-file = { $host } ha bloquejat aquest fitxer.
core-upload-vector-checking-time-relays = Vector està comprovant l’hora amb els teus relés; torna-ho a provar d’aquí a un moment.
core-upload-turn-decentralised-clock-settings = Activa el Rellotge descentralitzat a Configuració, o posa el rellotge d’aquest dispositiu perquè s’actualitzi automàticament.
core-upload-rejected-upload-signature-timestamp = { $host } ha rebutjat la marca de temps de la signatura de la pujada — potser el rellotge d’aquest dispositiu no va bé.
core-upload-rejected-upload-authorization = { $host } ha rebutjat l’autorització de la pujada ({ $detail }).
core-upload-hit-internal-error = { $host } ha tingut un error intern.
core-upload-refused-vector-upload-signature = { $host } ha refusat la signatura de pujada de Vector ({ $detail }).
core-upload-having-trouble-http = { $host } té problemes (HTTP { $status }).
core-upload-request-failed-short = Ha fallat la sol·licitud de pujada
core-upload-cancelled = Pujada cancel·lada
core-upload-stalled = La pujada s’ha encallat
core-upload-stopped-accepting-file-mid = { $host } ha deixat d’acceptar el fitxer a mig camí.
core-upload-could-not-reached = No s’ha pogut arribar a { $host }.
core-upload-altered-file-instead-storing = { $host } ha alterat el fitxer en lloc de desar-lo.
core-upload-no-media-server-is-configured-add = No hi ha cap servidor multimèdia configurat. Afegeix-ne un a Configuració → Xarxa.
core-upload-no-media-server-accepted = Cap servidor multimèdia ha acceptat el fitxer:
core-upload-i2p-only-media-servers = I2P-Only està activat, així que els teus servidors multimèdia estan desactivats.
core-upload-take-uploads-from-account = { $host } no acceptarà pujades d’aquest compte.
core-upload-allows-files-up = { $host } permet fitxers de fins a { $bytes }.
core-upload-invalid-server-url = URL del servidor no vàlida: { $error }
core-upload-clock-slow = { $host } diu que el rellotge d’aquest dispositiu va uns { $span } endarrerit. { $hint }
core-upload-clock-fast = { $host } diu que el rellotge d’aquest dispositiu va uns { $span } avançat. { $hint }
core-span-seconds = { $count ->
    [one] { $count } segon
   *[other] { $count } segons
}
core-span-minutes = { $count ->
    [one] { $count } minut
   *[other] { $count } minuts
}
core-span-hours = { $count ->
    [one] { $count } hora
   *[other] { $count } hores
}
core-span-days = { $count ->
    [one] { $count } dia
   *[other] { $count } dies
}

## Afegir un servidor multimèdia.

core-media-server-url-cannot-empty = L’URL no pot estar buida
core-media-server-url-must-use-https = L’URL ha d’usar https:// o http://
core-media-server-url-must-include-host = L’URL ha d’incloure un amfitrió
core-media-server-invalid-url = URL no vàlida: { $error }

## Reaccionar a un missatge.

core-reaction-message-reached-reaction-limit = Aquest missatge ha arribat al límit de reaccions
core-reaction-used-all-new-reactions = Has gastat totes les reaccions noves en aquest missatge

## Trucades un a un.

core-call-calls-not-available = Les trucades no estan disponibles
core-call-voice-available-platform-yet = La veu encara no està disponible en aquesta plataforma
core-call-not-available-platform = No disponible en aquesta plataforma
core-call-not-valid-npub = No és un npub vàlid
core-call-leave-voice-channel-first = Primer surt del canal de veu
core-call-already-call = Ja ets en una trucada
core-call-no-incoming-call-accept = No hi ha cap trucada entrant per acceptar
core-call-no-call = Cap trucada
core-call-they-cannot-receive-video = No poden rebre vídeo
core-call-screen-recording-off-vector = La gravació de pantalla està desactivada per a Vector a la Configuració del sistema

## Canals de veu d’una comunitat.

core-voice-not-call = No és en aquesta trucada
core-voice-unavailable = Veu no disponible: { $error }
core-voice-end-call-first = Primer acaba la trucada
core-voice-channel = Aquest no és un canal de veu
core-voice-channel-key-hasn-arrived = La clau d’aquest canal encara no ha arribat
core-voice-connect-channel = No pots connectar-te a aquest canal
core-voice-share-video-channel = No pots compartir vídeo en aquest canal
core-voice-not-in-that-call = No és en aquesta trucada
core-voice-moderator-muted-call = Un moderador t’ha silenciat en aquesta trucada
core-voice-moderator-deafened-call = Un moderador t’ha ensordit en aquesta trucada
core-voice-video-ready-call-yet = El vídeo encara no està a punt en aquesta trucada
core-voice-they-share-video-here = No poden compartir vídeo aquí
core-voice-no-such-channel = No existeix aquest canal

## Polítiques de moderació de les quals pot partir una comunitat: noms, descripcions, exemples i opcions.

core-preset-one-message = { $count ->
    [one] { $count } coincidència
   *[other] { $count } coincidències
} en un missatge
core-preset-window = { $count ->
    [one] { $count } coincidència
   *[other] { $count } coincidències
} a la finestra
core-preset-trips = Salta a { $thresholds }.
core-preset-list-matched-whole-words = { $count ->
    [one] { $count } paraula
   *[other] { $count } paraules
} a la llista, que només coincideixen com a paraules senceres si no les envoltes amb *.
core-preset-link-domains = Dominis dels enllaços
core-preset-blocked-subdomains-included = { $count ->
    [one] { $count } domini bloquejat
   *[other] { $count } dominis bloquejats
}, subdominis inclosos.
core-preset-same-message-repeated = Mateix missatge repetit
core-preset-one-account-posting-same = Un compte que publica una vegada i una altra el mateix en { $minutes ->
    [one] { $minutes } minut
   *[other] { $minutes } minuts
}. S’ignoren les majúscules, la puntuació i els dígits, així que canviar-los no serveix de res.
core-preset-one-account-posting-the-same-thing = Un compte que publica una vegada i una altra el mateix. S’ignoren les majúscules, la puntuació i els dígits, així que canviar-los no serveix de res.
core-preset-posting-too-fast = Publica massa de pressa
core-preset-one-account-messages-counted = Els missatges d’un compte comptats en qualsevol període de { $seconds ->
    [one] { $seconds } segon
   *[other] { $seconds } segons
}, sigui el que sigui que diguin.
core-preset-mass-tagging = Etiquetatge massiu
core-preset-how-many-distinct-people = Quantes persones DIFERENTS esmenta un missatge. Etiquetar la mateixa persona diverses vegades compta una sola vegada.
core-preset-many-accounts-one-line = Molts comptes, una sola línia
core-preset-more-separate-accounts-posting = { $count } o més comptes diferents que publiquen la mateixa línia alhora. La forma d’un atac massiu.
core-preset-join-flood = Allau d’unions
core-preset-more-joins-within-minutes = { $count } o més unions en { $minutes ->
    [one] { $minutes } minut
   *[other] { $minutes } minuts
}.
core-preset-new-account = Compte nou
core-preset-joined-less-than-hours = S’hi va unir fa menys de { $hours ->
    [one] { $hours } hora
   *[other] { $hours } hores
}.
core-preset-barely-posted = Gairebé no ha publicat
core-preset-posted-most = Ha publicat com a màxim { $count ->
    [one] { $count } missatge
   *[other] { $count } missatges
}.
core-preset-someone-posts-word-from = Algú publica una paraula de la teva llista.
core-preset-words-catch = Paraules a detectar
core-preset-one-per-line-use = Una per línia. Fes servir *paraula* per detectar-la dins de paraules més llargues.
core-preset-someone-posts-link-domain = Algú publica un enllaç a un domini de la teva llista.
core-preset-domains-block = Dominis a bloquejar
core-preset-one-per-line-matches = Un per línia. Coincideix amb el domini i els seus subdominis.
core-preset-one-account-posting-same-thing-over-over = Un compte que publica una vegada i una altra el mateix en mitja hora. S’ignoren les majúscules, la puntuació i els dígits, així que canviar-los no serveix de res.
core-preset-one-message-naming-crowd = Un missatge que esmenta una multitud. Compta persones diferents, així que vint tocs a una sola persona és una persona: molest, però no un atac massiu.
core-preset-one-account-posting-faster = Un compte que publica més de pressa del que una persona escriu amb raó, digui el que digui. Atrapa un spammer que varia el text just prou perquè sembli diferent cada vegada.
core-preset-over-how-many-seconds = En quants segons
core-preset-span-counts-within-10 = El període en què compta. Amb 10 atrapa una ràfega; amb 60 atrapa una allau sostinguda.
core-preset-separate-accounts-posting-same = Comptes diferents que publiquen la mateixa línia alhora. La forma d’un atac massiu.
core-preset-vector-defaults = Valors per defecte de Vector
core-preset-raid-detection-running-here = Detecció d’atacs massius, que ja funciona aquí. Obre-la per llegir totes les regles, o desa’n la teva pròpia versió.
core-preset-swarm-fresh-accounts-posting = Un eixam de comptes nous que publiquen una sola línia
core-preset-built-anti-raid-policy = Una política antiatac integrada: detecta els atacs massius de manera proactiva i t’avisa amb una llista de sospitosos per gestionar-los ràpidament.
core-preset-what-these-rules-do = Què fan aquestes regles
core-preset-every-rule-runs-here = Totes les regles que s’apliquen aquí, per ordre.
core-preset-how-much-takes-trip = Què cal perquè una regla salti, i com de segur és el resultat.
core-preset-scam-links = Enllaços d’estafa
core-preset-blocks-link-shorteners-redirectors = Bloqueja els escurçadors i redirectors d’enllaços darrere dels quals s’amaguen les estafes.
core-preset-claim-airdrop-bit-ly = Reclama el teu airdrop a bit.ly/…
core-preset-only-catches-shorteners-bundled = Només detecta els escurçadors de la llista inclosa, més qualsevol domini que hi afegeixis.
core-preset-also-block-these-domains = Bloqueja també aquests dominis
core-preset-one-per-line-bundled = Un per línia. La llista d’escurçadors inclosa sempre hi és.
core-preset-never-flag-these-domains = No marquis mai aquests dominis
core-preset-own-links-docs-anything = Els teus propis enllaços, documents, qualsevol cosa de confiança.
core-preset-no-spam = Sense spam
core-preset-same-message-over-over = El mateix missatge una vegada i una altra, d’un sol compte o de molts.
core-preset-same-pitch-twelve-times = El mateix discurs, dotze vegades
core-preset-counts-shapes-not-words = Compta formes, no paraules: canviar majúscules, puntuació o dígits no ajuda un spammer.
core-preset-word-filter = Filtre de paraules
core-preset-any-list-words-choose = Qualsevol llista de paraules que triïs, amb excepcions per canal.
core-preset-spoilers-slurs-scam-phrase = Espòilers, insults o una frase d’estafa
core-preset-whole-words-default-filtering = Paraules senceres per defecte, així que filtrar «art» deixa en pau «part».
core-preset-allowed-these-channels = Permès en aquests canals
core-preset-filter-ignores-these-channels = El filtre ignora del tot aquests canals.
core-preset-mass-tagging-name = Etiquetatge massiu
core-preset-one-message-names-crowd = Un missatge que esmenta una multitud, en lloc d’una persona.
core-preset-post-tagging-twelve-people = Una publicació que etiqueta dotze persones alhora
core-preset-counts-distinct-people-per = Compta persones diferents per missatge: tocar vint vegades una sola persona compta com una, perquè ho és.
core-preset-announcement-channels-where-tagging = Canals d’anuncis on etiquetar tothom és la gràcia.
core-preset-rate-limit = Límit de velocitat
core-preset-too-many-messages-too = Massa missatges massa de pressa d’un sol compte, digui el que digui.
core-preset-twelve-messages-ten-seconds = Dotze missatges en deu segons
core-preset-counts-messages-not-content = Compta missatges, no contingut: algú que escriu de pressa en un canal animat pot fer-la saltar, així que previsualitza abans d’activar-la.
core-preset-start-from-scratch = Comença de zero
core-preset-empty-policy-name-add = Una política buida. Posa-li nom, afegeix-hi les regles que vulguis i previsualitza abans que s’apliqui res.
core-preset-whatever-community-actually-needs = El que aquesta comunitat necessiti de debò
core-preset-policy-no-rules-catches = Una política sense regles no detecta res, i la previsualització t’ho dirà.
core-preset-policy-name = Nom de la política
core-preset-what-will-see-list = El que veuràs a la llista.
core-preset-add-many-like-any = Afegeix-ne tantes com vulguis. Qualsevol d’elles pot condemnar per si sola.
core-preset-these-channels-ignored-entirely = Aquests canals s’ignoren del tot.
core-preset-new-policy = Política nova
core-preset-words = Paraules
core-preset-patterns = Patrons
core-preset-rules = Regles
core-preset-expressions = { $count ->
    [one] { $count } expressió
   *[other] { $count } expressions
} comparades amb cada missatge.
core-preset-hits = { $count ->
    [one] { $count } coincidència
   *[other] { $count } coincidències
}
core-preset-then = { $first }, després { $next }

## Per què una política de moderació ha marcat un membre, a la previsualització.

core-policy-posted-same-message-other = Ha publicat el mateix missatge que { $count } { $count ->
    [one] altre membre
   *[other] altres membres
} — «{ $quoted }»
core-policy-joined-burst = S’hi ha unit en una ràfega de { $count }
core-policy-barely-posted = Gairebé no ha publicat
core-policy-repeated-one-message-times = Ha repetit un missatge { $count ->
    [one] una vegada
   *[other] { $count } vegades
}
core-policy-posted-flagged-link = Ha publicat { $count ->
    [one] { $count } enllaç marcat
   *[other] { $count } enllaços marcats
}
core-policy-posted-flagged-link-s = Ha publicat { $count ->
    [one] { $count } enllaç marcat
   *[other] { $count } enllaços marcats
}: { $domains }
core-policy-used-time = Ha usat { $name } { $count ->
    [one] (una vegada)
   *[other] ({ $count } vegades)
}
core-policy-matched-rule = Ha coincidit amb la regla { $rule }
core-policy-long-standing-member = Membre de fa temps
core-policy-sent-messages = Ha enviat { $count ->
    [one] { $count } missatge
   *[other] { $count } missatges
} en { $seconds } s

## Per què la comprovació d’atacs massius sospita d’un membre, o l’exculpa.

core-raid-community-owner = Propietari de la comunitat
core-raid-holds-role = Té un rol
core-raid-posted-same-message-other = Ha publicat el mateix missatge que { $count } { $count ->
    [one] altre membre
   *[other] altres membres
}
core-raid-joined-last-24h = S’hi ha unit en les últimes 24 h
core-raid-never-posted = Mai no ha publicat
core-raid-only-message = Només { $count ->
    [one] { $count } missatge
   *[other] { $count } missatges
}
core-raid-repeats-one-message = Repeteix un sol missatge
core-raid-long-standing-active-member = Membre actiu de fa temps
core-raid-varied-conversation-history = Historial de converses variat

## Comunitats: permisos, rols, canals, invitacions i moderació. Els errors comencen amb minúscula en anglès perquè l’aplicació els mostra tal com s’escriuen; comença’ls com convingui en el teu idioma.

core-community-svg-supported-community-icons = Els SVG no s’admeten com a icones ni bàners de comunitat
core-community-relay-stopped-answering = El relé ha deixat de respondre
core-community-still-connecting-wait-moment = { $network } encara s’està connectant. Espera un moment i torna-ho a provar.
core-community-none-community-relays-reachable = Cap dels relés d’aquesta comunitat és accessible per { $network }.
core-community-no-relay-accepted-event = Cap relé ha acceptat l’esdeveniment
core-community-no-relay-accepted-the-event-within = Cap relé ha acceptat l’esdeveniment en { $seconds } s
core-community-only-community-staff-hold = Només l’equip de la comunitat té la clau d’escriptura d’aquesta comunitat; demana a un administrador que torni a enviar la teva promoció
core-community-already-invite-link-labeled = Ja tens un enllaç d’invitació amb l’etiqueta «{ $label }». Tria una etiqueta diferent.
core-community-needs-permission = { $action } necessita el permís { $permission }
core-community-category-needs-name = Una categoria necessita un nom
core-community-holds-most-categories = Una comunitat pot tenir com a màxim { $max } categories
core-community-no-room-another-category = No hi ha lloc per a una altra categoria
core-community-no-room-between-those = No hi ha lloc entre aquestes categories
core-community-no-room-between-those-channels = No hi ha lloc entre aquests canals
core-community-category-sets-own-permissions = Aquesta categoria defineix els seus propis permisos, així que un canal que hi és necessita Gestionar rols per canviar-los
core-community-duplicate-private-channel-read = No pots duplicar un canal privat que no pots llegir
core-community-channel-permissions-set-above = Aquest canal té permisos definits per sobre dels teus rols, així que només algú per sobre teu el pot duplicar
core-community-channel-made-but-not = El canal s’ha creat, però no s’hi ha copiat tot: { $error }
core-community-no-room-order-these = No hi ha lloc per ordenar-los
core-community-making-channel-private-needs = Fer privat un canal necessita que la comunitat tingui els rols nous
core-community-only-edit-private-channel = Només pots editar un canal privat que puguis llegir
core-community-channel-public-every-member = El canal és públic: tots els membres ja el llegeixen
core-community-channel-is-public-every-member-already = El canal és públic — tots els membres ja el llegeixen
core-community-not-authorized-manage-channel = No tens autorització per gestionar l’accés d’aquest canal
core-community-channel-no-permission-less = El canal no té cap rol d’accés sense permisos per concedir
core-community-channel-public-there-no = El canal és públic — no hi ha cap accés per revocar
core-community-owner-supreme-cannot-removed = El propietari és suprem i no es pot treure
core-community-channel-access-role-not = El rol d’accés d’aquest canal encara no s’ha plegat — torna-ho a provar quan el plànol de control el serveixi
core-community-we-hold-no-key = No tenim cap clau d’aquest canal, així que no el podem rotar
core-community-roster-read-whole-no = No s’ha pogut llegir la llista completa, així que encara no s’ha rotat cap canal
core-community-the-roster-couldn-t-be-read = No s’ha pogut llegir la llista completa, així que encara no s’ha rotat cap canal; es reintentarà en el següent seguiment
core-community-too-many-invite-links = Hi ha massa enllaços d’invitació per sincronitzar: primer revoca’n alguns o deixa que caduquin
core-community-private-channel-key-not = La clau d’aquest canal privat encara no ha arribat
core-community-copy-invite-list-read = No s’ha pogut llegir una còpia de la teva llista d’invitacions, així que no se sobreescriu: { $error }
core-community-channel-pins-sealed-under = Els fixats d’aquest canal estan segellats amb una clau que no tens; fixar-ne n’esborraria els existents
core-community-channel-already-holds-pins = Aquest canal ja té { $max } fixats; primer deixa’n de fixar un
core-community-message-not-found-device = No s’ha trobat el missatge a l’historial d’aquest dispositiu
core-community-message-wrap-no-longer = Els relés d’aquesta comunitat ja no serveixen l’embolcall del missatge
core-community-message-from-key-epoch = Aquest missatge és d’una època de clau que aquest dispositiu ja no té
core-community-message-seal-form-cannot = La forma de segell d’aquest missatge no es pot fixar
core-community-message-proof-did-not = La prova d’aquest missatge no s’ha verificat
core-community-message-from-root-epoch = Aquest missatge és d’una època d’arrel que aquest dispositiu ja no té
core-community-no-invite-list-found = No s’ha trobat cap llista d’invitacions de la qual revocar
core-community-control-plane-read-whole = No s’ha pogut llegir sencer el plànol de control
core-community-invite-expired = Aquesta invitació ha caducat
core-community-invite-link-been-revoked = Aquest enllaç d’invitació s’ha revocat
core-community-invite-bundle-not-found = No s’ha trobat el paquet d’invitació als relés
core-community-timed-out-here-until = Estàs aïllat temporalment aquí fins a les { $time }
core-community-not-authorized-kick-member = No tens autorització per expulsar aquest membre
core-community-only-time-out-members = Només pots aïllar temporalment membres per sota teu, amb Aïllar membres temporalment
core-community-nickname-hold-line-breaks = Un sobrenom no pot tenir salts de línia ni caràcters de control
core-community-nickname-most-characters = Un sobrenom pot tenir com a màxim { $max } caràcters
core-community-change-nickname-here = No pots canviar el teu sobrenom aquí
core-community-only-change-nicknames-members = Només pots canviar els sobrenoms de membres per sota teu, amb Gestionar sobrenoms
core-community-do-not-outrank-member = No ets de rang superior a aquest membre
core-community-rescuing-stranded-members-requires = Rescatar membres encallats requereix autoritat de rotació (propietari o veto)
core-community-rescue-requires-split-community = El rescat requereix una comunitat dividida (sense clau pública de control)
core-community-dissolved-accepts-no-new = Aquesta comunitat està dissolta — no accepta cap acció de moderació nova
core-community-hide-message-channel = No pots amagar aquest missatge en aquest canal
core-community-only-owner-dissolve-community = Només el propietari pot dissoldre una comunitat
core-community-been-dissolved-cannot-founded = Aquesta comunitat s’ha dissolt; no es pot tornar a fundar
core-community-founding-requires-ban-permission = Tornar a fundar requereix el permís Vetar membres i ser de rang superior a tots els membres retirats
core-community-control-plane-too-deep = El plànol de control de la comunitat és massa profund per llegir-lo sencer ara mateix; s’ha aturat la nova fundació perquè no es quedi enrere cap membre.
core-community-do-member = No pots fer això a aquest membre
core-community-move-them-voice-channel = Mou-lo a un canal de veu
core-community-banned-from-community = Tens el veto en aquesta comunitat
core-community-fragment-would-not-open = Un fragment no s’ha pogut obrir, i podria ser la còpia més recent — es refusa escriure
core-community-no-relay-we-write = Cap relé on escrivim ha respost a la lectura
core-community-hold-fragments-refusing-rewrite = Tenim { $count } de { $total } fragments — es refusa reescriure un conjunt que no hem llegit del tot
core-community-tombstone-published-but-relays = La làpida s’ha publicat però no és als relés
core-community-admin-rights-synced-device = Els teus drets d’administrador encara no s’han sincronitzat en aquest dispositiu — torna a obrir la comunitat i reintenta
core-community-founded-mid-action-epoch = La comunitat s’ha tornat a fundar durant l’acció (època { $old } -> { $new }); reintenta
core-community-hold-community-staff-write = No tens la clau d’escriptura de l’equip d’aquesta comunitat, així que encara no pots promoure a l’equip
core-community-held-staff-write-key = La clau d’escriptura de l’equip d’aquesta comunitat està malmesa; torna a sincronitzar abans de promoure
core-community-only-community-owner-grant = Només el propietari de la comunitat pot concedir @admin
core-community-only-community-owner-revoke = Només el propietari de la comunitat pot revocar @admin
core-community-managing-roles-needs-manage = Gestionar rols necessita el permís Gestionar rols
core-community-role-current-state-could = No s’ha pogut obtenir l’estat actual d’aquest rol; torna-ho a provar quan els relés serveixin el plànol de control
core-community-holds-most-roles = Una comunitat pot tenir com a màxim { $max } rols
core-community-there-no-room-beneath = No hi ha lloc sota el teu rol per a un de nou; primer reordena els rols
core-community-give-role-permissions-hold = No pots donar a un rol permisos que no tens
core-community-only-edit-roles-beneath = Només pots editar rols per sota del teu
core-community-role-channel-changed-once = El canal d’un rol no es pot canviar un cop creat
core-community-move-permissions-hold = No pots moure «{ $role }»: té permisos que no tens
core-community-still-uses-legacy-roster = Aquesta comunitat encara usa la llista antiga
core-community-roles-read-try-again = No s’han pogut llegir els rols de la comunitat; torna-ho a provar
core-community-no-room-left-bottom = No queda lloc a la part inferior; primer reordena els rols
core-community-only-move-roles-beneath = Només pots moure rols per sota del teu, a un lloc per sota del teu
core-community-no-room-between-those-roles-move = No hi ha lloc entre aquests rols; primer mou’n un de veí
core-community-moving-there-would-take = Moure «{ $role }» allà el trauria a membres a qui no els el pots donar
core-community-only-delete-roles-beneath = Només pots eliminar rols per sota del teu
core-community-give-everyone-permissions-hold = No pots donar a tothom permisos que no tens
core-community-only-channel-permissions-set = Només es poden definir per canal els permisos de canal
core-community-no-such-channel-category = No existeix aquest canal o categoria
core-community-owner-holds-every-permission = El propietari té tots els permisos a tot arreu
core-community-only-set-permissions-hold = Només pots definir permisos que tens, per a rols i membres per sota teu
core-community-syncing-swaps-permissions-set = La sincronització canvia permisos que no pots definir; demana-ho a algú que pugui
core-community-change-who-see-private = No pots canviar qui pot veure aquest canal privat: tu mateix no hi tens accés.
core-community-device-hold-channel-key = Aquest dispositiu no té la clau d’aquest canal
core-community-active-signer-account = El signador actiu no és aquest compte
core-community-roster-read-whole-no-key-delivered = No s’ha pogut llegir la llista completa; no s’ha lliurat cap clau
core-community-only-owner-moves-community = Només el propietari pot passar una comunitat als rols nous
core-community-already-uses-new-roles = Aquesta comunitat ja usa els rols nous
core-community-moves-new-roles-most = Una comunitat passa als rols nous amb com a màxim { $max } canals
core-community-too-many-roles-carry = Hi ha massa rols per traslladar
core-community-the-control-plane-couldn-t-be = No s’ha pogut llegir sencer el plànol de control; no s’ha canviat res
core-community-member-holds-permissions-their = Aquest membre té permisos que tu no tens, així que no es poden conservar les seves decisions; demana-ho a algú que els tingui
core-community-member-decided-more-than = Aquest membre ha decidit més del que un registre pot conservar; no s’ha canviat res
core-community-member-earlier-record-being = El registre anterior d’aquest membre no s’està servint; no s’ha canviat res, torna-ho a provar d’aquí a una estona
core-community-only-owner-sets-owner = Només el propietari defineix els rols del propietari
core-community-owner-holds-roles-only = El propietari només té rols amb els rols nous
core-community-only-change-roles-members = Només pots canviar els rols de membres per sota teu
core-community-grant-beneath-own-role = No pots concedir «{ $role }»: no és per sota del teu rol
core-community-remove-beneath-own-role = No pots treure «{ $role }»: no és per sota del teu rol
core-community-member-holds-most-roles = Un membre pot tenir com a màxim { $max } rols
core-community-give-opens-access-someone = No pots donar { $what }: obre { $channels } als quals no tens accés. Ho ha de fer algú que hi tingui accés, o aconsegueix-hi accés primer.
core-community-member-current-grant-could = No s’ha pogut obtenir la concessió actual d’aquest membre; torna-ho a provar quan els relés serveixin el plànol de control
core-community-editing-banlist-needs-ban = Editar la llista de vetos necessita el permís Vetar membres
core-community-you-do-not-outrank-a-member = No ets de rang superior a un membre a qui afecta aquest veto
core-community-private-channel-details-sealed = Els detalls d’aquest canal privat estan segellats amb una clau que a aquest dispositiu li falta
core-community-history-read-full-try = No s’ha pogut llegir sencer l’historial d’aquesta comunitat; torna-ho a provar d’aquí a un moment

## Moure una comunitat a relés nous, pas a pas.

core-move-relay-address = { $address } no és una adreça de relé
core-move-community-needs-least-one = Una comunitat necessita almenys un relé
core-move-community-lists-most-relays = Una comunitat pot llistar com a màxim { $max } relés
core-move-answer = { $relay } no ha respost
core-move-account-changed-during-move = El compte ha canviat durant el trasllat
core-move-accept-which-concord-community = { $relay } no accepta { $what }, que una comunitat Concord necessita, així que no s’ha canviat res. Ha dit: { $error }
core-move-rate-limiting-check-relay = Estava limitant la velocitat de la comprovació, i un relé que descarta el que accepta sota càrrega perdria les publicacions d’aquesta comunitat quan estigui ocupat.
core-move-said-saved-test-but = { $relay } ha dit que ha desat una prova de { $what } però no la torna a servir, així que no s’ha canviat res.{ $load }
core-move-only-reached-over-device = { $relay } només és accessible per { $kind }, i aquest dispositiu ara no fa servir { $kind }, així que no s’ha pogut comprovar i no s’ha canviat res.
core-move-checking = Comprovant { $relay }
core-move-checking-relays = Comprovant { $count ->
    [one] { $count } relé
   *[other] { $count } relés
}
core-move-copying-message-history-far = Copiant l’historial de missatges (fins ara { $count })
core-move-refused-some-message-history = { $relay } ha refusat part de l’historial de missatges ({ $error })
core-move-catching-up-anything-posted = Posant-se al dia amb tot el que s’ha publicat mentrestant
core-move-channel-histories-read-whole = No s’ha pogut llegir sencer { $count ->
    [one] { $count } historial de canal
   *[other] { $count } historials de canal
} dels relés antics, així que potser falten algunes publicacions antigues als nous
core-move-reading-community-from-relays = Llegint la comunitat dels seus relés
core-move-none-relays-could-read = No s’ha pogut llegir cap dels seus relés
core-move-read-end = No s’ha pogut llegir { $relay } fins al final
core-move-read-whole = No s’ha pogut llegir sencer
core-move-community-rules-read-full = No s’han pogut llegir sencers les regles d’aquesta comunitat ({ $error }), així que no s’ha canviat res.
core-move-parts-community-history-read = No s’ha pogut llegir sencer { $count ->
    [one] { $count } part
   *[other] { $count } parts
} de l’historial de la comunitat dels seus relés antics
core-move-copying-community-structure = Copiant l’estructura de la comunitat
core-move-accept-all-community-events = { $relay } no ha acceptat tots els esdeveniments de la comunitat, així que no s’ha canviat res. Ha dit: { $error }
core-move-confirming-holds = Confirmant que { $relay } ho té
core-move-accepted-community-events-but = { $relay } ha acceptat els esdeveniments de la comunitat però no els torna a servir tots, així que no s’ha canviat res.
core-move-announcing-move = Anunciant el trasllat
core-move-community-no-longer-held = Aquesta comunitat ja no la tens
core-move-community-relays-changed-while = Els relés de la comunitat han canviat mentre es feia el trasllat, així que no s’ha anunciat res; torna-ho a provar
core-move-none-current-relays-took = Cap dels relés actuals ha pres l’anunci, així que els membres no podrien assabentar-se del trasllat i no s’ha canviat res ({ $error })
core-move-take-announcement = { $relay } no ha pres l’anunci ({ $error })
core-move-updating-community-list = Actualitzant la teva llista de comunitats

## Publicar en un canal de comunitat.

core-channel-join-calls-channel = No pots unir-te a trucades en aquest canal
core-channel-only-channel-writers-post = Només els qui poden escriure en aquest canal hi poden publicar

## Desbloquejar i xifrar les teves dades.

core-crypto-account-changed-before-write = El compte ha canviat abans d’aquesta escriptura; la seva clau ja no està desbloquejada
core-crypto-decryption-failed-wrong-key = Ha fallat el desxifratge (clau incorrecta o dades malmeses)
core-crypto-account-key-derivation-from = La derivació de la clau d’aquest compte és d’un Vector més nou; actualitza per desbloquejar-lo
core-crypto-account-key-derivation-record = El registre de derivació de la clau d’aquest compte està malmès
core-crypto-account-encryption-changed-while = El xifratge d’aquest compte ha canviat mentre es desbloquejava; torna a introduir el teu PIN
core-crypto-incorrect-password = Contrasenya incorrecta
core-crypto-encryption-failed = Ha fallat el xifratge: { $error }
core-crypto-file-too-large-encrypt = El fitxer és massa gran per xifrar-lo com un sol adjunt (més de 64 GiB)
core-crypto-refusing-download-name-outside = Es refusa un nom de baixada fora de la carpeta de baixades
core-crypto-file-changed-while-being = El fitxer ha canviat mentre s’enviava. Torna’l a adjuntar per enviar-lo.

## Eliminar missatges.

core-delete-account-changed-before-deletion = El compte ha canviat abans que se signés l’eliminació

## Paquets d’emojis.

core-emoji-pack-not-found-any = No s’ha trobat el paquet en cap relé
core-emoji-equip-most-packs-remove = Pots equipar com a màxim { $max } paquets. Treu-ne un per afegir-ne un altre.
core-emoji-pack-hold-most-emojis = Un paquet pot tenir com a màxim { $max } emojis.
core-emoji-cannot-delete-pack-own = No pots eliminar un paquet que no és teu
core-emoji-account-swapped-during-reorder = El compte ha canviat durant la reordenació — s’ha avortat

## Enviar missatges i fitxers.

core-send-too-large-send-once = Massa gran per enviar-lo: { $size } un cop xifrat, els relés n’accepten com a màxim 64 KB
core-send-read-file = No s’ha pogut llegir el fitxer: { $error }
core-send-upload-failed = Ha fallat la pujada:
core-send-upload-failed-error = Ha fallat la pujada: { $error }
core-send-no-relay-accepted-message = Cap relé ha acceptat el missatge.
core-send-failed-send-dm-after = No s’ha pogut enviar el missatge directe després de { $max } intents (cap relé ha acceptat l’embolcall regal)
core-send-invalid-npub = npub no vàlid: { $error }

## I2P: el router, el seu pont SAM i els outproxies.

core-i2p-service-port-i2p-sam = El servei del port { $port } no és un pont SAM d’I2P.
core-i2p-sam-port = SAM { $version } al port { $port }
core-i2p-not-answering = No respon
core-i2p-building = Construint… { $seconds } s
core-i2p-off-i2p-only = Desactivat (I2P-Only)
core-i2p-no-outproxy-answering = Cap outproxy respon
core-i2p-through = Mitjançant { $name }
core-i2p-not-used-yet = Encara no s’ha usat
core-i2p-reach-i2p-router-127 = No es pot arribar al teu router I2P a 127.0.0.1:{ $port }.
core-i2p-router-open-session = El teu router no ha pogut obrir una sessió: { $error }
core-i2p-lost-i2p-session-reconnecting = S’ha perdut la sessió d’I2P. Tornant a connectar.
core-i2p-refused-port = Port { $port } refusat ({ $code })
core-i2p-busy = Ocupat ({ $code })
core-i2p-router-closed-session = El router ha tancat la sessió
core-i2p-router-closed-connection = El router ha tancat la connexió
core-i2p-no-router-answered-port = Cap router ha respost al port { $port }
core-i2p-found-router-sam = S’ha trobat un router. SAM { $version }.
core-i2p-no-router-answered-on-this-port = Cap router ha respost en aquest port.
core-i2p-port-sam-bridge = Aquest port no és un pont SAM.
core-i2p-router-asks-sam-username = El teu router demana un nom d’usuari i una contrasenya de SAM.
core-i2p-router-turned-down-sam = El teu router ha rebutjat el nom d’usuari o la contrasenya de SAM.
core-i2p-router-sam-too-old = El SAM del teu router és massa antic. Vector necessita la 3.2 o una de més nova.
core-i2p-router-speaks-sam-vector = El teu router parla SAM { $version }. Vector necessita la 3.2 o una de més nova.
core-i2p-looking = Cercant…
core-i2p-tunnels = Túnels
core-i2p-ready = A punt
core-i2p-waiting = Esperant…

## Preparar una imatge per enviar-la.

core-image-svg-images-supported-use = Les imatges SVG no s’admeten; fes servir PNG, JPEG, GIF o WebP
core-image-not-image-vector-read = No és una imatge que Vector pugui llegir (PNG, JPEG, GIF o WebP)
core-image-read-strip-metadata = No s’ha pogut llegir aquest { $format } per treure’n les metadades
core-image-x-too-many-pixels = Aquesta imatge és de { $width }x{ $height }: massa píxels per tornar-la a codificar
core-image-brought-under-kb = Aquesta imatge no es pot reduir per sota de { $size } KB
core-image-gif-declares-x-canvas = Aquest GIF declara un llenç de { $width }x{ $height }; com a màxim 4096x4096

## Trobar on lliurar un missatge directe.

core-inbox-i2p-only-their-inbox = I2P-Only està activat, així que els seus relés de safata d’entrada estan desactivats.
core-inbox-their-inbox-relays-only = Els seus relés de safata d’entrada només són accessibles per { $network }.
core-inbox-none-their-inbox-relays = Cap dels seus relés de safata d’entrada és accessible en aquesta xarxa.
core-inbox-i2p-only-vector-find = I2P-Only està activat, així que Vector no pot trobar els seus relés de safata d’entrada.
core-inbox-vector-find-their-inbox = Vector no pot trobar els seus relés de safata d’entrada en aquesta xarxa.

## Comunitats, fitxers i missatges.

core-app-dms-no-per-message = Els missatges directes no tenen caducitat per missatge
core-app-only-own-author-withdraw = Només el seu propi autor pot retirar una reacció
core-app-empty-image-file = Fitxer d’imatge buit
core-app-no-blossom-servers-configured = No hi ha cap servidor Blossom configurat
core-app-not-vector-invite-link = No és un enllaç d’invitació de Vector
core-app-community-been-dissolved-invite = Aquesta comunitat s’ha dissolt — s’ha eliminat la invitació
core-app-npub-hex-pubkey = { $bot } no és un npub ni una clau pública en hexadecimal
core-app-empty-file = Fitxer buit
core-app-community-been-dissolved = Aquesta comunitat s’ha dissolt
core-app-reacted-message-not-found = No s’ha trobat el missatge al qual s’ha reaccionat
core-app-message-not-found-already = No s’ha trobat el missatge (potser ja està eliminat?)
core-app-no-such-channel-community = No existeix aquest canal en aquesta comunitat
core-app-private-channel-no-key = Aquest canal privat encara no té clau (esperant el lliurament de la nova clau)
core-app-moderation-tools-require-concord = Les eines de moderació requereixen una comunitat Concord v2
core-app-policies-require-concord-v2 = Les polítiques requereixen una comunitat Concord v2
core-app-policy-exceeds-maximum-document = La política supera la mida màxima del document
core-app-none-relays-answered = Cap dels teus relés ha respost
core-app-founding-requires-concord-v2 = Tornar a fundar requereix una comunitat Concord v2
core-app-kicking-requires-concord-v2 = Expulsar requereix una comunitat Concord v2
core-app-pins-only-available-concord = Els fixats només estan disponibles en comunitats Concord v2
core-app-message-not-pinned = Aquest missatge no està fixat
core-app-pin-carries-no-attachment = Aquest fixat no porta cap adjunt
core-app-roles-need-concord-v2 = Els rols necessiten una comunitat Concord v2
core-app-new-roles-channel-access = Amb els rols nous, l’accés als canals es defineix al canal
core-app-needs-concord-v2-community = Això necessita una comunitat Concord v2
core-app-rescuing-requires-concord-v2 = Rescatar requereix una comunitat Concord v2
core-app-community-image-url-refused = URL d’imatge de comunitat refusada: { $error }
core-app-community-image-too-large = La imatge de la comunitat és massa gran
core-app-community-image-failed-integrity = La imatge de la comunitat no ha superat la comprovació d’integritat
core-app-relay-address = { $relay } no és una adreça de relé
core-app-voice-relay-https-address = { $relay }: un relé de veu és una adreça https://
core-app-most-voice-relays = Com a màxim { $max } relés de veu
core-app-join-leave-messages-go = Els missatges d’entrada i sortida van a un canal de xat
core-app-new-members-start-public = Els membres nous comencen en un canal públic de text o de fòrum
core-app-send-uncompressed-share = { $error }; envia’l sense comprimir per compartir-lo tal com és
core-app-invalid-nsec = nsec no vàlid: { $error }

## Fitxers conservats en aquest dispositiu.

core-media-file-changed-while-being = El fitxer ha canviat mentre es movia a dins
core-media-keep-file = No s’ha pogut conservar el fitxer: { $error }

## Adreces web que Vector es nega a visitar.

core-net-only-http-urls-allowed = Només es permeten URL HTTP(S)
core-net-private-internal-ip-addresses = No es permeten adreces IP privades/internes
core-net-local-hostnames-not-allowed = No es permeten noms d’amfitrió locals
core-net-vector-open-local-proxy = Vector no ha pogut obrir el seu servidor intermediari local.
core-net-network-changed = La xarxa ha canviat.

## Previsualitzacions de publicacions de Nostr en un missatge.

core-embed-not-post-article-video = No és una referència a una publicació, article o vídeo
core-embed-not-found-any-relay = No s’ha trobat en cap relé
core-embed-repost-say-what-reposted = Aquesta republicació no diu què ha republicat
core-embed-reposted-post-wasn-found = No s’ha trobat la publicació republicada
core-embed-unsupported-nostr-event-kind = Esdeveniment de Nostr no compatible (tipus { $kind })

## Notificacions quan s’amaga la previsualització d’un missatge.

core-notify-sent-message = Ha enviat un missatge
core-notify-sent-you-a-message = T’ha enviat un missatge
core-notify-new-message = Missatge nou
core-notify-received-message = Has rebut un missatge

## Xats fixats.

core-pins-pin-up-chats-unpin = Pots fixar fins a { $max } xats — primer deixa’n de fixar un
core-pins-chat-not-pinned = Aquest xat no està fixat

## El teu perfil.

core-profile-relays-one-vector-read = El teu perfil als relés no és un que Vector pugui llegir, així que s’ha deixat tal com estava
core-profile-find-profile-relays = No s’ha trobat el teu perfil als teus relés
core-profile-read-profile-from-relays = No s’ha pogut llegir el teu perfil dels teus relés

## La barra de comunitats i les seves carpetes.

core-rail-arranged-newer-version-vector = Aquesta barra l’ha organitzat una versió més nova de Vector
core-rail-holds-most-folders = Una barra pot tenir com a màxim { $max } carpetes
core-rail-no-such-folder = No existeix aquesta carpeta
core-rail-no-such-row = No existeix aquesta fila
core-rail-no-such-community = No existeix aquesta comunitat

## Baixar fitxers.

core-download-file-exceeds-maximum-download = El fitxer supera la mida màxima de baixada
core-download-cancelled = Baixada cancel·lada
core-download-failed-prepare-download = No s’ha pogut preparar la baixada
core-download-failed-save-download = No s’ha pogut desar la baixada

## Missatges temporals.

core-expiry-message-already-expired = Aquest missatge ja ha caducat

## Signadors remots.

core-signer-network-changed-try-again = La xarxa ha canviat. Torna-ho a provar.
core-signer-connected-yet = El teu signador encara no està connectat.
core-signer-invalid-bunker-url = URL del bunker no vàlida: { $error }

## Fixats del menú d’inici.

core-start-pinned = Això no es pot fixar
core-start-pins-were-arranged-newer = Els teus fixats els ha organitzat un Vector més nou; actualitza per canviar-los
core-start-holds-up-pins = L’inici admet fins a { $max } fixats

## Configuració sincronitzada entre els teus dispositius.

core-sync-archive-full-chats = L’arxiu és ple ({ $max } xats)
core-sync-still-syncing-settings-try = Encara s’està sincronitzant la teva configuració, torna-ho a provar d’aquí a un moment
core-sync-list-full-would-no = Aquesta llista és plena: ja no cabria en un sol esdeveniment

## Tor: connexió, ponts i serveis onion.

core-tor-exit-timed-out-reaching = La sortida de Tor ha esgotat el temps en arribar a aquest servidor.
core-tor-timed-out-building-path = Tor ha esgotat el temps en construir un camí. Torna-ho a provar.
core-tor-server-refused-connection-from = Aquest servidor ha refusat la connexió des de Tor.
core-tor-no-tor-exit-allows = Cap sortida de Tor permet aquest port.
core-tor-exit-find-server = La sortida de Tor no ha trobat aquest servidor.
core-tor-exit-reach-server = La sortida de Tor no ha pogut arribar a aquest servidor.
core-tor-server-closed-connection = Aquest servidor ha tancat la connexió.
core-tor-relays-busy-try-again = Els relés de Tor estan ocupats. Torna-ho a provar.
core-tor-onion-service-found = No es pot trobar aquest servei onion.
core-tor-onion-service-online-right = Aquest servei onion ara no és en línia.
core-tor-reach-onion-service = No s’ha pogut arribar a aquest servei onion.
core-tor-onion-service-answered-incorrectly = Aquest servei onion ha respost de manera incorrecta.
core-tor-onion-service-needs-key = Aquest servei onion necessita una clau que Vector no té.
core-tor-onion-address-valid = Aquesta adreça onion no és vàlida.
core-tor-reach-server = Tor no ha pogut arribar a aquest servidor.
core-tor-needs-data-directories = Tor necessita els seus directoris de dades.
core-tor-timed-out-after = Tor ha esgotat el temps després de { $seconds } s.
core-tor-closed-connection = Tor ha tancat la connexió.
core-tor-program-port-tor = El programa d’aquest port no és Tor.
core-tor-refused-vector-connection = Tor ha refusat la connexió de Vector.
core-tor-answered-incorrectly = Tor ha respost de manera incorrecta.
core-tor-exit-policy-refused-connection = La política de sortida de Tor ha refusat aquesta connexió.
core-tor-exit-reach-server-network = La sortida de Tor no ha pogut arribar a la xarxa d’aquest servidor.
core-tor-onion-service-descriptor-invalid = El descriptor d’aquest servei onion no és vàlid.
core-tor-waiting-tor-port-open = Esperant Tor al port { $port }. Obre el Navegador Tor o inicia tor.
core-tor-waiting-tor-open-tor = Esperant Tor. Obre el Navegador Tor o inicia tor.
core-tor-vector-built-without-tor = Vector s’ha compilat sense la funcionalitat `tor`.
core-tor-install-via-brew-install = Instal·la’l amb `brew install obfs4proxy`.
core-tor-install-via-apt-install = Instal·la’l amb `apt install obfs4proxy` (o el gestor de paquets de la teva distribució).
core-tor-download-obfs4proxy-exe-from = Baixa `obfs4proxy.exe` de torproject.org i afegeix-lo al PATH.
core-tor-obfs4-supported-android-yet = Obfs4 encara no és compatible amb Android.
core-tor-install-obfs4proxy-platform-add = Instal·la `obfs4proxy` per a la teva plataforma i afegeix-lo al PATH.
core-tor-obfs4-bridges-configured-but = S’han configurat ponts obfs4 però no s’ha trobat `obfs4proxy` (ni `lyrebird`). { $hint }
core-tor-not-running = Tor no s’està executant

## Moure el teu compte a un altre dispositiu.

core-transfer-code-look-right-number = Aquest codi no sembla correcte. És un número i tres paraules, com 7-orbit-lemon-stage.
core-transfer-one-code-words-check = «{ $word }» no és una de les paraules del codi. Comprova l’ortografia.
core-transfer-account-no-key-device = Aquest compte no té cap clau en aquest dispositiu per moure
core-transfer-newer-transfer-replaced-one = Una transferència més nova ha substituït aquesta
core-transfer-no-transfer-running = No hi ha cap transferència en curs
core-transfer-codes-match-check-code = Els codis no coincidien. Comprova el codi i torna-ho a provar.
core-transfer-another-device-tried-use = Un altre dispositiu ha provat d’usar aquest codi, així que la transferència s’ha aturat. Torna a començar amb un codi nou.
core-transfer-both-devices-signed-new = Els dos dispositius tenen la sessió iniciada. Al dispositiu nou, tria Inicia la sessió amb un altre dispositiu a la pantalla d’inici de sessió.
core-transfer-neither-device-signed-signed = Cap dels dos dispositius té la sessió iniciada. Al dispositiu amb la sessió iniciada, obre Configuració i tria Inicia la sessió en un altre dispositiu.
core-transfer-other-device-running-different = L’altre dispositiu executa una versió diferent de Vector. Actualitza’ls tots dos i torna-ho a provar.
core-transfer-declined-other-device = La transferència s’ha rebutjat a l’altre dispositiu.
core-transfer-account-arrive-intact-nothing = El compte no ha arribat intacte, així que no s’ha desat res. Torna-ho a provar.
core-transfer-number-entered-wrong-too = El número s’ha escrit malament massa vegades. Torna a començar.
core-transfer-something-went-wrong-between = Alguna cosa ha anat malament entre els dispositius. Torna-ho a provar.
core-transfer-both-devices-same-side = Els dos dispositius són al mateix costat de la transferència. Un ha de tenir la sessió iniciada i l’altre ha de ser nou.
core-transfer-the-number-was-entered-wrong-too = El número s’ha escrit malament massa vegades a l’altre dispositiu. Torna a començar.
core-transfer-other-device-stopped-waiting = L’altre dispositiu ha deixat d’esperar. Torna a començar.
core-transfer-cancelled-other-device = La transferència s’ha cancel·lat a l’altre dispositiu.
core-transfer-lost-connection-relays-check = S’ha perdut la connexió amb els relés. Comprova la connexió i que el rellotge del dispositiu estigui bé.
core-transfer-nothing-happened-while-transfer = Durant una estona no ha passat res, així que la transferència s’ha aturat. Torna a començar quan estiguis a punt.
core-transfer-code-expired-start-again = El codi ha caducat. Torna a començar per obtenir-ne un de nou.
core-transfer-reach-relays-check-connection = No s’ha pogut arribar als relés. Comprova la connexió i torna-ho a provar.

## Com es connecta Vector: xarxes, adreces i el seu estat.

core-network-valid-server-address = Aquesta no és una adreça de servidor vàlida.
core-network-enter-b32-i2p-address = Introdueix una adreça .b32.i2p.
core-network-enter-onion-address = Introdueix una adreça .onion.
core-network-addresses-supported-yet = Les adreces { $kind } encara no són compatibles.
core-network-already-running = Ja hi ha una xarxa en funcionament.
core-network-add-up-8-outproxies = Pots afegir fins a 8 outproxies.
core-network-enter-name-up-32 = Introdueix un nom de fins a 32 caràcters.
core-network-enter-b32-i2p-i2p = Introdueix una adreça .b32.i2p o .i2p.
core-network-outproxy-already-list = Aquest outproxy ja és a la llista.
core-network-keep-one-outproxy-turn = Deixa un outproxy activat, o activa I2P-Only.
core-network-save-applies-until-vector = No s’ha pogut desar això. S’aplica fins que Vector es reiniciï.
core-network-i2p-address = Adreça I2P
core-network-vector-still-connecting = Vector encara s’està connectant.
core-network-still-connecting = { $network } encara s’està connectant.
core-network-cant-reach-tor = No es pot arribar a Tor a 127.0.0.1:{ $port }.
core-network-i2p-name-router-address = Aquest nom d’I2P no és a la llibreta d’adreces del teu router. Fes servir la seva adreça .b32.i2p.
core-network-i2p-address-online-right = Aquesta adreça d’I2P ara no és en línia.
core-network-outproxy-reach-server = L’outproxy { $name } no ha pogut arribar a aquest servidor.
core-network-no-outproxy-here-allows = Cap outproxy d’aquí permet el port { $port }.
core-network-timed-out = S’ha esgotat el temps.
core-network-use-wss-ws-i2p = Fes servir wss://, o ws:// per a una adreça .i2p o .onion.
core-network-relay-url-must-include = L’URL del relé ha d’incloure un amfitrió
core-network-server-only-reachable-over = Aquest servidor només és accessible per { $network }.
core-network-vector-reach-addresses-yet = Vector encara no pot arribar a adreces { $network }.
core-network-i2p-only-server-off = I2P-Only està activat, així que aquest servidor està desactivat.
core-network-i2p-reach-bare-ip = I2P no pot arribar a una adreça IP nua.
core-network-local-addresses-reachable-over = Les adreces locals no són accessibles per I2P.
core-network-blocked = Bloquejat: { $detail }
core-network-inside = Dins de { $network }
core-network-through = Mitjançant el seu { $address }
core-network-through-tor = Mitjançant Tor
core-network-through-outproxy = Mitjançant l’outproxy { $name }
core-network-through-an-outproxy = Mitjançant un outproxy
core-network-build-include = Aquesta compilació no inclou { $network }.
core-network-look-up-i2p-only = No es pot consultar en mode I2P-Only.
core-network-relay-list = Aquest relé no llista cap { $noun }.
core-network-relay-lists = Aquest relé llista una { $noun }.
core-network-checked-serves = Comprovat. Serveix { $host }.
core-network-address-serve-vector-use = Aquesta adreça no serveix { $host }. Vector no la farà servir.
core-network-connect-check-address = Connecta’t a { $network } per comprovar aquesta adreça.
core-network-server-no-yet = Aquest servidor encara no té cap { $address }.
core-network-cancelled = Cancel·lat.

## Fons de pantalla dels xats.

core-wallpaper-image-too-large-mb = La imatge és massa gran ({ $size } MB). Els fons de pantalla poden fer com a màxim { $max } MB.
core-wallpaper-wallpapers-must-image-files = Els fons de pantalla han de ser fitxers d’imatge.
core-wallpaper-svg-too-complex-use = Aquest SVG és massa complex per usar-lo com a fons de pantalla.
core-wallpaper-no-wallpaper-preview-publish = No hi ha cap previsualització de fons de pantalla per publicar. Tria primer una imatge.
core-wallpaper-upload-failed = Ha fallat la pujada del fons de pantalla: { $error }
core-wallpaper-send-wallpaper-check-relays = No s’ha pogut enviar el fons de pantalla. Comprova que els relés que compartiu tu i el teu contacte siguin accessibles i torna-ho a provar. ({ $error })
core-wallpaper-download-failed = Ha fallat la baixada del fons de pantalla: { $error }
core-wallpaper-remove-wallpaper-check-relays = No s’ha pogut treure el fons de pantalla. Comprova que els relés que compartiu tu i el teu contacte siguin accessibles i torna-ho a provar. ({ $error })

## Què pot demanar una Mini App.

core-permission-read-clipboard = Llegir el porta-retalls
core-permission-write-clipboard = Escriure al porta-retalls
core-permission-autoplay-media = Reproducció automàtica
core-permission-screen-capture = Captura de pantalla
core-permission-midi-devices = Dispositius MIDI
core-permission-keep-screen = Mantenir la pantalla encesa
core-permission-speaker-selection = Selecció d’altaveu
core-permission-light-sensor = Sensor de llum
core-permission-access-microphone-voice-chat = Accedir al micròfon per al xat de veu o per gravar
core-permission-access-camera-video-calls = Accedir a la càmera per a videotrucades o fotos
core-permission-access-device-location = Accedir a la ubicació del dispositiu
core-permission-read-text-from-clipboard = Llegir text del porta-retalls
core-permission-copy-text-clipboard = Copiar text al porta-retalls
core-permission-enter-fullscreen-mode = Entrar en mode de pantalla completa
core-permission-automatically-play-audio-video = Reproduir àudio i vídeo automàticament
core-permission-capture-screen-window = Capturar la pantalla o una finestra
core-permission-connect-midi-instruments-controllers = Connectar-se a instruments i controladors MIDI
core-permission-play-video-floating-window = Reproduir vídeo en una finestra flotant
core-permission-prevent-screen-from-sleeping = Evitar que la pantalla s’adormi
core-permission-choose-which-speaker-use = Triar quin altaveu fer servir per a l’àudio
core-permission-detect-device-acceleration-movement = Detectar l’acceleració i el moviment del dispositiu
core-permission-detect-device-rotation-orientation = Detectar la rotació i l’orientació del dispositiu
core-permission-access-compass-magnetic-field = Accedir a les dades de la brúixola i del camp magnètic
core-permission-detect-ambient-light-levels = Detectar els nivells de llum ambiental
core-permission-connect-bluetooth-devices = Connectar-se a dispositius Bluetooth
core-permission-camera = Càmera
core-permission-location = Ubicació
core-permission-fullscreen = Pantalla completa
core-permission-accelerometer = Acceleròmetre
core-permission-gyroscope = Giroscopi
core-permission-magnetometer = Magnetòmetre
core-permission-bluetooth = Bluetooth

## Mini Apps.

core-miniapp-listing-keeps-app-id = Una fitxa conserva el seu ID d’aplicació
core-miniapp-only-publisher-edit-listing = Només el seu editor pot editar aquesta fitxa
core-miniapp-realtime-unavailable = Temps real no disponible: { $error }
core-miniapp-not-community-channel = No és un canal de comunitat
core-miniapp-invalid-mini-app = Mini App no vàlida: { $error }
core-miniapp-invalid-manifest-too-large = Manifest no vàlid: massa gran
core-miniapp-invalid-manifest = Manifest no vàlid: { $error }
core-search-prepare-failed = No s’ha pogut preparar la consulta de cerca: { $error }
core-search-query-failed = No s’ha pogut executar la consulta de cerca: { $error }
