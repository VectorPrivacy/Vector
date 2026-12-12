### fr: machine-drafted, awaiting review by native speakers.

### Rôles de la communauté : la liste des rôles et les pages d’un rôle.

## Sections. Each section's .keys are the words a search finds it by, separated by spaces.

roles-section-role-list = Liste des rôles
    .keys = rôles rôle liste ordre rang créer permissions
roles-section-everyone-permissions = Permissions
    .keys = tout le monde everyone rôle permissions bannir expulser gérer
roles-section-role-display = Affichage
    .keys = rôle nom couleur accès canal portée
roles-section-role-permissions = Permissions
    .keys = rôle permissions bannir expulser gérer
roles-section-role-members = Membres
    .keys = rôle membres titulaires attribuer donner

## Permissions a role can hold. Each has a name and, in .desc, what it allows.

roles-perm-manage-community = Gérer la communauté
    .desc = Modifier le nom, l’icône et la description de la communauté.
roles-perm-manage-channels = Gérer les canaux
    .desc = Créer, renommer et supprimer des canaux.
roles-perm-manage-roles = Gérer les rôles
    .desc = Créer et modifier des rôles inférieurs au leur, et les attribuer aux membres.
roles-perm-create-invites = Créer des invitations
    .desc = Créer des liens d’invitation et inviter des personnes directement.
roles-perm-view-audit-log = Voir le journal d’audit
    .desc = Consulter le registre des actions de modération et de gestion.
roles-perm-kick = Expulser des membres
    .desc = Retirer des membres de rang inférieur. Un membre expulsé peut revenir.
roles-perm-ban = Bannir des membres
    .desc = Bannir des membres de rang inférieur, les réduire au silence et les couper définitivement.
roles-perm-manage-messages = Gérer les messages
    .desc = Masquer les messages de membres de rang inférieur.
roles-perm-pin = Épingler des messages
    .desc = Épingler des messages dans un canal pour que tout le monde les voie.
roles-perm-timeout = Mettre des membres en retrait
    .desc = Réduire au silence des membres de rang inférieur pour un temps.
roles-perm-manage-nicknames = Gérer les pseudos
    .desc = Changer les pseudos des membres de rang inférieur.
roles-perm-view-channels = Voir les canaux
    .desc = Voir les canaux et lire ce qui y est publié.
roles-perm-send = Envoyer des messages
    .desc = Publier dans les canaux.
roles-perm-threads = Envoyer dans les fils
    .desc = Répondre dans les fils.
roles-perm-attach = Joindre des fichiers
    .desc = Partager des images, vidéos et fichiers.
roles-perm-react = Ajouter des réactions
    .desc = Réagir aux messages.
roles-perm-history = Lire l’historique des messages
    .desc = Lire ce qui a été publié avant de pouvoir voir un canal.
roles-perm-connect = Se connecter
    .desc = Rejoindre des appels.
roles-perm-speak = Parler
    .desc = Prendre la parole dans les appels.
roles-perm-video = Vidéo
    .desc = Partager sa caméra ou son écran dans les appels.
roles-perm-priority = Voix prioritaire
    .desc = Être entendu par-dessus les autres pendant qu’il parle.
roles-perm-mute = Couper le micro des membres
    .desc = Couper le micro de membres de rang inférieur dans les appels.
roles-perm-deafen = Rendre sourds des membres
    .desc = Couper le son de membres de rang inférieur dans les appels.
roles-perm-move = Déplacer des membres
    .desc = Déplacer des membres de rang inférieur d’un appel à l’autre.
roles-perm-mention-everyone = Mentionner @everyone
    .desc = Notifier tout le monde d’un coup, et mentionner n’importe quel rôle.
roles-perm-change-nickname = Changer de pseudo
    .desc = Choisir son nom dans cette communauté.

## The groups the permissions are listed under

roles-group-community = Communauté
roles-group-moderation = Modération
roles-group-channels = Canaux
roles-group-voice = Voix
roles-group-chat = Discussion

## The role list

roles-title = Rôles
roles-loading = Chargement...
# Stands in for a channel whose name isn't known
roles-private-channel = un canal privé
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
roles-upgrade-text = @everyone, permissions de canal et de voix, et rôles supprimables. Chaque rôle est conservé, et les canaux privés gardent la liste de ceux qui peuvent les lire.
roles-upgrade = Passer
roles-create = Créer un rôle
roles-lede = Les membres obtiennent les permissions de chaque rôle qu’ils détiennent. Un rôle ne peut gérer que les rôles inférieurs, l’ordre compte donc : faites glisser pour organiser.
# $count is how many roles the community has, $max the most it can.
roles-count = { $max ->
    [one] { $count } rôle sur { $max }
    [many] { $count } rôles sur { $max }
   *[other] { $count } rôles sur { $max }
}

## One role's pages

roles-back = Tous les rôles
roles-everyone-lede = Ce que chaque membre détient avant tout rôle. Un rôle peut s’y ajouter, jamais en retirer.
roles-custom-colour = Couleur personnalisée
# The preview of a role that has no name yet
roles-preview-unnamed = nouveau rôle
roles-new = Nouveau rôle
roles-read-only = Ce rôle est au niveau du vôtre ou au-dessus, vous pouvez donc le consulter mais pas le modifier.
roles-name = Nom du rôle
roles-colour = Couleur du rôle
roles-display-separately = Afficher les membres séparément
    .desc = Lister ses membres sous le nom du rôle dans la liste des membres.
roles-mentionable = Permettre à tous de mentionner ce rôle
    .desc = Sinon seuls les membres pouvant mentionner @everyone le notifient.
roles-access = Accès
roles-access-every-channel = Tous les canaux
# A choice scoping a new role to one private channel. $channel is its name, after its # sign.
roles-access-only = #{ $channel } uniquement
roles-access-hint = Un rôle limité à un canal privé est la liste d’accès de ce canal : le détenir permet d’y lire. Cela ne peut plus être changé une fois le rôle créé.
# $channel is the private channel's name, after its # sign.
roles-access-scoped = #{ $channel } uniquement. Détenir ce rôle permet de lire ce canal.
roles-access-everywhere = Tous les canaux.
roles-permissions-lede = Vous ne pouvez activer que les permissions que vous détenez vous-même.
roles-all-hold = Tout le monde détient déjà ce rôle.
roles-no-matches = Aucun résultat.
roles-cancel = Annuler
roles-adding = Ajout...
roles-add = Ajouter
# $count is how many picked members the button adds.
roles-add-count = Ajouter { $count }
roles-nobody = Personne ne détient encore ce rôle.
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
    [0] Supprimer { $name } ? Cette action est irréversible.
    [one] Supprimer { $name } ? Le membre qui le détient perd ses permissions. Cette action est irréversible.
    [many] Supprimer { $name } ? Les { $holders } membres qui le détiennent perdent ses permissions. Cette action est irréversible.
   *[other] Supprimer { $name } ? Les { $holders } membres qui le détiennent perdent ses permissions. Cette action est irréversible.
}
roles-switch-title = Passer aux nouveaux rôles
roles-switch-text = Ajoute @everyone, les permissions de canal et la suppression de rôles. Chaque rôle est conservé. Les membres sur un Vector plus ancien gardent les rôles d’avant le changement et ne verront pas les modifications ultérieures avant de mettre à jour.
roles-switch = Passer
roles-name-required = Un rôle a besoin d’un nom
roles-change-failed = Impossible de modifier les rôles
roles-holders-failed = Impossible de modifier qui détient ce rôle
