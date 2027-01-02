### pt-BR: machine-drafted, awaiting review by native speakers.

### Texto que o motor do Vector escreve para as pessoas: erros, status da rede, políticas de moderação.

## Uploading a file to a media server.

core-upload-stalled-accepted-nothing-bytes = Upload travado: { $server } não aceitou nada por { $seconds } s ({ $sent } de { $total } bytes enviados)
core-upload-stalled-received-all-bytes = Upload travado: { $server } recebeu todos os { $total } bytes, mas não respondeu em { $seconds } s
core-upload-request-failed = O envio falhou: { $error }
core-upload-no-upload-attempts-were = Nenhuma tentativa de upload foi feita
core-upload-accepted-upload-but-blob = { $server } aceitou o upload, mas depois não dá para baixar o arquivo
core-upload-no-media-server-configured = Nenhum servidor de mídia está configurado.
core-upload-accept-files = { $host } não aceita arquivos { $kind }.
core-upload-refused-files-before = { $host } já recusou arquivos de { $size } antes.
core-upload-today-upload-allowance-used = Você já usou todo o limite de upload de hoje em { $host } ({ $used } de { $limit }). Ele renova à meia-noite (UTC).
core-upload-today-s-upload-allowance-on-is = Você já usou todo o limite de upload de hoje em { $host }. Ele renova à meia-noite (UTC).
core-upload-storage-full-delete-some = Seu armazenamento em { $host } está cheio ({ $used } de { $limit }). Exclua alguns arquivos lá ou use outro servidor.
core-upload-storage-full = Seu armazenamento em { $host } está cheio.
core-upload-allows-files-up-account = { $host } permite arquivos de até { $limit } para a sua conta.
core-upload-accept-file-large = { $host } não aceita um arquivo tão grande.
core-upload-accept-kind-file = { $host } não aceita este tipo de arquivo.
core-upload-only-takes-uploads-from = { $host } só aceita uploads de contas do Vector que já conhece. { $detail }
core-upload-rate-limiting-try-again = Muitas requisições para { $host }; tente de novo em { $seconds } s.
core-upload-is-rate-limiting-you-try-again = Muitas requisições para { $host }; tente de novo daqui a pouco.
core-upload-out-space = { $host } está sem espaço.
core-upload-blocked-file = { $host } bloqueou este arquivo.
core-upload-vector-checking-time-relays = O Vector está conferindo a hora com seus relays; tente novamente em instantes.
core-upload-turn-decentralised-clock-settings = Ative o Relógio descentralizado nas Configurações ou deixe o relógio deste dispositivo atualizar automaticamente.
core-upload-rejected-upload-signature-timestamp = { $host } rejeitou o upload por causa do horário: o relógio deste dispositivo pode estar errado.
core-upload-rejected-upload-authorization = { $host } não autorizou o upload ({ $detail }).
core-upload-hit-internal-error = { $host } encontrou um erro interno.
core-upload-refused-vector-upload-signature = { $host } recusou a assinatura de upload do Vector ({ $detail }).
core-upload-having-trouble-http = { $host } está com problemas (HTTP { $status }).
core-upload-request-failed-short = O envio falhou
core-upload-cancelled = Envio cancelado
core-upload-stalled = Upload travado
core-upload-stopped-accepting-file-mid = { $host } parou de aceitar o arquivo no meio do envio.
core-upload-could-not-reached = Não foi possível conectar a { $host }.
core-upload-altered-file-instead-storing = { $host } alterou o arquivo em vez de guardar como estava.
core-upload-no-media-server-is-configured-add = Nenhum servidor de mídia está configurado. Adicione um em Configurações → Rede.
core-upload-no-media-server-accepted = Nenhum servidor de mídia aceitou o arquivo:
core-upload-i2p-only-media-servers = Somente I2P está ativado, então seus servidores de mídia estão desativados.
core-upload-take-uploads-from-account = { $host } não aceita uploads desta conta.
core-upload-allows-files-up = { $host } permite arquivos de até { $bytes }.
core-upload-invalid-server-url = URL de servidor inválida: { $error }
core-upload-clock-slow = Segundo { $host }, o relógio deste dispositivo está uns { $span } atrasado. { $hint }
core-upload-clock-fast = Segundo { $host }, o relógio deste dispositivo está uns { $span } adiantado. { $hint }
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
    [one] { $count } dia
   *[other] { $count } dias
}

## Adding a media server.

core-media-server-url-cannot-empty = A URL não pode ficar vazia
core-media-server-url-must-use-https = A URL deve usar https:// ou http://
core-media-server-url-must-include-host = Falta o nome do servidor na URL
core-media-server-invalid-url = URL inválida: { $error }

## Reacting to a message.

core-reaction-message-reached-reaction-limit = Esta mensagem atingiu o limite de reações
core-reaction-used-all-new-reactions = Você usou todas as suas novas reações nesta mensagem

## One-to-one calls.

core-call-calls-not-available = As chamadas não estão disponíveis
core-call-voice-available-platform-yet = A voz ainda não está disponível nesta plataforma
core-call-not-available-platform = Não disponível nesta plataforma
core-call-not-valid-npub = Essa npub não é válida
core-call-leave-voice-channel-first = Saia do canal de voz primeiro
core-call-already-call = Você já está em uma chamada
core-call-no-incoming-call-accept = Não há nenhuma chamada tocando
core-call-no-call = Sem chamada
core-call-they-cannot-receive-video = Essa pessoa não pode receber vídeo
core-call-their-vector-cannot-play = O Vector da outra pessoa não consegue reproduzir seu vídeo. Uma versão mais nova consegue.
core-call-screen-recording-off-vector = A gravação de tela está desativada para o Vector nas configurações do sistema

## Voice channels in a community.

core-voice-not-call = Você não está nesta chamada
core-voice-unavailable = Voz indisponível: { $error }
core-voice-end-call-first = Encerre sua chamada primeiro
core-voice-channel = Esse não é um canal de voz
core-voice-channel-key-hasn-arrived = A chave deste canal ainda não chegou
core-voice-connect-channel = Você não pode se conectar a este canal
core-voice-share-video-channel = Você não pode compartilhar vídeo neste canal
core-voice-not-in-that-call = Você não está nessa chamada
core-voice-moderator-muted-call = Um moderador silenciou seu microfone nesta chamada
core-voice-moderator-deafened-call = Um moderador ensurdeceu você nesta chamada
core-voice-video-ready-call-yet = O vídeo ainda não está pronto nesta chamada
core-voice-they-share-video-here = Essa pessoa não pode compartilhar vídeo aqui
core-voice-no-such-channel = Canal inexistente

## Moderation policies a community can start from: names, descriptions, examples and settings.

core-preset-one-message = { $count ->
    [one] { $count } ocorrência
   *[other] { $count } ocorrências
} em uma mensagem
core-preset-window = { $count ->
    [one] { $count } ocorrência
   *[other] { $count } ocorrências
} no intervalo
core-preset-trips = Dispara com { $thresholds }.
core-preset-list-matched-whole-words = { $count ->
    [one] { $count } palavra na lista. Só conta como palavra inteira, a menos que você a coloque entre *.
   *[other] { $count } palavras na lista. Só contam como palavras inteiras, a menos que você as coloque entre *.
}
core-preset-link-domains = Domínios de links
core-preset-blocked-subdomains-included = { $count ->
    [one] { $count } domínio bloqueado
   *[other] { $count } domínios bloqueados
}, incluindo subdomínios.
core-preset-same-message-repeated = Mesma mensagem repetida
core-preset-one-account-posting-same = Uma conta publicando a mesma coisa várias vezes em { $minutes ->
    [one] { $minutes } minuto
   *[other] { $minutes } minutos
}. Maiúsculas, pontuação e números não contam, então mudar isso não adianta.
core-preset-one-account-posting-the-same-thing = Uma conta publicando a mesma coisa várias vezes. Maiúsculas, pontuação e números não contam, então mudar isso não adianta.
core-preset-posting-too-fast = Publicando rápido demais
core-preset-one-account-messages-counted = Mensagens de uma conta contadas em qualquer intervalo de { $seconds ->
    [one] { $seconds } segundo
   *[other] { $seconds } segundos
}, seja qual for o conteúdo.
core-preset-mass-tagging = Marcação em massa
core-preset-how-many-distinct-people = Quantas pessoas DIFERENTES uma mensagem marca. Marcar a mesma pessoa várias vezes conta só uma.
core-preset-many-accounts-one-line = Muitas contas, a mesma mensagem
core-preset-more-separate-accounts-posting = { $count } ou mais contas diferentes publicando a mesma mensagem ao mesmo tempo. É a cara de um raid.
core-preset-join-flood = Enxurrada de entradas
core-preset-more-joins-within-minutes = { $count } ou mais entradas em { $minutes ->
    [one] { $minutes } minuto
   *[other] { $minutes } minutos
}.
core-preset-new-account = Conta nova
core-preset-joined-less-than-hours = Entrou há menos de { $hours ->
    [one] { $hours } hora
   *[other] { $hours } horas
}.
core-preset-barely-posted = Quase não publicou
core-preset-posted-most = Publicou no máximo { $count ->
    [one] { $count } mensagem
   *[other] { $count } mensagens
}.
core-preset-someone-posts-word-from = Alguém publica uma palavra da sua lista.
core-preset-words-catch = Palavras a detectar
core-preset-one-per-line-use = Uma por linha. Use *palavra* para detectar também dentro de palavras maiores.
core-preset-someone-posts-link-domain = Alguém publica um link para um domínio da sua lista.
core-preset-domains-block = Domínios a bloquear
core-preset-one-per-line-matches = Um por linha. Detecta o domínio e seus subdomínios.
core-preset-one-account-posting-same-thing-over-over = Uma conta publicando a mesma coisa várias vezes em meia hora. Maiúsculas, pontuação e números não contam, então mudar isso não adianta.
core-preset-one-message-naming-crowd = Uma mensagem marcando uma multidão. Conta pessoas diferentes, então marcar a mesma pessoa vinte vezes vale uma: chato, mas não é um raid.
core-preset-one-account-posting-faster = Uma conta publicando mais rápido do que qualquer pessoa consegue digitar, seja qual for o conteúdo. Pega o spammer que muda o texto só o suficiente para parecer diferente toda vez.
core-preset-over-how-many-seconds = Em quantos segundos
core-preset-span-counts-within-10 = O intervalo que conta. Com 10, pega uma rajada; com 60, uma enxurrada contínua.
core-preset-separate-accounts-posting-same = Contas diferentes publicando a mesma mensagem ao mesmo tempo. É a cara de um raid.
core-preset-vector-defaults = Regras do Vector
core-preset-raid-detection-running-here = Detecção de raids, já ativa aqui. Abra para ver todas as regras ou salve sua própria versão.
core-preset-swarm-fresh-accounts-posting = Um enxame de contas novas publicando a mesma mensagem
core-preset-built-anti-raid-policy = Uma política antirraid integrada: detecta raids logo no começo e avisa você com uma lista de suspeitos, para agir rápido.
core-preset-what-these-rules-do = O que estas regras fazem
core-preset-every-rule-runs-here = Todas as regras ativas aqui, em ordem.
core-preset-how-much-takes-trip = O que é preciso para uma regra disparar e o quanto dá para confiar no resultado.
core-preset-scam-links = Links de golpe
core-preset-blocks-link-shorteners-redirectors = Bloqueia os encurtadores e redirecionadores onde os golpes se escondem.
core-preset-claim-airdrop-bit-ly = Resgate seu airdrop em bit.ly/…
core-preset-only-catches-shorteners-bundled = Só pega os encurtadores da lista incluída, mais os domínios que você adicionar.
core-preset-also-block-these-domains = Bloquear também estes domínios
core-preset-one-per-line-bundled = Um por linha. A lista de encurtadores incluída sempre vale.
core-preset-never-flag-these-domains = Nunca sinalizar estes domínios
core-preset-own-links-docs-anything = Seus próprios links, documentação, qualquer site em que você confia.
core-preset-no-spam = Sem spam
core-preset-same-message-over-over = A mesma mensagem várias vezes, de uma conta ou de muitas.
core-preset-same-pitch-twelve-times = A mesma propaganda, doze vezes
core-preset-counts-shapes-not-words = Olha o formato, não as palavras: mudar maiúsculas, pontuação ou números não ajuda o spammer.
core-preset-word-filter = Filtro de palavras
core-preset-any-list-words-choose = Qualquer lista de palavras que você escolher, com exceções por canal.
core-preset-spoilers-slurs-scam-phrase = Spoilers, ofensas ou uma frase de golpe
core-preset-whole-words-default-filtering = Só palavras inteiras por padrão: filtrar "arte" não afeta "parte".
core-preset-allowed-these-channels = Permitido nestes canais
core-preset-filter-ignores-these-channels = O filtro ignora completamente estes canais.
core-preset-mass-tagging-name = Marcação em massa
core-preset-one-message-names-crowd = Uma mensagem que marca um monte de gente, não uma pessoa.
core-preset-post-tagging-twelve-people = Uma mensagem marcando doze pessoas de uma vez
core-preset-counts-distinct-people-per = Conta pessoas diferentes por mensagem: marcar uma pessoa vinte vezes vale uma, porque é uma.
core-preset-announcement-channels-where-tagging = Canais de avisos, onde marcar todo mundo é o objetivo.
core-preset-rate-limit = Limite de mensagens
core-preset-too-many-messages-too = Mensagens demais, rápido demais, de uma só conta, seja qual for o conteúdo.
core-preset-twelve-messages-ten-seconds = Doze mensagens em dez segundos
core-preset-counts-messages-not-content = Conta mensagens, não conteúdo: quem digita rápido em um canal movimentado pode fazer a regra disparar, então veja a prévia antes de ativar.
core-preset-start-from-scratch = Começar do zero
core-preset-empty-policy-name-add = Uma política vazia. Dê um nome, adicione as regras que quiser e veja a prévia antes de colocar para funcionar.
core-preset-whatever-community-actually-needs = O que esta comunidade realmente precisa
core-preset-policy-no-rules-catches = Uma política sem regras não pega nada, e a prévia mostra isso.
core-preset-policy-name = Nome da política
core-preset-what-will-see-list = O que você verá na lista.
core-preset-add-many-like-any = Adicione quantas quiser. Basta uma delas disparar.
core-preset-these-channels-ignored-entirely = Estes canais são ignorados completamente.
core-preset-new-policy = Nova política
core-preset-words = Palavras
core-preset-patterns = Padrões
core-preset-rules = Regras
core-preset-expressions = { $count ->
    [one] { $count } expressão
   *[other] { $count } expressões
} comparadas com cada mensagem.
core-preset-hits = { $count ->
    [one] { $count } ocorrência
   *[other] { $count } ocorrências
}
core-preset-then = { $first } e depois { $next }

## Why a moderation policy flagged a member, in its preview.

core-policy-posted-same-message-other = Publicou a mesma mensagem que { $count } { $count ->
    [one] outro membro
   *[other] outros membros
} : “{ $quoted }”
core-policy-joined-burst = Entrou em uma leva de { $count }
core-policy-barely-posted = Quase não publicou
core-policy-repeated-one-message-times = Repetiu uma mensagem { $count ->
    [one] uma vez
   *[other] { $count } vezes
}
core-policy-posted-flagged-link = Publicou { $count ->
    [one] { $count } link sinalizado
   *[other] { $count } links sinalizados
}
core-policy-posted-flagged-link-s = Publicou { $count ->
    [one] { $count } link sinalizado
   *[other] { $count } links sinalizados
}: { $domains }
core-policy-used-time = Usou { $name } { $count ->
    [one] (uma vez)
   *[other] ({ $count } vezes)
}
core-policy-matched-rule = Corresponde à regra { $rule }
core-policy-long-standing-member = Membro antigo
core-policy-sent-messages = Enviou { $count ->
    [one] { $count } mensagem
   *[other] { $count } mensagens
} em { $seconds } s

## Why the raid check suspects a member, or clears one.

core-raid-community-owner = Dono da comunidade
core-raid-holds-role = Tem um cargo
core-raid-posted-same-message-other = Publicou a mesma mensagem que { $count } { $count ->
    [one] outro membro
   *[other] outros membros
}
core-raid-joined-last-24h = Entrou nas últimas 24 h
core-raid-never-posted = Nunca publicou
core-raid-only-message = Apenas { $count ->
    [one] { $count } mensagem
   *[other] { $count } mensagens
}
core-raid-repeats-one-message = Repete uma mensagem
core-raid-long-standing-active-member = Membro antigo e ativo
core-raid-varied-conversation-history = Histórico de conversas variado

## Communities: permissions, roles, channels, invites and moderation.

core-community-svg-supported-community-icons = SVG não é compatível com ícones ou banners de comunidade
core-community-relay-stopped-answering = O relay parou de responder
core-community-still-connecting-wait-moment = { $network } ainda está conectando. Aguarde um instante e tente novamente.
core-community-none-community-relays-reachable = Não dá para acessar nenhum relay desta comunidade por { $network }.
core-community-no-relay-accepted-event = Nenhum relay aceitou o evento
core-community-no-relay-accepted-the-event-within = Nenhum relay aceitou o evento em { $seconds } s
core-community-only-community-staff-hold = Só a equipe tem a chave de escrita desta comunidade; peça a um administrador para dar o cargo a você de novo
core-community-already-invite-link-labeled = Você já tem um link de convite com o rótulo “{ $label }”. Escolha outro rótulo.
core-community-needs-permission = { $action } exige a permissão { $permission }
core-community-category-needs-name = A categoria precisa de um nome
core-community-holds-most-categories = Uma comunidade pode ter no máximo { $max } categorias
core-community-no-room-another-category = Não cabem mais categorias
core-community-no-room-between-those = Não há espaço entre essas categorias
core-community-no-room-between-those-channels = Não há espaço entre esses canais
core-community-category-sets-own-permissions = Esta categoria tem permissões próprias, então para colocar um canal nela é preciso ter Gerenciar cargos
core-community-duplicate-private-channel-read = Você não pode duplicar um canal privado que não consegue ler
core-community-channel-permissions-set-above = Este canal tem permissões acima dos seus cargos, então só alguém acima de você pode duplicá-lo
core-community-channel-made-but-not = O canal foi criado, mas nem tudo foi copiado para ele: { $error }
core-community-no-room-order-these = Não há espaço para ordenar estes itens
core-community-making-channel-private-needs = Para tornar um canal privado, a comunidade precisa usar os novos cargos
core-community-only-edit-private-channel = Você só pode editar um canal privado que consegue ler
core-community-turn-view-channel-back = Reative “Ver canal” para todos antes de tornar este canal público
core-community-channel-public-every-member = O canal é público: todos os membros já o leem
core-community-channel-is-public-every-member-already = O canal é público: todos os membros já o leem
core-community-not-authorized-manage-channel = Você não tem permissão para gerenciar o acesso a este canal
core-community-channel-no-permission-less = Este canal não tem nenhum cargo que só dê acesso
core-community-channel-public-there-no = O canal é público: não há acesso para remover
core-community-owner-supreme-cannot-removed = O dono não pode ser removido
core-community-channel-access-role-not = O cargo de acesso deste canal ainda não chegou; tente de novo quando os relays o enviarem
core-community-we-hold-no-key = Não temos a chave deste canal, então não dá para trocá-la
core-community-roster-read-whole-no = Não foi possível ler a lista completa de membros, então nenhum canal teve a chave trocada ainda
core-community-the-roster-couldn-t-be-read = Não foi possível ler a lista completa de membros, então nenhum canal teve a chave trocada ainda; vamos tentar de novo na próxima sincronização
core-community-too-many-invite-links = Há links de convite demais para sincronizar: revogue alguns ou espere que expirem
core-community-private-channel-key-not = A chave deste canal privado ainda não chegou
core-community-copy-invite-list-read = Não foi possível ler uma cópia da sua lista de convites, então ela não será sobrescrita: { $error }
core-community-channel-pins-sealed-under = As mensagens fixadas deste canal estão criptografadas com uma chave que você não tem; fixar uma apagaria as outras
core-community-channel-already-holds-pins = Este canal já tem { $max } mensagens fixadas; desafixe uma primeiro
core-dm-already-holds-pins = Esta conversa já tem { $max } mensagens fixadas. Desafixe uma primeiro.
core-community-message-not-found-device = Mensagem não encontrada no histórico deste dispositivo
core-community-message-wrap-no-longer = Os relays desta comunidade não guardam mais o original desta mensagem
core-community-message-from-key-epoch = Essa mensagem usa uma chave antiga que este dispositivo não tem mais
core-community-message-seal-form-cannot = Não dá para fixar mensagens deste tipo
core-community-message-proof-did-not = Não foi possível verificar a autenticidade desta mensagem
core-community-message-from-root-epoch = Essa mensagem usa uma chave antiga da comunidade que este dispositivo não tem mais
core-community-no-invite-list-found = Nenhum convite encontrado para revogar
core-community-control-plane-read-whole = Não foi possível ler toda a configuração da comunidade
core-community-invite-expired = Este convite expirou
core-community-invite-link-been-revoked = Este link de convite foi revogado
core-community-invite-bundle-not-found = Convite não encontrado nos relays
core-community-timed-out-here-until = Você está de castigo aqui até: { $time }
core-community-not-authorized-kick-member = Você não tem permissão para expulsar este membro
core-community-only-time-out-members = Você só pode aplicar castigo a membros abaixo de você, com a permissão Castigar membros
core-community-nickname-hold-line-breaks = Um apelido não pode ter quebras de linha nem caracteres de controle
core-community-nickname-most-characters = Um apelido pode ter no máximo { $max } caracteres
core-community-change-nickname-here = Você não pode alterar seu apelido aqui
core-community-only-change-nicknames-members = Você só pode alterar o apelido de membros abaixo de você, com a permissão Gerenciar apelidos
core-community-do-not-outrank-member = Você não está acima deste membro
core-community-rescuing-stranded-members-requires = Para resgatar membros que ficaram para trás é preciso poder trocar chaves (dono ou permissão Banir membros)
core-community-rescue-requires-split-community = Esta comunidade não precisa de resgate (falta a chave de controle)
core-community-dissolved-accepts-no-new = Esta comunidade foi dissolvida e não aceita mais ações de moderação
core-community-hide-message-channel = Você não pode ocultar essa mensagem neste canal
core-community-hide-system-channel = Você não pode ocultar mensagens do sistema neste canal
core-community-only-owner-dissolve-community = Só o dono pode dissolver uma comunidade
core-community-been-dissolved-cannot-founded = Esta comunidade foi dissolvida; as chaves não podem mais ser trocadas
core-community-founding-requires-ban-permission = Para trocar as chaves da comunidade, você precisa da permissão Banir membros e de estar acima de todos os membros removidos
core-community-control-plane-too-deep = Não dá para ler toda a configuração da comunidade agora; a troca de chaves parou para não deixar ninguém de fora.
core-community-do-member = Você não pode fazer isso com este membro
core-community-move-them-voice-channel = Mover para um canal de voz
core-community-banned-from-community = Você foi banido desta comunidade
core-community-fragment-would-not-open = Não foi possível abrir um fragmento, que pode ser a cópia mais recente: nada será gravado
core-community-no-relay-we-write = Nenhum dos relays em que escrevemos respondeu
core-community-hold-fragments-refusing-rewrite = Só temos { $count } de { $total } fragmentos; nada será regravado até termos todos
core-community-tombstone-published-but-relays = O aviso de dissolução foi publicado, mas não aparece nos relays
core-community-admin-rights-synced-device = Seus direitos de administrador ainda não foram sincronizados neste dispositivo: reabra a comunidade e tente novamente
core-community-founded-mid-action-epoch = As chaves da comunidade foram trocadas no meio da ação (época { $old } -> { $new }); tente novamente
core-community-hold-community-staff-write = Você não tem a chave de escrita da equipe desta comunidade, então ainda não pode colocar ninguém na equipe
core-community-held-staff-write-key = A chave de escrita da equipe guardada aqui está corrompida; sincronize de novo antes de promover alguém
core-community-only-community-owner-grant = Só o dono da comunidade pode dar @admin
core-community-only-community-owner-revoke = Só o dono da comunidade pode tirar @admin
core-community-managing-roles-needs-manage = Para gerenciar cargos é preciso ter a permissão Gerenciar cargos
core-community-role-current-state-could = Não foi possível obter o estado atual deste cargo; tente de novo quando os relays responderem
core-community-holds-most-roles = Uma comunidade pode ter no máximo { $max } cargos
core-community-there-no-room-beneath = Não há espaço abaixo do seu cargo para um novo; reordene os cargos primeiro
core-community-give-role-permissions-hold = Você não pode dar a um cargo permissões que você não tem
core-community-only-edit-roles-beneath = Você só pode editar cargos abaixo do seu
core-community-role-channel-changed-once = O canal de um cargo não pode ser alterado depois de criado
core-community-move-permissions-hold = Você não pode mover "{ $role }": ele tem permissões que você não tem
core-community-still-uses-legacy-roster = Esta comunidade ainda usa o sistema de cargos antigo
core-community-roles-read-try-again = Não foi possível ler os cargos da comunidade; tente novamente
core-community-no-room-left-bottom = Não há mais espaço no fim; reordene os cargos primeiro
core-community-only-move-roles-beneath = Você só pode mover cargos abaixo do seu, para um lugar abaixo do seu
core-community-no-room-between-those-roles-move = Não há espaço entre esses cargos; mova primeiro um dos cargos ao lado
core-community-moving-there-would-take = Se você mover "{ $role }" para lá, membros a quem você não pode dar esse cargo o perderiam
core-community-only-delete-roles-beneath = Você só pode excluir cargos abaixo do seu
core-community-give-everyone-permissions-hold = Você não pode dar a todos permissões que você não tem
core-community-only-channel-permissions-set = Só permissões de canal podem ser definidas por canal
core-community-no-such-channel-category = Canal ou categoria inexistente
core-community-owner-holds-every-permission = O dono tem todas as permissões em todo lugar
core-community-only-set-permissions-hold = Você só pode definir permissões que você tem, para cargos e membros abaixo de você
core-community-syncing-swaps-permissions-set = A sincronização mudaria permissões que você não pode definir; peça a alguém que possa
core-community-change-who-see-private = Você não pode mudar quem vê este canal privado porque também não tem acesso a ele.
core-community-device-hold-channel-key = Este dispositivo não tem a chave desse canal
core-community-active-signer-account = O assinador ativo é de outra conta
core-community-roster-read-whole-no-key-delivered = Não foi possível ler a lista completa de membros; nenhuma chave foi entregue
core-community-only-owner-moves-community = Só o dono pode passar a comunidade para os novos cargos
core-community-already-uses-new-roles = Esta comunidade já usa os novos cargos
core-community-moves-new-roles-most = Para passar para os novos cargos, a comunidade pode ter no máximo { $max } canais
core-community-too-many-roles-carry = Cargos demais para migrar
core-community-the-control-plane-couldn-t-be = Não foi possível ler toda a configuração da comunidade; nada foi alterado
core-community-member-holds-permissions-their = Este membro tem permissões que você não tem, então não dá para manter as decisões dele; peça a alguém que as tenha
core-community-member-decided-more-than = Este membro decidiu mais do que um registro consegue guardar; nada foi alterado
core-community-member-earlier-record-being = Os relays não devolvem o registro anterior deste membro; nada foi alterado, tente de novo daqui a pouco
core-community-only-owner-sets-owner = Só o dono define os cargos do dono
core-community-owner-holds-roles-only = O dono só pode ter cargos se a comunidade usar os novos cargos
core-community-only-change-roles-members = Você só pode alterar os cargos de membros abaixo de você
core-community-grant-beneath-own-role = Você não pode dar "{ $role }": esse cargo não está abaixo do seu
core-community-remove-beneath-own-role = Você não pode remover "{ $role }": esse cargo não está abaixo do seu
core-community-member-holds-most-roles = Um membro pode ter no máximo { $max } cargos
core-community-give-opens-access-someone = Você não pode dar { $what }: isso abriria { $channels }, e você não tem acesso. Peça a alguém com acesso ou consiga o acesso primeiro.
core-community-member-current-grant-could = Não foi possível obter os cargos atuais deste membro; tente de novo quando os relays responderem
core-community-editing-banlist-needs-ban = Para editar a lista de banidos é preciso ter a permissão Banir membros
core-community-you-do-not-outrank-a-member = Você não está acima de um dos membros que quer banir
core-community-private-channel-details-sealed = Os dados deste canal privado estão criptografados com uma chave que este dispositivo não tem
core-community-history-read-full-try = O histórico desta comunidade não pôde ser lido por completo; tente novamente em instantes

## Moving a community to new relays, step by step.

core-move-relay-address = { $address } não é um endereço de relay
core-move-community-needs-least-one = Uma comunidade precisa de pelo menos um relay
core-move-community-lists-most-relays = Uma comunidade pode ter no máximo { $max } relays
core-move-answer = { $relay } não respondeu
core-move-account-changed-during-move = A conta foi trocada durante a mudança
core-move-accept-which-concord-community = { $relay } não aceita { $what }, indispensável em uma comunidade Concord, então nada foi alterado. Resposta: { $error }
core-move-rate-limiting-check-relay = Ele estava limitando as requisições da verificação, e um relay que perde o que aceita quando está sobrecarregado perderia mensagens desta comunidade nas horas de mais movimento.
core-move-said-saved-test-but = { $relay } disse que salvou um teste ({ $what }), mas não o devolve, então nada foi alterado.{ $load }
core-move-only-reached-over-device = Só dá para acessar { $relay } por { $kind }, e este dispositivo não está usando { $kind } agora, então não foi possível verificar e nada foi alterado.
core-move-checking = Verificando { $relay }
core-move-checking-relays = Verificando { $count ->
    [one] { $count } relay
   *[other] { $count } relays
}
core-move-copying-message-history-far = Copiando o histórico de mensagens ({ $count } até agora)
core-move-refused-some-message-history = { $relay } recusou parte do histórico de mensagens ({ $error })
core-move-catching-up-anything-posted = Atualizando o que foi publicado nesse meio-tempo
core-move-channel-histories-read-whole = Não foi possível ler por inteiro { $count ->
    [one] { $count } histórico de canal
   *[other] { $count } históricos de canais
} nos relays antigos, então algumas mensagens antigas podem faltar nos novos
core-move-reading-community-from-relays = Lendo a comunidade a partir dos relays
core-move-none-relays-could-read = Nenhum dos relays pôde ser lido
core-move-read-end = { $relay } não pôde ser lido até o fim
core-move-read-whole = Não pôde ser lido por inteiro
core-move-community-rules-read-full = As regras desta comunidade não puderam ser lidas por completo ({ $error }), então nada foi alterado.
core-move-parts-community-history-read = Não foi possível ler por inteiro { $count ->
    [one] { $count } parte
   *[other] { $count } partes
} do histórico da comunidade nos relays antigos
core-move-copying-community-structure = Copiando a estrutura da comunidade
core-move-accept-all-community-events = { $relay } não aceitou todos os eventos da comunidade, então nada foi alterado. Resposta: { $error }
core-move-confirming-holds = Confirmando que { $relay } tem tudo
core-move-accepted-community-events-but = { $relay } aceitou os eventos da comunidade, mas não os devolve todos, então nada foi alterado.
core-move-announcing-move = Anunciando a mudança
core-move-community-no-longer-held = Você não tem mais esta comunidade neste dispositivo
core-move-community-relays-changed-while = Os relays da comunidade mudaram durante a mudança, então nada foi anunciado; tente novamente
core-move-none-current-relays-took = Nenhum dos relays atuais aceitou o anúncio, então os membros não ficariam sabendo da mudança; nada foi alterado ({ $error })
core-move-take-announcement = { $relay } não aceitou o anúncio ({ $error })
core-move-updating-community-list = Atualizando sua lista de comunidades

## Posting in a community channel.

core-channel-join-calls-channel = Você não pode entrar em chamadas neste canal
core-channel-only-channel-writers-post = Só pode publicar aqui quem tem permissão para escrever neste canal

## Unlocking and encrypting your data.

core-crypto-account-changed-before-write = A conta foi trocada antes de salvar isto; a chave dela não está mais desbloqueada
core-crypto-decryption-failed-wrong-key = Falha na descriptografia (chave errada ou dados corrompidos)
core-crypto-account-key-derivation-from = A chave desta conta foi criada por um Vector mais novo; atualize para desbloqueá-la
core-crypto-account-key-derivation-record = Os dados de desbloqueio desta conta estão corrompidos
core-crypto-account-encryption-changed-while = A criptografia desta conta mudou durante o desbloqueio; digite seu PIN novamente
core-crypto-incorrect-password = Senha incorreta
core-crypto-encryption-failed = Falha na criptografia: { $error }
core-crypto-file-too-large-encrypt = Arquivo grande demais para criptografar como um único anexo (mais de 64 GiB)
core-crypto-refusing-download-name-outside = Um nome de arquivo que apontava para fora da pasta de downloads foi recusado
core-crypto-file-changed-while-being = O arquivo mudou durante o envio. Anexe-o novamente para enviá-lo.

## Deleting messages.

core-delete-account-changed-before-deletion = A conta mudou antes de a exclusão ser assinada

## Emoji packs.

core-emoji-pack-not-found-any = Pacote não encontrado em nenhum relay
core-emoji-equip-most-packs-remove = Você pode ter ativos no máximo { $max } pacotes. Remova um para adicionar outro.
core-emoji-pack-hold-most-emojis = Um pacote pode ter no máximo { $max } emojis.
core-emoji-cannot-delete-pack-own = Não é possível excluir um pacote que não é seu
core-emoji-account-swapped-during-reorder = A conta foi trocada durante a reordenação: cancelado

## Sending messages and files.

core-send-too-large-send-once = Grande demais para enviar: { $size } depois de criptografado; os relays aceitam no máximo 64 KB
core-send-read-file = Não foi possível ler o arquivo: { $error }
core-send-upload-failed = Falha no envio
core-send-upload-failed-error = Falha no envio: { $error }
core-send-no-relay-accepted-message = Nenhum relay aceitou a mensagem.
core-send-failed-send-dm-after = Não foi possível enviar a DM após { $max } tentativas (nenhum relay aceitou)
core-send-invalid-npub = npub inválida: { $error }

## I2P: the router, its SAM bridge and outproxies.

core-i2p-service-port-i2p-sam = O serviço na porta { $port } não é uma ponte SAM do I2P.
core-i2p-sam-port = SAM { $version } na porta { $port }
core-i2p-not-answering = Sem resposta
core-i2p-building = Construindo… { $seconds } s
core-i2p-off-i2p-only = Desligado (Somente I2P)
core-i2p-no-outproxy-answering = Nenhum outproxy respondendo
core-i2p-through = Por { $name }
core-i2p-not-used-yet = Ainda não usado
core-i2p-reach-i2p-router-127 = Seu roteador I2P não foi encontrado em 127.0.0.1:{ $port }.
core-i2p-router-open-session = Seu roteador não conseguiu abrir uma sessão: { $error }
core-i2p-lost-i2p-session-reconnecting = Sessão I2P perdida. Reconectando.
core-i2p-refused-port = Porta { $port } recusada ({ $code })
core-i2p-busy = Ocupado ({ $code })
core-i2p-router-closed-session = O roteador encerrou a sessão
core-i2p-router-closed-connection = O roteador encerrou a conexão
core-i2p-no-router-answered-port = Nenhum roteador respondeu na porta { $port }
core-i2p-found-router-sam = Roteador encontrado. SAM { $version }.
core-i2p-no-router-answered-on-this-port = Nenhum roteador respondeu nesta porta.
core-i2p-port-sam-bridge = Esta porta não é uma ponte SAM.
core-i2p-router-asks-sam-username = Seu roteador pede um usuário e uma senha SAM.
core-i2p-router-turned-down-sam = Seu roteador recusou o usuário ou a senha SAM.
core-i2p-router-sam-too-old = O SAM do seu roteador é antigo demais. O Vector precisa da versão 3.2 ou mais nova.
core-i2p-router-speaks-sam-vector = Seu roteador usa SAM { $version }. O Vector precisa da versão 3.2 ou mais nova.
core-i2p-looking = Procurando…
core-i2p-tunnels = Túneis
core-i2p-ready = Pronto
core-i2p-waiting = Aguardando…

## Preparing an image to send.

core-image-svg-images-supported-use = Imagens SVG não são compatíveis; use PNG, JPEG, GIF ou WebP
core-image-not-image-vector-read = Não é uma imagem que o Vector consiga ler (PNG, JPEG, GIF ou WebP)
core-image-read-strip-metadata = Não foi possível ler este { $format } para remover seus metadados
core-image-x-too-many-pixels = Esta imagem tem { $width }x{ $height }: pixels demais para recodificar
core-image-brought-under-kb = Esta imagem não pode ficar abaixo de { $size } KB
core-image-gif-declares-x-canvas = Este GIF tem { $width }x{ $height }; o máximo é 4096x4096

## Finding where to deliver a direct message.

core-inbox-i2p-only-their-inbox = O Somente I2P está ativado, então os relays de caixa de entrada da pessoa estão desativados.
core-inbox-their-inbox-relays-only = Os relays de caixa de entrada da pessoa só são acessíveis por { $network }.
core-inbox-none-their-inbox-relays = Nenhum dos relays de caixa de entrada da pessoa está acessível nesta rede.
core-inbox-i2p-only-vector-find = O Somente I2P está ativado, então o Vector não consegue encontrar os relays de caixa de entrada da pessoa.
core-inbox-vector-find-their-inbox = O Vector não consegue encontrar os relays de caixa de entrada da pessoa nesta rede.

## Communities, files and messages.

core-app-dms-no-per-message = DMs não podem expirar individualmente
core-app-only-own-author-withdraw = Só quem reagiu pode tirar a reação
core-app-empty-image-file = Arquivo de imagem vazio
core-app-no-blossom-servers-configured = Nenhum servidor Blossom configurado
core-app-not-vector-invite-link = Não é um link de convite do Vector
core-app-community-been-dissolved-invite = Esta comunidade foi dissolvida e o convite foi removido
core-app-npub-hex-pubkey = { $bot } não é uma npub nem uma chave pública em hex
core-app-empty-file = Arquivo vazio
core-app-community-been-dissolved = Esta comunidade foi dissolvida
core-app-reacted-message-not-found = Mensagem à qual você reagiu não encontrada
core-app-message-not-found-already = Mensagem não encontrada (já foi excluída?)
core-app-no-such-channel-community = Canal inexistente nesta comunidade
core-app-private-channel-no-key = Este canal privado ainda não tem chave (aguardando a nova)
core-app-moderation-tools-require-concord = As ferramentas de moderação exigem uma comunidade Concord v2
core-app-policies-require-concord-v2 = As políticas exigem uma comunidade Concord v2
core-app-policy-exceeds-maximum-document = A política é grande demais
core-app-none-relays-answered = Nenhum dos seus relays respondeu
core-app-founding-requires-concord-v2 = Para trocar as chaves é preciso uma comunidade Concord v2
core-app-kicking-requires-concord-v2 = Para expulsar é preciso uma comunidade Concord v2
core-app-pins-only-available-concord = Mensagens fixadas só estão disponíveis em comunidades Concord v2
core-app-message-not-pinned = Essa mensagem não está fixada
core-app-pin-carries-no-attachment = Esta mensagem fixada não tem anexo
core-app-roles-need-concord-v2 = Cargos exigem uma comunidade Concord v2
core-app-new-roles-channel-access = Com os novos cargos, o acesso é definido no próprio canal
core-app-needs-concord-v2-community = Isto exige uma comunidade Concord v2
core-app-rescuing-requires-concord-v2 = Para resgatar membros é preciso uma comunidade Concord v2
core-app-community-image-url-refused = URL da imagem da comunidade recusada: { $error }
core-app-community-image-too-large = Imagem da comunidade grande demais
core-app-community-image-failed-integrity = A imagem da comunidade está corrompida ou foi alterada
core-app-relay-address = { $relay } não é um endereço de relay
core-app-voice-relay-https-address = { $relay }: um relay de voz é um endereço https://
core-app-most-voice-relays = No máximo { $max } relays de voz
core-app-join-leave-messages-go = As mensagens de entrada e saída vão para um canal de chat
core-app-new-members-start-public = Novos membros começam em um canal de texto ou de fórum público
core-app-send-uncompressed-share = { $error }; envie sem compressão para compartilhar como está
core-app-invalid-nsec = nsec inválida: { $error }

## Files kept on this device.

core-media-file-changed-while-being = O arquivo mudou enquanto era movido para cá
core-media-keep-file = Não foi possível guardar o arquivo: { $error }

## Web addresses Vector refuses to visit.

core-net-only-http-urls-allowed = Só URLs HTTP(S) são permitidas
core-net-private-internal-ip-addresses = Endereços IP privados/internos não são permitidos
core-net-local-hostnames-not-allowed = Nomes de host locais não são permitidos
core-net-vector-open-local-proxy = O Vector não conseguiu abrir seu proxy local.
core-net-network-changed = A rede mudou.

## Previews of Nostr posts in a message.

core-embed-not-post-article-video = Não é uma referência a post, artigo ou vídeo
core-embed-not-found-any-relay = Não encontrado em nenhum relay
core-embed-repost-say-what-reposted = Este repost não diz o que foi repostado
core-embed-reposted-post-wasn-found = O post repostado não foi encontrado
core-embed-unsupported-nostr-event-kind = Evento Nostr não compatível (tipo { $kind })

## Notifications when a message preview is hidden.

core-notify-sent-message = Enviou uma mensagem
core-notify-sent-you-a-message = Enviou uma mensagem para você
core-notify-new-message = Nova mensagem
core-notify-received-message = Você recebeu uma mensagem

## Pinned chats.

core-pins-pin-up-chats-unpin = Você pode fixar até { $max } conversas; desafixe uma primeiro
core-pins-chat-not-pinned = Essa conversa não está fixada

## Your profile.

core-profile-relays-one-vector-read = O Vector não consegue ler o perfil que você tem nos relays, então ele ficou como estava
core-profile-find-profile-relays = Não foi possível encontrar seu perfil nos seus relays
core-profile-read-profile-from-relays = Não foi possível ler seu perfil nos seus relays

## The community rail and its folders.

core-rail-arranged-newer-version-vector = Esta barra foi organizada por uma versão mais nova do Vector
core-rail-holds-most-folders = Uma barra tem no máximo { $max } pastas
core-rail-no-such-folder = Pasta inexistente
core-rail-no-such-row = Linha inexistente
core-rail-no-such-community = Comunidade inexistente

## Downloading files.

core-download-file-exceeds-maximum-download = O arquivo excede o tamanho máximo de download
core-download-cancelled = Download cancelado
core-download-failed-prepare-download = Falha ao preparar o download
core-download-failed-save-download = Falha ao salvar o download

## Disappearing messages.

core-expiry-message-already-expired = Essa mensagem já expirou

## Remote signers.

core-signer-network-changed-try-again = A rede mudou. Tente novamente.
core-signer-connected-yet = Seu assinador ainda não está conectado.
core-signer-invalid-bunker-url = URL de bunker inválida: { $error }

## Start menu pins.

core-start-pinned = Isso não pode ser fixado
core-start-pins-were-arranged-newer = Seus itens fixados foram organizados por um Vector mais novo; atualize para alterá-los
core-start-holds-up-pins = O início aceita até { $max } itens fixados

## Settings synced between your devices.

core-sync-archive-full-chats = O arquivo está cheio ({ $max } conversas)
core-sync-still-syncing-settings-try = Ainda sincronizando suas configurações, tente novamente em instantes
core-sync-list-full-would-no = Esta lista está cheia

## Tor: connecting, bridges and onion services.

core-tor-exit-timed-out-reaching = O nó de saída do Tor demorou demais para acessar este servidor.
core-tor-timed-out-building-path = O Tor demorou demais para criar um circuito. Tente novamente.
core-tor-server-refused-connection-from = Este servidor recusou a conexão vinda do Tor.
core-tor-no-tor-exit-allows = Nenhum nó de saída do Tor permite esta porta.
core-tor-exit-find-server = O nó de saída do Tor não encontrou este servidor.
core-tor-exit-reach-server = O nó de saída do Tor não conseguiu acessar este servidor.
core-tor-server-closed-connection = Este servidor encerrou a conexão.
core-tor-relays-busy-try-again = Os relays do Tor estão ocupados. Tente novamente.
core-tor-onion-service-found = Este serviço onion não foi encontrado.
core-tor-onion-service-online-right = Este serviço onion não está online agora.
core-tor-reach-onion-service = Não foi possível acessar este serviço onion.
core-tor-onion-service-answered-incorrectly = Este serviço onion respondeu de forma incorreta.
core-tor-onion-service-needs-key = Este serviço onion precisa de uma chave que o Vector não tem.
core-tor-onion-address-valid = Esse endereço onion não é válido.
core-tor-reach-server = O Tor não conseguiu acessar este servidor.
core-tor-needs-data-directories = O Tor precisa dos seus diretórios de dados.
core-tor-timed-out-after = O Tor não respondeu em { $seconds } s.
core-tor-closed-connection = O Tor encerrou a conexão.
core-tor-program-port-tor = O programa nesta porta não é o Tor.
core-tor-refused-vector-connection = O Tor recusou a conexão do Vector.
core-tor-answered-incorrectly = O Tor respondeu de forma incorreta.
core-tor-exit-policy-refused-connection = A política de saída do Tor recusou esta conexão.
core-tor-exit-reach-server-network = O nó de saída do Tor não conseguiu acessar a rede deste servidor.
core-tor-onion-service-descriptor-invalid = O descritor deste serviço onion é inválido.
core-tor-waiting-tor-port-open = Aguardando o Tor na porta { $port }. Abra o Tor Browser ou inicie o tor.
core-tor-waiting-tor-open-tor = Aguardando o Tor. Abra o Tor Browser ou inicie o tor.
core-tor-vector-built-without-tor = O Vector foi compilado sem o recurso `tor`.
core-tor-install-via-brew-install = Instale com `brew install obfs4proxy`.
core-tor-install-via-apt-install = Instale com `apt install obfs4proxy` (ou o gerenciador de pacotes da sua distro).
core-tor-download-obfs4proxy-exe-from = Baixe `obfs4proxy.exe` em torproject.org e adicione ao PATH.
core-tor-obfs4-supported-android-yet = O Obfs4 ainda não é compatível com o Android.
core-tor-install-obfs4proxy-platform-add = Instale o `obfs4proxy` para a sua plataforma e adicione ao PATH.
core-tor-obfs4-bridges-configured-but = Pontes Obfs4 configuradas, mas o `obfs4proxy` (ou `lyrebird`) não foi encontrado. { $hint }
core-tor-not-running = O Tor não está rodando

## Moving your account to another device.

core-transfer-code-look-right-number = Esse código não parece certo. É um número e três palavras, como 7-orbit-lemon-stage.
core-transfer-one-code-words-check = "{ $word }" não é uma das palavras do código. Confira a grafia.
core-transfer-account-no-key-device = Esta conta não tem neste dispositivo nenhuma chave para transferir
core-transfer-newer-transfer-replaced-one = Uma transferência mais nova substituiu esta
core-transfer-no-transfer-running = Nenhuma transferência em andamento
core-transfer-codes-match-check-code = Os códigos não coincidiram. Confira o código e tente novamente.
core-transfer-another-device-tried-use = Outro dispositivo tentou usar este código, então a transferência foi interrompida. Comece de novo com um código novo.
core-transfer-both-devices-signed-new = Os dois dispositivos estão conectados. No dispositivo novo, escolha Entrar com outro dispositivo na tela de login.
core-transfer-neither-device-signed-signed = Nenhum dos dispositivos está conectado. No dispositivo em que você já está conectado, abra as Configurações e escolha Entrar em outro dispositivo.
core-transfer-other-device-running-different = O outro dispositivo está com uma versão diferente do Vector. Atualize os dois e tente novamente.
core-transfer-declined-other-device = A transferência foi recusada no seu outro dispositivo.
core-transfer-account-arrive-intact-nothing = A conta não chegou completa, então nada foi salvo. Tente novamente.
core-transfer-number-entered-wrong-too = O número foi digitado errado muitas vezes. Comece de novo.
core-transfer-something-went-wrong-between = Algo deu errado entre os dispositivos. Tente novamente.
core-transfer-both-devices-same-side = Os dois dispositivos estão fazendo a mesma coisa. Um deve estar conectado e o outro ser o novo.
core-transfer-the-number-was-entered-wrong-too = O número foi digitado errado muitas vezes no seu outro dispositivo. Comece de novo.
core-transfer-other-device-stopped-waiting = Seu outro dispositivo parou de esperar. Comece de novo.
core-transfer-cancelled-other-device = A transferência foi cancelada no seu outro dispositivo.
core-transfer-lost-connection-relays-check = A conexão com os relays foi perdida. Verifique sua conexão e se o relógio do dispositivo está certo.
core-transfer-nothing-happened-while-transfer = Nada aconteceu por um tempo, então a transferência foi interrompida. Comece de novo quando quiser.
core-transfer-code-expired-start-again = O código expirou. Comece de novo para obter outro.
core-transfer-reach-relays-check-connection = Não foi possível acessar os relays. Verifique sua conexão e tente novamente.

## How Vector connects: networks, addresses and their status.

core-network-valid-server-address = Esse não é um endereço de servidor válido.
core-network-enter-b32-i2p-address = Digite um endereço .b32.i2p.
core-network-enter-onion-address = Digite um endereço .onion.
core-network-addresses-supported-yet = Endereços { $kind } ainda não são compatíveis.
core-network-already-running = Já há uma rede em execução.
core-network-add-up-8-outproxies = Você pode adicionar até 8 outproxies.
core-network-enter-name-up-32 = Digite um nome de até 32 caracteres.
core-network-enter-b32-i2p-i2p = Digite um endereço .b32.i2p ou .i2p.
core-network-outproxy-already-list = Este outproxy já está na lista.
core-network-keep-one-outproxy-turn = Mantenha um outproxy ativo ou ative Somente I2P.
core-network-save-applies-until-vector = Não foi possível salvar. Vale até o Vector reiniciar.
core-network-vector-still-connecting = O Vector ainda está conectando.
core-network-still-connecting = { $network } ainda está conectando.
core-network-cant-reach-tor = Não foi possível acessar o Tor em 127.0.0.1:{ $port }.
core-network-i2p-name-router-address = Este nome I2P não está na agenda de endereços do seu roteador. Use o endereço .b32.i2p dele.
core-network-i2p-address-online-right = Este endereço I2P não está online agora.
core-network-outproxy-reach-server = O outproxy { $name } não conseguiu acessar este servidor.
core-network-no-outproxy-here-allows = Nenhum outproxy aqui permite a porta { $port }.
core-network-timed-out = Tempo esgotado.
core-network-use-wss-ws-i2p = Use wss://, ou ws:// para um endereço .i2p ou .onion.
core-network-relay-url-must-include = Falta o nome do servidor na URL do relay
core-network-server-only-reachable-over = Este servidor só é acessível por { $network }.
core-network-vector-reach-addresses-yet = O Vector ainda não consegue acessar endereços { $network }.
core-network-i2p-only-server-off = O Somente I2P está ativado, então este servidor está desativado.
core-network-i2p-reach-bare-ip = O I2P não consegue acessar um endereço IP.
core-network-local-addresses-reachable-over = Endereços locais não são acessíveis pelo I2P.
core-network-blocked = Bloqueado: { $detail }
core-network-inside = Dentro do { $network }
core-network-through-onion-address = Por meio do seu endereço onion
core-network-through-i2p-address = Por meio do seu endereço I2P
core-network-through-tor = Pelo Tor
core-network-through-outproxy = Pelo outproxy { $name }
core-network-through-an-outproxy = Por um outproxy
core-network-build-include = Esta versão não inclui { $network }.
core-network-look-up-i2p-only = Não é possível consultar com Somente I2P ativado.
core-network-relay-no-onion-address = Este relay não informa nenhum endereço onion.
core-network-relay-no-i2p-address = Este relay não informa nenhum endereço I2P.
core-network-relay-onion-address = Este relay informa um endereço onion.
core-network-relay-i2p-address = Este relay informa um endereço I2P.
core-network-checked-serves = Verificado. Leva a { $host }.
core-network-address-serve-vector-use = Este endereço não leva a { $host }. O Vector não vai usá-lo.
core-network-connect-check-address = Conecte-se ao { $network } para verificar este endereço.
core-network-server-no-onion-address = Este servidor ainda não tem endereço onion.
core-network-server-no-i2p-address = Este servidor ainda não tem endereço I2P.
core-network-cancelled = Cancelado.

## Chat wallpapers.

core-wallpaper-image-too-large-mb = A imagem é grande demais ({ $size } MB). O limite para papéis de parede é { $max } MB.
core-wallpaper-wallpapers-must-image-files = Papéis de parede devem ser arquivos de imagem.
core-wallpaper-svg-too-complex-use = Esse SVG é complexo demais para usar como papel de parede.
core-wallpaper-no-wallpaper-preview-publish = Nenhuma prévia de papel de parede para publicar. Escolha uma imagem primeiro.
core-wallpaper-upload-failed = Falha no upload do papel de parede: { $error }
core-wallpaper-send-wallpaper-check-relays = Não foi possível enviar o papel de parede. Verifique se os relays que você e seu contato têm em comum estão acessíveis e tente novamente. ({ $error })
core-wallpaper-download-failed = Falha no download do papel de parede: { $error }
core-wallpaper-remove-wallpaper-check-relays = Não foi possível remover o papel de parede. Verifique se os relays que você e seu contato têm em comum estão acessíveis e tente novamente. ({ $error })

## What a Mini App may ask for.

core-permission-read-clipboard = Ler a área de transferência
core-permission-write-clipboard = Escrever na área de transferência
core-permission-autoplay-media = Reprodução automática de mídia
core-permission-screen-capture = Captura de tela
core-permission-midi-devices = Dispositivos MIDI
core-permission-keep-screen = Manter a tela ligada
core-permission-speaker-selection = Seleção de alto-falante
core-permission-light-sensor = Sensor de luz
core-permission-access-microphone-voice-chat = Acessar seu microfone para chat de voz ou gravação
core-permission-access-camera-video-calls = Acessar sua câmera para chamadas de vídeo ou fotos
core-permission-access-device-location = Acessar a localização do seu dispositivo
core-permission-read-text-from-clipboard = Ler texto da sua área de transferência
core-permission-copy-text-clipboard = Copiar texto para a sua área de transferência
core-permission-enter-fullscreen-mode = Entrar no modo de tela cheia
core-permission-automatically-play-audio-video = Reproduzir áudio e vídeo automaticamente
core-permission-capture-screen-window = Capturar sua tela ou janela
core-permission-connect-midi-instruments-controllers = Conectar a instrumentos e controladores MIDI
core-permission-play-video-floating-window = Reproduzir vídeo em uma janela flutuante
core-permission-prevent-screen-from-sleeping = Impedir que sua tela entre em repouso
core-permission-choose-which-speaker-use = Escolher qual alto-falante usar para o áudio
core-permission-detect-device-acceleration-movement = Detectar aceleração e movimento do dispositivo
core-permission-detect-device-rotation-orientation = Detectar rotação e orientação do dispositivo
core-permission-access-compass-magnetic-field = Acessar dados da bússola e do campo magnético
core-permission-detect-ambient-light-levels = Detectar os níveis de luz do ambiente
core-permission-connect-bluetooth-devices = Conectar a dispositivos Bluetooth
core-permission-camera = Câmera
core-permission-location = Localização
core-permission-fullscreen = Tela cheia
core-permission-accelerometer = Acelerômetro
core-permission-gyroscope = Giroscópio
core-permission-magnetometer = Magnetômetro
core-permission-bluetooth = Bluetooth

## Mini Apps.

core-miniapp-listing-keeps-app-id = Uma página de app mantém seu ID
core-miniapp-only-publisher-edit-listing = Só quem a publicou pode editar esta página
core-miniapp-realtime-unavailable = Tempo real indisponível: { $error }
core-miniapp-not-community-channel = Não é um canal de comunidade
core-miniapp-invalid-mini-app = Mini App inválido: { $error }
core-miniapp-invalid-manifest-too-large = Manifesto inválido: grande demais
core-miniapp-invalid-manifest = Manifesto inválido: { $error }
core-search-prepare-failed = Falha ao preparar a consulta de busca: { $error }
core-search-query-failed = Falha ao executar a consulta de busca: { $error }
core-signer-not-answering = Seu assinador não está respondendo. Verifique se ele está aberto e online.
core-signer-undecided = Seu assinador não recebeu resposta a tempo. Aprove a solicitação nele e tente de novo.
core-signer-relays-unreachable = Não foi possível acessar nenhum dos relays do seu assinador. Verifique sua conexão.
core-signer-declined = Seu assinador recusou a solicitação.
core-signer-dismissed = Seu assinador foi fechado antes de dar uma resposta.
core-signer-needs-foreground = Seu assinador precisa da sua aprovação. Abra o Vector e tente de novo.
core-signer-missing = Seu app assinador não está mais instalado. Instale-o de novo e tente outra vez.
