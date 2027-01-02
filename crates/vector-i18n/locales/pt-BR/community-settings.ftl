### pt-BR: machine-drafted, awaiting review by native speakers.

## Pages

community-settings-page-overview = Visão geral
community-settings-page-relays = Relays
community-settings-page-roles = Cargos
community-settings-page-bans = Banimentos
community-settings-page-audit = Registro de auditoria

## Sections inside the pages. Each section's .keys are the words a search finds it by, separated by spaces.

community-settings-section-identity = Ícone e nome
    .keys = ícone icone avatar logo logotipo foto imagem nome título titulo renomear
community-settings-section-banner = Banner
    .keys = banner capa cabeçalho cabecalho arte fundo foto imagem
community-settings-section-description = Descrição
    .keys = descrição descricao sobre bio resumo
community-settings-section-system-messages = Mensagens do sistema
    .keys = mensagens sistema entrar sair entrou saiu boas-vindas bem-vindo canal
community-settings-section-landing-channel = Canal inicial
    .keys = canal inicial primeiro começo começar novos membros regras boas-vindas verificar captcha integração
community-settings-section-relay-list = Relays de hospedagem
    .keys = relays servidores hospedagem rede nostr
community-settings-section-voice-relays = Relays de voz
    .keys = relays voz iroh chamadas áudio audio
community-settings-section-ban-list = Membros banidos
    .keys = banimentos banidos desbanir bloqueados removidos expulsos
community-settings-section-audit-list = Registro de auditoria
    .keys = auditoria registro log histórico historico mudanças alterações ações quem quando

## Checking a relay address as it's added

community-settings-relay-invalid = Isso não é um endereço de relay.
community-settings-relay-scheme = Use wss://, ou ws:// para um endereço .onion ou .i2p.
community-settings-relay-listed = Esse relay já está na lista.
community-settings-voice-relay-scheme = Um relay de voz é um endereço https://.
# $count is the most voice relays a community can list.
community-settings-voice-relays-max = { $count ->
    [one] No máximo { $count } relay de voz.
    [many] No máximo { $count } de relays de voz.
   *[other] No máximo { $count } relays de voz.
}

## Overview

# A tag on an icon or banner picked but not saved yet
community-settings-new = Novo
community-settings-add-banner = Adicionar um banner
community-settings-no-banner = Sem banner
community-settings-change-icon = Alterar ícone
community-settings-change-banner = Alterar banner
community-settings-remove = Remover
community-settings-remove-banner = Remover banner
community-settings-name = Nome da comunidade
community-settings-icon-hint = O ícone aparece na barra lateral e ao lado de cada convite. Imagens quadradas ficam melhores.
community-settings-description-hint = Sobre o que é esta comunidade
community-settings-system-messages = Mensagens de entrada e saída
community-settings-system-messages-hint = Em um canal privado, só os membros que podem lê-lo as veem.
community-settings-landing = Onde os novos membros começam
community-settings-landing-hint = É o primeiro a abrir depois de entrar, até a pessoa escolher outro canal.
community-settings-landing-first = Primeiro canal que eles podem ler
community-settings-system-messages-off = Desativado

## Relays

community-settings-auth-tip = O que significa AUTH
community-settings-add = Adicionar
community-settings-no-relays = Nenhum relay registrado para esta comunidade.
community-settings-iroh-relays = Usando os relays públicos do iroh, mantidos pela n0.
community-settings-learn-more = Saiba mais
community-settings-relays-lede = Toda mensagem, canal e lista de membros desta comunidade fica nesses relays, com criptografia de ponta a ponta.
community-settings-relays-hint = Um novo relay é verificado e recebe todo o histórico desta comunidade antes de qualquer pessoa mudar para ele, e os relays antigos avisam os membros para onde todo mundo foi.
# Tag on a relay that asks members to sign in before reading. Shown in capitals.
community-settings-relay-auth = Auth
community-settings-voice-relays-lede = Os canais de voz se conectam por esses relays, com criptografia de ponta a ponta. Cada relay vê de onde as pessoas na chamada se conectam.

## Bans

community-settings-no-matches = Nenhum resultado.
community-settings-no-bans = Ninguém está banido desta comunidade.
# $count is how many banned members the list shows.
community-settings-select-all = Selecionar tudo ({ $count })
# $count is how many banned members the list shows.
community-settings-deselect-all = Desmarcar tudo ({ $count })
# $count is how many banned members match the search.
community-settings-select-matches = Selecionar resultados ({ $count })
# $count is how many banned members match the search.
community-settings-deselect-matches = Desmarcar resultados ({ $count })
community-settings-bans-lede = Um membro banido é silenciado em toda a comunidade e não pode voltar até ser desbanido.
# How full the ban list is. $count is how many are banned, $max the most it holds.
community-settings-bans-count = { $count } de { $max }
community-settings-unban-all = Desbanir todos
# $count is how many selected members the button unbans.
community-settings-unban = Desbanir { $count }
# $count is how many members are being unbanned.
community-settings-unbanning = Desbanindo { $count }...
# $count is how many banned members are selected.
community-settings-selected = { $count ->
    [one] { $count } membro selecionado
    [many] { $count } de membros selecionados
   *[other] { $count } membros selecionados
}
community-settings-clear = Limpar

## Audit Log

community-settings-audit-reading = Lendo o histórico desta comunidade…
community-settings-audit-empty = Nada aconteceu aqui ainda.
community-settings-show-more = Mostrar mais
community-settings-audit-compacted = Parte do histórico anterior a uma troca de chaves não pode ser lida, porque este dispositivo ainda não estava na comunidade.
community-settings-sync-report = Relatório de sincronização
community-settings-refresh = Atualizar
community-settings-audit-lede = Cada alteração nesta comunidade, assinada por quem a fez.

## The save bar

# $percent is how much of an upload has gone.
community-settings-saving-progress = Salvando { $percent }%
community-settings-saving = Salvando...
community-settings-save-before-closing = Salve ou descarte suas alterações antes de fechar
community-settings-unsaved = Você tem alterações não salvas
community-settings-reset = Descartar
community-settings-save = Salvar alterações

# The title over the pages when the community has no name
community-settings-unnamed = Comunidade

## Sync Report, an Advanced-mode diagnostic. Its findings stay in English, as in the copied report.

community-settings-report-reading = Lendo o plano de controle…
community-settings-report-flagged = Vale conferir
community-settings-report-full = Relatório completo
community-settings-report-lede = Como este dispositivo lê a comunidade. Apenas versões e IDs curtos, seguro para compartilhar.
community-settings-report-close = Fechar
community-settings-report-copy = Copiar relatório

## Leaving or deleting a community

community-settings-not-deleted = Não excluída
community-settings-not-deleted-text = O nome não correspondeu, então nada foi alterado.
community-settings-delete-failed = Falha ao excluir
community-settings-leave-failed = Falha ao sair

## Relays

community-settings-auth-title = Este relay usa AUTH
community-settings-auth-text = Relays com AUTH pedem que todo app entre com sua chave Nostr. O Vector entra como você, então o relay pode vincular seu npub a esta comunidade toda vez que você se conecta. Sem AUTH, o relay vê esta comunidade apenas pelas chaves anônimas do Concord.

    Para conexões mais rápidas e mais privacidade, use relays sem AUTH.
# $max is the most relays a community can have.
community-settings-relays-max = No máximo { $max } relays.
community-settings-relays-checking = Verificando os novos relays
community-settings-relay-refused = Este relay não pode hospedar a comunidade
# $relay is the relay's address.
community-settings-relay-cant-hold = { $relay } não pode hospedar esta comunidade.
community-settings-move-title = Antes de mover esta comunidade
# <br> is a line break. $cautions is each caution, already set out as paragraphs.
community-settings-move-text = { $cautions }<br><br>Mover mesmo assim?
community-settings-move-anyway = Mover mesmo assim
community-settings-moving = Mudando para novos relays
community-settings-moved = Todos vão seguir a comunidade para os novos relays
community-settings-moved-gaps = Movida, com algumas lacunas
community-settings-unban-failed = Falha ao desbanir
community-settings-report-copied = Relatório de sincronização copiado
community-settings-report-unread = Não foi possível ler o relatório.
community-settings-audit-unread = Não foi possível ler o registro de auditoria.

## What could go wrong moving to these relays. $relays is a list of relay addresses and
## $count how many there are.

# $relays lists the relays, in bold.
community-settings-caution-throttled = { $relays } reduziu a velocidade de uma pequena rajada de eventos de teste. Uma comunidade em um relay com limite de requisições pode perder publicações e ficar dessincronizada quando houver muito movimento.
# $relays lists the relays and $count is how many.
community-settings-caution-tor = { $count ->
    [one] { $relays } só pode ser acessado pelo Tor. Membros que usam o Vector pela rede Padrão ou I2P não vão alcançá-lo.
   *[other] { $relays } só podem ser acessados pelo Tor. Membros que usam o Vector pela rede Padrão ou I2P não vão alcançá-los.
}
# $relays lists the relays and $count is how many. Every relay is Tor-only.
community-settings-caution-tor-last = { $count ->
    [one] { $relays } só pode ser acessado pelo Tor. Membros que usam o Vector pela rede Padrão ou I2P não vão alcançá-lo e, sem nenhum outro relay, perderiam esta comunidade.
   *[other] { $relays } só podem ser acessados pelo Tor. Membros que usam o Vector pela rede Padrão ou I2P não vão alcançá-los e, sem nenhum outro relay, perderiam esta comunidade.
}
# $relays lists the relays and $count is how many.
community-settings-caution-i2p = { $count ->
    [one] { $relays } só pode ser acessado pelo I2P. Membros que usam o Vector pela rede Padrão ou Tor não vão alcançá-lo.
   *[other] { $relays } só podem ser acessados pelo I2P. Membros que usam o Vector pela rede Padrão ou Tor não vão alcançá-los.
}
# $relays lists the relays and $count is how many. Every relay is I2P-only.
community-settings-caution-i2p-last = { $count ->
    [one] { $relays } só pode ser acessado pelo I2P. Membros que usam o Vector pela rede Padrão ou Tor não vão alcançá-lo e, sem nenhum outro relay, perderiam esta comunidade.
   *[other] { $relays } só podem ser acessados pelo I2P. Membros que usam o Vector pela rede Padrão ou Tor não vão alcançá-los e, sem nenhum outro relay, perderiam esta comunidade.
}

## Changing a community's icon or banner

community-art-upload-stopped = O envio foi interrompido
community-art-icon-failed = Não foi possível atualizar o ícone
community-art-pick-icon = Escolher ícone da comunidade
community-art-pick-image = Escolher imagem
community-art-unreadable = Não foi possível ler essa imagem
