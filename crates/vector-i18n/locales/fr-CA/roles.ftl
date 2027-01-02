### fr-CA: machine-drafted, awaiting review by native speakers.

### Rôles de la communauté : la liste des rôles et les pages d’un rôle.

## Sections. Each section's .keys are the words a search finds it by, separated by spaces.

roles-section-role-list = Liste des rôles
    .keys = rôles rôle liste ordre rang créer permissions
roles-section-everyone-permissions = Permissions
    .keys = tout le monde everyone rôle permissions bannir expulser gérer
roles-section-role-display = Affichage
    .keys = rôle nom couleur accès salon portée
roles-section-role-permissions = Permissions
    .keys = rôle permissions bannir expulser gérer
roles-section-role-members = Membres
    .keys = rôle membres titulaires attribuer donner

## Permissions a role can hold. Each has a name and, in .desc, what it allows.

roles-perm-manage-community = Gérer la communauté
    .desc = Modifier le nom, l’icône et la description de la communauté.
roles-perm-manage-channels = Gérer les salons
    .desc = Créer, renommer et supprimer des salons.
roles-perm-manage-roles = Gérer les rôles
    .desc = Créer et modifier des rôles inférieurs au leur, et les attribuer aux membres.
roles-perm-create-invites = Créer des invitations
    .desc = Créer des liens d’invitation et inviter des personnes directement.
roles-perm-view-audit-log = Voir le journal d’audit
    .desc = Consulter le registre des actions de modération et de gestion.
roles-perm-kick = Expulser des membres
    .desc = Expulser des membres de rang inférieur. Ils peuvent revenir.
roles-perm-ban = Bannir des membres
    .desc = Bannir des membres de rang inférieur : ils ne peuvent plus écrire ni revenir.
roles-perm-manage-messages = Gérer les messages
    .desc = Masquer les messages de membres de rang inférieur.
roles-perm-pin = Épingler des messages
    .desc = Épingler des messages dans un salon pour que tout le monde les voie.
roles-perm-manage-threads = Gérer les fils
    .desc = Verrouiller des publications, modifier le titre et les étiquettes de n’importe quelle publication.
roles-perm-timeout = Exclure temporairement des membres
    .desc = Empêcher des membres de rang inférieur d’écrire pendant un temps.
roles-perm-manage-nicknames = Gérer les surnoms
    .desc = Changer les surnoms des membres de rang inférieur.
roles-perm-view-channels = Voir les salons
    .desc = Voir les salons et lire ce qui y est publié.
roles-perm-view-channels-locks = Tant que c’est désactivé, les salons deviennent privés : seuls les rôles et les membres autorisés par un salon peuvent le lire.
roles-perm-send = Envoyer des messages
    .desc = Publier dans les salons.
roles-perm-threads = Envoyer dans les fils
    .desc = Répondre dans les fils.
roles-perm-attach = Joindre des fichiers
    .desc = Partager des images, des vidéos et des fichiers.
roles-perm-react = Ajouter des réactions
    .desc = Réagir aux messages.
roles-perm-history = Lire l’historique des messages
    .desc = Lire ce qui a été publié avant de pouvoir voir un salon.
roles-perm-connect = Se connecter
    .desc = Rejoindre des appels.
roles-perm-speak = Parler
    .desc = Prendre la parole dans les appels.
roles-perm-video = Vidéo
    .desc = Partager sa caméra ou son écran dans les appels.
roles-perm-priority = Voix prioritaire
    .desc = Se faire entendre par-dessus les autres en parlant.
roles-perm-mute = Couper le micro de membres
    .desc = Couper le micro de membres de rang inférieur dans les appels.
roles-perm-deafen = Couper le son de membres
    .desc = Couper le son de membres de rang inférieur dans les appels.
roles-perm-move = Déplacer des membres
    .desc = Déplacer des membres de rang inférieur d’un appel à l’autre.
roles-perm-mention-everyone = Mentionner @everyone
    .desc = Notifier tout le monde d’un coup, et mentionner n’importe quel rôle.
roles-perm-change-nickname = Changer de surnom
    .desc = Choisir son propre surnom dans cette communauté.

## The groups the permissions are listed under

roles-group-community = Communauté
roles-group-moderation = Modération
roles-group-channels = Salons
roles-group-voice = Voix
roles-group-chat = Discussion

## The role list

roles-title = Rôles
roles-loading = Chargement…
# Stands in for a channel whose name isn't known
roles-private-channel = un salon privé
# Marks the community's owner at the top of the role list
roles-owner = Propriétaire
roles-none = Aucun rôle pour l’instant. Créez-en un pour commencer à donner des permissions aux membres.
roles-unnamed = Rôle sans nom
# $count is how many members hold the role.
roles-held = { $count ->
    [one] { $count } membre
    [many] { $count } membres
   *[other] { $count } membres
}
# Beside @everyone, in place of a count
roles-held-everyone = tous les membres
roles-upgrade-title = De nouveaux rôles sont disponibles
roles-upgrade-text = @everyone, permissions de salon et de voix, et rôles supprimables. Chaque rôle est conservé, et les salons privés gardent la liste de ceux qui peuvent les lire.
roles-upgrade = Activer
roles-create = Créer un rôle
roles-lede = Les membres ont les permissions de tous leurs rôles. Un rôle ne gère que les rôles placés en dessous, l’ordre compte donc : faites glisser pour les classer.
# $count is how many roles the community has, $max the most it can.
roles-count = { $max ->
    [one] { $count } rôle sur { $max }
    [many] { $count } rôles sur { $max }
   *[other] { $count } rôles sur { $max }
}

## One role's pages

roles-back = Tous les rôles
roles-everyone-lede = Les permissions de base de tous les membres. Un rôle peut en ajouter, jamais en retirer.
roles-custom-colour = Couleur personnalisée
# The preview of a role that has no name yet
roles-preview-unnamed = nouveau rôle
roles-new = Nouveau rôle
roles-read-only = Ce rôle est au niveau du vôtre ou au-dessus, vous pouvez donc le consulter mais pas le modifier.
roles-name = Nom du rôle
roles-colour = Couleur du rôle
roles-display-separately = Afficher les membres séparément
    .desc = Affiche ses membres sous le nom du rôle dans la liste des membres.
roles-mentionable = Permettre à tous de mentionner ce rôle
    .desc = Sinon, seules les mentions des membres qui peuvent utiliser @everyone le notifient.
roles-access = Accès
roles-access-every-channel = Tous les salons
# A choice scoping a new role to one private channel. $channel is its name, after its # sign.
roles-access-only = #{ $channel } uniquement
roles-access-hint = Un rôle limité à un salon privé lui sert de liste d’accès : ceux qui l’ont peuvent lire le salon. Cela ne pourra plus être changé une fois le rôle créé.
# $channel is the private channel's name, after its # sign.
roles-access-scoped = #{ $channel } uniquement. Ceux qui ont ce rôle peuvent lire ce salon.
roles-access-everywhere = Tous les salons.
roles-permissions-lede = Vous ne pouvez activer que les permissions que vous avez vous-même.
roles-all-hold = Tout le monde a déjà ce rôle.
roles-no-matches = Aucun résultat.
roles-cancel = Annuler
roles-adding = Ajout…
roles-add = Ajouter
# $count is how many picked members the button adds.
roles-add-count = Ajouter { $count }
roles-nobody = Personne n’a encore ce rôle.
roles-remove = Retirer du rôle
roles-members = Membres
roles-add-members = Ajouter des membres
roles-delete = Supprimer le rôle

## Deleting a role, and switching a community to the new roles

# A new role's name until it's given one.
roles-new-name = nouveau rôle
# Stands in for a role with no name in roles-delete-text.
roles-this-role = ce rôle
roles-delete-title = Supprimer le rôle
# $name is the role's name; $holders is how many members hold it.
roles-delete-text = { $holders ->
    [0] Supprimer { $name }? Cette action est irréversible.
    [one] Supprimer { $name }? Le membre qui l’a perdra ses permissions. Cette action est irréversible.
   *[other] Supprimer { $name }? Les { $holders } membres qui l’ont perdront ses permissions. Cette action est irréversible.
}
roles-switch-title = Passer aux nouveaux rôles
roles-switch-text = Ajoute @everyone, les permissions de salon et la suppression de rôles. Chaque rôle est conservé. Les membres qui ont une ancienne version de Vector gardent les rôles d’avant le changement et ne verront les modifications suivantes qu’après leur mise à jour.
roles-switch = Passer
roles-name-required = Un rôle a besoin d’un nom
roles-change-failed = Impossible de modifier les rôles
roles-holders-failed = Impossible de modifier qui a ce rôle
