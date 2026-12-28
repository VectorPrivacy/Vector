### fr-CA: machine-drafted, awaiting review by native speakers.

### La vue d’une communauté : sa bannière, sa liste de canaux et sa liste de membres.

community-hide-banner = Masquer la bannière
community-show-banner = Afficher la bannière

## The community's menu

community-invite = Inviter des personnes
community-nickname = Changer de surnom
community-settings = Paramètres de la communauté
community-moderation = Modération
# Beside Moderation during a raid. $count is how many members are flagged.
community-flagged = { $count } à surveiller
community-delete = Supprimer la communauté
community-leave = Quitter la communauté

## A channel's or category's menu

channel-menu-delete = Supprimer le salon
channel-menu-edit-category = Modifier la catégorie
channel-menu-delete-category = Supprimer la catégorie

## Leaving or deleting a community

community-delete-title = Supprimer cette communauté?
# <b> is bold, <br> a line break. $name is the community's name.
community-delete-text = Cela met fin définitivement à « <b>{ $name }</b> » pour tout le monde, vous compris. Aucun nouveau message ne pourra être envoyé et personne ne pourra la rejoindre de nouveau. Chacun peut toujours supprimer ses propres anciens messages. Cette action est irréversible.<br><br>Saisissez le nom de la communauté pour confirmer :
# <b> is bold. $name is the community's name.
community-leave-text = Quitter « <b>{ $name }</b> »? Vous aurez besoin d’une nouvelle invitation pour revenir.

## A member posting without a membership on record, on clicking their mark

community-departed-title = Membre parti
community-departed-text = Cette personne est partie ou a été retirée, mais continue de publier. Cela peut être suspect, gardez un œil dessus.
community-unannounced-title = Membre non annoncé
community-unannounced-text = Cette personne a rejoint la communauté et publie sans avoir jamais annoncé son arrivée. Cela peut être suspect, gardez un œil dessus.

# A private channel whose name this device can't read.
community-private-channel = salon privé
# The community name field's and description field's placeholders.
community-name-placeholder = Nom de la communauté
community-description-placeholder = Dites aux gens ce qui vous réunit

## Setting a nickname in a community

community-nickname-title = Changer de surnom
# $name is the member's name.
community-nickname-title-other = Changer le surnom de { $name }
community-nickname-placeholder = Surnom
community-nickname-text-mine = Tout le monde dans cette communauté le voit. Laissez vide pour garder votre propre nom.
community-nickname-text-theirs = Tout le monde dans cette communauté le voit. Laissez vide pour afficher son propre nom.
community-nickname-failed = Impossible de définir le surnom

## Joining

community-invalid-invite = Invitation invalide
community-invalid-invite-text = Ce lien d’invitation n’a pas pu être chargé.
# $error is why, as the relays gave it.
community-invalid-invite-why = Ce lien d’invitation n’a pas pu être chargé.

    { $error }
community-invite-loading = Chargement de l’invitation à la communauté…
# $name is the community's name.
community-join-title = Rejoindre { $name }?
# $name is the community's name.
community-join-text = Vous avez reçu une invitation à rejoindre { $name }.
# $name is the community's name.
community-joining = Arrivée dans { $name }…
community-join-failed = Impossible d’entrer
community-join-refused = Impossible d’entrer
community-removed-by-admin = Un administrateur vous a exclu de cette communauté
community-move-failed = Impossible de la déplacer

## Opening a go link

go-broken = Ce lien est cassé
go-not-member = Vous ne faites pas partie de cette communauté
go-channel-unavailable = Ce salon ne vous est pas accessible
go-message-deleted = Ce message a été supprimé
go-message-not-yet = Ce message n’est pas encore sur cet appareil
go-message-missing = Ce message n’est pas sur cet appareil

## A channel row's buttons, and the header's

community-channel-invite = Inviter des personnes
community-channel-edit = Modifier le salon
community-channel-chat = Ouvrir la discussion
# $category is the category's name.
community-add-channel-to = Ajouter un salon à { $category }
community-chat-options = Options de la discussion
community-details-hide = Masquer les détails
community-details-show = Afficher les détails
# $count is how many members the community has.
community-member-count = { $count ->
    [one] { $count } membre
    [many] { $count } membres
   *[other] { $count } membres
}

## A quiet hint at the top or bottom edge of the channel list: unread channels are scrolled
## out of view (or inside a folded category) that way. Tapping it scrolls to the next one.

community-unread-messages = Messages non lus
# Shown instead when one of those channels mentions you.
community-unread-mentions = Mentions non lues

community-no-access-title = Pas encore d’accès
community-no-access-text = Vous ne voyez encore aucun salon ici. Ils apparaîtront quand vous recevrez un rôle qui les ouvre.
community-keys-wait-title = Déverrouillage de vos salons
community-keys-wait-text = Vous avez été admis. Les salons apparaîtront dès que leurs clés arriveront sur cet appareil.
community-no-channels-title = Pas encore de salons
community-no-channels-wait = Cette communauté n’a aucun salon. Ils s’afficheront ici quand quelqu’un en ajoutera un.
community-no-channels-create = Créez le premier salon pour que les gens aient où jaser.

## The member list. Section headings are shown in capitals.

community-section-admin = Admin
community-section-members = Membres
community-owner = Propriétaire
community-bot = Bot
community-departed = Publie après son départ
community-unannounced = N’a jamais annoncé son arrivée
community-members-loading = Chargement des membres…
community-members-quiet = Personne n’a encore parlé. Les membres apparaissent ici dès qu’ils publient.
community-members-no-matches = Aucun résultat.

## An invite to a community

community-invite-card = Invitation à une communauté
community-invite-accept = Accepter l’invitation
community-invite-decline = Refuser l’invitation
community-invite-from = De
community-invite-owner = Propriétaire
community-invite-sent = Envoyée
community-invite-received = Reçue
community-invite-expires = Expire
community-invite-accept-short = Accepter
community-invite-decline-short = Refuser

## Why a community step failed

community-not-found = Communauté introuvable
community-unknown-channel = Salon de communauté inconnu
community-channel-not-found = Salon introuvable dans la communauté
community-channel-needs-name = Un salon a besoin d’un nom
community-no-relays = Aucun relais disponible pour héberger la communauté
community-no-media-servers = Aucun serveur Blossom configuré.
community-first-channel = Le premier salon de la communauté ne peut pas être supprimé
community-empty-attachment = Pièce jointe vide
# $error is why.
community-signer-unavailable = Signataire indisponible : { $error }
# $error is why.
community-upload-failed = Échec du téléversement : { $error }
