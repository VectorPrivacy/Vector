### gl: machine-drafted, awaiting review by native speakers.

community-settings-page-overview = Resumo

community-settings-page-relays = Relés

community-settings-page-roles = Roles

community-settings-page-bans = Vetos

community-settings-page-audit = Rexistro de auditoría

community-settings-section-identity = Icona e nome
    .keys = icona avatar logo logotipo imaxe foto nome título renomear

community-settings-section-banner = Cabeceira
    .keys = cabeceira banner portada fondo imaxe foto

community-settings-section-description = Descrición
    .keys = descrición sobre información resumo bio

community-settings-section-system-messages = Mensaxes do sistema
    .keys = mensaxes sistema entrar saír marchar entrada saída benvida canle

community-settings-section-landing-channel = Canle de inicio
    .keys = canle inicio primeira empezar novos membros normas regras benvida verificar captcha

community-settings-section-relay-list = Relés de aloxamento
    .keys = relés relays servidores aloxamento rede nostr

community-settings-section-voice-relays = Relés de voz
    .keys = voz relés relays iroh chamadas audio son

community-settings-section-ban-list = Membros vetados
    .keys = vetos vetados vetar ban retirar veto bloqueados expulsados

community-settings-section-audit-list = Rexistro de auditoría
    .keys = auditoría rexistro historial cambios accións quen cando log

community-settings-relay-invalid = Iso non é un enderezo de relé.

community-settings-relay-scheme = Usa wss://, ou ws:// para un enderezo .onion ou .i2p.

community-settings-relay-listed = Ese relé xa está na lista.

community-settings-voice-relay-scheme = Un relé de voz é un enderezo https://.

community-settings-voice-relays-max = { $count ->
    [one] { $count } relé de voz como máximo.
   *[other] { $count } relés de voz como máximo.
}

community-settings-new = Nova

community-settings-add-banner = Engadir unha cabeceira

community-settings-no-banner = Sen cabeceira

community-settings-change-icon = Cambiar icona

community-settings-change-banner = Cambiar cabeceira

community-settings-remove = Quitar

community-settings-remove-banner = Quitar cabeceira

community-settings-name = Nome da comunidade

community-settings-icon-hint = A icona aparece na barra lateral e en cada convite. As imaxes cadradas son as que mellor quedan.

community-settings-description-hint = De que vai esta comunidade

community-settings-system-messages = Mensaxes de entrada e saída

community-settings-system-messages-hint = Nunha canle privada, só as ven os membros que a poden ler.

community-settings-landing = Onde empezan os novos membros

community-settings-landing-hint = É a primeira que se abre ao unirse, ata que escollan outra canle.

community-settings-landing-first = A primeira canle que poidan ler

community-settings-system-messages-off = Desactivadas

community-settings-auth-tip = Que significa AUTH

community-settings-add = Engadir

community-settings-no-relays = Non consta ningún relé para esta comunidade.

community-settings-iroh-relays = Úsanse os relés públicos de iroh, xestionados por n0.

community-settings-learn-more = Máis información

community-settings-relays-lede = As mensaxes, as canles e a lista de membros desta comunidade gárdanse nestes relés, con cifrado de extremo a extremo.

community-settings-relays-hint = Antes do traslado, cada relé novo compróbase e recibe todo o historial da comunidade. Os relés antigos indícanlles aos membros o novo sitio.

community-settings-relay-auth = Auth

community-settings-voice-relays-lede = As canles de voz conéctanse a través destes relés, con cifrado de extremo a extremo. Cada relé ve desde onde se conecta quen participa.

community-settings-no-matches = Non hai coincidencias.

community-settings-no-bans = Esta comunidade non ten membros vetados.

community-settings-select-all = Seleccionar todo ({ $count })

community-settings-deselect-all = Anular a selección ({ $count })

community-settings-select-matches = Seleccionar coincidencias ({ $count })

community-settings-deselect-matches = Desmarcar coincidencias ({ $count })

community-settings-bans-lede = Un membro vetado non pode falar en ningún sitio desta comunidade nin volver entrar ata que se lle retire o veto.

community-settings-bans-count = { $count } de { $max }

community-settings-unban-all = Retirar todos os vetos

community-settings-unban = Retirar vetos ({ $count })

community-settings-unbanning = Retirando vetos ({ $count })…

community-settings-selected = { $count ->
    [one] { $count } membro seleccionado
   *[other] { $count } membros seleccionados
}

community-settings-clear = Limpar

community-settings-audit-reading = Lendo o historial da comunidade…

community-settings-audit-empty = Aquí aínda non pasou nada.

community-settings-show-more = Mostrar máis

community-settings-audit-compacted = Hai unha parte do historial, anterior a unha renovación de chaves, que este dispositivo non pode ler.

community-settings-sync-report = Informe de sincronización

community-settings-refresh = Actualizar

community-settings-audit-lede = Todos os cambios desta comunidade, asinados por quen os fixo.

community-settings-saving-progress = Gardando: { $percent } %

community-settings-saving = Gardando…

community-settings-save-before-closing = Garda ou desfai os cambios antes de pechar

community-settings-unsaved = Tes cambios sen gardar

community-settings-reset = Desfacer

community-settings-save = Gardar cambios

community-settings-unnamed = Comunidade

community-settings-report-reading = Lendo o plano de control…

community-settings-report-flagged = Convén revisalo

community-settings-report-full = Informe completo

community-settings-report-lede = Así le este dispositivo a comunidade. Só contén versións e ID curtos: podes compartilo sen perigo.

community-settings-report-close = Pechar

community-settings-report-copy = Copiar informe

community-settings-not-deleted = Non se eliminou

community-settings-not-deleted-text = O nome non coincide, así que non se cambiou nada.

community-settings-delete-failed = Non se puido eliminar

community-settings-leave-failed = Non se puido saír

community-settings-auth-title = Este relé usa AUTH

community-settings-auth-text = Os relés con AUTH piden que cada aplicación inicie sesión coa súa chave de Nostr. Vector faino coa túa, así que o relé pode relacionar o teu npub con esta comunidade cada vez que te conectas. Sen AUTH, o relé só ve a comunidade a través das chaves anónimas de Concord. Para ter conexións máis rápidas e máis privacidade, usa relés sen AUTH.

community-settings-relays-max = { $max } relés como máximo.

community-settings-relays-checking = Comprobando os novos relés

community-settings-relay-refused = Este relé non pode aloxar a comunidade

community-settings-relay-cant-hold = { $relay } non pode aloxar esta comunidade.

community-settings-move-title = Antes de trasladar a comunidade

community-settings-move-text = { $cautions }<br><br>Queres facer o traslado igualmente?

community-settings-move-anyway = Trasladar igualmente

community-settings-moving = Trasladando a comunidade aos novos relés

community-settings-moved = Todo o mundo seguirá a comunidade aos seus novos relés

community-settings-moved-gaps = Traslado feito, pero con algúns ocos

community-settings-unban-failed = Non se puido retirar o veto

community-settings-report-copied = Copiouse o informe de sincronización

community-settings-report-unread = Non se puido ler o informe.

community-settings-audit-unread = Non se puido ler o rexistro de auditoría.

community-settings-caution-throttled = Hai límite de velocidade en { $relays }: abondaron uns poucos eventos de proba seguidos para notalo. Cando haxa moita actividade, a comunidade pode perder publicacións e desincronizarse.

community-settings-caution-tor = { $count ->
    [one] A { $relays } só se chega por Tor. Os membros que usen Vector con Estándar ou I2P non poderán conectarse a ese relé.
   *[other] A { $relays } só se chega por Tor. Os membros que usen Vector con Estándar ou I2P non poderán conectarse a eses relés.
}

community-settings-caution-tor-last = { $count ->
    [one] A { $relays } só se chega por Tor. Os membros que usen Vector con Estándar ou I2P non poderán conectarse a ese relé e, como non queda ningún outro, perderán esta comunidade.
   *[other] A { $relays } só se chega por Tor. Os membros que usen Vector con Estándar ou I2P non poderán conectarse a eses relés e, como non queda ningún outro, perderán esta comunidade.
}

community-settings-caution-i2p = { $count ->
    [one] A { $relays } só se chega por I2P. Os membros que usen Vector con Estándar ou Tor non poderán conectarse a ese relé.
   *[other] A { $relays } só se chega por I2P. Os membros que usen Vector con Estándar ou Tor non poderán conectarse a eses relés.
}

community-settings-caution-i2p-last = { $count ->
    [one] A { $relays } só se chega por I2P. Os membros que usen Vector con Estándar ou Tor non poderán conectarse a ese relé e, como non queda ningún outro, perderán esta comunidade.
   *[other] A { $relays } só se chega por I2P. Os membros que usen Vector con Estándar ou Tor non poderán conectarse a eses relés e, como non queda ningún outro, perderán esta comunidade.
}

community-art-upload-stopped = Interrompeuse a subida

community-art-icon-failed = Non se puido cambiar a icona

community-art-pick-icon = Escoller icona da comunidade

community-art-pick-image = Escoller imaxe

community-art-unreadable = Non se puido ler esa imaxe
