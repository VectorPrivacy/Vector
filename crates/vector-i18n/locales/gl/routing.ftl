### gl: machine-drafted, awaiting review by native speakers.

routing-standard = Estándar

routing-in-use = En uso

routing-choose = Escolle como se conecta Vector.

routing-missing = Esta versión non inclúe { $network }.

routing-direct-note = Conéctase directamente aos relés e servidores.

routing-connected = Conectado.

routing-bootstrapping-at = Preparando a conexión: { $percent } %…

routing-bootstrapping = Preparando a conexión…

routing-failed = Non se puido iniciar.

routing-starting = Iniciando…

routing-connected-inside = Só hai conexión dentro de I2P.

routing-finding-router = Buscando o teu router…

routing-building-tunnels = Construíndo túneles…

routing-not-in-use = Sen usar.

routing-held-call = Remata a chamada para cambiar de rede.

routing-held-tor = Agarda a que Tor remate de conectarse.

routing-retrying-in = Novo intento en { $seconds } s.

routing-retry-now = Tentar agora

routing-retry = Tentar de novo

routing-choose-title = Escolle unha rede

routing-tor-title = Enviar o tráfico a través de Tor

routing-direct-title = Conexión directa

routing-route-through = Enviar o tráfico a través de { $network }

routing-spoken-connected = { $network }: hai conexión.

routing-spoken-failed = { $network }: non se puido iniciar.

routing-spoken-connecting = { $network }: conectando.

routing-visit-tor = Visitar torproject.org

routing-use = Usar { $network }

routing-tor-external = Usar un Tor xa aberto

routing-save = Gardar

routing-find = Buscar

routing-port = Porto

routing-found-tor-browser = Atopouse Tor Browser no porto { $port }.

routing-found-tor = Atopouse Tor no porto { $port }.

routing-no-tor = Non se atopou Tor. Abre Tor Browser ou inicia tor.

routing-bridges = Usar pontes

routing-multi-circuit = Varios circuítos

routing-bridges-none = Non hai pontes configuradas.

routing-bridges-count = { $count ->
    [one] { $count } ponte configurada
   *[other] { $count } pontes configuradas
}

routing-obfs4-missing = As pontes obfs4 precisan ter obfs4proxy instalado. Ata entón, non se poderán gardar.

routing-bridges-hint = Unha ponte por liña. Recoméndase obfs4 (esquiva a inspección de tráfico, DPI). Para pontes privadas tamén vale o formato simple IP:porto e pegada dixital.

routing-bridges-get = Consigue pontes en bridges.torproject.org.

routing-apply-reconnect = Aplicar e reconectar

routing-circuit-new-tip = Construír un circuíto novo

routing-circuit-new = Novo

routing-circuits = Circuítos

routing-circuit-active = Circuíto activo

routing-circuits-external = Os circuítos constrúeos ese Tor. Con «Novo», cada servidor estrea circuíto.

routing-circuits-active = { $count ->
    [one] circuíto activo
   *[other] circuítos activos
}

routing-circuits-across = { $hosts ->
    [one] para { $hosts } servidor. O circuíto de cada un está na súa información.
   *[other] para { $hosts } relés e servidores. O circuíto de cada un está na súa información.
}

routing-circuit-building = Construíndo o circuíto…

routing-circuit-failed = Fallou: { $error }

routing-circuit-none = Non hai ningún circuíto activo.

routing-hop-guard = Garda

routing-hop-middle = Intermedio

routing-hop-exit = Saída

routing-hop-onion = Onion

routing-hop-rendezvous = Punto de encontro

routing-hop-bridge = { $position } · Ponte

routing-connection = Conexión

routing-test = Probar

routing-router = Router

routing-signs-in-as = Identifícase como { $user }.

routing-remove = Quitar

routing-sam-password = Contrasinal SAM

routing-username = Nome de usuario

routing-password = Contrasinal

routing-add-sam-password = Engadir contrasinal SAM

routing-address = Enderezo

routing-address-account = os teus relés

routing-address-shared = outros servidores

routing-new-address = Enderezo novo

routing-renew = Renovar

routing-i2p-only = Só I2P

routing-stranded = Ningún dos teus relés está en I2P.

routing-open-network = Abrir Rede

routing-only-note = Só os servidores de I2P e os enderezos I2P que engadiches.

routing-outproxies = Outproxies

routing-reset = Restablecer

routing-move-up = Subir

routing-move-down = Baixar

routing-stale = Último dato coñecido. I2P non está conectado.

routing-on = Activado

routing-off = Desactivado

routing-name = Nome

routing-add-outproxy = Engadir outproxy

routing-outproxies-max = Podes engadir ata { $count } outproxies.

routing-foot = Funciona con i2pd ou Java I2P, con SAM activado.

routing-health-untried = Sen probar

routing-health-resting = En pausa { $minutes } min

routing-health-failing = Falla

routing-health-ok = Vai ben

routing-health-ok-except = Vai ben, agás os portos: { $ports }

routing-health-refuses = Rexeita os portos: { $ports }

routing-health-unreached = Aínda sen contactar

routing-notice-router-unreachable = O router I2P non responde.

routing-notice-sam-refused = Nese porto non hai un router I2P.

routing-notice-sam-too-old = O router I2P é vello de máis para Vector.

routing-notice-sam-auth-required = O router I2P pide un contrasinal.

routing-notice-sam-auth-failed = O router I2P rexeitou o contrasinal.

routing-notice-session-failed = O router I2P non puido abrir unha sesión.

routing-notice-session-lost = Reconectando con I2P.

routing-notice-tor-failed = Tor non se puido conectar.

routing-notice-not-starting = { $network } non arranca.

routing-notice-unnamed-not-starting = A rede non arranca.

routing-notice-stranded = «Só I2P» está activado e ningún dos teus relés está en I2P.

routing-notice-no-outproxy = Agora mesmo non responde ningún outproxy.

routing-new-address-toast = Xa se usa o novo enderezo I2P.

routing-port-auto = Auto

routing-i2p-only-ask = Activar «Só I2P»?

routing-i2p-only-ask-text = Ningún dos teus relés está en I2P. Activar «Só I2P» igualmente?

routing-i2p-only-ask-confirm = Activar

routing-outproxy-remove-ask = Quitar { $name }?

routing-outproxy-remove-text = Vector deixará de usar este outproxy.

routing-outproxies-reset-ask = Volver aos outproxies incluídos?

routing-outproxies-reset-own = Quitaranse os que engadiches ti.

routing-outproxies-reset-order = Volverán á súa orde inicial.

routing-address-copied = Enderezo copiado

routing-no-router = Ningún router I2P respondeu no porto { $port }.

routing-switch-i2p-ask = Cambiar a I2P?

routing-switch-i2p-text = { $reason } Cambiar igualmente?

routing-switch = Cambiar

routing-keep-realtime-ask = Manter a sesión da Mini App?

routing-keep-realtime-text = Conéctase directamente, fóra de { $network }.

routing-keep-realtime-end = Remátaa para que todo vaia por { $network }.

routing-keep = Manter

routing-end = Rematar

routing-bridges-add-apply = Engade as liñas das pontes e preme «Aplicar».

routing-bridges-add-save = Engade as liñas das pontes e preme «Gardar».

routing-bridges-enabling = Activando as pontes e reconectando…

routing-bridges-disabling = Desactivando as pontes e reconectando…

routing-bridges-applying = Aplicando e reconectando…

routing-bridges-saving = Gardando…

routing-bridges-enabled = Pontes activadas. Tor volveu conectarse.

routing-bridges-disabled = Pontes desactivadas. Tor volveu conectarse directamente.

routing-bridges-on = Pontes activadas. Tor conectarase a través delas.

routing-bridges-off = Pontes desactivadas. Tor conectarase directamente.

routing-bridges-saved = Pontes gardadas. Tor xa as vai usar.

routing-bridges-applied = Pontes aplicadas. Tor volveu conectarse.

routing-port-range = Escribe un porto do 1 ao 65535.

routing-pref-not-loaded = Aínda non se cargou a rede que escolliches.

routing-change-before-login = Aquí só se pode cambiar a rede antes de iniciar sesión.

routing-finish-signer = Antes remata ou cancela a conexión co asinador.

routing-end-call = Remata a chamada para cambiar de rede.

routing-save-failed = Non se puido gardar a rede escollida. Valerá só ata que se reinicie Vector.

routing-alias-needs-network = Usa Tor ou I2P para comprobar este enderezo.

routing-alias-own-relays = Vector só busca estes enderezos para os teus propios relés.

routing-tor-before-login = Aquí só se pode activar ou desactivar Tor antes de iniciar sesión.

routing-circuit-timeout = O circuíto tardou de máis en responder (20 s)
