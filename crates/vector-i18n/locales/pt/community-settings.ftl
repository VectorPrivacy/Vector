### pt: machine-drafted, awaiting review by native speakers.

## Pages

community-settings-page-overview = Visão geral
community-settings-page-relays = Relays
community-settings-page-roles = Cargos
community-settings-page-bans = Banimentos
community-settings-page-audit = Registo de auditoria

## Sections

community-settings-section-identity = Ícone e nome
    .keys = ícone avatar logótipo logo imagem foto nome título renomear icon name
community-settings-section-banner = Banner
    .keys = banner capa cabeçalho arte fundo imagem foto cover header
community-settings-section-description = Descrição
    .keys = descrição sobre bio resumo about description
community-settings-section-system-messages = Mensagens do sistema
    .keys = mensagens do sistema entrar sair entrou saiu boas-vindas canal system messages join leave welcome
community-settings-section-landing-channel = Canal de entrada
    .keys = canal de entrada inicial primeiro novos membros regras boas-vindas verificar captcha integração landing onboarding
community-settings-section-relay-list = Relays de alojamento
    .keys = relays servidores alojamento rede nostr hosting
community-settings-section-voice-relays = Relays de voz
    .keys = relays de voz iroh chamadas áudio voice calls audio
community-settings-section-ban-list = Membros banidos
    .keys = banimentos banidos desbanir bloqueados removidos bans banned unban
community-settings-section-audit-list = Registo de auditoria
    .keys = registo auditoria histórico alterações ações quem quando audit log history

## Checking a relay address as it's added

community-settings-relay-invalid = Isso não é um endereço de relay.
community-settings-relay-scheme = Use wss://, ou ws:// para um endereço .onion ou .i2p.
community-settings-relay-listed = Esse relay já está na lista.
community-settings-voice-relay-scheme = Um relay de voz é um endereço https://.
community-settings-voice-relays-max = { $count ->
    [0] No máximo { $count } relays de voz.
    [one] No máximo { $count } relay de voz.
    [many] No máximo { $count } de relays de voz.
   *[other] No máximo { $count } relays de voz.
}

## Overview

community-settings-new = Novo
community-settings-add-banner = Adicionar um banner
community-settings-no-banner = Sem banner
community-settings-change-icon = Alterar ícone
community-settings-change-banner = Alterar banner
community-settings-remove = Remover
community-settings-remove-banner = Remover banner
community-settings-name = Nome da comunidade
community-settings-icon-hint = O ícone aparece na barra lateral e junto a cada convite. As imagens quadradas ficam melhor.
community-settings-description-hint = Sobre o que é esta comunidade
community-settings-system-messages = Mensagens de entrada e saída
community-settings-system-messages-hint = Num canal privado, só os membros que o podem ler as veem.
community-settings-landing = Onde os novos membros começam
community-settings-landing-hint = Abre primeiro depois de entrarem, até escolherem outro canal.
community-settings-landing-first = Primeiro canal que podem ler
community-settings-system-messages-off = Desativado

## Relays

community-settings-auth-tip = O que significa AUTH
community-settings-add = Adicionar
community-settings-no-relays = Nenhum relay registado para esta comunidade.
community-settings-iroh-relays = A usar os relays públicos do iroh, geridos pela n0.
community-settings-learn-more = Saber mais
community-settings-relays-lede = Todas as mensagens, canais e listas de membros desta comunidade estão nestes relays, com encriptação de ponta a ponta.
community-settings-relays-hint = Um novo relay é verificado e recebe todo o histórico desta comunidade antes de alguém mudar para ele, e os relays antigos dizem aos membros para onde todos foram.
community-settings-relay-auth = Auth
community-settings-voice-relays-lede = Os canais de voz ligam-se através destes relays, com encriptação de ponta a ponta. Cada relay vê de onde os participantes se ligam.

## Bans

community-settings-no-matches = Sem resultados.
community-settings-no-bans = Ninguém está banido desta comunidade.
community-settings-select-all = Selecionar tudo ({ $count })
community-settings-deselect-all = Desselecionar tudo ({ $count })
community-settings-select-matches = Selecionar resultados ({ $count })
community-settings-deselect-matches = Desselecionar resultados ({ $count })
community-settings-bans-lede = Um membro banido é silenciado em toda a comunidade e não pode voltar a entrar até ser desbanido.
community-settings-bans-count = { $count } de { $max }
community-settings-unban-all = Desbanir todos
community-settings-unban = Desbanir { $count }
community-settings-unbanning = A desbanir { $count }...
community-settings-selected = { $count ->
    [0] { $count } membros selecionados
    [one] { $count } membro selecionado
    [many] { $count } de membros selecionados
   *[other] { $count } membros selecionados
}
community-settings-clear = Limpar

## Audit Log

community-settings-audit-reading = A ler o histórico desta comunidade…
community-settings-audit-empty = Ainda não aconteceu nada aqui.
community-settings-show-more = Mostrar mais
community-settings-audit-compacted = Parte do histórico anterior a uma renovação de chaves não pode ser lida, porque este dispositivo ainda não estava na comunidade.
community-settings-sync-report = Relatório de sincronização
community-settings-refresh = Atualizar
community-settings-audit-lede = Todas as alterações a esta comunidade, assinadas por quem as fez.

## The save bar

community-settings-saving-progress = A guardar { $percent }%
community-settings-saving = A guardar...
community-settings-save-before-closing = Guarde ou reponha as alterações antes de fechar
community-settings-unsaved = Tem alterações por guardar
community-settings-reset = Repor
community-settings-save = Guardar alterações

community-settings-unnamed = Comunidade

## Sync Report

community-settings-report-reading = A ler o plano de controlo…
community-settings-report-flagged = Merece atenção
community-settings-report-full = Relatório completo
community-settings-report-lede = Como este dispositivo lê a comunidade. Apenas versões e IDs curtos, seguro para partilhar.
community-settings-report-close = Fechar
community-settings-report-copy = Copiar relatório

## Leaving or deleting a community

community-settings-not-deleted = Não eliminada
community-settings-not-deleted-text = O nome não correspondia, pelo que nada foi alterado.
community-settings-delete-failed = Falha ao eliminar
community-settings-leave-failed = Falha ao sair

## Relays

community-settings-auth-title = Este relay usa AUTH
community-settings-auth-text = Os relays AUTH pedem a cada aplicação que inicie sessão com a sua chave Nostr. O Vector inicia sessão em seu nome, pelo que o relay pode associar o seu npub a esta comunidade sempre que se ligar. Sem AUTH, o relay vê esta comunidade apenas através das chaves anónimas do Concord.

    Para ligações mais rápidas e mais privacidade, use relays sem AUTH.
community-settings-relays-max = No máximo { $max } relays.
community-settings-relays-checking = A verificar os novos relays
community-settings-relay-refused = Este relay não pode alojar a comunidade
community-settings-relay-cant-hold = { $relay } não pode alojar esta comunidade.
community-settings-move-title = Antes de esta comunidade mudar
community-settings-move-text = { $cautions }<br><br>Mudar mesmo assim?
community-settings-move-anyway = Mudar mesmo assim
community-settings-moving = A mudar para novos relays
community-settings-moved = Todos seguirão a comunidade para os novos relays
community-settings-moved-gaps = Mudança feita, com algumas lacunas
community-settings-unban-failed = Falha ao desbanir
community-settings-report-copied = Relatório de sincronização copiado
community-settings-report-unread = Não foi possível ler o relatório.
community-settings-audit-unread = Não foi possível ler o registo de auditoria.

## What could go wrong moving to these relays.

community-settings-caution-throttled = { $relays } abrandou uma pequena rajada de eventos de teste. Uma comunidade num relay com limite de pedidos pode perder publicações e dessincronizar-se quando há muita atividade.
community-settings-caution-tor = { $count ->
    [0] { $relays } só podem ser alcançados através do Tor. Os membros que usam o Vector em modo Normal ou I2P não os alcançarão.
    [one] { $relays } só pode ser alcançado através do Tor. Os membros que usam o Vector em modo Normal ou I2P não o alcançarão.
    [many] { $relays } só podem ser alcançados através do Tor. Os membros que usam o Vector em modo Normal ou I2P não os alcançarão.
   *[other] { $relays } só podem ser alcançados através do Tor. Os membros que usam o Vector em modo Normal ou I2P não os alcançarão.
}
community-settings-caution-tor-last = { $count ->
    [0] { $relays } só podem ser alcançados através do Tor. Os membros que usam o Vector em modo Normal ou I2P não os alcançarão e, sem mais nenhum relay, perderiam esta comunidade.
    [one] { $relays } só pode ser alcançado através do Tor. Os membros que usam o Vector em modo Normal ou I2P não o alcançarão e, sem mais nenhum relay, perderiam esta comunidade.
    [many] { $relays } só podem ser alcançados através do Tor. Os membros que usam o Vector em modo Normal ou I2P não os alcançarão e, sem mais nenhum relay, perderiam esta comunidade.
   *[other] { $relays } só podem ser alcançados através do Tor. Os membros que usam o Vector em modo Normal ou I2P não os alcançarão e, sem mais nenhum relay, perderiam esta comunidade.
}
community-settings-caution-i2p = { $count ->
    [0] { $relays } só podem ser alcançados através do I2P. Os membros que usam o Vector em modo Normal ou Tor não os alcançarão.
    [one] { $relays } só pode ser alcançado através do I2P. Os membros que usam o Vector em modo Normal ou Tor não o alcançarão.
    [many] { $relays } só podem ser alcançados através do I2P. Os membros que usam o Vector em modo Normal ou Tor não os alcançarão.
   *[other] { $relays } só podem ser alcançados através do I2P. Os membros que usam o Vector em modo Normal ou Tor não os alcançarão.
}
community-settings-caution-i2p-last = { $count ->
    [0] { $relays } só podem ser alcançados através do I2P. Os membros que usam o Vector em modo Normal ou Tor não os alcançarão e, sem mais nenhum relay, perderiam esta comunidade.
    [one] { $relays } só pode ser alcançado através do I2P. Os membros que usam o Vector em modo Normal ou Tor não o alcançarão e, sem mais nenhum relay, perderiam esta comunidade.
    [many] { $relays } só podem ser alcançados através do I2P. Os membros que usam o Vector em modo Normal ou Tor não os alcançarão e, sem mais nenhum relay, perderiam esta comunidade.
   *[other] { $relays } só podem ser alcançados através do I2P. Os membros que usam o Vector em modo Normal ou Tor não os alcançarão e, sem mais nenhum relay, perderiam esta comunidade.
}

## Changing a community's icon or banner

community-art-upload-stopped = O envio parou
community-art-icon-failed = Não foi possível atualizar o ícone
community-art-pick-icon = Escolhar ícone da comunidade
community-art-pick-image = Escolhar imagem
community-art-unreadable = Não foi possível ler essa imagem
