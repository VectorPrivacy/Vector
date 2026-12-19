### pt: machine-drafted, awaiting review by native speakers.

core-upload-stalled-accepted-nothing-bytes = Envio parado: { $server } não aceitou nada durante { $seconds } s ({ $sent } de { $total } bytes enviados)
core-upload-stalled-received-all-bytes = Envio parado: { $server } recebeu todos os { $total } bytes mas não respondeu em { $seconds } s
core-upload-request-failed = O pedido de envio falhou: { $error }
core-upload-no-upload-attempts-were = Não foi feita nenhuma tentativa de envio
core-upload-accepted-upload-but-blob = { $server } aceitou o envio mas o blob não pode ser obtido
core-upload-no-media-server-configured = Nenhum servidor de multimédia está configurado.
core-upload-accept-files = { $host } não aceita ficheiros { $kind }.
core-upload-refused-files-before = { $host } já recusou ficheiros de { $size }.
core-upload-today-upload-allowance-used = O limite diário de envio de { $limit } em { $host } está esgotado ({ $used } enviados até agora). É reposto à meia-noite UTC.
core-upload-today-s-upload-allowance-on-is = O limite diário de envio em { $host } está esgotado. É reposto à meia-noite UTC.
core-upload-storage-full-delete-some = O seu armazenamento em { $host } está cheio ({ $used } de { $limit }). Elimine alguns ficheiros lá, ou use outro servidor.
core-upload-storage-full = O seu armazenamento em { $host } está cheio.
core-upload-allows-files-up-account = { $host } permite ficheiros até { $limit } na sua conta.
core-upload-accept-file-large = { $host } não aceita um ficheiro tão grande.
core-upload-accept-kind-file = { $host } não aceita este tipo de ficheiro.
core-upload-only-takes-uploads-from = { $host } só aceita envios de contas Vector que reconheça. { $detail }
core-upload-rate-limiting-try-again = { $host } está a limitar os seus pedidos; tente novamente dentro de { $seconds } s.
core-upload-is-rate-limiting-you-try-again = { $host } está a limitar os seus pedidos; tente novamente daqui a pouco.
core-upload-out-space = { $host } ficou sem espaço.
core-upload-blocked-file = { $host } bloqueou este ficheiro.
core-upload-vector-checking-time-relays = O Vector está a verificar a hora com os seus relays; tente novamente daqui a um momento.
core-upload-turn-decentralised-clock-settings = Ative o Relógio descentralizado nas Definições, ou configure o relógio deste dispositivo para atualizar automaticamente.
core-upload-rejected-upload-signature-timestamp = { $host } rejeitou a data e hora da assinatura do envio — o relógio deste dispositivo pode estar errado.
core-upload-rejected-upload-authorization = { $host } rejeitou a autorização do envio ({ $detail }).
core-upload-hit-internal-error = { $host } teve um erro interno.
core-upload-refused-vector-upload-signature = { $host } recusou a assinatura de envio do Vector ({ $detail }).
core-upload-having-trouble-http = { $host } está com problemas (HTTP { $status }).
core-upload-request-failed-short = O pedido de envio falhou
core-upload-cancelled = Envio cancelado
core-upload-stalled = Envio parado
core-upload-stopped-accepting-file-mid = { $host } deixou de aceitar o ficheiro a meio.
core-upload-could-not-reached = Não foi possível contactar { $host }.
core-upload-altered-file-instead-storing = { $host } alterou o ficheiro em vez de o guardar.
core-upload-no-media-server-is-configured-add = Nenhum servidor de multimédia está configurado. Adicione um em Definições → Rede.
core-upload-no-media-server-accepted = Nenhum servidor de multimédia aceitou o ficheiro:
core-upload-i2p-only-media-servers = O modo só I2P está ativo, por isso os seus servidores de multimédia estão desligados.
core-upload-take-uploads-from-account = { $host } não aceita envios desta conta.
core-upload-allows-files-up = { $host } permite ficheiros até { $bytes }.
core-upload-invalid-server-url = URL de servidor inválido: { $error }
core-upload-clock-slow = { $host } indica que o relógio deste dispositivo está cerca de { $span } atrasado. { $hint }
core-upload-clock-fast = { $host } indica que o relógio deste dispositivo está cerca de { $span } adiantado. { $hint }
core-span-seconds = { $count ->
    [0] { $count } segundos
    [one] { $count } segundo
    [many] { $count } de segundos
   *[other] { $count } segundos
}
core-span-minutes = { $count ->
    [0] { $count } minutos
    [one] { $count } minuto
    [many] { $count } de minutos
   *[other] { $count } minutos
}
core-span-hours = { $count ->
    [0] { $count } horas
    [one] { $count } hora
    [many] { $count } de horas
   *[other] { $count } horas
}
core-span-days = { $count ->
    [0] { $count } dias
    [one] { $count } dia
    [many] { $count } de dias
   *[other] { $count } dias
}

## Adding a media server.

core-media-server-url-cannot-empty = O URL não pode estar vazio
core-media-server-url-must-use-https = O URL tem de usar https:// ou http://
core-media-server-url-must-include-host = O URL tem de incluir um anfitrião
core-media-server-invalid-url = URL inválido: { $error }

## Reacting to a message.

core-reaction-message-reached-reaction-limit = Esta mensagem atingiu o limite de reações
core-reaction-used-all-new-reactions = Já usou todas as suas novas reações nesta mensagem

## One-to-one calls.

core-call-calls-not-available = As chamadas não estão disponíveis
core-call-voice-available-platform-yet = A voz ainda não está disponível nesta plataforma
core-call-not-available-platform = Não disponível nesta plataforma
core-call-not-valid-npub = Não é uma npub válida
core-call-leave-voice-channel-first = Saia primeiro do canal de voz
core-call-already-call = Já está numa chamada
core-call-no-incoming-call-accept = Não há nenhuma chamada a receber para atender
core-call-no-call = Sem chamada
core-call-they-cannot-receive-video = Não podem receber vídeo
core-call-screen-recording-off-vector = A gravação de ecrã está desativada para o Vector nas Definições do sistema

## Voice channels in a community.

core-voice-not-call = Não está nesta chamada
core-voice-unavailable = Voz indisponível: { $error }
core-voice-end-call-first = Termine primeiro a sua chamada
core-voice-channel = Isso não é um canal de voz
core-voice-channel-key-hasn-arrived = A chave deste canal ainda não chegou
core-voice-connect-channel = Não pode ligar-se a este canal
core-voice-share-video-channel = Não pode partilhar vídeo neste canal
core-voice-not-in-that-call = Não está nessa chamada
core-voice-moderator-muted-call = Um moderador silenciou-o nesta chamada
core-voice-moderator-deafened-call = Um moderador ensurdeceu-o nesta chamada
core-voice-video-ready-call-yet = O vídeo ainda não está pronto nesta chamada
core-voice-they-share-video-here = Não podem partilhar vídeo aqui
core-voice-no-such-channel = Esse canal não existe

## Moderation policies a community can start from: names, descriptions, examples and settings.

core-preset-one-message = { $count ->
    [one] { $count } ocorrência
    [many] { $count } de ocorrências
   *[other] { $count } ocorrências
} numa mensagem
core-preset-window = { $count ->
    [one] { $count } ocorrência
    [many] { $count } de ocorrências
   *[other] { $count } ocorrências
} na janela
core-preset-trips = Dispara com { $thresholds }.
core-preset-list-matched-whole-words = { $count ->
    [one] { $count } palavra
    [many] { $count } de palavras
   *[other] { $count } palavras
} na lista, correspondidas como palavras inteiras, a menos que as envolva em *.
core-preset-link-domains = Domínios de ligações
core-preset-blocked-subdomains-included = { $count ->
    [one] { $count } domínio
    [many] { $count } de domínios
   *[other] { $count } domínios
} bloqueados, subdomínios incluídos.
core-preset-same-message-repeated = Mesma mensagem repetida
core-preset-one-account-posting-same = Uma conta a publicar a mesma coisa vezes sem conta em { $minutes ->
    [one] { $minutes } minuto
    [many] { $minutes } de minutos
   *[other] { $minutes } minutos
}. As maiúsculas, a pontuação e os algarismos são ignorados, por isso alterá-los não ajuda.
core-preset-one-account-posting-the-same-thing = Uma conta a publicar a mesma coisa vezes sem conta. As maiúsculas, a pontuação e os algarismos são ignorados, por isso alterá-los não ajuda.
core-preset-posting-too-fast = Publicar depressa demais
core-preset-one-account-messages-counted = As mensagens de uma conta contadas em qualquer intervalo de { $seconds ->
    [one] { $seconds } segundo
    [many] { $seconds } de segundos
   *[other] { $seconds } segundos
}, seja o que for que digam.
core-preset-mass-tagging = Menções em massa
core-preset-how-many-distinct-people = Quantas pessoas DISTINTAS uma mensagem nomeia. Mencionar a mesma pessoa várias vezes conta uma só vez.
core-preset-many-accounts-one-line = Muitas contas, uma só linha
core-preset-more-separate-accounts-posting = { $count } ou mais contas distintas a publicar a mesma linha ao mesmo tempo. A forma de um raid.
core-preset-join-flood = Enxurrada de entradas
core-preset-more-joins-within-minutes = { $count } ou mais entradas em { $minutes ->
    [one] { $minutes } minuto
    [many] { $minutes } de minutos
   *[other] { $minutes } minutos
}.
core-preset-new-account = Conta nova
core-preset-joined-less-than-hours = Entrou há menos de { $hours ->
    [one] { $hours } hora
    [many] { $hours } de horas
   *[other] { $hours } horas
}.
core-preset-barely-posted = Quase sem publicações
core-preset-posted-most = Publicou no máximo { $count ->
    [one] { $count } mensagem
    [many] { $count } de mensagens
   *[other] { $count } mensagens
}.
core-preset-someone-posts-word-from = Alguém publica uma palavra da sua lista.
core-preset-words-catch = Palavras a apanhar
core-preset-one-per-line-use = Uma por linha. Use *palavra* para corresponder dentro de palavras mais longas.
core-preset-someone-posts-link-domain = Alguém publica uma ligação para um domínio da sua lista.
core-preset-domains-block = Domínios a bloquear
core-preset-one-per-line-matches = Um por linha. Corresponde ao domínio e aos seus subdomínios.
core-preset-one-account-posting-same-thing-over-over = Uma conta a publicar a mesma coisa vezes sem conta em meia hora. As maiúsculas, a pontuação e os algarismos são ignorados, por isso alterá-los não ajuda.
core-preset-one-message-naming-crowd = Uma mensagem a nomear uma multidão. Conta pessoas distintas, por isso vinte menções à mesma pessoa é uma só pessoa — irritante, mas não é um raid.
core-preset-one-account-posting-faster = Uma conta a publicar mais depressa do que uma pessoa escreve razoavelmente, seja o que for que diga. Apanha quem envia spam e varia o texto apenas o suficiente para parecer diferente de cada vez.
core-preset-over-how-many-seconds = Em quantos segundos
core-preset-span-counts-within-10 = O intervalo em que conta. 10 apanha uma rajada; 60 apanha uma enxurrada prolongada.
core-preset-separate-accounts-posting-same = Contas distintas a publicar a mesma linha ao mesmo tempo. A forma de um raid.
core-preset-vector-defaults = Predefinições do Vector
core-preset-raid-detection-running-here = Deteção de raids, já ativa aqui. Abra-a para ler todas as regras, ou guarde a sua própria versão.
core-preset-swarm-fresh-accounts-posting = Um enxame de contas novas a publicar a mesma linha
core-preset-built-anti-raid-policy = Uma política antirraid integrada: deteta raids de forma proativa e alerta-o com uma lista de suspeitos para tratar rapidamente.
core-preset-what-these-rules-do = O que estas regras fazem
core-preset-every-rule-runs-here = Todas as regras que correm aqui, por ordem.
core-preset-how-much-takes-trip = O que é preciso para disparar uma regra, e o grau de confiança do resultado.
core-preset-scam-links = Ligações de burla
core-preset-blocks-link-shorteners-redirectors = Bloqueia os encurtadores de ligações e redirecionadores atrás dos quais as burlas se escondem.
core-preset-claim-airdrop-bit-ly = Reclame o seu airdrop em bit.ly/…
core-preset-only-catches-shorteners-bundled = Só apanha os encurtadores da lista incluída, mais qualquer domínio que adicione.
core-preset-also-block-these-domains = Bloquear também estes domínios
core-preset-one-per-line-bundled = Um por linha. A lista de encurtadores incluída está sempre incluída.
core-preset-never-flag-these-domains = Nunca assinalar estes domínios
core-preset-own-links-docs-anything = As suas próprias ligações, documentos, tudo o que considere fiável.
core-preset-no-spam = Sem spam
core-preset-same-message-over-over = A mesma mensagem vezes sem conta, de uma conta ou de muitas.
core-preset-same-pitch-twelve-times = O mesmo discurso, doze vezes
core-preset-counts-shapes-not-words = Conta formas, não palavras: mudar maiúsculas, pontuação ou algarismos não ajuda quem envia spam.
core-preset-word-filter = Filtro de palavras
core-preset-any-list-words-choose = Qualquer lista de palavras que escolher, com exceções por canal.
core-preset-spoilers-slurs-scam-phrase = Spoilers, insultos ou uma frase de burla
core-preset-whole-words-default-filtering = Palavras inteiras por predefinição, por isso filtrar "arte" deixa "parte" em paz.
core-preset-allowed-these-channels = Permitido nestes canais
core-preset-filter-ignores-these-channels = O filtro ignora totalmente estes canais.
core-preset-mass-tagging-name = Menções em massa
core-preset-one-message-names-crowd = Uma mensagem que nomeia uma multidão, em vez de uma pessoa.
core-preset-post-tagging-twelve-people = Uma publicação a mencionar doze pessoas de uma vez
core-preset-counts-distinct-people-per = Conta pessoas distintas por mensagem: mencionar uma pessoa vinte vezes conta como uma, porque é uma.
core-preset-announcement-channels-where-tagging = Canais de anúncios em que mencionar todos é o objetivo.
core-preset-rate-limit = Limite de ritmo
core-preset-too-many-messages-too = Demasiadas mensagens depressa demais de uma conta, seja o que for que digam.
core-preset-twelve-messages-ten-seconds = Doze mensagens em dez segundos
core-preset-counts-messages-not-content = Conta mensagens, não conteúdo: quem escreve depressa num canal movimentado pode dispará-la, por isso veja a pré-visualização antes de ativar.
core-preset-start-from-scratch = Começar do zero
core-preset-empty-policy-name-add = Uma política vazia. Dê-lhe um nome, adicione as regras que quiser e veja a pré-visualização antes de algo correr.
core-preset-whatever-community-actually-needs = O que esta comunidade realmente precisar
core-preset-policy-no-rules-catches = Uma política sem regras não apanha nada, e a pré-visualização di-lo-á.
core-preset-policy-name = Nome da política
core-preset-what-will-see-list = O que verá na lista.
core-preset-add-many-like-any = Adicione as que quiser. Qualquer uma delas pode condenar por si só.
core-preset-these-channels-ignored-entirely = Estes canais são totalmente ignorados.
core-preset-new-policy = Nova política
core-preset-words = Palavras
core-preset-patterns = Padrões
core-preset-rules = Regras
core-preset-expressions = { $count ->
    [one] { $count } expressão
    [many] { $count } de expressões
   *[other] { $count } expressões
} comparadas com cada mensagem.
core-preset-hits = { $count ->
    [0] { $count } ocorrências
    [one] { $count } ocorrência
    [many] { $count } de ocorrências
   *[other] { $count } ocorrências
}
core-preset-then = { $first }, depois { $next }

## Why a moderation policy flagged a member, in its preview.

core-policy-posted-same-message-other = Publicou a mesma mensagem que { $count ->
    [one] { $count } outro membro
    [many] { $count } de outros membros
   *[other] { $count } outros membros
} — “{ $quoted }”
core-policy-joined-burst = Entrou numa rajada de { $count }
core-policy-barely-posted = Quase não publicou
core-policy-repeated-one-message-times = Repetiu uma mensagem { $count ->
    [0] { $count } vezes
    [one] uma vez
    [many] { $count } de vezes
   *[other] { $count } vezes
}
core-policy-posted-flagged-link = Publicou { $count ->
    [0] { $count } ligações assinaladas
    [one] { $count } ligação assinalada
    [many] { $count } de ligações assinaladas
   *[other] { $count } ligações assinaladas
}
core-policy-posted-flagged-link-s = Publicou { $count ->
    [one] { $count } ligação assinalada
    [many] { $count } de ligações assinaladas
   *[other] { $count } ligações assinaladas
}: { $domains }
core-policy-used-time = Usou { $name } { $count ->
    [0] ({ $count } vezes)
    [one] (uma vez)
    [many] ({ $count } de vezes)
   *[other] ({ $count } vezes)
}
core-policy-matched-rule = Correspondeu à regra { $rule }
core-policy-long-standing-member = Membro antigo
core-policy-sent-messages = Enviou { $count ->
    [one] { $count } mensagem
    [many] { $count } de mensagens
   *[other] { $count } mensagens
} em { $seconds } s

## Why the raid check suspects a member, or clears one.

core-raid-community-owner = Proprietário da comunidade
core-raid-holds-role = Tem um cargo
core-raid-posted-same-message-other = Publicou a mesma mensagem que { $count ->
    [0] { $count } outros membros
    [one] { $count } outro membro
    [many] { $count } de outros membros
   *[other] { $count } outros membros
}
core-raid-joined-last-24h = Entrou nas últimas 24 h
core-raid-never-posted = Nunca publicou
core-raid-only-message = Apenas { $count ->
    [0] { $count } mensagens
    [one] { $count } mensagem
    [many] { $count } de mensagens
   *[other] { $count } mensagens
}
core-raid-repeats-one-message = Repete uma mensagem
core-raid-long-standing-active-member = Membro antigo e ativo
core-raid-varied-conversation-history = Histórico de conversas variado

## Communities: permissions, roles, channels, invites and moderation.

core-community-svg-supported-community-icons = O SVG não é suportado em ícones ou faixas de comunidade
core-community-relay-stopped-answering = O relay deixou de responder
core-community-still-connecting-wait-moment = O { $network } ainda está a ligar. Aguarde um momento e tente novamente.
core-community-none-community-relays-reachable = Nenhum dos relays desta comunidade está acessível em { $network }.
core-community-no-relay-accepted-event = Nenhum relay aceitou o evento
core-community-no-relay-accepted-the-event-within = Nenhum relay aceitou o evento em { $seconds } s
core-community-only-community-staff-hold = Só a equipa da comunidade tem a chave de escrita desta comunidade; peça a um administrador que volte a enviar a sua promoção
core-community-already-invite-link-labeled = Já tem uma ligação de convite com a etiqueta “{ $label }”. Escolha outra etiqueta.
core-community-needs-permission = { $action } requer a permissão { $permission }
core-community-category-needs-name = Uma categoria precisa de um nome
core-community-holds-most-categories = Uma comunidade tem no máximo { $max } categorias
core-community-no-room-another-category = Não há espaço para outra categoria
core-community-no-room-between-those = Não há espaço entre essas categorias
core-community-no-room-between-those-channels = Não há espaço entre esses canais
core-community-category-sets-own-permissions = Esta categoria define as suas próprias permissões, por isso um canal nela requer Gerir cargos para as alterar
core-community-duplicate-private-channel-read = Não pode duplicar um canal privado que não pode ler
core-community-channel-permissions-set-above = Este canal tem permissões definidas acima dos seus cargos, por isso só alguém acima de si o pode duplicar
core-community-channel-made-but-not = O canal foi criado, mas nem tudo foi copiado para ele: { $error }
core-community-no-room-order-these = Não há espaço para ordenar estes
core-community-making-channel-private-needs = Tornar um canal privado requer que a comunidade use os novos cargos
core-community-only-edit-private-channel = Só pode editar um canal privado que consiga ler
core-community-channel-public-every-member = O canal é público: todos os membros já o leem
core-community-channel-is-public-every-member-already = O canal é público — todos os membros já o leem
core-community-not-authorized-manage-channel = Sem autorização para gerir o acesso a este canal
core-community-channel-no-permission-less = O canal não tem nenhum cargo de acesso sem permissões para conceder
core-community-channel-public-there-no = O canal é público — não há acesso para revogar
core-community-owner-supreme-cannot-removed = O proprietário é supremo e não pode ser removido
core-community-channel-access-role-not = O cargo de acesso deste canal ainda não foi consolidado — tente novamente quando o plano de controlo o fornecer
core-community-we-hold-no-key = Não temos nenhuma chave deste canal, por isso não o podemos rodar
core-community-roster-read-whole-no = A lista de membros não pôde ser lida por inteiro, por isso nenhum canal foi rodado ainda
core-community-the-roster-couldn-t-be-read = A lista de membros não pôde ser lida por inteiro, por isso nenhum canal foi rodado ainda; vamos tentar novamente no próximo acompanhamento
core-community-too-many-invite-links = Demasiadas ligações de convite para sincronizar: revogue algumas, ou deixe-as expirar, primeiro
core-community-private-channel-key-not = A chave deste canal privado ainda não chegou
core-community-copy-invite-list-read = Não foi possível ler uma cópia da sua lista de convites, por isso não é substituída: { $error }
core-community-channel-pins-sealed-under = As mensagens fixadas deste canal estão seladas com uma chave que não possui; fixar apagá-las-ia
core-community-channel-already-holds-pins = Este canal já tem { $max } mensagens fixadas; desafixe uma primeiro
core-community-message-not-found-device = Mensagem não encontrada no histórico deste dispositivo
core-community-message-wrap-no-longer = O wrap da mensagem já não é fornecido pelos relays desta comunidade
core-community-message-from-key-epoch = Essa mensagem é de uma época de chave que este dispositivo já não tem
core-community-message-seal-form-cannot = A forma de selo desta mensagem não pode ser fixada
core-community-message-proof-did-not = A prova desta mensagem não foi validada
core-community-message-from-root-epoch = Essa mensagem é de uma época de raiz que este dispositivo já não tem
core-community-no-invite-list-found = Não foi encontrada nenhuma lista de convites de onde revogar
core-community-control-plane-read-whole = O plano de controlo não pôde ser lido por inteiro
core-community-invite-expired = Este convite expirou
core-community-invite-link-been-revoked = Esta ligação de convite foi revogada
core-community-invite-bundle-not-found = Pacote de convite não encontrado nos relays
core-community-timed-out-here-until = Está suspenso aqui até { $time }
core-community-not-authorized-kick-member = Sem autorização para expulsar este membro
core-community-only-time-out-members = Só pode suspender membros abaixo de si, com Suspender membros
core-community-nickname-hold-line-breaks = Uma alcunha não pode ter quebras de linha nem caracteres de controlo
core-community-nickname-most-characters = Uma alcunha tem no máximo { $max } carateres
core-community-change-nickname-here = Não pode alterar a sua alcunha aqui
core-community-only-change-nicknames-members = Só pode alterar as alcunhas de membros abaixo de si, com Gerir alcunhas
core-community-do-not-outrank-member = Não tem uma posição superior à deste membro
core-community-rescuing-stranded-members-requires = Resgatar membros isolados requer autoridade de rotação (proprietário ou BAN)
core-community-rescue-requires-split-community = O resgate requer uma comunidade dividida (sem chave pública de controlo)
core-community-dissolved-accepts-no-new = Esta comunidade foi dissolvida — não aceita novas ações de moderação
core-community-hide-message-channel = Não pode ocultar essa mensagem neste canal
core-community-only-owner-dissolve-community = Só o proprietário pode dissolver uma comunidade
core-community-been-dissolved-cannot-founded = Esta comunidade foi dissolvida; não pode ser refundada
core-community-founding-requires-ban-permission = Refundar requer a permissão BAN e uma posição superior à de todos os membros removidos
core-community-control-plane-too-deep = O plano de controlo da comunidade é demasiado profundo para ser lido por inteiro agora; a refundação parou para que nenhum membro fique para trás.
core-community-do-member = Não pode fazer isso a este membro
core-community-move-them-voice-channel = Mova-o para um canal de voz
core-community-banned-from-community = Está banido desta comunidade
core-community-fragment-would-not-open = Um fragmento não abriu, e pode ser a cópia mais recente — recusa-se a escrever
core-community-no-relay-we-write = Nenhum relay onde escrevemos respondeu à leitura
core-community-hold-fragments-refusing-rewrite = Temos { $count } de { $total } fragmentos — recusa-se a reescrever um conjunto que não lemos por inteiro
core-community-tombstone-published-but-relays = A lápide foi publicada mas não está nos relays
core-community-admin-rights-synced-device = Os seus direitos de administrador ainda não estão sincronizados neste dispositivo — reabra a comunidade e tente novamente
core-community-founded-mid-action-epoch = A comunidade foi refundada a meio da ação (época { $old } -> { $new }); tente novamente
core-community-hold-community-staff-write = Não tem a chave de escrita da equipa desta comunidade, por isso ainda não pode promover alguém a equipa
core-community-held-staff-write-key = A chave de escrita da equipa guardada desta comunidade está corrompida; sincronize novamente antes de promover
core-community-only-community-owner-grant = Só o proprietário da comunidade pode conceder @admin
core-community-only-community-owner-revoke = Só o proprietário da comunidade pode revogar @admin
core-community-managing-roles-needs-manage = Gerir cargos requer a permissão Gerir cargos
core-community-role-current-state-could = O estado atual deste cargo não pôde ser obtido; tente novamente quando os relays fornecerem o plano de controlo
core-community-holds-most-roles = Uma comunidade tem no máximo { $max } cargos
core-community-there-no-room-beneath = Não há espaço abaixo do seu cargo para um novo; reordene primeiro os cargos
core-community-give-role-permissions-hold = Não pode dar a um cargo permissões que não tem
core-community-only-edit-roles-beneath = Só pode editar cargos abaixo do seu
core-community-role-channel-changed-once = O canal de um cargo não pode ser alterado depois de criado
core-community-move-permissions-hold = Não pode mover "{ $role }": tem permissões que não possui
core-community-still-uses-legacy-roster = Esta comunidade ainda usa a lista de membros antiga
core-community-roles-read-try-again = Os cargos da comunidade não puderam ser lidos; tente novamente
core-community-no-room-left-bottom = Não há mais espaço no fundo; reordene primeiro os cargos
core-community-only-move-roles-beneath = Só pode mover cargos abaixo do seu, para um lugar abaixo do seu
core-community-no-room-between-those-roles-move = Não há espaço entre esses cargos; mova primeiro um vizinho
core-community-moving-there-would-take = Mover "{ $role }" para lá retirá-lo-ia a membros a quem não o pode dar
core-community-only-delete-roles-beneath = Só pode eliminar cargos abaixo do seu
core-community-give-everyone-permissions-hold = Não pode dar a todos permissões que não tem
core-community-only-channel-permissions-set = Só as permissões de canal podem ser definidas por canal
core-community-no-such-channel-category = Esse canal ou categoria não existe
core-community-owner-holds-every-permission = O proprietário tem todas as permissões em todo o lado
core-community-only-set-permissions-hold = Só pode definir permissões que tem, para cargos e membros abaixo de si
core-community-syncing-swaps-permissions-set = A sincronização troca permissões que não pode definir; peça a quem possa
core-community-change-who-see-private = Não pode alterar quem vê este canal privado: nem você tem acesso a ele.
core-community-device-hold-channel-key = Este dispositivo não tem a chave desse canal
core-community-active-signer-account = O assinador ativo não é esta conta
core-community-roster-read-whole-no-key-delivered = A lista de membros não pôde ser lida por inteiro; nenhuma chave foi entregue
core-community-only-owner-moves-community = Só o proprietário passa uma comunidade para os novos cargos
core-community-already-uses-new-roles = Esta comunidade já usa os novos cargos
core-community-moves-new-roles-most = Uma comunidade passa para os novos cargos com no máximo { $max } canais
core-community-too-many-roles-carry = Demasiados cargos para transportar
core-community-the-control-plane-couldn-t-be = O plano de controlo não pôde ser lido por inteiro; nada foi alterado
core-community-member-holds-permissions-their = Este membro tem permissões que você não tem, por isso as suas decisões não podem ser mantidas; peça a alguém que as tenha
core-community-member-decided-more-than = Este membro decidiu mais do que um registo consegue guardar; nada foi alterado
core-community-member-earlier-record-being = O registo anterior deste membro não está a ser fornecido; nada foi alterado, tente novamente daqui a pouco
core-community-only-owner-sets-owner = Só o proprietário define os cargos do proprietário
core-community-owner-holds-roles-only = O proprietário só tem cargos nos novos cargos
core-community-only-change-roles-members = Só pode alterar os cargos de membros abaixo de si
core-community-grant-beneath-own-role = Não pode conceder "{ $role }": não está abaixo do seu cargo
core-community-remove-beneath-own-role = Não pode remover "{ $role }": não está abaixo do seu cargo
core-community-member-holds-most-roles = Um membro tem no máximo { $max } cargos
core-community-give-opens-access-someone = Não pode dar { $what }: abre { $channels } a que não tem acesso. Alguém com acesso tem de o fazer, ou obtenha primeiro acesso.
core-community-member-current-grant-could = A atribuição atual deste membro não pôde ser obtida; tente novamente quando os relays fornecerem o plano de controlo
core-community-editing-banlist-needs-ban = Editar a lista de banidos requer a permissão BAN
core-community-you-do-not-outrank-a-member = Não tem uma posição superior à de um membro visado por este banimento
core-community-private-channel-details-sealed = Os detalhes deste canal privado estão selados com uma chave que este dispositivo não tem
core-community-history-read-full-try = O histórico desta comunidade não pôde ser lido por completo; tente novamente daqui a um momento

## Moving a community to new relays, step by step.

core-move-relay-address = { $address } não é um endereço de relay
core-move-community-needs-least-one = Uma comunidade precisa de pelo menos um relay
core-move-community-lists-most-relays = Uma comunidade lista no máximo { $max } relays
core-move-answer = { $relay } não respondeu
core-move-account-changed-during-move = A conta mudou durante a mudança
core-move-accept-which-concord-community = { $relay } não aceita { $what }, de que uma comunidade Concord precisa, por isso nada foi alterado. Respondeu: { $error }
core-move-rate-limiting-check-relay = Estava a limitar a verificação, e um relay que descarta o que aceita sob carga perderia as publicações desta comunidade quando estiver ocupado.
core-move-said-saved-test-but = { $relay } disse que guardou um { $what } de teste mas não o devolve, por isso nada foi alterado.{ $load }
core-move-only-reached-over-device = { $relay } só pode ser contactado por { $kind }, e este dispositivo não está a usar { $kind } neste momento, por isso não foi possível verificá-lo e nada foi alterado.
core-move-checking = A verificar { $relay }
core-move-checking-relays = A verificar { $count ->
    [0] { $count } relays
    [one] { $count } relay
    [many] { $count } de relays
   *[other] { $count } relays
}
core-move-copying-message-history-far = A copiar o histórico de mensagens ({ $count } até agora)
core-move-refused-some-message-history = { $relay } recusou parte do histórico de mensagens ({ $error })
core-move-catching-up-anything-posted = A recuperar o que foi publicado entretanto
core-move-channel-histories-read-whole = { $count ->
    [one] { $count } histórico de canal não pôde
    [many] { $count } de históricos de canal não puderam
   *[other] { $count } históricos de canal não puderam
} ser lido(s) por inteiro dos relays antigos, por isso algumas publicações antigas podem faltar nos novos
core-move-reading-community-from-relays = A ler a comunidade a partir dos seus relays
core-move-none-relays-could-read = Nenhum dos seus relays pôde ser lido
core-move-read-end = { $relay } não pôde ser lido até ao fim
core-move-read-whole = Não pôde ser lido por inteiro
core-move-community-rules-read-full = As regras desta comunidade não puderam ser lidas por completo ({ $error }), por isso nada foi alterado.
core-move-parts-community-history-read = { $count ->
    [one] { $count } parte do histórico da comunidade não pôde
    [many] { $count } de partes do histórico da comunidade não puderam
   *[other] { $count } partes do histórico da comunidade não puderam
} ser lida(s) por inteiro dos relays antigos
core-move-copying-community-structure = A copiar a estrutura da comunidade
core-move-accept-all-community-events = { $relay } não aceitou todos os eventos da comunidade, por isso nada foi alterado. Respondeu: { $error }
core-move-confirming-holds = A confirmar que { $relay } o tem
core-move-accepted-community-events-but = { $relay } aceitou os eventos da comunidade mas não os devolve todos, por isso nada foi alterado.
core-move-announcing-move = A anunciar a mudança
core-move-community-no-longer-held = Esta comunidade já não é mantida
core-move-community-relays-changed-while = Os relays da comunidade mudaram enquanto esta mudança decorria, por isso nada foi anunciado; tente novamente
core-move-none-current-relays-took = Nenhum dos relays atuais aceitou o anúncio, por isso os membros não souberam da mudança e nada foi alterado ({ $error })
core-move-take-announcement = { $relay } não aceitou o anúncio ({ $error })
core-move-updating-community-list = A atualizar a sua lista de comunidades

## Posting in a community channel.

core-channel-join-calls-channel = Não pode entrar em chamadas neste canal
core-channel-only-channel-writers-post = Só quem escreve neste canal pode publicar aqui

## Unlocking and encrypting your data.

core-crypto-account-changed-before-write = A conta mudou antes desta escrita; a sua chave já não está desbloqueada
core-crypto-decryption-failed-wrong-key = Falha na desencriptação (chave errada ou dados corrompidos)
core-crypto-account-key-derivation-from = A derivação de chaves desta conta é de um Vector mais recente; atualize para a desbloquear
core-crypto-account-key-derivation-record = O registo de derivação de chaves desta conta está danificado
core-crypto-account-encryption-changed-while = A encriptação desta conta mudou durante o desbloqueio; introduza novamente o seu PIN
core-crypto-incorrect-password = Palavra-passe incorreta
core-crypto-encryption-failed = Falha na encriptação: { $error }
core-crypto-file-too-large-encrypt = Ficheiro demasiado grande para encriptar como um único anexo (mais de 64 GiB)
core-crypto-refusing-download-name-outside = A recusar um nome de transferência fora da pasta de transferências
core-crypto-file-changed-while-being = O ficheiro mudou enquanto estava a ser enviado. Anexe-o novamente para o enviar.

## Deleting messages.

core-delete-account-changed-before-deletion = A conta mudou antes de a eliminação ser assinada

## Emoji packs.

core-emoji-pack-not-found-any = Pacote não encontrado em nenhum relay
core-emoji-equip-most-packs-remove = Pode equipar no máximo { $max } pacotes. Remova um para adicionar outro.
core-emoji-pack-hold-most-emojis = Um pacote pode ter no máximo { $max } emojis.
core-emoji-cannot-delete-pack-own = Não pode eliminar um pacote que não é seu
core-emoji-account-swapped-during-reorder = A conta mudou durante a reordenação — abortado

## Sending messages and files.

core-send-too-large-send-once = Demasiado grande para enviar: { $size } depois de encriptado, os relays aceitam no máximo 64 KB
core-send-read-file = Não foi possível ler o ficheiro: { $error }
core-send-upload-failed = O envio falhou:
core-send-upload-failed-error = O envio falhou: { $error }
core-send-no-relay-accepted-message = Nenhum relay aceitou a mensagem.
core-send-failed-send-dm-after = Falha ao enviar a mensagem direta após { $max } tentativas (nenhum relay aceitou o gift-wrap)
core-send-invalid-npub = npub inválida: { $error }

## I2P: the router, its SAM bridge and outproxies.

core-i2p-service-port-i2p-sam = O serviço na porta { $port } não é uma ponte SAM do I2P.
core-i2p-sam-port = SAM { $version } na porta { $port }
core-i2p-not-answering = Não responde
core-i2p-building = A construir… { $seconds } s
core-i2p-off-i2p-only = Desligado (só I2P)
core-i2p-no-outproxy-answering = Nenhum outproxy responde
core-i2p-through = Através de { $name }
core-i2p-not-used-yet = Ainda não utilizado
core-i2p-reach-i2p-router-127 = Não foi possível contactar o seu router I2P em 127.0.0.1:{ $port }.
core-i2p-router-open-session = O seu router não conseguiu abrir uma sessão: { $error }
core-i2p-lost-i2p-session-reconnecting = Perdeu-se a sessão I2P. A religar.
core-i2p-refused-port = Porta { $port } recusada ({ $code })
core-i2p-busy = Ocupado ({ $code })
core-i2p-router-closed-session = O router fechou a sessão
core-i2p-router-closed-connection = O router fechou a ligação
core-i2p-no-router-answered-port = Nenhum router respondeu na porta { $port }
core-i2p-found-router-sam = Encontrado um router. SAM { $version }.
core-i2p-no-router-answered-on-this-port = Nenhum router respondeu nesta porta.
core-i2p-port-sam-bridge = Esta porta não é uma ponte SAM.
core-i2p-router-asks-sam-username = O seu router pede um nome de utilizador e palavra-passe SAM.
core-i2p-router-turned-down-sam = O seu router recusou o nome de utilizador ou a palavra-passe SAM.
core-i2p-router-sam-too-old = O SAM do seu router é demasiado antigo. O Vector precisa da versão 3.2 ou superior.
core-i2p-router-speaks-sam-vector = O seu router fala SAM { $version }. O Vector precisa da versão 3.2 ou superior.
core-i2p-looking = A procurar…
core-i2p-tunnels = Túneis
core-i2p-ready = Pronto
core-i2p-waiting = A aguardar…

## Preparing an image to send.

core-image-svg-images-supported-use = As imagens SVG não são suportadas; use PNG, JPEG, GIF ou WebP
core-image-not-image-vector-read = Não é uma imagem que o Vector consiga ler (PNG, JPEG, GIF ou WebP)
core-image-read-strip-metadata = Este { $format } não pôde ser lido para remover os seus metadados
core-image-x-too-many-pixels = Esta imagem tem { $width }x{ $height }: demasiados píxeis para recodificar
core-image-brought-under-kb = Esta imagem não pode ser reduzida para menos de { $size } KB
core-image-gif-declares-x-canvas = Este GIF declara um ecrã de { $width }x{ $height }; o máximo é 4096x4096

## Finding where to deliver a direct message.

core-inbox-i2p-only-their-inbox = O modo só I2P está ativo, por isso os relays de caixa de entrada deles estão desligados.
core-inbox-their-inbox-relays-only = Os relays de caixa de entrada deles só são acessíveis através de { $network }.
core-inbox-none-their-inbox-relays = Nenhum dos relays de caixa de entrada deles está acessível nesta rede.
core-inbox-i2p-only-vector-find = O modo só I2P está ativo, por isso o Vector não consegue encontrar os relays de caixa de entrada deles.
core-inbox-vector-find-their-inbox = O Vector não consegue encontrar os relays de caixa de entrada deles nesta rede.

## Communities, files and messages.

core-app-dms-no-per-message = As mensagens diretas não têm expiração por mensagem
core-app-only-own-author-withdraw = Só o próprio autor pode retirar uma reação
core-app-empty-image-file = Ficheiro de imagem vazio
core-app-no-blossom-servers-configured = Nenhum servidor Blossom configurado
core-app-not-vector-invite-link = Não é uma ligação de convite do Vector
core-app-community-been-dissolved-invite = Esta comunidade foi dissolvida — o convite foi removido
core-app-npub-hex-pubkey = { $bot } não é uma npub nem uma chave pública hex
core-app-empty-file = Ficheiro vazio
core-app-community-been-dissolved = Esta comunidade foi dissolvida
core-app-reacted-message-not-found = Mensagem reagida não encontrada
core-app-message-not-found-already = Mensagem não encontrada (já eliminada?)
core-app-no-such-channel-community = Esse canal não existe nesta comunidade
core-app-private-channel-no-key = Este canal privado ainda não tem chave (a aguardar a entrega da nova chave)
core-app-moderation-tools-require-concord = As ferramentas de moderação requerem uma comunidade Concord v2
core-app-policies-require-concord-v2 = As políticas requerem uma comunidade Concord v2
core-app-policy-exceeds-maximum-document = A política excede o tamanho máximo do documento
core-app-none-relays-answered = Nenhum dos seus relays respondeu
core-app-founding-requires-concord-v2 = Refundar requer uma comunidade Concord v2
core-app-kicking-requires-concord-v2 = Expulsar requer uma comunidade Concord v2
core-app-pins-only-available-concord = As mensagens fixadas só estão disponíveis em comunidades Concord v2
core-app-message-not-pinned = Essa mensagem não está fixada
core-app-pin-carries-no-attachment = Esta mensagem fixada não tem anexo
core-app-roles-need-concord-v2 = Os cargos requerem uma comunidade Concord v2
core-app-new-roles-channel-access = Nos novos cargos, o acesso ao canal é definido no canal
core-app-needs-concord-v2-community = Isto requer uma comunidade Concord v2
core-app-rescuing-requires-concord-v2 = Resgatar requer uma comunidade Concord v2
core-app-community-image-url-refused = URL da imagem da comunidade recusado: { $error }
core-app-community-image-too-large = Imagem da comunidade demasiado grande
core-app-community-image-failed-integrity = A imagem da comunidade falhou a verificação de integridade
core-app-relay-address = { $relay } não é um endereço de relay
core-app-voice-relay-https-address = { $relay }: um relay de voz é um endereço https://
core-app-most-voice-relays = No máximo { $max } relays de voz
core-app-join-leave-messages-go = As mensagens de entrada e saída vão para um canal de conversa
core-app-new-members-start-public = Os novos membros começam num canal de texto ou fórum público
core-app-send-uncompressed-share = { $error }; envie-o sem compressão para o partilhar tal como está
core-app-invalid-nsec = nsec inválida: { $error }

## Files kept on this device.

core-media-file-changed-while-being = O ficheiro mudou enquanto estava a ser movido
core-media-keep-file = Não foi possível guardar o ficheiro: { $error }

## Web addresses Vector refuses to visit.

core-net-only-http-urls-allowed = Só são permitidos URLs HTTP(S)
core-net-private-internal-ip-addresses = Os endereços IP privados/internos não são permitidos
core-net-local-hostnames-not-allowed = Os nomes de anfitrião locais não são permitidos
core-net-vector-open-local-proxy = O Vector não conseguiu abrir o seu proxy local.
core-net-network-changed = A rede mudou.

## Previews of Nostr posts in a message.

core-embed-not-post-article-video = Não é uma referência a publicação, artigo ou vídeo
core-embed-not-found-any-relay = Não encontrado em nenhum relay
core-embed-repost-say-what-reposted = Esta republicação não diz o que republicou
core-embed-reposted-post-wasn-found = A publicação republicada não foi encontrada
core-embed-unsupported-nostr-event-kind = Evento Nostr não suportado (tipo { $kind })

## Notifications when a message preview is hidden.

core-notify-sent-message = Enviou uma mensagem
core-notify-sent-you-a-message = Enviou-lhe uma mensagem
core-notify-new-message = Nova mensagem
core-notify-received-message = Recebeu uma mensagem

## Pinned chats.

core-pins-pin-up-chats-unpin = Pode fixar até { $max } conversas — desafixe uma primeiro
core-pins-chat-not-pinned = Essa conversa não está fixada

## Your profile.

core-profile-relays-one-vector-read = O seu perfil nos relays não é um que o Vector consiga ler, por isso foi deixado como está
core-profile-find-profile-relays = Não foi possível encontrar o seu perfil nos seus relays
core-profile-read-profile-from-relays = Não foi possível ler o seu perfil a partir dos seus relays

## The community rail and its folders.

core-rail-arranged-newer-version-vector = Esta barra foi organizada por uma versão mais recente do Vector
core-rail-holds-most-folders = Uma barra tem no máximo { $max } pastas
core-rail-no-such-folder = Essa pasta não existe
core-rail-no-such-row = Essa linha não existe
core-rail-no-such-community = Essa comunidade não existe

## Downloading files.

core-download-file-exceeds-maximum-download = O ficheiro excede o tamanho máximo de transferência
core-download-cancelled = Transferência cancelada
core-download-failed-prepare-download = Falha ao preparar a transferência
core-download-failed-save-download = Falha ao guardar a transferência

## Disappearing messages.

core-expiry-message-already-expired = Essa mensagem já expirou

## Remote signers.

core-signer-network-changed-try-again = A rede mudou. Tente novamente.
core-signer-connected-yet = O seu assinador ainda não está ligado.
core-signer-invalid-bunker-url = URL de bunker inválido: { $error }

## Start menu pins.

core-start-pinned = Isso não pode ser fixado
core-start-pins-were-arranged-newer = Os seus itens fixados foram organizados por um Vector mais recente; atualize para os alterar
core-start-holds-up-pins = O menu Iniciar suporta até { $max } itens fixados

## Settings synced between your devices.

core-sync-archive-full-chats = O arquivo está cheio ({ $max } conversas)
core-sync-still-syncing-settings-try = Ainda a sincronizar as suas definições, tente novamente daqui a um momento
core-sync-list-full-would-no = Esta lista está cheia: já não caberia num só evento

## Tor: connecting, bridges and onion services.

core-tor-exit-timed-out-reaching = A saída Tor excedeu o tempo ao contactar este servidor.
core-tor-timed-out-building-path = O Tor excedeu o tempo ao construir um caminho. Tente novamente.
core-tor-server-refused-connection-from = Este servidor recusou a ligação do Tor.
core-tor-no-tor-exit-allows = Nenhuma saída Tor permite esta porta.
core-tor-exit-find-server = A saída Tor não conseguiu encontrar este servidor.
core-tor-exit-reach-server = A saída Tor não conseguiu contactar este servidor.
core-tor-server-closed-connection = Este servidor fechou a ligação.
core-tor-relays-busy-try-again = Os relays Tor estão ocupados. Tente novamente.
core-tor-onion-service-found = Este serviço onion não foi encontrado.
core-tor-onion-service-online-right = Este serviço onion não está online neste momento.
core-tor-reach-onion-service = Não foi possível contactar este serviço onion.
core-tor-onion-service-answered-incorrectly = Este serviço onion respondeu incorretamente.
core-tor-onion-service-needs-key = Este serviço onion precisa de uma chave que o Vector não tem.
core-tor-onion-address-valid = Esse endereço onion não é válido.
core-tor-reach-server = O Tor não conseguiu contactar este servidor.
core-tor-needs-data-directories = O Tor precisa das suas pastas de dados.
core-tor-timed-out-after = O Tor excedeu o tempo após { $seconds } s.
core-tor-closed-connection = O Tor fechou a ligação.
core-tor-program-port-tor = O programa nesta porta não é o Tor.
core-tor-refused-vector-connection = O Tor recusou a ligação do Vector.
core-tor-answered-incorrectly = O Tor respondeu incorretamente.
core-tor-exit-policy-refused-connection = A política de saída do Tor recusou esta ligação.
core-tor-exit-reach-server-network = A saída Tor não conseguiu contactar a rede deste servidor.
core-tor-onion-service-descriptor-invalid = O descritor deste serviço onion é inválido.
core-tor-waiting-tor-port-open = A aguardar o Tor na porta { $port }. Abra o Tor Browser ou inicie o tor.
core-tor-waiting-tor-open-tor = A aguardar o Tor. Abra o Tor Browser ou inicie o tor.
core-tor-vector-built-without-tor = O Vector foi compilado sem a funcionalidade `tor`.
core-tor-install-via-brew-install = Instale com `brew install obfs4proxy`.
core-tor-install-via-apt-install = Instale com `apt install obfs4proxy` (ou o gestor de pacotes da sua distribuição).
core-tor-download-obfs4proxy-exe-from = Transfira `obfs4proxy.exe` de torproject.org e adicione-o ao PATH.
core-tor-obfs4-supported-android-yet = O Obfs4 ainda não é suportado no Android.
core-tor-install-obfs4proxy-platform-add = Instale `obfs4proxy` para a sua plataforma e adicione-o ao PATH.
core-tor-obfs4-bridges-configured-but = Pontes Obfs4 configuradas mas `obfs4proxy` (ou `lyrebird`) não foi encontrado. { $hint }
core-tor-not-running = Tor não está em execução

## Moving your account to another device.

core-transfer-code-look-right-number = Esse código não parece correto. É um número e três palavras, como 7-orbit-lemon-stage.
core-transfer-one-code-words-check = "{ $word }" não é uma das palavras do código. Verifique a ortografia.
core-transfer-account-no-key-device = Esta conta não tem nenhuma chave neste dispositivo para mover
core-transfer-newer-transfer-replaced-one = Uma transferência mais recente substituiu esta
core-transfer-no-transfer-running = Nenhuma transferência está em curso
core-transfer-codes-match-check-code = Os códigos não coincidiram. Verifique o código e tente novamente.
core-transfer-another-device-tried-use = Outro dispositivo tentou usar este código, por isso a transferência parou. Recomece com um novo código.
core-transfer-both-devices-signed-new = Ambos os dispositivos têm sessão iniciada. No novo dispositivo, escolha Iniciar sessão com outro dispositivo no ecrã de início de sessão.
core-transfer-neither-device-signed-signed = Nenhum dos dispositivos tem sessão iniciada. No dispositivo com sessão iniciada, abra as Definições e escolha Iniciar sessão noutro dispositivo.
core-transfer-other-device-running-different = O outro dispositivo está a usar uma versão diferente do Vector. Atualize ambos e tente novamente.
core-transfer-declined-other-device = A transferência foi recusada no seu outro dispositivo.
core-transfer-account-arrive-intact-nothing = A conta não chegou intacta, por isso nada foi guardado. Tente novamente.
core-transfer-number-entered-wrong-too = O número foi introduzido incorretamente demasiadas vezes. Recomece.
core-transfer-something-went-wrong-between = Algo correu mal entre os dispositivos. Tente novamente.
core-transfer-both-devices-same-side = Ambos os dispositivos estão do mesmo lado da transferência. Um deve ter sessão iniciada e o outro ser novo.
core-transfer-the-number-was-entered-wrong-too = O número foi introduzido incorretamente demasiadas vezes no seu outro dispositivo. Recomece.
core-transfer-other-device-stopped-waiting = O seu outro dispositivo deixou de esperar. Recomece.
core-transfer-cancelled-other-device = A transferência foi cancelada no seu outro dispositivo.
core-transfer-lost-connection-relays-check = Perdeu-se a ligação aos relays. Verifique a sua ligação e se o relógio do dispositivo está certo.
core-transfer-nothing-happened-while-transfer = Nada aconteceu durante algum tempo, por isso a transferência parou. Recomece quando estiver pronto.
core-transfer-code-expired-start-again = O código expirou. Recomece para obter um novo.
core-transfer-reach-relays-check-connection = Não foi possível contactar os relays. Verifique a sua ligação e tente novamente.

## How Vector connects: networks, addresses and their status.

core-network-valid-server-address = Esse não é um endereço de servidor válido.
core-network-enter-b32-i2p-address = Introduza um endereço .b32.i2p.
core-network-enter-onion-address = Introduza um endereço .onion.
core-network-addresses-supported-yet = Os endereços { $kind } ainda não são suportados.
core-network-already-running = Já está em execução uma rede.
core-network-add-up-8-outproxies = Pode adicionar até 8 outproxies.
core-network-enter-name-up-32 = Introduza um nome até 32 carateres.
core-network-enter-b32-i2p-i2p = Introduza um endereço .b32.i2p ou .i2p.
core-network-outproxy-already-list = Este outproxy já está na lista.
core-network-keep-one-outproxy-turn = Mantenha um outproxy ativo, ou ative o modo só I2P.
core-network-save-applies-until-vector = Não foi possível guardar isto. Aplica-se até o Vector reiniciar.
core-network-i2p-address = Endereço I2P
core-network-vector-still-connecting = O Vector ainda está a ligar.
core-network-still-connecting = O { $network } ainda está a ligar.
core-network-cant-reach-tor = Não foi possível contactar o Tor em 127.0.0.1:{ $port }.
core-network-i2p-name-router-address = Este nome I2P não está no livro de endereços do seu router. Use o seu endereço .b32.i2p.
core-network-i2p-address-online-right = Este endereço I2P não está online neste momento.
core-network-outproxy-reach-server = O outproxy { $name } não conseguiu contactar este servidor.
core-network-no-outproxy-here-allows = Nenhum outproxy aqui permite a porta { $port }.
core-network-timed-out = Tempo esgotado.
core-network-use-wss-ws-i2p = Use wss://, ou ws:// para um endereço .i2p ou .onion.
core-network-relay-url-must-include = O URL do relay tem de incluir um anfitrião
core-network-server-only-reachable-over = Este servidor só é acessível através de { $network }.
core-network-vector-reach-addresses-yet = O Vector ainda não consegue contactar endereços { $network }.
core-network-i2p-only-server-off = O modo só I2P está ativo, por isso este servidor está desligado.
core-network-i2p-reach-bare-ip = O I2P não consegue contactar um endereço IP simples.
core-network-local-addresses-reachable-over = Os endereços locais não são acessíveis através do I2P.
core-network-blocked = Bloqueado: { $detail }
core-network-inside = Dentro de { $network }
core-network-through = Através do seu { $address }
core-network-through-tor = Através do Tor
core-network-through-outproxy = Através do outproxy { $name }
core-network-through-an-outproxy = Através de um outproxy
core-network-build-include = Esta compilação não inclui o { $network }.
core-network-look-up-i2p-only = Não é possível consultá-lo no modo só I2P.
core-network-relay-list = Este relay não indica { $noun }.
core-network-relay-lists = Este relay indica { $noun }.
core-network-checked-serves = Verificado. Serve { $host }.
core-network-address-serve-vector-use = Este endereço não serve { $host }. O Vector não o vai usar.
core-network-connect-check-address = Ligue-se ao { $network } para verificar este endereço.
core-network-server-no-yet = Este servidor ainda não tem { $address }.
core-network-cancelled = Cancelado.

## Chat wallpapers.

core-wallpaper-image-too-large-mb = A imagem é demasiado grande ({ $size } MB). Os papéis de parede têm um máximo de { $max } MB.
core-wallpaper-wallpapers-must-image-files = Os papéis de parede têm de ser ficheiros de imagem.
core-wallpaper-svg-too-complex-use = Esse SVG é demasiado complexo para usar como papel de parede.
core-wallpaper-no-wallpaper-preview-publish = Não há pré-visualização de papel de parede para publicar. Escolha primeiro uma imagem.
core-wallpaper-upload-failed = O envio do papel de parede falhou: { $error }
core-wallpaper-send-wallpaper-check-relays = Não foi possível enviar o papel de parede. Verifique se os relays que partilha com o seu contacto estão acessíveis e tente novamente. ({ $error })
core-wallpaper-download-failed = A transferência do papel de parede falhou: { $error }
core-wallpaper-remove-wallpaper-check-relays = Não foi possível remover o papel de parede. Verifique se os relays que partilha com o seu contacto estão acessíveis e tente novamente. ({ $error })

## What a Mini App may ask for.

core-permission-read-clipboard = Ler área de transferência
core-permission-write-clipboard = Escrever na área de transferência
core-permission-autoplay-media = Reprodução automática de multimédia
core-permission-screen-capture = Captura de ecrã
core-permission-midi-devices = Dispositivos MIDI
core-permission-keep-screen = Manter ecrã ligado
core-permission-speaker-selection = Seleção de altifalante
core-permission-light-sensor = Sensor de luz
core-permission-access-microphone-voice-chat = Aceder ao seu microfone para conversa de voz ou gravação
core-permission-access-camera-video-calls = Aceder à sua câmara para videochamadas ou fotografias
core-permission-access-device-location = Aceder à localização do seu dispositivo
core-permission-read-text-from-clipboard = Ler texto da sua área de transferência
core-permission-copy-text-clipboard = Copiar texto para a sua área de transferência
core-permission-enter-fullscreen-mode = Entrar em modo de ecrã inteiro
core-permission-automatically-play-audio-video = Reproduzir áudio e vídeo automaticamente
core-permission-capture-screen-window = Capturar o seu ecrã ou janela
core-permission-connect-midi-instruments-controllers = Ligar a instrumentos e controladores MIDI
core-permission-play-video-floating-window = Reproduzir vídeo numa janela flutuante
core-permission-prevent-screen-from-sleeping = Impedir que o ecrã entre em suspensão
core-permission-choose-which-speaker-use = Escolhar o altifalante a usar para o áudio
core-permission-detect-device-acceleration-movement = Detetar a aceleração e o movimento do dispositivo
core-permission-detect-device-rotation-orientation = Detetar a rotação e a orientação do dispositivo
core-permission-access-compass-magnetic-field = Aceder aos dados da bússola e do campo magnético
core-permission-detect-ambient-light-levels = Detetar os níveis de luz ambiente
core-permission-connect-bluetooth-devices = Ligar a dispositivos Bluetooth
core-permission-camera = Câmara
core-permission-location = Localização
core-permission-fullscreen = Ecrã inteiro
core-permission-accelerometer = Acelerómetro
core-permission-gyroscope = Giroscópio
core-permission-magnetometer = Magnetómetro
core-permission-bluetooth = Bluetooth

## Mini Apps.

core-miniapp-listing-keeps-app-id = Uma listagem mantém o seu ID da app
core-miniapp-only-publisher-edit-listing = Só o seu publicador pode editar esta listagem
core-miniapp-realtime-unavailable = Tempo real indisponível: { $error }
core-miniapp-not-community-channel = Não é um canal de comunidade
core-miniapp-invalid-mini-app = Mini app inválida: { $error }
core-miniapp-invalid-manifest-too-large = Manifesto inválido: demasiado grande
core-miniapp-invalid-manifest = Manifesto inválido: { $error }
core-search-prepare-failed = Falha ao preparar a consulta de pesquisa: { $error }
core-search-query-failed = Falha ao executar a consulta de pesquisa: { $error }
