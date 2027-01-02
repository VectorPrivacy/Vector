### fr-CA: machine-drafted, awaiting review by native speakers.

### L’onglet Politiques de la console de modération : règles automatiques, modèles et aperçu.

## Sensitivity, how much it takes to trip a rule

policies-relaxed = Souple
    .desc = Deux détections dans un même message avant de réagir, avec une confiance plus faible.
policies-balanced = Équilibrée
    .desc = Une détection suffit, avec la confiance propre à ce modèle.
policies-strict = Stricte
    .desc = Une détection suffit, avec une confiance plus élevée.
policies-sensitivity = Sensibilité
policies-sensitivity-intro = La sensibilité détermine ce qu’il faut pour déclencher une règle, et le degré de confiance du résultat.
policies-sensitivity-relaxed = Souple : deux détections dans un même message, avec une confiance plus faible.
policies-sensitivity-balanced = Équilibrée : une détection, avec la confiance propre au modèle.
policies-sensitivity-strict = Stricte : une détection, avec une confiance plus élevée.

## Why a policy can't be previewed yet

policies-not-ready = Cette politique n’est pas encore prête.
policies-no-rules = Ajoutez au moins une règle avant l’aperçu.
policies-no-domains = L’une de vos règles ne contient aucun domaine.
policies-no-words = L’une de vos règles ne contient aucun mot.
policies-invalid = Cette politique n’est pas valide.
policies-save-failed = Impossible d’enregistrer la politique

## The policy list

policies-builtin = Règles de Vector
policies-builtin-running = Surveillance des vagues de raid · active
policies-builtin-replaced = Remplacée par votre propre version ci-dessous.
policies-inspect = Voir les règles
# $count is how many rules the policy has.
policies-active = { $count ->
    [one] { $count } règle · active
    [many] { $count } règles · active
   *[other] { $count } règles · active
}
# $count is how many rules the policy has.
policies-paused = { $count ->
    [one] { $count } règle · en pause
    [many] { $count } règles · en pause
   *[other] { $count } règles · en pause
}
# $reason is why the engine refused it, from the engine in English.
policies-not-running = Inactive : { $reason }
policies-not-running-invalid = Inactive : invalide

## Templates and the editor

# Shown in capitals
policies-templates = Partir d’un modèle
# $example is a message the template would catch.
policies-catches = Détecte : { $example }
policies-after-another = seulement après le déclenchement d’une autre règle
policies-no-channels = Cette communauté n’a aucun salon.
policies-loading-channels = Chargement des salons…
policies-words-placeholder = un mot par ligne
policies-spoiler-placeholder = Filtre anti-divulgâcheur

## The preview

# $reason is why the preview couldn't run.
policies-preview-failed = Pas prête : { $reason }
# $count is how many members it would have flagged, $cited how many messages it cited. The <b> parts are emphasised.
policies-preview-head = Au cours des 7 derniers jours, cela aurait signalé { $count ->
    [one] <b>{ $count }</b> membre
    [many] <b>{ $count }</b> membres
   *[other] <b>{ $count }</b> membres
} et relevé { $cited ->
    [one] <b>{ $cited }</b> message
    [many] <b>{ $cited }</b> messages
   *[other] <b>{ $cited }</b> messages
}.
# $count is how many messages were checked.
policies-preview-nothing = { $count ->
    [one] Vérifié sur { $count } message, et rien n’a déclenché cette règle. C’est généralement une bonne nouvelle, mais l’aperçu ne peut alors pas dire si la règle fonctionne. Essayez un mot que quelqu’un a certainement employé.
    [many] Vérifié sur { $count } messages, et rien n’a déclenché cette règle. C’est généralement une bonne nouvelle, mais l’aperçu ne peut alors pas dire si la règle fonctionne. Essayez un mot que quelqu’un a certainement employé.
   *[other] Vérifié sur { $count } messages, et rien n’a déclenché cette règle. C’est généralement une bonne nouvelle, mais l’aperçu ne peut alors pas dire si la règle fonctionne. Essayez un mot que quelqu’un a certainement employé.
}
# A trusted member the rule also caught. $name is who, $count how many of their messages.
policies-shielded-name = { $count ->
    [one] { $name } ({ $count } msg)
    [many] { $name } ({ $count } msg)
   *[other] { $name } ({ $count } msg)
}
# $count is how many trusted members matched, $names who, separated by commas.
policies-shielded = { $count ->
    [one] { $count } membre de confiance correspond aussi à cette règle et n’a été épargné que par son statut : { $names }. Si cette règle vise les auteurs de raids, elle attrape des conversations ordinaires.
    [many] { $count } membres de confiance correspondent aussi à cette règle et n’ont été épargnés que par leur statut : { $names }. Si cette règle vise les auteurs de raids, elle attrape des conversations ordinaires.
   *[other] { $count } membres de confiance correspondent aussi à cette règle et n’ont été épargnés que par leur statut : { $names }. Si cette règle vise les auteurs de raids, elle attrape des conversations ordinaires.
}
# $rules names the rules the preview couldn't check, separated by commas.
policies-unchecked = Non vérifié ici : { $rules }
# $score is how strongly the member was flagged.
policies-suspected = { $score } · suspecté
# $score is how strongly the member was flagged.
policies-provable = { $score } · avéré
policies-checking = Vérification de l’historique réel…
policies-preview = Aperçu sur l’historique réel
policies-enable = Activer cette politique
policies-preview-first = Prévisualiser avant d’activer
