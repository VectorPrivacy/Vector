### es: machine-drafted, awaiting review by native speakers.

server-notice-offline = Vector no pudo conectar con este servidor recientemente. Las subidas se dirigen a otro hasta que responda de nuevo.
server-notice-maxed = Se agotó una cuota de este servidor. Las subidas se dirigen a otro hasta que se libere.
server-notice-no-access = Este servidor no aceptará subidas de tu cuenta.
server-notice-disabled = Desactivado — las subidas no se dirigen aquí.
server-remove = Quitar
server-add-failed = No se pudo añadir el servidor
server-disable = Desactivar
server-enable = Activar
server-latency = Latencia
server-upload = Subida
server-best = Mejor
server-unit-ms = ms
server-unit-mbits = Mbit/s
server-mbits = { $speed } Mbit/s
server-uploads = { $count ->
    [one] { $count } subida
    [many] { $count } de subidas
   *[other] { $count } subidas
}
server-speed-of-last = { $count ->
    [one] Velocidad de tu última subida
    [many] Velocidad de tus últimas { $count } de subidas
   *[other] Velocidad de tus últimas { $count } subidas
}
server-meter-of = de { $size }
server-accepts-up-to = Acepta archivos de hasta { $size }.
server-no-access = Sin acceso
server-member = Miembro
server-your-plan = Tu plan
server-per-file = por archivo
server-storage = Almacenamiento
server-files = { $count ->
    [one] { $count } archivo
    [many] { $count } de archivos
   *[other] { $count } archivos
}
server-today = Hoy
server-resets = se reinicia a las 00:00 UTC
server-caps-title = Lo que hemos aprendido
server-caps-blurb = Este servidor no dice qué acepta, así que Vector aprende mientras envías: el archivo más grande que ha aceptado de cada tipo y los tipos que ha rechazado. Las subidas se dirigen automáticamente al servidor más adecuado.
server-caps-loading = Cargando…
server-caps-error = No se pudieron cargar los datos de capacidades.
server-caps-none = Aún no hay datos de capacidades. Vector aprende los tipos de archivo y límites de tamaño de cada servidor a medida que envías archivos.
server-caps-accepts = Acepta
server-caps-limited = Con límite de tamaño
server-caps-rejects = Rechaza
server-cap-encrypted = Cifrado
    .tip = Probado con datos de chat cifrados
server-cap-public = Público
    .tip = Probado con subidas públicas (avatar, banner, etc.)
server-cap-max = máx. { $size }
server-cap-rejects-from = rechaza ≥ { $size }

## Why a media server couldn't be added or changed

server-exists = El servidor ya existe
server-not-found = Servidor no encontrado
server-is-default = No se puede añadir un servidor predeterminado como personalizado
