### fr: machine-drafted, awaiting review by native speakers.
### Le sélecteur de commandes « / » et les commandes intégrées à Vector.

command-text-arg = Le message à mettre en { $colour }
command-message-arg = Ce qu’il faut dire avant
command-rainbow = Envoyer votre message dans les { $colours } de l’arc-en-ciel
command-gradient = Faire passer votre message d’une { $colour } à une autre
command-gradient-from = La { $colour } de départ¤: un nom ou #hex
command-gradient-to = La { $colour } d’arrivée¤: un nom ou #hex
command-colour = Envoyer votre message dans une seule { $colour }
command-colour-arg = Sa { $colour }¤: un nom ou #hex
command-time = Une heure que chacun voit dans son propre fuseau
command-time-arg = Comme “friday 8pm” ou “in 2 hours”
command-face = Ajouter { $face } à votre message
command-coinflip = Lancer une pièce¤: pile ou face
command-coinflip-heads = 🪙 Pile ou face¤: **Pile**
command-coinflip-tails = 🪙 Pile ou face¤: **Face**

## When a command's arguments don't fit

command-arg-too-long = « { $name } » est trop long (1024 caractères maximum)
command-arg-whole-number = « { $name } » doit être un nombre entier
command-arg-number = « { $name } » doit être un nombre
command-arg-bool = « { $name } » doit valoir true ou false
command-arg-user = « { $name } » doit être un utilisateur (npub)
command-arg-choice = « { $name } » doit être l’une de ces valeurs¤: { $choices }
command-arg-colour = « { $name } » doit être un nom de { $colour } ou #hex
command-arg-missing = Argument obligatoire « { $name } » manquant
command-unclosed-quote = Guillemet non fermé dans /{ $command }
command-error = /{ $command }¤: { $error }

## The picker

command-loading-bots = { $count ->
    [one] Chargement de { $count } bot…
   *[other] Chargement de { $count } bots…
}
command-finding-bots = Recherche de bots…
command-recent = Utilisées récemment
command-checking-updates = Recherche de mises à jour
command-using = Utilisation de <b>{ $command }</b> avec <bot>{ $bot }</bot>
