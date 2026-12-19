### La consola de Moderació: els membres, l’avís d’atac massiu i les accions d’expulsió i veto.

## Capçalera i pestanyes

moderation-title = Moderació
moderation-unnamed = Comunitat
moderation-epoch = Època { $epoch }
moderation-close = Tanca
moderation-tab-members = Membres
moderation-tab-policies = Polítiques
moderation-search = Cerca membres...

## Durades, escrites en curt: 5 s, 3 min, 2 h, 4 d, 1,5 a

moderation-ago-unknown = desconegut
moderation-ago-seconds = { $count } s
moderation-ago-minutes = { $count } min
moderation-ago-hours = { $count } h
moderation-ago-days = { $count } d
moderation-ago-years = { NUMBER($count, minimumFractionDigits: 1, maximumFractionDigits: 1) } a

## L’avís d’atac massiu

moderation-raid = { $count ->
    [one] Atac massiu: { $count } compte marcat.
   *[other] Atac massiu: { $count } comptes marcats.
}
moderation-raid-cohort = { $count } han publicat «{ $sample }».
moderation-raid-burst = { $count } s’hi han unit amb pocs moments de diferència ({ $span }).
moderation-raid-unticked = Comencen sense marcar, així que són els que se suprimiran.
moderation-publishing = Publicant. Deixa això obert fins que acabi.

## Recomptes a la part superior, en majúscules

moderation-stat-members = Membres
moderation-stat-trusted = De confiança
moderation-stat-staff = Equip
moderation-stat-flagged = Marcats

## La llista de membres

moderation-filter-all = Tothom
moderation-filter-removing = Se suprimeixen
moderation-filter-staying = Es queden
moderation-kept-note = Per defecte es queden tots. Desmarca algú per tallar-li l’accés en la propera rotació.
moderation-no-match = Cap membre coincideix.
moderation-protected = Protegit
moderation-badge-owner = Propietari
moderation-badge-you = Tu
moderation-badge-staff = Equip
moderation-badge-regular = Habitual
moderation-badge-check = Revisa
moderation-meta-here = aquí fa <b>{ $age }</b>
moderation-meta-age-unknown = antiguitat desconeguda
moderation-meta-messages = { $count ->
    [one] <b>{ $count }</b> missatge
   *[other] <b>{ $count }</b> missatges
}
moderation-meta-distinct = <b>{ $count }</b> de diferents
moderation-meta-via = per { $label }

## El peu

moderation-staying = <b>{ $count }</b> es queden
moderation-removing = <b>{ $count }</b> se suprimeixen
moderation-banlist = llista de vetos { $count }/{ $max }
moderation-revoke = { $count ->
    [one] Revoca { $count } invitació
   *[other] Revoca { $count } invitacions
}
moderation-no-invites = No hi ha enllaços d’invitació
moderation-remove-rotate = Suprimeix { $count } i rota
moderation-rotate = Rota les claus
moderation-ban-rotate-count = Veta { $count } i rota
moderation-ban-rotate = Veta i rota
moderation-banlist-full = { $room ->
    [one] La llista de vetos admet { $max }; només queda { $room } lloc lliure. Rota les claus: no té límit.
   *[other] La llista de vetos admet { $max }; només queden { $room } llocs lliures. Rota les claus: no té límit.
}

## Confirmar una acció

moderation-revoke-title = Revoca tots els enllaços d’invitació
moderation-revoke-text = { $count ->
    [one] Vols retirar l’enllaç d’invitació públic? Qui el tingui ja no s’hi podrà unir. Els membres actuals no es veuen afectats.
   *[other] Vols retirar els { $count } enllaços d’invitació públics? Qui en tingui un ja no s’hi podrà unir. Els membres actuals no es veuen afectats.
}
moderation-remove-title = Suprimeix membres i rota
moderation-remove-text = { $count ->
    [one] Se suprimirà { $count } membre de la comunitat i després es crearà una època nova que només podran seguir els { $kept } restants. Se’l traurà de la llista de membres de tothom i perdrà l’accés, sense ser vetat.
   *[other] Se suprimiran { $count } membres de la comunitat i després es crearà una època nova que només podran seguir els { $kept } restants. Se’ls traurà de la llista de membres de tothom i perdran l’accés, sense ser vetats.
}
moderation-remove-slow = Es publica una supressió per membre, així que { $count } trigaran una estona.
moderation-rotate-title = Rota les claus
moderation-rotate-text = Crea una època nova per a tothom qui ara és a la comunitat. Fes-ho servir quan s’hagi filtrat un enllaç d’invitació però tots els membres siguin reals.
moderation-links-live = { $count ->
    [one] 1 enllaç d’invitació encara és actiu. Qui el tingui podrà tornar a unir-se just després d’això. Revoca’l primer.
   *[other] { $count } enllaços d’invitació encara són actius. Qui en tingui un podrà tornar a unir-se just després d’això. Revoca’ls primer.
}
moderation-ban-title = Veta i rota
moderation-ban-text = { $count ->
    [one] Vetaràs { $count } membre i es rotaran les claus al seu voltant. S’afegirà a la llista de vetos, perdrà tots els rols i no podrà tornar a unir-se fins que se li aixequi el veto.
   *[other] Vetaràs { $count } membres i es rotaran les claus al seu voltant. S’afegiran a la llista de vetos, perdran tots els rols i no podran tornar a unir-se fins que se’ls aixequi el veto.
}

## Progrés i resultats

moderation-revoking = Revocant els enllaços d’invitació…
moderation-revoked = { $count ->
    [one] S’ha revocat { $count } enllaç d’invitació
   *[other] S’han revocat { $count } enllaços d’invitació
}
moderation-revoked-some = S’han revocat { $count }; { $failed } han fallat
moderation-revoke-failed = No s’ha pogut revocar
moderation-banning = Vetant { $count }…
moderation-removing-progress = Suprimint { $done }/{ $total }
moderation-removing-percent = { $percent }% — deixa això obert fins que acabi.
moderation-rotating = Rotant les claus…
moderation-banned = S’han vetat { $count } i s’han rotat les claus.
moderation-removed = S’han suprimit { $count } i s’han rotat les claus.
moderation-removed-refused = S’han suprimit { $count } i s’han rotat les claus. { $refused } rebutjats.
moderation-rotated = Claus rotades.
moderation-ban-failed = No s’ha pogut vetar
moderation-ban-unrotated = Vetat, però les claus NO s’han rotat
moderation-ban-unrotated-text = { $count ->
    [one] El { $count } compte està vetat i no pot publicar. Encara té la clau actual i pot LLEGIR fins que es faci una rotació. Fes servir Rota les claus per acabar.
   *[other] Els { $count } comptes estan vetats i no poden publicar. Encara tenen la clau actual i poden LLEGIR fins que es faci una rotació. Fes servir Rota les claus per acabar.
}
moderation-remove-failed = No s’ha pogut completar la supressió
moderation-no-data = No hi ha dades de moderació.
