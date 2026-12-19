### es: machine-drafted, awaiting review by native speakers.

## Sensitivity

policies-relaxed = Relajada
    .desc = Dos coincidencias en un mismo mensaje antes de actuar, con menor confianza.
policies-balanced = Equilibrada
    .desc = Basta una coincidencia, con la confianza propia de esta plantilla.
policies-strict = Estricta
    .desc = Basta una coincidencia, con mayor confianza.
policies-sensitivity = Sensibilidad
policies-sensitivity-intro = La sensibilidad define cuánto hace falta para activar una regla y qué confianza tiene el resultado.
policies-sensitivity-relaxed = Relajada: dos coincidencias en un mensaje, con menor confianza.
policies-sensitivity-balanced = Equilibrada: una coincidencia, con la confianza propia de la plantilla.
policies-sensitivity-strict = Estricta: una coincidencia, con mayor confianza.

## Why a policy can't be previewed yet

policies-not-ready = Esta política aún no está lista.
policies-no-rules = Añade al menos una regla antes de previsualizar.
policies-no-domains = Una de tus reglas no tiene dominios.
policies-no-words = Una de tus reglas no tiene palabras.
policies-invalid = Esta política no es válida.
policies-save-failed = No se pudo guardar la política

## The policy list

policies-builtin = Predeterminadas de Vector
policies-builtin-running = Vigilando oleadas de raids · en ejecución
policies-builtin-replaced = Reemplazada por tu propia versión de abajo.
policies-inspect = Ver las reglas
policies-active = { $count ->
    [one] { $count } regla · activa
    [many] { $count } de reglas · activas
   *[other] { $count } reglas · activas
}
policies-paused = { $count ->
    [one] { $count } regla · en pausa
    [many] { $count } de reglas · en pausa
   *[other] { $count } reglas · en pausa
}
policies-not-running = Sin ejecutar: { $reason }
policies-not-running-invalid = Sin ejecutar: no válida

## Templates and the editor

policies-templates = Empezar desde una plantilla
policies-catches = Detecta: { $example }
policies-after-another = solo después de que se active otra regla
policies-no-channels = Esta comunidad no tiene canales.
policies-loading-channels = Cargando canales…
policies-words-placeholder = una palabra por línea
policies-spoiler-placeholder = Filtro de spoilers

## The preview

policies-preview-failed = No está lista: { $reason }
policies-preview-head = En los últimos 7 días esto habría marcado a { $count ->
    [one] <b>{ $count }</b> miembro
    [many] <b>{ $count }</b> de miembros
   *[other] <b>{ $count }</b> miembros
} y citado { $cited ->
    [one] <b>{ $cited }</b> mensaje
    [many] <b>{ $cited }</b> de mensajes
   *[other] <b>{ $cited }</b> mensajes
}.
policies-preview-nothing = { $count ->
    [one] Se comprobó con { $count } mensaje y nada activó esta regla. Suele ser buena noticia, aunque también significa que la vista previa no puede decirte si la regla funciona. Prueba una palabra que sepas que alguien ha usado.
    [many] Se comprobó con { $count } de mensajes y nada activó esta regla. Suele ser buena noticia, aunque también significa que la vista previa no puede decirte si la regla funciona. Prueba una palabra que sepas que alguien ha usado.
   *[other] Se comprobó con { $count } mensajes y nada activó esta regla. Suele ser buena noticia, aunque también significa que la vista previa no puede decirte si la regla funciona. Prueba una palabra que sepas que alguien ha usado.
}
policies-shielded-name = { $count ->
    [one] { $name } ({ $count } msj)
    [many] { $name } ({ $count } de msj)
   *[other] { $name } ({ $count } msj)
}
policies-shielded = { $count ->
    [one] { $count } miembro de confianza también coincidió con esta regla y se libró solo por su reputación: { $names }. Si esta regla es para raiders, está detectando conversación normal.
    [many] { $count } de miembros de confianza también coincidieron con esta regla y se libraron solo por su reputación: { $names }. Si esta regla es para raiders, está detectando conversación normal.
   *[other] { $count } miembros de confianza también coincidieron con esta regla y se libraron solo por su reputación: { $names }. Si esta regla es para raiders, está detectando conversación normal.
}
policies-unchecked = No comprobado aquí: { $rules }
policies-suspected = { $score } · sospechoso
policies-provable = { $score } · demostrable
policies-checking = Comprobando el historial real…
policies-preview = Previsualizar con el historial real
policies-enable = Activar esta política
policies-preview-first = Previsualiza antes de activar
