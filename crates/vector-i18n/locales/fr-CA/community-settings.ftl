### fr-CA: machine-drafted, awaiting review by native speakers.

### Paramètres d’une communauté : ses pages et leurs sections.

## Pages

community-settings-page-overview = Vue d’ensemble
community-settings-page-relays = Relais
community-settings-page-roles = Rôles
community-settings-page-bans = Bannissements
community-settings-page-audit = Journal d’audit

## Sections inside the pages. Each section's .keys are the words a search finds it by, separated by spaces.

community-settings-section-identity = Icône et nom
    .keys = icône avatar logo photo image nom titre renommer
community-settings-section-banner = Bannière
    .keys = bannière couverture en-tête illustration arrière-plan fond photo image
community-settings-section-description = Description
    .keys = description à propos bio résumé présentation
community-settings-section-system-messages = Messages système
    .keys = messages système arrivée départ rejoint quitté bienvenue salon
community-settings-section-landing-channel = Salon d’accueil
    .keys = salon accueil premier début nouveaux membres règles bienvenue vérification captcha intégration
community-settings-section-relay-list = Relais d’hébergement
    .keys = relais serveurs hébergement réseau nostr
community-settings-section-voice-relays = Relais vocaux
    .keys = relais vocaux iroh appels audio
community-settings-section-ban-list = Membres bannis
    .keys = bannissements bannis débannir bloqués exclus retirés
community-settings-section-audit-list = Journal d’audit
    .keys = audit journal historique modifications actions qui quand registre

## Checking a relay address as it's added

community-settings-relay-invalid = Ce n’est pas une adresse de relais.
community-settings-relay-scheme = Utilisez wss://, ou ws:// pour une adresse .onion ou .i2p.
community-settings-relay-listed = Ce relais figure déjà dans la liste.
community-settings-voice-relay-scheme = Un relais vocal est une adresse https://.
# $count is the most voice relays a community can list.
community-settings-voice-relays-max = { $count ->
    [one] { $count } relais vocal au maximum.
    [many] { $count } relais vocaux au maximum.
   *[other] { $count } relais vocaux au maximum.
}

## Overview

# A tag on an icon or banner picked but not saved yet
community-settings-new = Nouveau
community-settings-add-banner = Ajouter une bannière
community-settings-no-banner = Aucune bannière
community-settings-change-icon = Changer l’icône
community-settings-change-banner = Changer la bannière
community-settings-remove = Retirer
community-settings-remove-banner = Retirer la bannière
community-settings-name = Nom de la communauté
community-settings-icon-hint = L’icône s’affiche dans la barre latérale et à côté de chaque invitation. Les images carrées se recadrent le mieux.
community-settings-description-hint = De quoi parle cette communauté
community-settings-system-messages = Messages d’arrivée et de départ
community-settings-system-messages-hint = Dans un salon privé, seuls les membres qui peuvent le lire les voient.
community-settings-landing = Où commencent les nouveaux membres
community-settings-landing-hint = Il s’ouvre en premier après l’arrivée, jusqu’à ce qu’ils choisissent un autre salon.
community-settings-landing-first = Premier salon qu’ils peuvent lire
community-settings-system-messages-off = Désactivés

## Relays

community-settings-auth-tip = Ce que signifie AUTH
community-settings-add = Ajouter
community-settings-no-relays = Aucun relais enregistré pour cette communauté.
community-settings-iroh-relays = Utilise les relais publics d’iroh, gérés par n0.
community-settings-learn-more = En savoir plus
community-settings-relays-lede = Chaque message, salon et liste de membres de cette communauté vit sur ces relais, chiffré de bout en bout.
community-settings-relays-hint = Un nouveau relais est vérifié et reçoit tout l’historique de la communauté avant que quiconque s’y déplace, et les anciens relais indiquent aux membres où tout le monde est allé.
# Tag on a relay that asks members to sign in before reading. Shown in capitals.
community-settings-relay-auth = Auth
community-settings-voice-relays-lede = Les salons vocaux se connectent via ces relais, chiffrés de bout en bout. Chaque relais voit d’où les participants se connectent.

## Bans

community-settings-no-matches = Aucun résultat.
community-settings-no-bans = Personne n’est banni de cette communauté.
# $count is how many banned members the list shows.
community-settings-select-all = Tout sélectionner ({ $count })
# $count is how many banned members the list shows.
community-settings-deselect-all = Tout désélectionner ({ $count })
# $count is how many banned members match the search.
community-settings-select-matches = Sélectionner les résultats ({ $count })
# $count is how many banned members match the search.
community-settings-deselect-matches = Désélectionner les résultats ({ $count })
community-settings-bans-lede = Un membre banni est réduit au silence partout dans cette communauté et ne peut pas la rejoindre de nouveau tant qu’il n’est pas débanni.
# How full the ban list is. $count is how many are banned, $max the most it holds.
community-settings-bans-count = { $count } sur { $max }
community-settings-unban-all = Tout débannir
# $count is how many selected members the button unbans.
community-settings-unban = Débannir { $count }
# $count is how many members are being unbanned.
community-settings-unbanning = Débannissement de { $count }…
# $count is how many banned members are selected.
community-settings-selected = { $count ->
    [one] { $count } membre sélectionné
    [many] { $count } membres sélectionnés
   *[other] { $count } membres sélectionnés
}
community-settings-clear = Effacer

## Audit Log

community-settings-audit-reading = Lecture de l’historique de cette communauté…
community-settings-audit-empty = Rien ne s’est encore passé ici.
community-settings-show-more = Afficher plus
community-settings-audit-compacted = Une partie de l’historique antérieur à un renouvellement des clés est illisible, car cet appareil n’était pas encore dans la communauté.
community-settings-sync-report = Rapport de synchronisation
community-settings-refresh = Actualiser
community-settings-audit-lede = Chaque modification de cette communauté, signée par son auteur.

## The save bar

# $percent is how much of an upload has gone.
community-settings-saving-progress = Enregistrement { $percent } %
community-settings-saving = Enregistrement…
community-settings-save-before-closing = Enregistrez ou réinitialisez vos modifications avant de fermer
community-settings-unsaved = Vous avez des modifications non enregistrées
community-settings-reset = Réinitialiser
community-settings-save = Enregistrer les modifications

# The title over the pages when the community has no name
community-settings-unnamed = Communauté

## Sync Report, an Advanced-mode diagnostic. Its findings stay in English, as in the copied report.

community-settings-report-reading = Lecture du plan de contrôle…
community-settings-report-flagged = À examiner
community-settings-report-full = Rapport complet
community-settings-report-lede = Comment cet appareil lit la communauté. Versions et ID courts uniquement, sans risque à partager.
community-settings-report-close = Fermer
community-settings-report-copy = Copier le rapport

## Leaving or deleting a community

community-settings-not-deleted = Non supprimée
community-settings-not-deleted-text = Le nom ne correspondait pas, rien n’a donc été modifié.
community-settings-delete-failed = Échec de la suppression
community-settings-leave-failed = Échec du départ

## Relays

community-settings-auth-title = Ce relais utilise AUTH
community-settings-auth-text = Les relais AUTH demandent à chaque application de se connecter avec sa clé Nostr. Vector se connecte en tant que vous, donc le relais peut relier votre npub à cette communauté à chaque connexion. Sans AUTH, le relais ne voit cette communauté qu’à travers les clés anonymes de Concord.

    Pour des connexions plus rapides et plus de confidentialité, utilisez des relais sans AUTH.
# $max is the most relays a community can have.
community-settings-relays-max = { $max } relais au maximum.
community-settings-relays-checking = Vérification des nouveaux relais
community-settings-relay-refused = Ce relais ne peut pas héberger la communauté
# $relay is the relay's address.
community-settings-relay-cant-hold = { $relay } ne peut pas héberger cette communauté.
community-settings-move-title = Avant le déplacement de cette communauté
# <br> is a line break. $cautions is each caution, already set out as paragraphs.
community-settings-move-text = { $cautions }<br><br>Déplacer quand même?
community-settings-move-anyway = Déplacer quand même
community-settings-moving = Déplacement vers les nouveaux relais
community-settings-moved = Tout le monde suivra la communauté vers ses nouveaux relais
community-settings-moved-gaps = Déplacée, avec quelques lacunes
community-settings-unban-failed = Échec du débannissement
community-settings-report-copied = Rapport de synchronisation copié
community-settings-report-unread = Le rapport n’a pas pu être lu.
community-settings-audit-unread = Le journal d’audit n’a pas pu être lu.

## What could go wrong moving to these relays. $relays is a list of relay addresses and
## $count how many there are.

# $relays lists the relays, in bold.
community-settings-caution-throttled = { $relays } a ralenti une courte rafale d’événements de test. Une communauté sur un relais à débit limité peut perdre des messages et se désynchroniser quand l’activité est forte.
# $relays lists the relays and $count is how many.
community-settings-caution-tor = { $count ->
    [one] { $relays } n’est joignable que via Tor. Les membres qui utilisent Vector en mode Standard ou I2P ne l’atteindront pas.
    [many] { $relays } ne sont joignables que via Tor. Les membres qui utilisent Vector en mode Standard ou I2P ne les atteindront pas.
   *[other] { $relays } ne sont joignables que via Tor. Les membres qui utilisent Vector en mode Standard ou I2P ne les atteindront pas.
}
# $relays lists the relays and $count is how many. Every relay is Tor-only.
community-settings-caution-tor-last = { $count ->
    [one] { $relays } n’est joignable que via Tor. Les membres qui utilisent Vector en mode Standard ou I2P ne l’atteindront pas, et sans autre relais ils perdraient cette communauté.
    [many] { $relays } ne sont joignables que via Tor. Les membres qui utilisent Vector en mode Standard ou I2P ne les atteindront pas, et sans autre relais ils perdraient cette communauté.
   *[other] { $relays } ne sont joignables que via Tor. Les membres qui utilisent Vector en mode Standard ou I2P ne les atteindront pas, et sans autre relais ils perdraient cette communauté.
}
# $relays lists the relays and $count is how many.
community-settings-caution-i2p = { $count ->
    [one] { $relays } n’est joignable que via I2P. Les membres qui utilisent Vector en mode Standard ou Tor ne l’atteindront pas.
    [many] { $relays } ne sont joignables que via I2P. Les membres qui utilisent Vector en mode Standard ou Tor ne les atteindront pas.
   *[other] { $relays } ne sont joignables que via I2P. Les membres qui utilisent Vector en mode Standard ou Tor ne les atteindront pas.
}
# $relays lists the relays and $count is how many. Every relay is I2P-only.
community-settings-caution-i2p-last = { $count ->
    [one] { $relays } n’est joignable que via I2P. Les membres qui utilisent Vector en mode Standard ou Tor ne l’atteindront pas, et sans autre relais ils perdraient cette communauté.
    [many] { $relays } ne sont joignables que via I2P. Les membres qui utilisent Vector en mode Standard ou Tor ne les atteindront pas, et sans autre relais ils perdraient cette communauté.
   *[other] { $relays } ne sont joignables que via I2P. Les membres qui utilisent Vector en mode Standard ou Tor ne les atteindront pas, et sans autre relais ils perdraient cette communauté.
}

## Changing a community's icon or banner

community-art-upload-stopped = Le téléversement s’est arrêté
community-art-icon-failed = Impossible de mettre à jour l’icône
community-art-pick-icon = Choisir l’icône de la communauté
community-art-pick-image = Choisir une image
community-art-unreadable = Cette image n’a pas pu être lue
