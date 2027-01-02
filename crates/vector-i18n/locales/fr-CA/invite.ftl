### fr-CA: machine-drafted, awaiting review by native speakers.

### Inviter des personnes dans une communauté : ses liens, et la rendre privée.

## Naming a new invite link

invite-label-title = Nommer ce lien
invite-label-text = Facultatif. Une étiquette permet de voir par quel lien les gens arrivent (p. ex. « Reddit », « Twitter »). Laissez vide pour passer.
invite-label-create = Créer le lien
invite-label-placeholder = Étiquette (facultatif)

## Progress

invite-creating = Création du lien…
invite-revoking = Révocation…
invite-privatizing = Passage de la communauté en privé
invite-privatized = La communauté est maintenant privée
invite-privatize-failed = Impossible de la rendre privée

## Making a community public or private through its links

invite-public-title = Rendre la communauté publique?
# <b> is bold.
invite-public-text = Créer un lien d’invitation rend cette communauté <b>publique</b> : toute personne ayant le lien peut s’y joindre. Vous pourrez la rendre de nouveau privée plus tard en révoquant tous les liens.
invite-public-confirm = Rendre publique
invite-private-title = Rendre la communauté privée?
# <b> is bold.
invite-private-text = Révoquer le dernier lien d’invitation rend de nouveau cette communauté <b>privée</b>. Cela peut prendre quelques secondes.
invite-private-confirm = Rendre privée

## Inviting people directly

# $count is how many people are being invited.
invite-sending = { $count ->
    [one] Invitation de { $count } personne…
    [many] Invitation de { $count } personnes…
   *[other] Invitation de { $count } personnes…
}
# $count is how many people were invited.
invite-sent = { $count ->
    [one] { $count } personne invitée!
    [many] { $count } personnes invitées!
   *[other] { $count } personnes invitées!
}
# $ok is how many invites went out and $failed how many didn't.
invite-partial = { $ok } invitées, { $failed } en échec.

## A community link's visibility tag. Shown in capitals.

invite-public = Publique
invite-private = Privée

## The invite screen

invite-public-tip = Toute personne ayant un lien peut s’y joindre
invite-private-tip = Sur invitation uniquement — aucun lien public
# $count is how many invite links other members made.
invite-view-others = { $count ->
    [one] Voir { $count } autre invitation
    [many] Voir { $count } autres invitations
   *[other] Voir { $count } autres invitations
}
# $name made $count invite links that still work.
invite-member-links = { $count ->
    [one] { $name } a { $count } lien d’invitation actif
    [many] { $name } a { $count } liens d’invitation actifs
   *[other] { $name } a { $count } liens d’invitation actifs
}
invite-none-yet = Aucun lien actif pour l’instant. Créez-en un pour commencer à inviter.
invite-none-own = Vous n’avez pas encore de lien à vous. Créez-en un pour commencer à inviter.
invite-links-title = Liens d’invitation
invite-links-text = Toute personne ayant un lien peut s’y joindre. Révoquez tous les liens pour repasser en privé.
# A link with no label. $tail is the end of its code.
invite-link-unlabelled = Invitation · { $tail }
# $count is how many people joined through the link.
invite-link-joins = { $count ->
    [one] { $count } membre est arrivé par ce lien
    [many] { $count } membres sont arrivés par ce lien
   *[other] { $count } membres sont arrivés par ce lien
}
invite-copy-link = Copier le lien
invite-revoke-link = Révoquer le lien
invite-creating-short = Création…
invite-create-link = Créer un lien d’invitation
# $name is the community's name.
invite-title = Inviter dans { $name }
invite-lead = Faites venir des gens dans votre communauté.
invite-direct-title = Invitations directes
invite-direct-text = Choisissez des contacts à inviter, ou collez une npub pour ajouter quelqu’un de nouveau.
# $count is how many contacts are picked.
invite-send = Inviter { $count }
invite-done = Terminé
