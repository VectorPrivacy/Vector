### fr: machine-drafted, awaiting review by native speakers.
### Journal d’audit d’une communauté.

## The filter

audit-family-all = Toutes les actions
audit-family-community = Communauté
audit-family-roles = Rôles
audit-family-members = Membres
audit-family-channels = Canaux
audit-family-messages = Messages
audit-family-voice = Vocal

## Names standing in for what can't be named

audit-someone = Quelqu’un
audit-deleted-role = un rôle supprimé
audit-private-channel = un canal privé
audit-unknown-category = une catégorie
audit-permission-unknown = Autorisation { $bit }

## Sentences

audit-community-create = { $actor } a créé la communauté
audit-community-update = { $actor } a mis à jour la communauté
audit-roles-activate = { $actor } a basculé la communauté vers ses nouveaux rôles
audit-everyone-update = { $actor } a modifié ce que { $role } peut faire
audit-role-create = { $actor } a créé le rôle { $role }
audit-role-update = { $actor } a mis à jour le rôle { $role }
audit-role-delete = { $actor } a supprimé le rôle { $role }
audit-member-role-give = { $actor } a donné le rôle { $role } à { $member }
audit-member-role-take = { $actor } a retiré { $role } à { $member }
audit-member-roles-update = { $actor } a modifié les rôles de { $member }
audit-member-ban = { $actor } a banni { $member }
audit-member-unban = { $actor } a levé le bannissement de { $member }
audit-banlist-update = { $actor } a mis à jour la liste des bannis
audit-member-kick = { $actor } a expulsé { $member }
audit-member-timeout = { $actor } a mis { $member } en sourdine temporaire
audit-member-timeout-until = { $actor } a mis { $member } en sourdine temporaire jusqu’au { $until }
audit-member-timeout-remove = { $actor } a levé la sourdine temporaire de { $member }
audit-nick-set-own = { $actor } a défini son pseudo sur { $nick }
audit-nick-set = { $actor } a défini le pseudo de { $member } sur { $nick }
audit-nick-remove-own = { $actor } a supprimé son pseudo
audit-nick-remove = { $actor } a supprimé le pseudo de { $member }
audit-channel-create = { $actor } a créé le canal { $channel }
audit-channel-create-private = { $actor } a créé le canal privé { $channel }
audit-channel-create-voice = { $actor } a créé le canal vocal { $channel }
audit-channel-create-private-voice = { $actor } a créé le canal vocal privé { $channel }
audit-channel-update = { $actor } a mis à jour { $channel }
audit-channel-delete = { $actor } a supprimé le canal { $channel }
audit-category-create = { $actor } a créé la catégorie { $category }
audit-category-update = { $actor } a mis à jour la catégorie { $category }
audit-category-delete = { $actor } a supprimé la catégorie { $category }
audit-overwrite-create = { $actor } a défini les autorisations de { $target } dans { $channel }
audit-overwrite-update = { $actor } a modifié les autorisations de { $target } dans { $channel }
audit-overwrite-delete = { $actor } a effacé les autorisations de { $target } dans { $channel }
audit-channel-sync = { $actor } a synchronisé { $channel } avec { $category }
audit-channel-unsync = { $actor } a désynchronisé { $channel } de sa catégorie
audit-message-pin = { $actor } a épinglé un message de { $author } dans { $channel }
audit-message-unpin = { $actor } a désépinglé un message de { $author } dans { $channel }
audit-pins-update = { $actor } a modifié les épingles dans { $channel }
audit-message-delete = { $actor } a supprimé un message de { $author } dans { $channel }
audit-invite-create = { $count ->
    [one] { $actor } a créé un lien d’invitation
   *[other] { $actor } a créé { $count } liens d’invitation
}
audit-invite-delete = { $count ->
    [one] { $actor } a révoqué un lien d’invitation
   *[other] { $actor } a révoqué { $count } liens d’invitation
}
audit-keys-lockdown = { $actor } a verrouillé la communauté et renouvelé ses clés
audit-keys-rotate = { $actor } a renouvelé les clés de la communauté
audit-voice-mute = { $actor } a rendu { $member } muet dans { $channel }
audit-voice-unmute = { $actor } a rétabli le micro de { $member } dans { $channel }
audit-voice-deafen = { $actor } a rendu { $member } sourd dans { $channel }
audit-voice-undeafen = { $actor } a rétabli l’audio de { $member } dans { $channel }
audit-voice-move = { $actor } a déplacé { $member } vers { $channel }
audit-voice-disconnect = { $actor } a déconnecté { $member } de { $channel }
audit-unknown = { $actor } a effectué une modification

## Details

audit-view-chat = Texte
audit-view-voice = Vocal
audit-view-forum = Forum
audit-colour-none = aucune
audit-detail-rename = Nom¤: { $old } → { $new }
audit-detail-name = Nom¤: { $new }
audit-detail-description = Description modifiée
audit-detail-description-removed = Description supprimée
audit-detail-topic = Sujet¤: { $topic }
audit-detail-topic-removed = Sujet supprimé
audit-detail-icon-added = Icône ajoutée
audit-detail-icon-removed = Icône supprimée
audit-detail-icon-changed = Icône modifiée
audit-detail-banner-added = Bannière ajoutée
audit-detail-banner-removed = Bannière supprimée
audit-detail-banner-changed = Bannière modifiée
audit-detail-landing = Les nouveaux membres arrivent dans { $channel }
audit-detail-landing-default = Les nouveaux membres arrivent dans le canal par défaut
audit-detail-system-off = Messages d’arrivée et de départ désactivés
audit-detail-system = Les messages d’arrivée et de départ vont dans { $channel }
audit-detail-system-default = Les messages d’arrivée et de départ vont dans le canal par défaut
audit-detail-relay-added = Relais ajouté¤: { $relay }
audit-detail-relay-removed = Relais retiré¤: { $relay }
audit-detail-voice-relay-added = Relais vocal ajouté¤: { $relay }
audit-detail-voice-relay-removed = Relais vocal retiré¤: { $relay }
audit-detail-recolour = Couleur¤: { $old } → { $new }
audit-detail-colour = Couleur¤: { $new }
audit-detail-permissions = Autorisations¤: { $list }
audit-detail-granted = Accordées¤: { $list }
audit-detail-revoked = Révoquées¤: { $list }
audit-detail-allowed = Autorisées¤: { $list }
audit-detail-unallowed = Plus autorisées¤: { $list }
audit-detail-denied = Refusées¤: { $list }
audit-detail-undenied = Plus refusées¤: { $list }
audit-detail-position = Déplacé dans la liste
audit-detail-display = Affiché séparément dans la liste des membres
audit-detail-display-off = N’est plus affiché séparément dans la liste des membres
audit-detail-mentionable = Tout le monde peut le mentionner
audit-detail-mentionable-off = N’est plus mentionnable par tout le monde
audit-detail-view = Type¤: { $old } → { $new }
audit-detail-private = Rendu privé
audit-detail-moved = Déplacé vers { $category }
audit-detail-uncategorised = Sorti de sa catégorie
audit-detail-role-added = { $role } ajouté
audit-detail-role-removed = { $role } retiré
audit-detail-no-roles = Aucun rôle
audit-detail-roles = Rôles¤: { $roles }
audit-detail-renick = Pseudo¤: { $old } → { $new }
audit-detail-nick-removed = Était { $old }
audit-detail-no-bans = Personne n’est banni
audit-detail-bans = Bannis¤: { $members }
audit-detail-partial = Ce qui précède a été compacté lors du renouvellement des clés de la communauté, les modifications effectuées ne sont donc pas connues.

## When an entry happened

audit-just-now = À l’instant
audit-minutes-ago = { $count ->
    [one] Il y a { $count } minute
   *[other] Il y a { $count } minutes
}
audit-today-at = Aujourd’hui à { $time }
audit-yesterday-at = Hier à { $time }
