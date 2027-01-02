### fr-CA: machine-drafted, awaiting review by native speakers.

### Créer une communauté : un parcours guidé de nom, d’accès et d’invitation.

## The steps along the top

create-community-step-name = Nom
create-community-step-access = Accès
create-community-step-invite = Invitation

## Each step's title and lead line

create-community-name-title = Nommez votre communauté
    .lead = Choisissez un nom et, si vous voulez, une icône. Vous pourrez modifier les deux plus tard.
create-community-access-title = Qui peut s’y joindre?
    .lead = Vous pourrez le modifier plus tard depuis Inviter des personnes.
# The last step of a public community: it has a link to share.
create-community-share-title = Partagez votre lien d’invitation
    .lead = Votre communauté est en ligne. Envoyez ce lien à qui vous voulez.
# The last step of a private community: picking people to invite.
create-community-invite-title = Invitez vos amis
    .lead = Seules les personnes que vous invitez peuvent s’y joindre. Choisissez-en dès maintenant, ou invitez-les plus tard.

## The form

create-community-icon = Choisir l’icône de la communauté
create-community-private = Privée
    .desc = Seuls les membres peuvent inviter d’autres personnes.
create-community-public = Publique
    .desc = Toute personne ayant un lien d’invitation peut s’y joindre. Vous en recevrez un à partager tout de suite.

## A public community's invite link. Headings are shown in capitals.

create-community-link = Lien d’invitation
create-community-link-enlarge = Agrandir le code QR
# $error says what went wrong.
create-community-link-failed = Impossible de créer le lien. { $error }
create-community-link-preparing = Préparation
create-community-link-retry = Réessayer
create-community-link-copy = Copier le lien
create-community-link-copied = Copié
create-community-link-qr = Afficher le code QR
create-community-link-note = Vous pouvez créer d’autres liens, ou désactiver celui-ci, à tout moment dans Inviter des personnes.

## Buttons

create-community-next = Suivant
create-community-back = Retour
create-community-create = Créer la communauté
create-community-open = Ouvrir la communauté
# $count is how many people are picked; with none, the button reads create-community-invite-none.
create-community-invite = Inviter { $count }
create-community-invite-none = Inviter
create-community-skip = Passer pour l’instant

## While it's made

create-community-name-placeholder = Nom de la communauté
create-community-friends-search = Rechercher des amis, ou coller une npub
create-community-link-making = Création de votre lien
create-community-link-ready = Lien d’invitation prêt dans Inviter des personnes
create-community-stage-creating = Création de votre communauté
create-community-stage-online = Mise en ligne
create-community-stage-owner = Vous devenez propriétaire
create-community-stage-done = Presque terminé
create-community-failed = Échec de la création de la communauté
create-community-avatar-failed = Communauté créée, mais le téléversement de l’avatar a échoué
# $done is which invite is going out and $total how many there are.
create-community-inviting = Invitation { $done } sur { $total }
create-community-invites-failed = Échec des invitations
create-community-invites-sent = Invitations envoyées
# $count is how many invites didn't go out.
create-community-invites-some-failed = { $count ->
    [one] { $count } invitation n’a pas pu être envoyée
    [many] { $count } invitations n’ont pas pu être envoyées
   *[other] { $count } invitations n’ont pas pu être envoyées
}
