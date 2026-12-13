### La pestanya Polítiques de la consola de Moderació: regles automàtiques, les seves plantilles i la previsualització.

## Sensibilitat: què cal per activar una regla

policies-relaxed = Relaxada
    .desc = Dues coincidències en un mateix missatge abans de dir res, amb menys confiança.
policies-balanced = Equilibrada
    .desc = Una coincidència n’hi ha prou, amb la confiança pròpia d’aquesta plantilla.
policies-strict = Estricta
    .desc = Una coincidència n’hi ha prou, amb més confiança.
policies-sensitivity = Sensibilitat
policies-sensitivity-intro = La sensibilitat defineix què cal per activar una regla i com de fiable és el resultat.
policies-sensitivity-relaxed = Relaxada: dues coincidències en un missatge, amb menys confiança.
policies-sensitivity-balanced = Equilibrada: una coincidència, amb la confiança pròpia de la plantilla.
policies-sensitivity-strict = Estricta: una coincidència, amb més confiança.

## Per què encara no es pot previsualitzar una política

policies-not-ready = Aquesta política encara no està a punt.
policies-no-rules = Afegeix almenys una regla abans de previsualitzar.
policies-no-domains = Una de les teves regles no té cap domini.
policies-no-words = Una de les teves regles no té cap paraula.
policies-invalid = Aquesta política no és vàlida.
policies-save-failed = No s’ha pogut desar la política

## La llista de polítiques

policies-builtin = Valors predeterminats de Vector
policies-builtin-running = Vigilant onades d’atacs massius · activa
policies-builtin-replaced = Substituïda per la teva pròpia versió a continuació.
policies-inspect = Mira les regles
policies-active = { $count ->
    [one] { $count } regla · activa
   *[other] { $count } regles · actives
}
policies-paused = { $count ->
    [one] { $count } regla · en pausa
   *[other] { $count } regles · en pausa
}
policies-not-running = No s’executa: { $reason }
policies-not-running-invalid = No s’executa: no és vàlida

## Plantilles i l’editor

policies-templates = Comença amb una plantilla
policies-catches = Detecta: { $example }
policies-after-another = només quan s’activa una altra regla
policies-no-channels = Aquesta comunitat no té canals.
policies-loading-channels = Carregant els canals…
policies-words-placeholder = una paraula per línia
policies-spoiler-placeholder = Filtre d’espòilers

## La previsualització

policies-preview-failed = No està a punt: { $reason }
policies-preview-head = Durant els últims 7 dies això hauria marcat { $count ->
    [one] <b>{ $count }</b> membre
   *[other] <b>{ $count }</b> membres
} i hauria citat { $cited ->
    [one] <b>{ $cited }</b> missatge
   *[other] <b>{ $cited }</b> missatges
}.
policies-preview-nothing = { $count ->
    [one] S’ha comprovat amb { $count } missatge i res ha activat aquesta regla. Normalment és bona notícia, però també vol dir que la previsualització no et pot dir si la regla funciona. Prova una paraula que sàpigues que algú ha fet servir.
   *[other] S’ha comprovat amb { $count } missatges i res ha activat aquesta regla. Normalment és bona notícia, però també vol dir que la previsualització no et pot dir si la regla funciona. Prova una paraula que sàpigues que algú ha fet servir.
}
policies-shielded-name = { $count ->
    [one] { $name } ({ $count } missatge)
   *[other] { $name } ({ $count } missatges)
}
policies-shielded = { $count ->
    [one] { $count } membre de confiança també ha coincidit amb aquesta regla i només s’ha salvat per la seva reputació: { $names }. Si aquesta regla és per als atacants, està agafant converses normals.
   *[other] { $count } membres de confiança també han coincidit amb aquesta regla i només s’han salvat per la seva reputació: { $names }. Si aquesta regla és per als atacants, està agafant converses normals.
}
policies-unchecked = No comprovat aquí: { $rules }
policies-suspected = { $score } · sospitós
policies-provable = { $score } · demostrable
policies-checking = Comprovant l’historial real…
policies-preview = Previsualitza amb l’historial real
policies-enable = Activa aquesta política
policies-preview-first = Previsualitza abans d’activar
