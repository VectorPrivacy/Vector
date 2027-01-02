### es-419: machine-drafted, awaiting review by native speakers.

server-notice-offline = Vector no pudo conectarse con este servidor recientemente. Los archivos se suben a otro hasta que vuelva a responder.
server-notice-maxed = Se agotó la cuota de este servidor. Los archivos se suben a otro hasta que se libere.
server-notice-no-access = Este servidor no acepta archivos de tu cuenta.
server-notice-disabled = Desactivado: aquí no se suben archivos.
server-remove = Quitar
server-add-failed = No se pudo agregar el servidor
server-disable = Desactivar
server-enable = Activar
server-latency = Latencia
server-upload = Carga
server-best = Mejor
server-unit-ms = ms
server-unit-mbits = Mbit/s
server-mbits = { $speed } Mbit/s
server-uploads = { $count ->
    [one] { $count } archivo subido
    [many] { $count } de archivos subidos
   *[other] { $count } archivos subidos
}
server-speed-of-last = { $count ->
    [one] Velocidad de tu última carga
    [many] Velocidad de tus últimas { $count } de cargas
   *[other] Velocidad de tus últimas { $count } cargas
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
server-caps-title = Lo que sabemos hasta ahora
server-caps-blurb = Este servidor no dice qué acepta, así que Vector aprende mientras envías: el archivo más grande que aceptó de cada tipo y los tipos que rechazó. Cada archivo se envía automáticamente al servidor más adecuado.
server-caps-loading = Cargando…
server-caps-error = No se pudieron cargar los datos del servidor.
server-caps-none = Aún no hay datos. Vector aprende qué tipos y tamaños de archivo acepta cada servidor a medida que envías archivos.
server-caps-accepts = Acepta
server-caps-limited = Con límite de tamaño
server-caps-rejects = Rechaza
server-cap-encrypted = Cifrado
    .tip = Probado con datos de chat cifrados
server-cap-public = Público
    .tip = Probado con archivos públicos (avatar, banner, etc.)
server-cap-max = máx. { $size }
server-cap-rejects-from = rechaza ≥ { $size }

## Why a media server couldn't be added or changed

server-exists = El servidor ya existe
server-not-found = Servidor no encontrado
server-is-default = No se puede agregar un servidor predeterminado como personalizado
