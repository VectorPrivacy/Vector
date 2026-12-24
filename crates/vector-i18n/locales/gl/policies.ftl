### gl: machine-drafted, awaiting review by native speakers.

policies-relaxed = Relaxada
    .desc = Fan falta dúas coincidencias nunha mesma mensaxe para que avise, e a certeza é menor.

policies-balanced = Equilibrada
    .desc = Abonda cunha coincidencia, coa certeza propia deste modelo.

policies-strict = Estrita
    .desc = Abonda cunha coincidencia, e a certeza é maior.

policies-sensitivity = Sensibilidade

policies-sensitivity-intro = A sensibilidade marca canto fai falta para que salte unha regra e que certeza ten o resultado.

policies-sensitivity-relaxed = Relaxada: dúas coincidencias nunha mesma mensaxe, con menos certeza.

policies-sensitivity-balanced = Equilibrada: unha coincidencia, coa certeza propia do modelo.

policies-sensitivity-strict = Estrita: unha coincidencia, con máis certeza.

policies-not-ready = Esta política aínda non está lista.

policies-no-rules = Engade polo menos unha regra para ver a vista previa.

policies-no-domains = Unha das regras non ten ningún dominio.

policies-no-words = Unha das regras non ten ningunha palabra.

policies-invalid = Esta política non é válida.

policies-save-failed = Non se puido gardar a política

policies-builtin = Predeterminada de Vector

policies-builtin-running = Vixiando posibles asaltos · activa

policies-builtin-replaced = Substituída pola túa propia versión, máis abaixo.

policies-inspect = Ver as regras

policies-active = { $count ->
    [one] { $count } regra · activa
   *[other] { $count } regras · activa
}

policies-paused = { $count ->
    [one] { $count } regra · en pausa
   *[other] { $count } regras · en pausa
}

policies-not-running = Non está activa: { $reason }

policies-not-running-invalid = Non está activa: non é válida

policies-templates = Empezar cun modelo

policies-catches = Detecta: { $example }

policies-after-another = só despois de que salte outra regra

policies-no-channels = Esta comunidade non ten canles.

policies-loading-channels = Cargando canles…

policies-words-placeholder = unha palabra por liña

policies-spoiler-placeholder = Filtro de spoilers

policies-preview-failed = Aínda non está lista: { $reason }

policies-preview-head = Nos últimos 7 días, isto tería sinalado a { $count ->
    [one] <b>{ $count }</b> membro
   *[other] <b>{ $count }</b> membros
} por { $cited ->
    [one] <b>{ $cited }</b> mensaxe
   *[other] <b>{ $cited }</b> mensaxes
}.

policies-preview-nothing = { $count ->
    [one] Revisouse { $count } mensaxe e a regra non saltou. Adoita ser bo sinal, pero tamén quere dicir que así non podes saber se a regra funciona. Proba cunha palabra que saibas que alguén usou.
   *[other] Revisáronse { $count } mensaxes e a regra non saltou ningunha vez. Adoita ser bo sinal, pero tamén quere dicir que así non podes saber se a regra funciona. Proba cunha palabra que saibas que alguén usou.
}

policies-shielded-name = { $count ->
    [one] { $name } ({ $count } mensaxe)
   *[other] { $name } ({ $count } mensaxes)
}

policies-shielded = { $count ->
    [one] A regra tamén saltou con { $count } membro de confianza, que só se librou pola súa traxectoria: { $names }. Se a regra é contra asaltos, está a coller conversas normais.
   *[other] A regra tamén saltou con { $count } membros de confianza, que só se libraron pola súa traxectoria: { $names }. Se a regra é contra asaltos, está a coller conversas normais.
}

policies-unchecked = Sen comprobar aquí: { $rules }

policies-suspected = { $score } · sospeita

policies-provable = { $score } · demostrable

policies-checking = Revisando o historial real…

policies-preview = Probar co historial real

policies-enable = Activar esta política

policies-preview-first = Proba antes de activar
