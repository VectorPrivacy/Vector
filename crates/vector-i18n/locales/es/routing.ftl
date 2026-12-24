### es: machine-drafted, awaiting review by native speakers.

routing-standard = Estándar
routing-in-use = En uso
routing-choose = Elige cómo se conecta Vector.
routing-missing = Esta versión no incluye { $network }.
routing-direct-note = Se conecta directamente a relés y servidores.
routing-connected = Conectado.
routing-bootstrapping-at = Iniciando { $percent } %…
routing-bootstrapping = Iniciando…
routing-failed = No se pudo iniciar.
routing-starting = Iniciando…
routing-connected-inside = Conectado solo dentro de I2P.
routing-finding-router = Buscando tu router…
routing-building-tunnels = Construyendo túneles…
routing-not-in-use = Sin usar.
routing-held-call = Termina la llamada para cambiar de red.
routing-held-tor = Espera a que Tor termine de conectarse.
routing-retrying-in = Reintentando en { $seconds } s.
routing-retry-now = Reintentar ahora
routing-retry = Reintentar
routing-choose-title = Elige una red
routing-tor-title = Pasar el tráfico por Tor
routing-direct-title = Conexión directa
routing-route-through = Pasar el tráfico por { $network }
routing-spoken-connected = { $network } conectado.
routing-spoken-failed = { $network } no se pudo iniciar.
routing-spoken-connecting = Conectando { $network }.
routing-visit-tor = Visitar torproject.org
routing-use = Usar { $network }

## Tor

routing-tor-external = Usar Tor en ejecución
routing-save = Guardar
routing-find = Buscar
routing-port = Puerto
routing-found-tor-browser = Se encontró Tor Browser en el puerto { $port }.
routing-found-tor = Se encontró Tor en el puerto { $port }.
routing-no-tor = No se encontró Tor. Abre Tor Browser o inicia tor.
routing-bridges = Usar puentes
routing-multi-circuit = Multicircuito
routing-bridges-none = No hay puentes configurados.
routing-bridges-count = { $count ->
    [one] { $count } puente configurado
    [many] { $count } de puentes configurados
   *[other] { $count } puentes configurados
}
routing-obfs4-missing = Los puentes obfs4 necesitan obfs4proxy. No podrás guardar hasta que lo instales.
routing-bridges-hint = Un puente por línea. Recomendamos obfs4, que sortea los bloqueos. Para puentes privados también vale el formato simple «IP:puerto huella».
routing-bridges-get = Consigue puentes en bridges.torproject.org.
routing-apply-reconnect = Aplicar y reconectar
routing-circuit-new-tip = Construir un circuito nuevo
routing-circuit-new = Nuevo
routing-circuits = Circuitos
routing-circuit-active = Circuito activo
routing-circuits-external = Los circuitos los crea ese Tor. «Nuevo» le da uno nuevo a cada servidor.
routing-circuits-active = { $count ->
    [one] circuito activo
    [many] circuitos activos
   *[other] circuitos activos
}
routing-circuits-across = { $hosts ->
    [one] en { $hosts } servidor. El circuito de cada uno está en su información.
    [many] en { $hosts } de relés y servidores. El circuito de cada uno está en su información.
   *[other] en { $hosts } relés y servidores. El circuito de cada uno está en su información.
}
routing-circuit-building = Construyendo circuito…
routing-circuit-failed = Falló: { $error }
routing-circuit-none = Ningún circuito activo.
routing-hop-guard = Guardia
routing-hop-middle = Intermedio
routing-hop-exit = Salida
routing-hop-onion = Onion
routing-hop-rendezvous = Encuentro
routing-hop-bridge = { $position } · Puente

## I2P

routing-connection = Conexión
routing-test = Probar
routing-router = Router
routing-signs-in-as = Inicia sesión como { $user }.
routing-remove = Quitar
routing-sam-password = Contraseña SAM
routing-username = Nombre de usuario
routing-password = Contraseña
routing-add-sam-password = Añadir contraseña SAM
routing-address = Dirección
routing-address-account = tus relés
routing-address-shared = otros servidores
routing-new-address = Nueva dirección
routing-renew = Renovar
routing-i2p-only = Solo I2P
routing-stranded = Ninguno de tus relés está en I2P.
routing-open-network = Red abierta
routing-only-note = Solo servidores I2P y las direcciones I2P que hayas añadido.
routing-outproxies = Outproxies
routing-reset = Restablecer
routing-move-up = Subir
routing-move-down = Bajar
routing-stale = Último estado conocido: I2P no está conectado.
routing-on = Sí
routing-off = No
routing-name = Nombre
routing-add-outproxy = Añadir outproxy
routing-outproxies-max = Puedes añadir hasta { $count } outproxies.
routing-foot = Funciona con i2pd o Java I2P con SAM activado.
routing-health-untried = Sin probar
routing-health-resting = En reposo { $minutes } min
routing-health-failing = Fallando
routing-health-ok = OK
routing-health-ok-except = OK, salvo el puerto { $ports }
routing-health-refuses = Rechaza el puerto { $ports }
routing-health-unreached = Aún sin conexión

## Notices

routing-notice-router-unreachable = El router I2P no responde.
routing-notice-sam-refused = Ese puerto no es un router I2P.
routing-notice-sam-too-old = Router I2P demasiado antiguo para Vector.
routing-notice-sam-auth-required = El router I2P pide una contraseña.
routing-notice-sam-auth-failed = El router I2P ha rechazado la contraseña.
routing-notice-session-failed = El router I2P no pudo abrir una sesión.
routing-notice-session-lost = Reconectando a I2P.
routing-notice-tor-failed = Tor no pudo conectarse.
routing-notice-not-starting = { $network } no arranca.
routing-notice-unnamed-not-starting = La red no arranca.
routing-notice-stranded = «Solo I2P» está activado y ninguno de tus relés está en I2P.
routing-notice-no-outproxy = Ningún outproxy está disponible ahora.

## Popups, toasts and notes

routing-new-address-toast = Nueva dirección I2P en uso.
routing-port-auto = Auto
routing-i2p-only-ask = ¿Activar «Solo I2P»?
routing-i2p-only-ask-text = Ninguno de tus relés está en I2P. ¿Activar «Solo I2P» de todos modos?
routing-i2p-only-ask-confirm = Activar
routing-outproxy-remove-ask = ¿Quitar { $name }?
routing-outproxy-remove-text = Vector dejará de usar este outproxy.
routing-outproxies-reset-ask = ¿Usar los outproxies integrados?
routing-outproxies-reset-own = Se quitan tus propios outproxies.
routing-outproxies-reset-order = Se restablece el orden original.
routing-address-copied = Dirección copiada
routing-no-router = Ningún router I2P ha respondido en el puerto { $port }.
routing-switch-i2p-ask = ¿Cambiar a I2P?
routing-switch-i2p-text = { $reason } ¿Cambiar de todos modos?
routing-switch = Cambiar
routing-keep-realtime-ask = ¿Mantener tu sesión de Mini App?
routing-keep-realtime-text = Se conecta directamente, fuera de { $network }.
routing-keep-realtime-end = Termínala para mantener todo en { $network }.
routing-keep = Mantener
routing-end = Terminar
routing-bridges-add-apply = Añade líneas de puentes y pulsa Aplicar.
routing-bridges-add-save = Añade líneas de puentes y pulsa Guardar.
routing-bridges-enabling = Activando puentes, reconectando…
routing-bridges-disabling = Desactivando puentes, reconectando…
routing-bridges-applying = Aplicando y reconectando…
routing-bridges-saving = Guardando…
routing-bridges-enabled = Puentes activados. Tor se ha reconectado.
routing-bridges-disabled = Puentes desactivados. Tor se ha reconectado directamente.
routing-bridges-on = Puentes activados. Tor se conectará a través de ellos.
routing-bridges-off = Puentes desactivados. Tor se conectará directamente.
routing-bridges-saved = Puentes guardados. Tor los usará.
routing-bridges-applied = Puentes aplicados. Tor se ha reconectado.
routing-port-range = Introduce un puerto del 1 al 65535.

## Why a network change was refused

routing-pref-not-loaded = La configuración de red aún no se ha cargado.
routing-change-before-login = La red solo se puede cambiar aquí antes de iniciar sesión.
routing-finish-signer = Termina o cancela primero la conexión del firmante.
routing-end-call = Termina la llamada para cambiar de red.
routing-save-failed = No se pudo guardar la red elegida. Se aplica hasta que Vector se reinicie.
routing-alias-needs-network = Usa Tor o I2P para comprobar esta dirección.
routing-alias-own-relays = Vector las busca solo para tus propios relés.
routing-tor-before-login = Tor solo se puede activar aquí antes de iniciar sesión.
routing-circuit-timeout = Se agotó el tiempo al preparar el circuito (20 s)
