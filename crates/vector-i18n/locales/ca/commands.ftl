### El selector d’ordres amb / i les ordres integrades a Vector.

## Què fa cada ordre integrada. $colour és «colour» o «color», segons l’ortografia del lector,
## i $colours el seu plural; un altre idioma pot fer servir la seva pròpia paraula.

command-text-arg = El missatge que vols acolorir
command-message-arg = Què dir abans
command-rainbow = Envia el teu missatge en colors de l’arc de Sant Martí
command-gradient = Fes que el teu missatge passi d’un color a un altre
command-gradient-from = El color amb què comença: un nom o #hex
command-gradient-to = El color amb què acaba: un nom o #hex
command-colour = Envia el teu missatge d’un sol color
command-colour-arg = El seu color: un nom o #hex
command-time = Una hora que tothom veu en el seu fus horari
command-time-arg = Com «friday 8pm» o «in 2 hours»
command-face = Afegeix { $face } al teu missatge
command-coinflip = Llança una moneda: cara o creu
command-coinflip-heads = 🪙 Moneda: **Cara**
command-coinflip-tails = 🪙 Moneda: **Creu**
command-translate = Tradueix el missatge i edita’l abans d’enviar-lo
command-translate-language = Un idioma o el seu codi, com «ja» o «alemany»
command-translate-text = Què vols traduir
command-translate-unknown = /translate: Vector no pot traduir a «{ $language }»

## Quan els arguments d’una ordre no encaixen. $name és el nom de l’argument.

command-arg-too-long = «{ $name }» és massa llarg (màxim 1024 caràcters)
command-arg-whole-number = «{ $name }» ha de ser un nombre enter
command-arg-number = «{ $name }» ha de ser un nombre
command-arg-bool = «{ $name }» ha de ser true o false
command-arg-user = «{ $name }» ha de ser un usuari (npub)
command-arg-choice = «{ $name }» ha de ser un d’aquests: { $choices }
command-arg-colour = «{ $name }» ha de ser un nom de color o #hex
command-arg-missing = Falta l’argument obligatori «{ $name }»
command-unclosed-quote = Cometes sense tancar a /{ $command }
command-error = /{ $command }: { $error }

## El selector

command-loading-bots = { $count ->
    [one] Carregant { $count } bot…
   *[other] Carregant { $count } bots…
}
command-finding-bots = Cercant bots…
command-recent = Usats recentment
command-checking-updates = Cercant actualitzacions
command-using = Usant <b>{ $command }</b> amb <bot>{ $bot }</bot>
