### pt-BR: machine-drafted, awaiting review by native speakers.

routing-standard = Padrão
routing-in-use = Em uso
routing-choose = Escolha como o Vector se conecta.
# $network is the network's name, like Tor or I2P.
routing-missing = Esta versão não inclui { $network }.
routing-direct-note = Conecta direto a relays e servidores.
routing-connected = Conectado.
# $percent is a whole number from 0 to 100.
routing-bootstrapping-at = Inicializando { $percent }%…
routing-bootstrapping = Inicializando…
routing-failed = Falha ao iniciar.
routing-starting = Iniciando…
routing-connected-inside = Conectado somente dentro do I2P.
routing-finding-router = Procurando seu roteador…
routing-building-tunnels = Construindo túneis…
routing-not-in-use = Não está em uso.
routing-held-call = Encerre a chamada para trocar de rede.
routing-held-tor = Aguarde o Tor terminar de conectar.
# $seconds is a whole number of seconds.
routing-retrying-in = Tentando de novo em { $seconds } s.
routing-retry-now = Tentar agora
routing-retry = Tentar de novo
routing-choose-title = Escolha uma rede
routing-tor-title = Rotear o tráfego pelo Tor
routing-direct-title = Conexão direta
# $network is the network's name, like I2P.
routing-route-through = Rotear o tráfego pelo { $network }
# Read out by screen readers. $network is the network's name, like Tor or I2P, or the word for Standard.
routing-spoken-connected = { $network } conectado.
# Read out by screen readers. $network is the network's name, like Tor or I2P, or the word for Standard.
routing-spoken-failed = { $network } falhou ao iniciar.
# Read out by screen readers. $network is the network's name, like Tor or I2P, or the word for Standard.
routing-spoken-connecting = { $network } conectando.
routing-visit-tor = Visitar torproject.org
# $network is the network's name, like Tor or I2P, or the word for Standard.
routing-use = Usar { $network }

## Tor

routing-tor-external = Usar Tor em execução
routing-save = Salvar
routing-find = Procurar
routing-port = Porta
# $port is a port number.
routing-found-tor-browser = Tor Browser encontrado na porta { $port }.
# $port is a port number.
routing-found-tor = Tor encontrado na porta { $port }.
routing-no-tor = Nenhum Tor encontrado. Abra o Tor Browser ou inicie o tor.
routing-bridges = Usar bridges
routing-multi-circuit = Multicircuito
routing-bridges-none = Nenhuma bridge configurada.
# $count is how many bridges are saved.
routing-bridges-count = { $count ->
    [one] { $count } bridge configurada
    [many] { $count } de bridges configuradas
   *[other] { $count } bridges configuradas
}
routing-obfs4-missing = Bridges obfs4 exigem o obfs4proxy instalado. Salvar vai falhar até ele estar disponível.
routing-bridges-hint = Uma bridge por linha. obfs4 recomendado (contorna DPI). Fingerprint simples IP:porta também funciona para bridges privadas.
routing-bridges-get = Obtenha bridges em bridges.torproject.org.
routing-apply-reconnect = Aplicar e reconectar
routing-circuit-new-tip = Criar um novo circuito
routing-circuit-new = Novo
routing-circuits = Circuitos
routing-circuit-active = Circuito ativo
routing-circuits-external = Esse Tor constrói os circuitos. Novo dá a cada servidor um circuito novo.
# Under the number of open circuits, which shows larger beside it. $count is that number.
routing-circuits-active = { $count ->
    [one] circuito ativo
    [many] de circuitos ativos
   *[other] circuitos ativos
}
# $hosts is how many relays and servers the circuits serve.
routing-circuits-across = { $hosts ->
    [one] em { $hosts } host. O circuito de cada um está nas informações dele.
    [many] em { $hosts } de relays e servidores. O circuito de cada um está nas informações dele.
   *[other] em { $hosts } relays e servidores. O circuito de cada um está nas informações dele.
}
routing-circuit-building = Construindo circuito…
# $error is the reason, as the network gave it.
routing-circuit-failed = Falhou: { $error }
routing-circuit-none = Nenhum circuito ativo.
routing-hop-guard = Guard
routing-hop-middle = Middle
routing-hop-exit = Exit
routing-hop-onion = Onion
routing-hop-rendezvous = Rendezvous
# A circuit hop that is also a bridge. $position is the hop's name, like Guard.
routing-hop-bridge = { $position } · Bridge

## I2P

routing-connection = Conexão
routing-test = Testar
routing-router = Roteador
# $user is the user name the router knows Vector by.
routing-signs-in-as = Entra como { $user }.
routing-remove = Remover
routing-sam-password = Senha do SAM
routing-username = Nome de usuário
routing-password = Senha
routing-add-sam-password = Adicionar senha do SAM
routing-address = Endereço
routing-address-account = seus relays
routing-address-shared = outros servidores
routing-new-address = Novo endereço
routing-renew = Renovar
routing-i2p-only = Somente I2P
routing-stranded = Nenhum dos seus relays está no I2P.
routing-open-network = Rede aberta
routing-only-note = Apenas servidores I2P e endereços I2P que você adicionou.
routing-outproxies = Outproxies
routing-reset = Redefinir
routing-move-up = Mover para cima
routing-move-down = Mover para baixo
routing-stale = Último conhecido. O I2P não está conectado.
routing-on = Ativado
routing-off = Desativado
routing-name = Nome
routing-add-outproxy = Adicionar outproxy
# $count is the most outproxies allowed.
routing-outproxies-max = Você pode adicionar até { $count } outproxies.
routing-foot = Funciona com i2pd ou Java I2P com o SAM ativado.
routing-health-untried = Não testado
# $minutes is a whole number of minutes.
routing-health-resting = Em pausa { $minutes }min
routing-health-failing = Falhando
routing-health-ok = OK
# $ports is a list of port numbers, like "80, 443".
routing-health-ok-except = OK, exceto a porta { $ports }
# $ports is a list of port numbers, like "80, 443".
routing-health-refuses = Recusa a porta { $ports }
routing-health-unreached = Ainda não alcançado

## The line over the chat list while the network holds traffic back. The pane is narrow, so
## these are short.

routing-notice-router-unreachable = Roteador I2P não responde.
routing-notice-sam-refused = Essa porta não é um roteador I2P.
routing-notice-sam-too-old = Roteador I2P antigo demais para o Vector.
routing-notice-sam-auth-required = O roteador I2P pede uma senha.
routing-notice-sam-auth-failed = O roteador I2P recusou a senha.
routing-notice-session-failed = O roteador I2P não conseguiu abrir uma sessão.
routing-notice-session-lost = Reconectando ao I2P.
routing-notice-tor-failed = O Tor não conseguiu conectar.
# $network is the network's name, like Tor or I2P.
routing-notice-not-starting = { $network } não está iniciando.
routing-notice-unnamed-not-starting = A rede não está iniciando.
routing-notice-stranded = Somente I2P está ativado e nenhum dos seus relays está no I2P.
routing-notice-no-outproxy = Nenhum outproxy está acessível no momento.

## Routing's popups, toasts and notes

routing-new-address-toast = Novo endereço I2P em uso.
routing-port-auto = Auto
routing-i2p-only-ask = Ativar somente I2P?
routing-i2p-only-ask-text = Nenhum dos seus relays está no I2P. Ativar Somente I2P mesmo assim?
routing-i2p-only-ask-confirm = Ativar
# $name is the outproxy's name.
routing-outproxy-remove-ask = Remover { $name }?
routing-outproxy-remove-text = O Vector deixa de usar este outproxy.
routing-outproxies-reset-ask = Usar os outproxies integrados?
routing-outproxies-reset-own = Seus próprios outproxies são removidos.
routing-outproxies-reset-order = A ordem integrada volta.
routing-address-copied = Endereço copiado
# $port is a port number.
routing-no-router = Nenhum roteador I2P respondeu na porta { $port }.
routing-switch-i2p-ask = Mudar para o I2P?
# $reason is why the router check failed, in one or more sentences.
routing-switch-i2p-text = { $reason } mudar mesmo assim?
routing-switch = Mudar
routing-keep-realtime-ask = Manter sua sessão do Mini App?
# $network is the network's name, like Tor or I2P.
routing-keep-realtime-text = Ela se conecta diretamente, fora do { $network }.
# $network is the network's name, like Tor or I2P.
routing-keep-realtime-end = Encerre-a para manter tudo no { $network }.
routing-keep = Manter
routing-end = Encerrar
routing-bridges-add-apply = Adicione linhas de bridge e depois Aplique.
routing-bridges-add-save = Adicione linhas de bridge e depois Salve.
routing-bridges-enabling = Ativando bridges, reconectando…
routing-bridges-disabling = Desativando bridges, reconectando…
routing-bridges-applying = Aplicando e reconectando…
routing-bridges-saving = Salvando…
routing-bridges-enabled = Bridges ativadas. Tor reconectado.
routing-bridges-disabled = Bridges desativadas. Tor reconectado diretamente.
routing-bridges-on = Bridges ativadas. O Tor vai conectar por elas.
routing-bridges-off = Bridges desativadas. O Tor vai conectar diretamente.
routing-bridges-saved = Bridges salvas. O Tor vai usá-las.
routing-bridges-applied = Bridges aplicadas. Tor reconectado.
routing-port-range = Digite uma porta de 1 a 65535.

## Why a network change was refused

routing-pref-not-loaded = A preferência de rede não foi carregada.
routing-change-before-login = A rede só pode ser alterada aqui antes de entrar.
routing-finish-signer = Conclua ou cancele primeiro a conexão com o assinador.
routing-end-call = Encerre a chamada para trocar de rede.
routing-save-failed = Não foi possível salvar a escolha de rede. Ela vale até o Vector reiniciar.
routing-alias-needs-network = Use Tor ou I2P para verificar este endereço.
routing-alias-own-relays = O Vector consulta isso apenas para os seus próprios relays.
routing-tor-before-login = O Tor só pode ser ativado aqui antes de entrar.
routing-circuit-timeout = Tempo esgotado ao construir/ler o circuito (20s)
