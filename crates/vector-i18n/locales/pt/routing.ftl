### pt: machine-drafted, awaiting review by native speakers.

routing-standard = Normal
routing-in-use = Em uso
routing-choose = Escolha como o Vector se liga.
routing-missing = Esta versão não inclui { $network }.
routing-direct-note = Liga-se diretamente a relays e servidores.
routing-connected = Ligado.
routing-bootstrapping-at = A estabelecer ligação { $percent }%…
routing-bootstrapping = A estabelecer ligação…
routing-failed = Falha ao iniciar.
routing-starting = A iniciar…
routing-connected-inside = Ligado apenas dentro do I2P.
routing-finding-router = A procurar o seu router…
routing-building-tunnels = A construir túneis…
routing-not-in-use = Não está em uso.
routing-held-call = Termine a chamada para mudar de rede.
routing-held-tor = Aguarde que o Tor termine de se ligar.
routing-retrying-in = Nova tentativa em { $seconds }s.
routing-retry-now = Tentar agora
routing-retry = Tentar novamente
routing-choose-title = Escolhar uma rede
routing-tor-title = Encaminhar o tráfego através do Tor
routing-direct-title = Ligação direta
routing-route-through = Encaminhar o tráfego através de { $network }
routing-spoken-connected = { $network } ligado.
routing-spoken-failed = { $network } falhou ao iniciar.
routing-spoken-connecting = { $network } a ligar.
routing-visit-tor = Visitar torproject.org
routing-use = Usar { $network }

## Tor

routing-tor-external = Usar Tor em execução
routing-save = Guardar
routing-find = Procurar
routing-port = Porta
routing-found-tor-browser = Tor Browser encontrado na porta { $port }.
routing-found-tor = Tor encontrado na porta { $port }.
routing-no-tor = Nenhum Tor encontrado. Abra o Tor Browser ou inicie o tor.
routing-bridges = Usar pontes
routing-multi-circuit = Multicircuito
routing-bridges-none = Nenhuma ponte configurada.
routing-bridges-count = { $count ->
    [0] { $count } pontes configuradas
    [one] { $count } ponte configurada
    [many] { $count } de pontes configuradas
   *[other] { $count } pontes configuradas
}
routing-obfs4-missing = As pontes obfs4 precisam do obfs4proxy instalado. Guardar falhará até estar disponível.
routing-bridges-hint = Uma ponte por linha. obfs4 recomendado (contorna DPI). A impressão digital IP:porta simples também funciona para pontes privadas.
routing-bridges-get = Obtenha pontes em bridges.torproject.org.
routing-apply-reconnect = Aplicar e voltar a ligar
routing-circuit-new-tip = Construir um novo circuito
routing-circuit-new = Novo
routing-circuits = Circuitos
routing-circuit-active = Circuito ativo
routing-circuits-external = Esse Tor constrói os circuitos. Novo dá a cada servidor um circuito novo.
routing-circuits-active = { $count ->
    [0] circuitos ativos
    [one] circuito ativo
    [many] de circuitos ativos
   *[other] circuitos ativos
}
routing-circuits-across = { $hosts ->
    [one] em { $hosts } anfitrião. O circuito de cada um está na sua informação.
    [many] em { $hosts } de relays e servidores. O circuito de cada um está na sua informação.
   *[other] em { $hosts } relays e servidores. O circuito de cada um está na sua informação.
}
routing-circuit-building = A construir circuito…
routing-circuit-failed = Falhou: { $error }
routing-circuit-none = Nenhum circuito ativo.
routing-hop-guard = Guarda
routing-hop-middle = Intermédio
routing-hop-exit = Saída
routing-hop-onion = Onion
routing-hop-rendezvous = Ponto de encontro
routing-hop-bridge = { $position } · Ponte

## I2P

routing-connection = Ligação
routing-test = Testar
routing-router = Router
routing-signs-in-as = Inicia sessão como { $user }.
routing-remove = Remover
routing-sam-password = Palavra-passe SAM
routing-username = Nome de utilizador
routing-password = Palavra-passe
routing-add-sam-password = Adicionar palavra-passe SAM
routing-address = Endereço
routing-address-account = os seus relays
routing-address-shared = outros servidores
routing-new-address = Novo endereço
routing-renew = Renovar
routing-i2p-only = Apenas I2P
routing-stranded = Nenhum dos seus relays está no I2P.
routing-open-network = Rede aberta
routing-only-note = Apenas servidores I2P e endereços I2P que adicionou.
routing-outproxies = Outproxies
routing-reset = Repor
routing-move-up = Mover para cima
routing-move-down = Mover para baixo
routing-stale = Último conhecido. O I2P não está ligado.
routing-on = Ativado
routing-off = Desativado
routing-name = Nome
routing-add-outproxy = Adicionar outproxy
routing-outproxies-max = Pode adicionar até { $count } outproxies.
routing-foot = Funciona com i2pd ou Java I2P com SAM ativado.
routing-health-untried = Não testado
routing-health-resting = Em pausa { $minutes }m
routing-health-failing = Com falhas
routing-health-ok = OK
routing-health-ok-except = OK, exceto porta { $ports }
routing-health-refuses = Recusa a porta { $ports }
routing-health-unreached = Ainda não alcançado

## Notices

routing-notice-router-unreachable = O router I2P não responde.
routing-notice-sam-refused = Essa porta não é um router I2P.
routing-notice-sam-too-old = Router I2P demasiado antigo para o Vector.
routing-notice-sam-auth-required = O router I2P pede uma palavra-passe.
routing-notice-sam-auth-failed = O router I2P recusou a palavra-passe.
routing-notice-session-failed = O router I2P não conseguiu abrir uma sessão.
routing-notice-session-lost = A voltar a ligar ao I2P.
routing-notice-tor-failed = O Tor não conseguiu ligar-se.
routing-notice-not-starting = { $network } não está a iniciar.
routing-notice-unnamed-not-starting = A rede não está a iniciar.
routing-notice-stranded = O modo Apenas I2P está ativado e nenhum dos seus relays está no I2P.
routing-notice-no-outproxy = Nenhum outproxy está acessível neste momento.

## Routing's popups, toasts and notes

routing-new-address-toast = Novo endereço I2P em uso.
routing-port-auto = Auto
routing-i2p-only-ask = Ativar Apenas I2P?
routing-i2p-only-ask-text = Nenhum dos seus relays está no I2P. Ativar Apenas I2P mesmo assim?
routing-i2p-only-ask-confirm = Ativar
routing-outproxy-remove-ask = Remover { $name }?
routing-outproxy-remove-text = O Vector deixa de usar este outproxy.
routing-outproxies-reset-ask = Usar os outproxies incorporados?
routing-outproxies-reset-own = Os seus próprios outproxies são removidos.
routing-outproxies-reset-order = A ordem incorporada volta.
routing-address-copied = Endereço copiado
routing-no-router = Nenhum router I2P respondeu na porta { $port }.
routing-switch-i2p-ask = Mudar para I2P?
routing-switch-i2p-text = { $reason } Mudar mesmo assim?
routing-switch = Mudar
routing-keep-realtime-ask = Manter a sessão da Mini App?
routing-keep-realtime-text = Liga-se diretamente, fora de { $network }.
routing-keep-realtime-end = Termine-a para manter tudo em { $network }.
routing-keep = Manter
routing-end = Terminar
routing-bridges-add-apply = Adicione linhas de pontes e depois Aplique.
routing-bridges-add-save = Adicione linhas de pontes e depois Guarde.
routing-bridges-enabling = A ativar pontes, a voltar a ligar…
routing-bridges-disabling = A desativar pontes, a voltar a ligar…
routing-bridges-applying = A aplicar e a voltar a ligar…
routing-bridges-saving = A guardar…
routing-bridges-enabled = Pontes ativadas. O Tor voltou a ligar-se.
routing-bridges-disabled = Pontes desativadas. O Tor voltou a ligar-se diretamente.
routing-bridges-on = Pontes ativadas. O Tor ligar-se-á através delas.
routing-bridges-off = Pontes desativadas. O Tor ligar-se-á diretamente.
routing-bridges-saved = Pontes guardadas. O Tor vai usá-las.
routing-bridges-applied = Pontes aplicadas. O Tor voltou a ligar-se.
routing-port-range = Introduza uma porta de 1 a 65535.

## Why a network change was refused

routing-pref-not-loaded = A preferência de rede não está carregada.
routing-change-before-login = A rede só pode ser alterada aqui antes de iniciar sessão.
routing-finish-signer = Conclua ou cancele primeiro a ligação do assinador.
routing-end-call = Termine a chamada para mudar de rede.
routing-save-failed = Não foi possível guardar a escolha de rede. Aplica-se até o Vector reiniciar.
routing-alias-needs-network = Use Tor ou I2P para verificar este endereço.
routing-alias-own-relays = O Vector procura-os apenas para os seus próprios relays.
routing-tor-before-login = O Tor só pode ser ativado aqui antes de iniciar sessão.
routing-circuit-timeout = Tempo limite excedido ao construir/ler o circuito (20 s)
