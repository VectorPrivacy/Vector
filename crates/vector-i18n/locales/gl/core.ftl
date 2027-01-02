### gl: machine-drafted, awaiting review by native speakers.

core-upload-stalled-accepted-nothing-bytes = A subida quedou parada: { $server } non recibiu nada en { $seconds } s ({ $sent } de { $total } bytes enviados)

core-upload-stalled-received-all-bytes = A subida quedou parada: { $server } recibiu os { $total } bytes pero non respondeu en { $seconds } s

core-upload-request-failed = Fallou a subida: { $error }

core-upload-no-upload-attempts-were = Non se intentou ningunha subida

core-upload-accepted-upload-but-blob = { $server } aceptou a subida, pero o ficheiro non se pode recuperar

core-upload-no-media-server-configured = Non hai ningún servidor multimedia configurado.

core-upload-accept-files = { $host } non acepta ficheiros { $kind }.

core-upload-refused-files-before = { $host } xa rexeitou antes ficheiros de { $size }.

core-upload-today-upload-allowance-used = Xa gastaches o límite de subida de hoxe en { $host }: { $limit } ({ $used } subidos). Renóvase á medianoite UTC.

core-upload-today-s-upload-allowance-on-is = Xa gastaches o límite de subida de hoxe en { $host }. Renóvase á medianoite UTC.

core-upload-storage-full-delete-some = O teu espazo en { $host } está cheo ({ $used } de { $limit }). Elimina algúns ficheiros alí ou usa outro servidor.

core-upload-storage-full = O teu espazo en { $host } está cheo.

core-upload-allows-files-up-account = Coa túa conta, { $host } admite ficheiros de ata { $limit }.

core-upload-accept-file-large = { $host } non acepta ficheiros tan grandes.

core-upload-accept-kind-file = { $host } non acepta este tipo de ficheiro.

core-upload-only-takes-uploads-from = { $host } só acepta subidas de contas de Vector que recoñeza. { $detail }

core-upload-rate-limiting-try-again = { $host } está a limitar as túas peticións; proba de novo en { $seconds } s.

core-upload-is-rate-limiting-you-try-again = { $host } está a limitar as túas peticións; proba de novo nun momento.

core-upload-out-space = { $host } quedou sen espazo.

core-upload-blocked-file = { $host } bloqueou este ficheiro.

core-upload-vector-checking-time-relays = Vector está comprobando a hora cos teus relés; proba de novo nun momento.

core-upload-turn-decentralised-clock-settings = Activa «Reloxo descentralizado» en Axustes ou pon o reloxo do dispositivo en hora automática.

core-upload-rejected-upload-signature-timestamp = { $host } rexeitou a hora da sinatura da subida. Pode que o reloxo deste dispositivo non estea en hora.

core-upload-rejected-upload-authorization = { $host } non autorizou a subida ({ $detail }).

core-upload-hit-internal-error = { $host } tivo un erro interno.

core-upload-refused-vector-upload-signature = { $host } rexeitou a sinatura de subida de Vector ({ $detail }).

core-upload-having-trouble-http = { $host } está a ter problemas (HTTP { $status }).

core-upload-request-failed-short = Fallou a subida

core-upload-cancelled = Subida cancelada

core-upload-stalled = A subida quedou parada

core-upload-stopped-accepting-file-mid = { $host } deixou de recibir o ficheiro a medio camiño.

core-upload-could-not-reached = Non se puido conectar con { $host }.

core-upload-altered-file-instead-storing = { $host } modificou o ficheiro en vez de gardalo tal cal.

core-upload-no-media-server-is-configured-add = Non hai ningún servidor multimedia configurado. Engade un en Axustes → Rede.

core-upload-no-media-server-accepted = Ningún servidor multimedia aceptou o ficheiro:

core-upload-i2p-only-media-servers = «Só I2P» está activado, así que os teus servidores multimedia están desactivados.

core-upload-take-uploads-from-account = { $host } non acepta subidas desta conta.

core-upload-allows-files-up = { $host } admite ficheiros de ata { $bytes }.

core-upload-invalid-server-url = O URL do servidor non é válido: { $error }

core-upload-clock-slow = Segundo { $host }, o reloxo deste dispositivo vai atrasado aproximadamente { $span }. { $hint }

core-upload-clock-fast = Segundo { $host }, o reloxo deste dispositivo vai adiantado aproximadamente { $span }. { $hint }

core-span-seconds = { $count ->
    [one] { $count } segundo
   *[other] { $count } segundos
}

core-span-minutes = { $count ->
    [one] { $count } minuto
   *[other] { $count } minutos
}

core-span-hours = { $count ->
    [one] { $count } hora
   *[other] { $count } horas
}

core-span-days = { $count ->
    [one] { $count } día
   *[other] { $count } días
}

core-media-server-url-cannot-empty = O URL non pode quedar baleiro

core-media-server-url-must-use-https = O URL ten que empezar por https:// ou http://

core-media-server-url-must-include-host = Ao URL fáltalle o enderezo do servidor

core-media-server-invalid-url = O URL non é válido: { $error }

core-reaction-message-reached-reaction-limit = Esta mensaxe xa ten o máximo de reaccións

core-reaction-used-all-new-reactions = Xa non podes engadir máis reaccións novas a esta mensaxe

core-call-calls-not-available = As chamadas non están dispoñibles

core-call-voice-available-platform-yet = A voz aínda non está dispoñible nesta plataforma

core-call-not-available-platform = Non está dispoñible nesta plataforma

core-call-not-valid-npub = Non é un npub válido

core-call-leave-voice-channel-first = Sae antes da canle de voz

core-call-already-call = Xa estás nunha chamada

core-call-no-incoming-call-accept = Non hai ningunha chamada entrante

core-call-no-call = Non hai ningunha chamada

core-call-they-cannot-receive-video = A outra persoa non pode recibir vídeo

core-call-their-vector-cannot-play = O Vector da outra persoa non pode reproducir o teu vídeo. Cunha versión máis nova si podería.

core-call-screen-recording-off-vector = Vector non ten permiso para gravar a pantalla nos Axustes do sistema

core-voice-not-call = Non estás nesta chamada

core-voice-unavailable = A voz non está dispoñible: { $error }

core-voice-end-call-first = Remata antes a túa chamada

core-voice-channel = Esa non é unha canle de voz

core-voice-channel-key-hasn-arrived = Aínda non chegou a chave desta canle

core-voice-connect-channel = Non podes conectarte a esta canle

core-voice-share-video-channel = Non podes compartir vídeo nesta canle

core-voice-not-in-that-call = Non estás nesa chamada

core-voice-moderator-muted-call = A moderación silencioute nesta chamada

core-voice-moderator-deafened-call = A moderación quitouche o son nesta chamada

core-voice-video-ready-call-yet = O vídeo aínda non está listo nesta chamada

core-voice-they-share-video-here = Esa persoa non pode compartir vídeo aquí

core-voice-no-such-channel = Esa canle non existe

core-preset-one-message = { $count ->
    [one] { $count } coincidencia
   *[other] { $count } coincidencias
} nunha mesma mensaxe

core-preset-window = { $count ->
    [one] { $count } coincidencia
   *[other] { $count } coincidencias
} no período

core-preset-trips = Salta con { $thresholds }.

core-preset-list-matched-whole-words = { $count ->
    [one] { $count } palabra na lista
   *[other] { $count } palabras na lista
}. Só contan as palabras enteiras, agás que as poñas entre *.

core-preset-link-domains = Dominios das ligazóns

core-preset-blocked-subdomains-included = { $count ->
    [one] { $count } dominio bloqueado, cos seus subdominios
   *[other] { $count } dominios bloqueados, cos seus subdominios
}.

core-preset-same-message-repeated = A mesma mensaxe repetida

core-preset-one-account-posting-same = Unha conta que publica o mesmo unha e outra vez en { $minutes ->
    [one] { $minutes } minuto
   *[other] { $minutes } minutos
}. Non se teñen en conta as maiúsculas, a puntuación nin os números, así que cambialos non serve de nada.

core-preset-one-account-posting-the-same-thing = Unha conta que publica o mesmo unha e outra vez. Non se teñen en conta as maiúsculas, a puntuación nin os números, así que cambialos non serve de nada.

core-preset-posting-too-fast = Publicar demasiado rápido

core-preset-one-account-messages-counted = Conta as mensaxes dunha mesma conta en { $seconds ->
    [one] { $seconds } segundo
   *[other] { $seconds } segundos
}, digan o que digan.

core-preset-mass-tagging = Mencións masivas

core-preset-how-many-distinct-people = A cantas persoas distintas menciona unha mensaxe. Mencionar varias veces á mesma persoa conta como unha.

core-preset-many-accounts-one-line = Moitas contas, unha mesma frase

core-preset-more-separate-accounts-posting = { $count } contas distintas ou máis que publican a mesma frase á vez. Así se ve un asalto.

core-preset-join-flood = Avalancha de entradas

core-preset-more-joins-within-minutes = { $count } entradas ou máis en { $minutes ->
    [one] { $minutes } minuto
   *[other] { $minutes } minutos
}.

core-preset-new-account = Conta nova

core-preset-joined-less-than-hours = Entrou hai menos de { $hours ->
    [one] { $hours } hora
   *[other] { $hours } horas
}.

core-preset-barely-posted = Case non publicou

core-preset-posted-most = Publicou como moito { $count ->
    [one] { $count } mensaxe
   *[other] { $count } mensaxes
}.

core-preset-someone-posts-word-from = Alguén escribe unha palabra da túa lista.

core-preset-words-catch = Palabras que detectar

core-preset-one-per-line-use = Unha por liña. Usa *palabra* para atopala tamén dentro doutras máis longas.

core-preset-someone-posts-link-domain = Alguén publica unha ligazón a un dominio da túa lista.

core-preset-domains-block = Dominios que bloquear

core-preset-one-per-line-matches = Un por liña. Inclúe o dominio e os seus subdominios.

core-preset-one-account-posting-same-thing-over-over = Unha conta que publica o mesmo unha e outra vez en media hora. Non se teñen en conta as maiúsculas, a puntuación nin os números, así que cambialos non serve de nada.

core-preset-one-message-naming-crowd = Unha mensaxe que menciona a moita xente. Conta persoas distintas: vinte mencións á mesma persoa son unha soa persoa. É molesto, pero non é un asalto.

core-preset-one-account-posting-faster = Unha conta que publica máis rápido do que ninguén pode escribir, diga o que diga. Detecta a quen fai spam cambiando un pouco o texto cada vez para que pareza distinto.

core-preset-over-how-many-seconds = En cantos segundos

core-preset-span-counts-within-10 = O tempo no que se conta. Con 10 detectas unha andanada curta; con 60, unha avalancha continuada.

core-preset-separate-accounts-posting-same = Contas distintas que publican a mesma frase á vez. Así se ve un asalto.

core-preset-vector-defaults = Predeterminada de Vector

core-preset-raid-detection-running-here = Detección de asaltos, xa activa aquí. Ábrea para ler todas as regras ou garda a túa propia versión.

core-preset-swarm-fresh-accounts-posting = Unha morea de contas recentes publicando a mesma frase

core-preset-built-anti-raid-policy = Unha política contra asaltos integrada: detéctaos a tempo e avísate cunha lista de contas sospeitosas para que actúes rápido.

core-preset-what-these-rules-do = Que fan estas regras

core-preset-every-rule-runs-here = Todas as regras activas aquí, por orde.

core-preset-how-much-takes-trip = Canto fai falta para que salte unha regra e que certeza ten o resultado.

core-preset-scam-links = Ligazóns fraudulentas

core-preset-blocks-link-shorteners-redirectors = Bloquea os acurtadores e as redireccións tras os que se agochan as estafas.

core-preset-claim-airdrop-bit-ly = Reclama o teu airdrop en bit.ly/…

core-preset-only-catches-shorteners-bundled = Só detecta os acurtadores da lista incluída e os dominios que engadas ti.

core-preset-also-block-these-domains = Bloquear tamén estes dominios

core-preset-one-per-line-bundled = Un por liña. A lista de acurtadores incluída aplícase sempre.

core-preset-never-flag-these-domains = Non sinalar nunca estes dominios

core-preset-own-links-docs-anything = As túas ligazóns, a túa documentación, todo o que sexa de confianza.

core-preset-no-spam = Sen spam

core-preset-same-message-over-over = A mesma mensaxe unha e outra vez, dunha ou de moitas contas.

core-preset-same-pitch-twelve-times = O mesmo anuncio, doce veces

core-preset-counts-shapes-not-words = Conta patróns, non palabras: de nada lle serve a quen fai spam cambiar maiúsculas, puntuación ou números.

core-preset-word-filter = Filtro de palabras

core-preset-any-list-words-choose = A lista de palabras que ti queiras, con excepcións por canle.

core-preset-spoilers-slurs-scam-phrase = Spoilers, insultos ou a frase dunha estafa

core-preset-whole-words-default-filtering = De entrada busca palabras enteiras: se filtras «mar», non afecta a «marzo».

core-preset-allowed-these-channels = Permitidas nestas canles

core-preset-filter-ignores-these-channels = O filtro ignora estas canles por completo.

core-preset-mass-tagging-name = Mencións masivas

core-preset-one-message-names-crowd = Unha mensaxe que menciona a unha multitude e non a unha persoa.

core-preset-post-tagging-twelve-people = Unha mensaxe que menciona a doce persoas á vez

core-preset-counts-distinct-people-per = Conta as persoas distintas de cada mensaxe: mencionar vinte veces á mesma persoa conta como unha, porque é unha.

core-preset-announcement-channels-where-tagging = Canles de anuncios, onde se trata xustamente de mencionar a todo o mundo.

core-preset-rate-limit = Límite de mensaxes

core-preset-too-many-messages-too = Demasiadas mensaxes moi seguidas dunha mesma conta, digan o que digan.

core-preset-twelve-messages-ten-seconds = Doce mensaxes en dez segundos

core-preset-counts-messages-not-content = Conta mensaxes, non contido: pode saltar con alguén que escriba rápido nunha canle animada, así que próbaa antes de activala.

core-preset-start-from-scratch = Empezar de cero

core-preset-empty-policy-name-add = Unha política baleira. Ponlle nome, engade as regras que queiras e próbaa antes de poñela en marcha.

core-preset-whatever-community-actually-needs = O que de verdade necesite esta comunidade

core-preset-policy-no-rules-catches = Unha política sen regras non detecta nada, e xa o verás na vista previa.

core-preset-policy-name = Nome da política

core-preset-what-will-see-list = O que verás na lista.

core-preset-add-many-like-any = Engade todas as que queiras. Con que salte unha, xa abonda.

core-preset-these-channels-ignored-entirely = Estas canles ignóranse por completo.

core-preset-new-policy = Nova política

core-preset-words = Palabras

core-preset-patterns = Patróns

core-preset-rules = Regras

core-preset-expressions = { $count ->
    [one] { $count } expresión que se compara con cada mensaxe
   *[other] { $count } expresións que se comparan con cada mensaxe
}.

core-preset-hits = { $count ->
    [one] { $count } coincidencia
   *[other] { $count } coincidencias
}

core-preset-then = { $first } e despois { $next }

core-policy-posted-same-message-other = { $count ->
    [one] Publicou a mesma mensaxe que outro membro
   *[other] Publicou a mesma mensaxe que outros { $count } membros
}: «{ $quoted }»

core-policy-joined-burst = Entrou á vez que outras contas ({ $count } en total)

core-policy-barely-posted = Case non publicou

core-policy-repeated-one-message-times = { $count ->
    [one] Repetiu unha mesma mensaxe unha vez
   *[other] Repetiu unha mesma mensaxe { $count } veces
}

core-policy-posted-flagged-link = { $count ->
    [one] Publicou { $count } ligazón sinalada
   *[other] Publicou { $count } ligazóns sinaladas
}

core-policy-posted-flagged-link-s = { $count ->
    [one] Publicou { $count } ligazón sinalada
   *[other] Publicou { $count } ligazóns sinaladas
}: { $domains }

core-policy-used-time = Usou { $name } { $count ->
    [one] (unha vez)
   *[other] ({ $count } veces)
}

core-policy-matched-rule = Saltou a regra { $rule }

core-policy-long-standing-member = Leva moito tempo na comunidade

core-policy-sent-messages = Enviou { $count ->
    [one] { $count } mensaxe
   *[other] { $count } mensaxes
} en { $seconds } s

core-raid-community-owner = Conta propietaria da comunidade

core-raid-holds-role = Ten un rol

core-raid-posted-same-message-other = { $count ->
    [one] Publicou a mesma mensaxe que outro membro
   *[other] Publicou a mesma mensaxe que outros { $count } membros
}

core-raid-joined-last-24h = Entrou nas últimas 24 h

core-raid-never-posted = Nunca publicou nada

core-raid-only-message = Só { $count ->
    [one] { $count } mensaxe
   *[other] { $count } mensaxes
}

core-raid-repeats-one-message = Repite unha mesma mensaxe

core-raid-long-standing-active-member = Membro activo desde hai tempo

core-raid-varied-conversation-history = Historial de conversas variado

core-community-svg-supported-community-icons = As iconas e cabeceiras das comunidades non admiten SVG

core-community-relay-stopped-answering = O relé deixou de responder

core-community-still-connecting-wait-moment = { $network } aínda se está conectando. Agarda un momento e proba de novo.

core-community-none-community-relays-reachable = Non se pode chegar a ningún relé desta comunidade por { $network }.

core-community-no-relay-accepted-event = Ningún relé aceptou o cambio

core-community-no-relay-accepted-the-event-within = Ningún relé aceptou o cambio en { $seconds } s

core-community-only-community-staff-hold = Só o equipo da comunidade ten a súa chave de escritura; pídelle a alguén da administración que che volva dar o rol

core-community-already-invite-link-labeled = Xa tes unha ligazón de convite chamada «{ $label }». Escolle outro nome.

core-community-needs-permission = Fai falta o permiso «{ $permission }» ({ $action })

core-community-category-needs-name = A categoría ten que ter un nome

core-community-holds-most-categories = Unha comunidade pode ter como máximo { $max } categorías

core-community-no-room-another-category = Non caben máis categorías

core-community-no-room-between-those = Non queda sitio entre esas categorías

core-community-no-room-between-those-channels = Non queda sitio entre esas canles

core-community-category-sets-own-permissions = Esta categoría ten os seus propios permisos; para poñer unha canle nela fai falta «Xestionar roles»

core-community-duplicate-private-channel-read = Non podes duplicar unha canle privada que non podes ler

core-community-channel-permissions-set-above = Os permisos desta canle defíneos un rol superior aos teus, así que só pode duplicala alguén por riba de ti

core-community-channel-made-but-not = Creouse a canle, pero non se copiou todo nela: { $error }

core-community-no-room-order-these = Non queda sitio para reordenar isto

core-community-making-channel-private-needs = Para facer privada unha canle, a comunidade ten que usar os novos roles

core-community-only-edit-private-channel = Só podes editar canles privadas que poidas ler
core-community-turn-view-channel-back = Volve activar «Ver canle» para todos antes de facer pública esta canle

core-community-channel-public-every-member = A canle é pública: xa a poden ler todos os membros

core-community-channel-is-public-every-member-already = A canle é pública: xa a poden ler todos os membros

core-community-not-authorized-manage-channel = Non tes permiso para xestionar o acceso a esta canle

core-community-channel-no-permission-less = Esta canle non ten ningún rol que dea só acceso, sen máis permisos

core-community-channel-public-there-no = A canle é pública: non hai ningún acceso que retirar

core-community-owner-supreme-cannot-removed = Non se pode expulsar a persoa propietaria da comunidade

core-community-channel-access-role-not = O rol de acceso desta canle aínda non chegou; proba de novo cando o envíen os relés

core-community-we-hold-no-key = Non temos a chave desta canle, así que non a podemos renovar

core-community-roster-read-whole-no = Non se puido ler enteira a lista de membros e roles, así que aínda non se renovou a chave de ningunha canle

core-community-the-roster-couldn-t-be-read = Non se puido ler enteira a lista de membros e roles, así que aínda non se renovou a chave de ningunha canle; volverase intentar na próxima sincronización

core-community-too-many-invite-links = Hai demasiadas ligazóns de convite para sincronizar: revoga algunhas ou agarda a que caduquen

core-community-private-channel-key-not = Aínda non chegou a chave desta canle privada

core-community-copy-invite-list-read = Non se puido ler unha copia da túa lista de convites, así que non se sobrescribiu: { $error }

core-community-channel-pins-sealed-under = As mensaxes fixadas desta canle están cifradas cunha chave que non tes; se fixases algo, borraríanse

core-community-channel-already-holds-pins = Esta canle xa ten { $max } mensaxes fixadas; deixa de fixar algunha antes
core-dm-already-holds-pins = Esta conversa xa ten { $max } mensaxes fixadas. Deixa de fixar algunha antes.

core-community-message-not-found-device = A mensaxe non está no historial deste dispositivo

core-community-message-wrap-no-longer = Os relés desta comunidade xa non gardan esa mensaxe

core-community-message-from-key-epoch = Esa mensaxe usa unha chave antiga que este dispositivo xa non ten

core-community-message-seal-form-cannot = Unha mensaxe con este formato non se pode fixar

core-community-message-proof-did-not = Non se puido verificar a autenticidade desta mensaxe

core-community-message-from-root-epoch = Esa mensaxe usa unha chave antiga da comunidade que este dispositivo xa non ten

core-community-no-invite-list-found = Non se atopou ningunha lista de convites da que revogar

core-community-control-plane-read-whole = Non se puideron ler enteiros os datos de control da comunidade

core-community-invite-expired = Este convite caducou

core-community-invite-link-been-revoked = Esta ligazón de convite xa se revogou

core-community-invite-bundle-not-found = Non se atopou o convite nos relés

core-community-timed-out-here-until = Tes un silencio temporal aquí ata { $time }

core-community-not-authorized-kick-member = Non tes permiso para expulsar a este membro

core-community-only-time-out-members = Só podes silenciar temporalmente a membros por debaixo do teu rol, e co permiso «Silenciar membros temporalmente»

core-community-nickname-hold-line-breaks = Un alcume non pode ter saltos de liña nin caracteres de control

core-community-nickname-most-characters = Un alcume pode ter como máximo { $max } caracteres

core-community-change-nickname-here = Aquí non podes cambiar o teu alcume

core-community-only-change-nicknames-members = Só podes cambiar o alcume de membros por debaixo do teu rol, e co permiso «Xestionar alcumes»

core-community-do-not-outrank-member = O teu rol non está por riba do deste membro

core-community-rescuing-stranded-members-requires = Para recuperar os membros que quedaron fóra tes que poder renovar as chaves (ter a propiedade da comunidade ou o permiso «Vetar membros»)

core-community-rescue-requires-split-community = Isto só se pode facer cando a comunidade quedou dividida

core-community-dissolved-accepts-no-new = Esta comunidade está disolta e xa non admite accións de moderación

core-community-hide-message-channel = Non podes ocultar esa mensaxe nesta canle

core-community-hide-system-channel = Non podes ocultar mensaxes do sistema nesta canle

core-community-only-owner-dissolve-community = Só pode disolver a comunidade a persoa propietaria

core-community-been-dissolved-cannot-founded = Esta comunidade está disolta e xa non se poden renovar as súas chaves

core-community-founding-requires-ban-permission = Para renovar as chaves da comunidade fai falta o permiso «Vetar membros» e estar por riba de todos os membros que se expulsan

core-community-control-plane-too-deep = Agora mesmo non se poden ler enteiros os datos de control da comunidade; parouse a renovación de chaves para non deixar a ninguén fóra.

core-community-do-member = Non lle podes facer iso a este membro

core-community-move-them-voice-channel = Escolle unha canle de voz á que mover esa persoa

core-community-banned-from-community = Vetáronte nesta comunidade

core-community-fragment-would-not-open = Non se puido abrir unha parte dos datos, e pode ser a copia máis recente; non se gardou nada

core-community-no-relay-we-write = Ningún dos teus relés de escritura respondeu

core-community-hold-fragments-refusing-rewrite = Só chegaron { $count } de { $total } partes; non se sobrescribe nada ata poder ler todo

core-community-tombstone-published-but-relays = Enviouse o aviso de disolución, pero non aparece nos relés

core-community-admin-rights-synced-device = Os teus permisos de administración aínda non se sincronizaron neste dispositivo; abre outra vez a comunidade e proba de novo

core-community-founded-mid-action-epoch = A comunidade renovou as chaves mentres tanto (época { $old } → { $new }); proba de novo

core-community-hold-community-staff-write = Non tes a chave de escritura do equipo desta comunidade, así que aínda non podes engadir xente ao equipo

core-community-held-staff-write-key = A chave de escritura do equipo desta comunidade está danada; sincroniza de novo antes de engadir xente ao equipo

core-community-only-community-owner-grant = Só pode dar @admin a persoa propietaria da comunidade

core-community-only-community-owner-revoke = Só pode retirar @admin a persoa propietaria da comunidade

core-community-managing-roles-needs-manage = Para xestionar roles fai falta o permiso «Xestionar roles»

core-community-role-current-state-could = Non se puido obter o estado actual deste rol; proba de novo cando respondan os relés

core-community-holds-most-roles = Unha comunidade pode ter como máximo { $max } roles

core-community-there-no-room-beneath = Non queda sitio para un novo rol por debaixo do teu; reordena antes os roles

core-community-give-role-permissions-hold = Non podes darlle a un rol permisos que ti non tes

core-community-only-edit-roles-beneath = Só podes editar roles por debaixo do teu

core-community-role-channel-changed-once = A canle dun rol non se pode cambiar unha vez creado

core-community-move-permissions-hold = Non podes mover «{ $role }»: ten permisos que ti non tes

core-community-still-uses-legacy-roster = Esta comunidade aínda usa a lista de roles antiga

core-community-roles-read-try-again = Non se puideron ler os roles da comunidade; proba de novo

core-community-no-room-left-bottom = Non queda sitio ao final; reordena antes os roles

core-community-only-move-roles-beneath = Só podes mover roles por debaixo do teu, e a un sitio que tamén estea por debaixo

core-community-no-room-between-those-roles-move = Non queda sitio entre eses roles; move antes un dos que ten ao lado

core-community-moving-there-would-take = Se moves «{ $role }» aí, perderíano membros aos que non llo podes dar

core-community-only-delete-roles-beneath = Só podes eliminar roles por debaixo do teu

core-community-give-everyone-permissions-hold = Non lle podes dar a todo o mundo permisos que ti non tes

core-community-only-channel-permissions-set = En cada canle só se poden definir permisos de canle

core-community-no-such-channel-category = Esa canle ou categoría non existe

core-community-owner-holds-every-permission = A persoa propietaria ten todos os permisos en todas partes

core-community-only-set-permissions-hold = Só podes definir permisos que ti teñas, e para roles e membros por debaixo de ti

core-community-syncing-swaps-permissions-set = Ao sincronizar cambiaríanse permisos que ti non podes tocar; pídello a alguén que poida

core-community-change-who-see-private = Non podes cambiar quen ve esta canle privada: ti tampouco tes acceso a ela.

core-community-device-hold-channel-key = Este dispositivo non ten a chave desa canle

core-community-active-signer-account = O asinador activo non é o desta conta

core-community-roster-read-whole-no-key-delivered = Non se puido ler enteira a lista de membros e roles; non se enviou ningunha chave

core-community-only-owner-moves-community = Só a persoa propietaria pode pasar a comunidade aos novos roles

core-community-already-uses-new-roles = Esta comunidade xa usa os novos roles

core-community-moves-new-roles-most = Para pasar aos novos roles, a comunidade pode ter como máximo { $max } canles

core-community-too-many-roles-carry = Hai demasiados roles para pasalos todos

core-community-the-control-plane-couldn-t-be = Non se puideron ler enteiros os datos de control da comunidade; non se cambiou nada

core-community-member-holds-permissions-their = Este membro ten permisos que ti non tes, así que non se poden conservar as súas decisións; pídello a alguén que os teña

core-community-member-decided-more-than = Este membro tomou máis decisións das que caben nun rexistro; non se cambiou nada

core-community-member-earlier-record-being = Os relés non devolven o rexistro anterior deste membro; non se cambiou nada, proba de novo nun momento

core-community-only-owner-sets-owner = Só a persoa propietaria pode cambiar os seus roles

core-community-owner-holds-roles-only = A persoa propietaria só pode ter roles co novo sistema de roles

core-community-only-change-roles-members = Só podes cambiar os roles de membros por debaixo de ti

core-community-grant-beneath-own-role = Non podes dar «{ $role }»: non está por debaixo do teu rol

core-community-remove-beneath-own-role = Non podes quitar «{ $role }»: non está por debaixo do teu rol

core-community-member-holds-most-roles = Un membro pode ter como máximo { $max } roles

core-community-give-opens-access-someone = Non podes dar isto: { $what }. Abriría canles ás que non tes acceso ({ $channels }). Teno que facer alguén con acceso, ou consígueo ti antes.

core-community-member-current-grant-could = Non se puideron obter os roles actuais deste membro; proba de novo cando respondan os relés

core-community-editing-banlist-needs-ban = Para cambiar a lista de vetos fai falta o permiso «Vetar membros»

core-community-you-do-not-outrank-a-member = Este veto afecta a alguén que non está por debaixo do teu rol

core-community-private-channel-details-sealed = Os datos desta canle privada están cifrados cunha chave que este dispositivo non ten

core-community-history-read-full-try = Non se puido ler enteiro o historial desta comunidade; proba de novo nun momento

core-move-relay-address = { $address } non é o enderezo dun relé

core-move-community-needs-least-one = A comunidade precisa polo menos un relé

core-move-community-lists-most-relays = Unha comunidade pode ter como máximo { $max } relés

core-move-answer = { $relay } non respondeu

core-move-account-changed-during-move = A conta cambiou durante o traslado

core-move-accept-which-concord-community = { $relay } non acepta { $what }, que é necesario para unha comunidade Concord, así que non se cambiou nada. Resposta: { $error }

core-move-rate-limiting-check-relay = O relé limitou as peticións durante a comprobación. Se perde o que acepta cando vai cargado, a comunidade quedaría sen mensaxes nos momentos de máis actividade.

core-move-said-saved-test-but = { $relay } dixo que gardara unha proba ({ $what }), pero non a devolve, así que non se cambiou nada.{ $load }

core-move-only-reached-over-device = A { $relay } só se pode chegar por { $kind }, e este dispositivo non está usando { $kind } agora mesmo, así que non se puido comprobar e non se cambiou nada.

core-move-checking = Comprobando { $relay }

core-move-checking-relays = Comprobando { $count ->
    [one] { $count } relé
   *[other] { $count } relés
}

core-move-copying-message-history-far = Copiando o historial de mensaxes ({ $count } polo de agora)

core-move-refused-some-message-history = { $relay } rexeitou parte do historial de mensaxes ({ $error })

core-move-catching-up-anything-posted = Recollendo o que se publicou mentres tanto

core-move-channel-histories-read-whole = { $count ->
    [one] Non se puido ler enteiro o historial de { $count } canle nos relés antigos, así que poden faltar mensaxes antigas nos novos
   *[other] Non se puido ler enteiro o historial de { $count } canles nos relés antigos, así que poden faltar mensaxes antigas nos novos
}

core-move-reading-community-from-relays = Lendo a comunidade nos seus relés

core-move-none-relays-could-read = Non se puido ler ningún dos seus relés

core-move-read-end = Non se puido ler { $relay } ata o final

core-move-read-whole = Non se puido ler todo

core-move-community-rules-read-full = Non se puideron ler enteiras as regras desta comunidade ({ $error }), así que non se cambiou nada.

core-move-parts-community-history-read = { $count ->
    [one] Non se puido ler enteira { $count } parte do historial da comunidade nos relés antigos
   *[other] Non se puideron ler enteiras { $count } partes do historial da comunidade nos relés antigos
}

core-move-copying-community-structure = Copiando a estrutura da comunidade

core-move-accept-all-community-events = { $relay } non aceptou todos os datos da comunidade, así que non se cambiou nada. Resposta: { $error }

core-move-confirming-holds = Confirmando que { $relay } o ten todo

core-move-accepted-community-events-but = { $relay } aceptou os datos da comunidade pero non os devolve todos, así que non se cambiou nada.

core-move-announcing-move = Anunciando o traslado

core-move-community-no-longer-held = Este dispositivo xa non ten esta comunidade

core-move-community-relays-changed-while = Os relés da comunidade cambiaron durante o traslado, así que non se anunciou nada; proba de novo

core-move-none-current-relays-took = Ningún dos relés actuais aceptou o anuncio, así que os membros non se decatarían do traslado e non se cambiou nada ({ $error })

core-move-take-announcement = { $relay } non aceptou o anuncio ({ $error })

core-move-updating-community-list = Actualizando a túa lista de comunidades

core-channel-join-calls-channel = Non podes entrar nas chamadas desta canle

core-channel-only-channel-writers-post = Só pode publicar aquí quen ten permiso de escritura nesta canle

core-crypto-account-changed-before-write = Cambiaches de conta antes de que se gardase isto; a súa chave xa non está desbloqueada

core-crypto-decryption-failed-wrong-key = Non se puido descifrar (a chave non é correcta ou os datos están danados)

core-crypto-account-key-derivation-from = A chave desta conta creouse cun Vector máis novo; actualiza para desbloqueala

core-crypto-account-key-derivation-record = Os datos para obter a chave desta conta están danados

core-crypto-account-encryption-changed-while = O cifrado desta conta cambiou mentres se desbloqueaba; volve poñer o PIN

core-crypto-incorrect-password = Contrasinal incorrecto

core-crypto-encryption-failed = Non se puido cifrar: { $error }

core-crypto-file-too-large-encrypt = O ficheiro é demasiado grande para cifralo nun só anexo (máis de 64 GiB)

core-crypto-refusing-download-name-outside = Rexeitouse a descarga porque o seu nome apunta fóra do cartafol de descargas

core-crypto-file-changed-while-being = O ficheiro cambiou mentres se enviaba. Anéxao outra vez para envialo.

core-delete-account-changed-before-deletion = A conta cambiou antes de asinar a eliminación

core-emoji-pack-not-found-any = Non se atopou o paquete en ningún relé

core-emoji-equip-most-packs-remove = Podes ter como máximo { $max } paquetes. Quita un para engadir outro.

core-emoji-pack-hold-most-emojis = Un paquete pode ter como máximo { $max } emojis.

core-emoji-cannot-delete-pack-own = Non podes eliminar un paquete que non é teu

core-emoji-account-swapped-during-reorder = Cancelouse a reordenación porque cambiaches de conta

core-send-too-large-send-once = É demasiado grande para envialo: ocupa { $size } unha vez cifrado, e os relés aceptan como máximo 64 KB

core-send-read-file = Non se puido ler o ficheiro: { $error }

core-send-upload-failed = Fallou a subida:

core-send-upload-failed-error = Fallou a subida: { $error }

core-send-no-relay-accepted-message = Ningún relé aceptou a mensaxe.

core-send-failed-send-dm-after = Non se puido enviar a mensaxe directa despois de { $max } intentos (ningún relé a aceptou)

core-send-invalid-npub = O npub non é válido: { $error }

core-i2p-service-port-i2p-sam = O servizo do porto { $port } non é unha ponte SAM de I2P.

core-i2p-sam-port = SAM { $version } no porto { $port }

core-i2p-not-answering = Non responde

core-i2p-building = Creando… { $seconds } s

core-i2p-off-i2p-only = Desactivado (Só I2P)

core-i2p-no-outproxy-answering = Non responde ningún outproxy

core-i2p-through = A través de { $name }

core-i2p-not-used-yet = Aínda sen usar

core-i2p-reach-i2p-router-127 = Non se pode conectar co teu router I2P en 127.0.0.1:{ $port }.

core-i2p-router-open-session = O teu router non puido abrir unha sesión: { $error }

core-i2p-lost-i2p-session-reconnecting = Perdeuse a sesión de I2P. Conectando de novo.

core-i2p-refused-port = Rexeitou o porto { $port } ({ $code })

core-i2p-busy = Ocupado ({ $code })

core-i2p-router-closed-session = O router pechou a sesión

core-i2p-router-closed-connection = O router pechou a conexión

core-i2p-no-router-answered-port = Non respondeu ningún router no porto { $port }

core-i2p-found-router-sam = Atopouse un router. SAM { $version }.

core-i2p-no-router-answered-on-this-port = Non respondeu ningún router neste porto.

core-i2p-port-sam-bridge = Neste porto non hai unha ponte SAM.

core-i2p-router-asks-sam-username = O teu router pide un nome de usuario e un contrasinal de SAM.

core-i2p-router-turned-down-sam = O teu router rexeitou o nome de usuario ou o contrasinal de SAM.

core-i2p-router-sam-too-old = O SAM do teu router é demasiado antigo. Vector necesita a versión 3.2 ou posterior.

core-i2p-router-speaks-sam-vector = O teu router usa SAM { $version }. Vector necesita a versión 3.2 ou posterior.

core-i2p-looking = Buscando…

core-i2p-tunnels = Túneles

core-i2p-ready = Listo

core-i2p-waiting = Agardando…

core-image-svg-images-supported-use = As imaxes SVG non son compatibles; usa PNG, JPEG, GIF ou WebP

core-image-not-image-vector-read = Vector non pode ler esta imaxe (ten que ser PNG, JPEG, GIF ou WebP)

core-image-read-strip-metadata = Non se puido ler o ficheiro { $format } para quitarlle os metadatos

core-image-x-too-many-pixels = Esta imaxe mide { $width }x{ $height }: ten demasiados píxeles para convertela

core-image-brought-under-kb = Non se puido reducir esta imaxe a menos de { $size } KB

core-image-gif-declares-x-canvas = Este GIF mide { $width }x{ $height }; o máximo é 4096x4096

core-inbox-i2p-only-their-inbox = «Só I2P» está activado, así que os relés de entrada desta persoa están desactivados.

core-inbox-their-inbox-relays-only = Aos relés de entrada desta persoa só se pode chegar por { $network }.

core-inbox-none-their-inbox-relays = Con esta rede non se pode chegar a ningún dos relés de entrada desta persoa.

core-inbox-i2p-only-vector-find = «Só I2P» está activado, así que Vector non pode atopar os relés de entrada desta persoa.

core-inbox-vector-find-their-inbox = Con esta rede, Vector non pode atopar os relés de entrada desta persoa.

core-app-dms-no-per-message = Nas mensaxes directas non se pode poñer caducidade a cada mensaxe

core-app-only-own-author-withdraw = Só pode retirar unha reacción quen a puxo

core-app-empty-image-file = O ficheiro da imaxe está baleiro

core-app-no-blossom-servers-configured = Non hai ningún servidor Blossom configurado

core-app-not-vector-invite-link = Non é unha ligazón de convite de Vector

core-app-community-been-dissolved-invite = Esta comunidade disolveuse; quitouse o convite

core-app-npub-hex-pubkey = { $bot } non é un npub nin unha chave pública hexadecimal

core-app-empty-file = O ficheiro está baleiro

core-app-community-been-dissolved = Esta comunidade disolveuse

core-app-reacted-message-not-found = Non se atopou a mensaxe á que reaccionaches

core-app-message-not-found-already = Non se atopou a mensaxe (se cadra xa se eliminou)

core-app-no-such-channel-community = Esa canle non existe nesta comunidade

core-app-private-channel-no-key = Esta canle privada aínda non ten chave (agardando a que chegue a nova)

core-app-moderation-tools-require-concord = As ferramentas de moderación só funcionan en comunidades Concord v2

core-app-policies-require-concord-v2 = As políticas só funcionan en comunidades Concord v2

core-app-policy-exceeds-maximum-document = A política supera o tamaño máximo

core-app-none-relays-answered = Ningún dos teus relés respondeu

core-app-founding-requires-concord-v2 = Só se poden renovar as chaves en comunidades Concord v2

core-app-kicking-requires-concord-v2 = Só se pode expulsar en comunidades Concord v2

core-app-pins-only-available-concord = Só se poden fixar mensaxes en comunidades Concord v2

core-app-message-not-pinned = Esa mensaxe non está fixada

core-app-pin-carries-no-attachment = Esta mensaxe fixada non ten ningún anexo

core-app-roles-need-concord-v2 = Os roles só funcionan en comunidades Concord v2

core-app-new-roles-channel-access = Cos novos roles, o acceso defínese na propia canle

core-app-needs-concord-v2-community = Isto só funciona en comunidades Concord v2

core-app-rescuing-requires-concord-v2 = Só se poden recuperar membros en comunidades Concord v2

core-app-community-image-url-refused = Rexeitouse o URL da imaxe da comunidade: { $error }

core-app-community-image-too-large = A imaxe da comunidade é demasiado grande

core-app-community-image-failed-integrity = A imaxe da comunidade está danada ou foi modificada

core-app-relay-address = { $relay } non é o enderezo dun relé

core-app-voice-relay-https-address = { $relay }: o enderezo dun relé de voz ten que empezar por https://

core-app-most-voice-relays = Como máximo, { $max } relés de voz

core-app-join-leave-messages-go = As mensaxes de entrada e saída teñen que ir a unha canle de texto

core-app-new-members-start-public = Os novos membros teñen que entrar por unha canle pública de texto ou de foro

core-app-send-uncompressed-share = { $error }; envíao sen comprimir para compartilo tal cal

core-app-invalid-nsec = O nsec non é válido: { $error }

core-media-file-changed-while-being = O ficheiro cambiou mentres se movía

core-media-keep-file = Non se puido conservar o ficheiro: { $error }

core-net-only-http-urls-allowed = Só se permiten URL de tipo HTTP(S)

core-net-private-internal-ip-addresses = Non se permiten enderezos IP privados ou internos

core-net-local-hostnames-not-allowed = Non se permiten nomes de equipos locais

core-net-vector-open-local-proxy = Vector non puido abrir o seu proxy local.

core-net-network-changed = Cambiou a rede.

core-embed-not-post-article-video = Non é unha referencia a unha publicación, un artigo ou un vídeo

core-embed-not-found-any-relay = Non se atopou en ningún relé

core-embed-repost-say-what-reposted = Falta o contido orixinal nesta publicación compartida

core-embed-reposted-post-wasn-found = Non se atopou a publicación orixinal

core-embed-unsupported-nostr-event-kind = Evento de Nostr non compatible (tipo { $kind })

core-notify-sent-message = Enviou unha mensaxe

core-notify-sent-you-a-message = Enviouche unha mensaxe

core-notify-new-message = Nova mensaxe

core-notify-received-message = Recibiches unha mensaxe

core-pins-pin-up-chats-unpin = Podes fixar ata { $max } conversas; deixa de fixar unha antes

core-pins-chat-not-pinned = Esa conversa non está fixada

core-profile-relays-one-vector-read = Vector non pode ler o perfil que tes nos relés, así que o deixou como está

core-profile-find-profile-relays = Non se atopou o teu perfil nos teus relés

core-profile-read-profile-from-relays = Non se puido ler o teu perfil nos teus relés

core-rail-arranged-newer-version-vector = Esta barra ordenouse cunha versión máis nova de Vector

core-rail-holds-most-folders = Unha barra pode ter como máximo { $max } cartafoles

core-rail-no-such-folder = Ese cartafol non existe

core-rail-no-such-row = Esa fila non existe

core-rail-no-such-community = Esa comunidade non existe

core-download-file-exceeds-maximum-download = O ficheiro supera o tamaño máximo de descarga

core-download-cancelled = Descarga cancelada

core-download-failed-prepare-download = Non se puido preparar a descarga

core-download-failed-save-download = Non se puido gardar a descarga

core-expiry-message-already-expired = Esa mensaxe xa caducou

core-signer-network-changed-try-again = Cambiou a rede. Proba de novo.

core-signer-connected-yet = O teu asinador aínda non está conectado.

core-signer-invalid-bunker-url = O URL de bunker non é válido: { $error }

core-start-pinned = Iso non se pode fixar

core-start-pins-were-arranged-newer = Os elementos fixados ordenáronse cun Vector máis novo; actualiza para cambialos

core-start-holds-up-pins = En Inicio podes fixar ata { $max } elementos

core-sync-archive-full-chats = O arquivo está cheo ({ $max } conversas)

core-sync-still-syncing-settings-try = Os teus axustes aínda se están sincronizando; proba de novo nun momento

core-sync-list-full-would-no = Esta lista está chea: non cabe nada máis

core-tor-exit-timed-out-reaching = O nodo de saída de Tor tardou demasiado en conectar con este servidor.

core-tor-timed-out-building-path = Tor tardou demasiado en crear unha ruta. Proba de novo.

core-tor-server-refused-connection-from = Este servidor rexeitou a conexión desde Tor.

core-tor-no-tor-exit-allows = Ningún nodo de saída de Tor permite este porto.

core-tor-exit-find-server = O nodo de saída de Tor non atopou este servidor.

core-tor-exit-reach-server = O nodo de saída de Tor non puido conectar con este servidor.

core-tor-server-closed-connection = Este servidor pechou a conexión.

core-tor-relays-busy-try-again = Os relés de Tor están ocupados. Proba de novo.

core-tor-onion-service-found = Non se atopa este servizo onion.

core-tor-onion-service-online-right = Este servizo onion non está en liña agora mesmo.

core-tor-reach-onion-service = Non se puido conectar con este servizo onion.

core-tor-onion-service-answered-incorrectly = Este servizo onion deu unha resposta incorrecta.

core-tor-onion-service-needs-key = Este servizo onion pide unha chave que Vector non ten.

core-tor-onion-address-valid = Ese enderezo onion non é válido.

core-tor-reach-server = Tor non puido conectar con este servidor.

core-tor-needs-data-directories = Tor necesita os seus cartafoles de datos.

core-tor-timed-out-after = Tor non respondeu en { $seconds } s.

core-tor-closed-connection = Tor pechou a conexión.

core-tor-program-port-tor = O programa deste porto non é Tor.

core-tor-refused-vector-connection = Tor rexeitou a conexión de Vector.

core-tor-answered-incorrectly = Tor deu unha resposta incorrecta.

core-tor-exit-policy-refused-connection = A política de saída de Tor rexeitou esta conexión.

core-tor-exit-reach-server-network = O nodo de saída de Tor non puido chegar á rede deste servidor.

core-tor-onion-service-descriptor-invalid = O descritor deste servizo onion non é válido.

core-tor-waiting-tor-port-open = Agardando por Tor no porto { $port }. Abre Tor Browser ou inicia tor.

core-tor-waiting-tor-open-tor = Agardando por Tor. Abre Tor Browser ou inicia tor.

core-tor-vector-built-without-tor = Esta versión de Vector compilouse sen a función `tor`.

core-tor-install-via-brew-install = Instálao con `brew install obfs4proxy`.

core-tor-install-via-apt-install = Instálao con `apt install obfs4proxy` (ou co xestor de paquetes da túa distribución).

core-tor-download-obfs4proxy-exe-from = Descarga `obfs4proxy.exe` desde torproject.org e engádeo ao PATH.

core-tor-obfs4-supported-android-yet = Obfs4 aínda non é compatible con Android.

core-tor-install-obfs4proxy-platform-add = Instala `obfs4proxy` para a túa plataforma e engádeo ao PATH.

core-tor-obfs4-bridges-configured-but = Hai pontes obfs4 configuradas, pero non se atopou `obfs4proxy` (nin `lyrebird`). { $hint }

core-tor-not-running = Tor non está en marcha

core-transfer-code-look-right-number = Ese código non parece correcto. É un número e tres palabras, como 7-orbit-lemon-stage.

core-transfer-one-code-words-check = «{ $word }» non é unha das palabras do código. Mira se está ben escrita.

core-transfer-account-no-key-device = Esta conta non ten neste dispositivo ningunha chave que trasladar

core-transfer-newer-transfer-replaced-one = Outra transferencia máis recente substituíu esta

core-transfer-no-transfer-running = Non hai ningunha transferencia en marcha

core-transfer-codes-match-check-code = Os códigos non coinciden. Revisa o código e proba de novo.

core-transfer-another-device-tried-use = Outro dispositivo intentou usar este código, así que se detivo a transferencia. Empeza de novo cun código distinto.

core-transfer-both-devices-signed-new = Os dous dispositivos teñen xa a sesión iniciada. No novo, escolle «Iniciar sesión con outro dispositivo» na pantalla de inicio de sesión.

core-transfer-neither-device-signed-signed = Ningún dos dispositivos ten a sesión iniciada. No que xa a teña, abre Axustes e escolle «Iniciar sesión noutro dispositivo».

core-transfer-other-device-running-different = O outro dispositivo ten outra versión de Vector. Actualiza os dous e proba de novo.

core-transfer-declined-other-device = Rexeitouse a transferencia no teu outro dispositivo.

core-transfer-account-arrive-intact-nothing = A conta non chegou completa, así que non se gardou nada. Proba de novo.

core-transfer-number-entered-wrong-too = O número introduciuse mal demasiadas veces. Empeza de novo.

core-transfer-something-went-wrong-between = Algo fallou entre os dispositivos. Proba de novo.

core-transfer-both-devices-same-side = Os dous dispositivos están no mesmo lado da transferencia. Un ten que ter a sesión iniciada e o outro ten que ser o novo.

core-transfer-the-number-was-entered-wrong-too = O número introduciuse mal demasiadas veces no teu outro dispositivo. Empeza de novo.

core-transfer-other-device-stopped-waiting = O teu outro dispositivo deixou de agardar. Empeza de novo.

core-transfer-cancelled-other-device = Cancelouse a transferencia no teu outro dispositivo.

core-transfer-lost-connection-relays-check = Perdeuse a conexión cos relés. Comproba a conexión e que o dispositivo estea en hora.

core-transfer-nothing-happened-while-transfer = Pasou un anaco sen actividade, así que se detivo a transferencia. Empeza de novo cando queiras.

core-transfer-code-expired-start-again = O código caducou. Empeza de novo para obter outro.

core-transfer-reach-relays-check-connection = Non se puido conectar cos relés. Comproba a conexión e proba de novo.

core-network-valid-server-address = Ese enderezo de servidor non é válido.

core-network-enter-b32-i2p-address = Escribe un enderezo .b32.i2p.

core-network-enter-onion-address = Escribe un enderezo .onion.

core-network-addresses-supported-yet = Os enderezos { $kind } aínda non son compatibles.

core-network-already-running = Xa hai unha rede en marcha.

core-network-add-up-8-outproxies = Podes engadir ata 8 outproxies.

core-network-enter-name-up-32 = Escribe un nome de ata 32 caracteres.

core-network-enter-b32-i2p-i2p = Escribe un enderezo .b32.i2p ou .i2p.

core-network-outproxy-already-list = Este outproxy xa está na lista.

core-network-keep-one-outproxy-turn = Deixa activado algún outproxy ou activa «Só I2P».

core-network-save-applies-until-vector = Non se puido gardar isto. Aplicarase ata que se reinicie Vector.


core-network-vector-still-connecting = Vector aínda se está conectando.

core-network-still-connecting = { $network } aínda se está conectando.

core-network-cant-reach-tor = Non se pode conectar con Tor en 127.0.0.1:{ $port }.

core-network-i2p-name-router-address = Este nome de I2P non está na axenda de enderezos do teu router. Usa o seu enderezo .b32.i2p.

core-network-i2p-address-online-right = Este enderezo I2P non está en liña agora mesmo.

core-network-outproxy-reach-server = O outproxy { $name } non puido conectar con este servidor.

core-network-no-outproxy-here-allows = Ningún outproxy de aquí permite o porto { $port }.

core-network-timed-out = Esgotouse o tempo de espera.

core-network-use-wss-ws-i2p = Usa wss://, ou ws:// se o enderezo é .i2p ou .onion.

core-network-relay-url-must-include = Ao URL do relé fáltalle o enderezo do servidor

core-network-server-only-reachable-over = A este servidor só se pode chegar por { $network }.

core-network-vector-reach-addresses-yet = Vector aínda non pode conectar con enderezos de { $network }.

core-network-i2p-only-server-off = «Só I2P» está activado, así que este servidor está desactivado.

core-network-i2p-reach-bare-ip = I2P non pode conectar directamente cun enderezo IP.

core-network-local-addresses-reachable-over = Por I2P non se pode chegar a enderezos locais.

core-network-blocked = Bloqueado: { $detail }

core-network-inside = Dentro de { $network }

core-network-through-onion-address = A través do seu enderezo onion
core-network-through-i2p-address = A través do seu enderezo I2P

core-network-through-tor = A través de Tor

core-network-through-outproxy = A través do outproxy { $name }

core-network-through-an-outproxy = A través dun outproxy

core-network-build-include = Esta versión non inclúe { $network }.

core-network-look-up-i2p-only = Non se pode consultar co modo «Só I2P».

core-network-relay-no-onion-address = Este relé non indica ningún enderezo onion.
core-network-relay-no-i2p-address = Este relé non indica ningún enderezo I2P.

core-network-relay-onion-address = Este relé indica un enderezo onion.
core-network-relay-i2p-address = Este relé indica un enderezo I2P.

core-network-checked-serves = Comprobado. Leva a { $host }.

core-network-address-serve-vector-use = Este enderezo non leva a { $host }. Vector non o usará.

core-network-connect-check-address = Conéctate a { $network } para comprobar este enderezo.

core-network-server-no-onion-address = Este servidor aínda non ten enderezo onion.
core-network-server-no-i2p-address = Este servidor aínda non ten enderezo I2P.

core-network-cancelled = Cancelouse.

core-wallpaper-image-too-large-mb = A imaxe é demasiado grande ({ $size } MB). Os fondos poden ocupar como máximo { $max } MB.

core-wallpaper-wallpapers-must-image-files = Os fondos teñen que ser ficheiros de imaxe.

core-wallpaper-svg-too-complex-use = Ese SVG é demasiado complexo para usalo como fondo.

core-wallpaper-no-wallpaper-preview-publish = Aínda non hai ningún fondo que publicar. Escolle antes unha imaxe.

core-wallpaper-upload-failed = Non se puido subir o fondo: { $error }

core-wallpaper-send-wallpaper-check-relays = Non se puido enviar o fondo. Comproba que se poida conectar cos relés que compartides ti e o teu contacto e proba de novo. ({ $error })

core-wallpaper-download-failed = Non se puido descargar o fondo: { $error }

core-wallpaper-remove-wallpaper-check-relays = Non se puido quitar o fondo. Comproba que se poida conectar cos relés que compartides ti e o teu contacto e proba de novo. ({ $error })

core-permission-read-clipboard = Ler o portapapeis

core-permission-write-clipboard = Escribir no portapapeis

core-permission-autoplay-media = Reprodución automática

core-permission-screen-capture = Captura de pantalla

core-permission-midi-devices = Dispositivos MIDI

core-permission-keep-screen = Manter a pantalla acesa

core-permission-speaker-selection = Selección de altofalante

core-permission-light-sensor = Sensor de luz

core-permission-access-microphone-voice-chat = Usar o micrófono para falar ou gravar

core-permission-access-camera-video-calls = Usar a cámara para videochamadas ou fotos

core-permission-access-device-location = Acceder á localización do dispositivo

core-permission-read-text-from-clipboard = Ler texto do portapapeis

core-permission-copy-text-clipboard = Copiar texto no portapapeis

core-permission-enter-fullscreen-mode = Poñerse a pantalla completa

core-permission-automatically-play-audio-video = Reproducir audio e vídeo automaticamente

core-permission-capture-screen-window = Capturar a pantalla ou unha xanela

core-permission-connect-midi-instruments-controllers = Conectar con instrumentos e controladores MIDI

core-permission-play-video-floating-window = Reproducir vídeo nunha xanela flotante

core-permission-prevent-screen-from-sleeping = Evitar que se apague a pantalla

core-permission-choose-which-speaker-use = Escoller por que altofalante soa o audio

core-permission-detect-device-acceleration-movement = Detectar a aceleración e o movemento do dispositivo

core-permission-detect-device-rotation-orientation = Detectar a rotación e a orientación do dispositivo

core-permission-access-compass-magnetic-field = Acceder ao compás e aos datos do campo magnético

core-permission-detect-ambient-light-levels = Detectar a luz ambiental

core-permission-connect-bluetooth-devices = Conectar con dispositivos Bluetooth

core-permission-camera = Cámara

core-permission-location = Localización

core-permission-fullscreen = Pantalla completa

core-permission-accelerometer = Acelerómetro

core-permission-gyroscope = Xiroscopio

core-permission-magnetometer = Magnetómetro

core-permission-bluetooth = Bluetooth

core-miniapp-listing-keeps-app-id = O ID da aplicación dunha ficha non se pode cambiar

core-miniapp-only-publisher-edit-listing = Só pode editar esta ficha quen a publicou

core-miniapp-realtime-unavailable = A conexión en tempo real non está dispoñible: { $error }

core-miniapp-not-community-channel = Non é unha canle dunha comunidade

core-miniapp-invalid-mini-app = A Mini App non é válida: { $error }

core-miniapp-invalid-manifest-too-large = O manifesto non é válido: é demasiado grande

core-miniapp-invalid-manifest = O manifesto non é válido: { $error }

core-search-prepare-failed = Non se puido preparar a busca: { $error }

core-search-query-failed = Non se puido facer a busca: { $error }
core-signer-not-answering = O teu asinador non responde. Comproba que estea aberto e en liña.
core-signer-undecided = O teu asinador non obtivo resposta a tempo. Aproba alí a solicitude e proba de novo.
core-signer-relays-unreachable = Non se puido conectar con ningún relé do teu asinador. Comproba a conexión.
core-signer-declined = O teu asinador rexeitou a solicitude.
core-signer-dismissed = O teu asinador pechouse antes de dar resposta.
core-signer-needs-foreground = O teu asinador precisa a túa aprobación. Abre Vector e proba de novo.
core-signer-missing = A aplicación do teu asinador xa non está instalada. Volve instalala e proba de novo.
