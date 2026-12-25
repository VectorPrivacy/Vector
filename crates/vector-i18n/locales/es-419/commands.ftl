### es-419: machine-drafted, awaiting review by native speakers.

command-text-arg = El mensaje que quieres colorear
command-message-arg = Qué decir antes
command-rainbow = Envía tu mensaje en los colores del arcoíris
command-gradient = Haz que tu mensaje pase de un color a otro
command-gradient-from = El color con el que empieza: un nombre o #hex
command-gradient-to = El color con el que termina: un nombre o #hex
command-colour = Envía tu mensaje en un solo color
command-colour-arg = Su color: un nombre o #hex
command-time = Una hora que todos ven en su propia zona
command-time-arg = Como “friday 8pm” o “in 2 hours”
command-face = Agrega { $face } a tu mensaje
command-coinflip = Lanza una moneda: cara o cruz
command-coinflip-heads = 🪙 Lanzamiento de moneda: **Cara**
command-coinflip-tails = 🪙 Lanzamiento de moneda: **Cruz**
command-translate = Traduce tu mensaje y edítalo antes de enviarlo
command-translate-language = Un idioma o su código, como “ja” o “alemán”
command-translate-text = Qué quieres traducir
command-translate-unknown = /translate: Vector no puede traducir a “{ $language }”

command-arg-too-long = “{ $name }” es demasiado largo (máx. 1024 caracteres)
command-arg-whole-number = “{ $name }” debe ser un número entero
command-arg-number = “{ $name }” debe ser un número
command-arg-bool = “{ $name }” debe ser true o false
command-arg-user = “{ $name }” debe ser un usuario (npub)
command-arg-choice = “{ $name }” debe ser uno de estos: { $choices }
command-arg-colour = “{ $name }” debe ser un nombre de color o #hex
command-arg-missing = Falta el argumento obligatorio “{ $name }”
command-unclosed-quote = Comillas sin cerrar en /{ $command }
command-error = /{ $command }: { $error }

command-loading-bots = { $count ->
    [one] Cargando { $count } bot…
    [many] Cargando { $count } de bots…
   *[other] Cargando { $count } bots…
}
command-finding-bots = Buscando bots…
command-recent = Usados recientemente
command-checking-updates = Buscando actualizaciones
command-using = Usando <b>{ $command }</b> con <bot>{ $bot }</bot>
