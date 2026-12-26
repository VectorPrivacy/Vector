### La consola de Moderació: els membres, l’avís d’atac massiu i les accions d’expulsió i veto.

## Capçalera i pestanyes

moderation-title = Moderació
moderation-unnamed = Comunitat
moderation-epoch = Versió de les claus { $epoch }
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
moderation-raid-burst = { $count } s’hi han unit amb menys de { $span } de diferència.
moderation-raid-unticked = Apareixen sense marcar: són els comptes que es trauran.
moderation-publishing = S’està publicant. Deixa això obert fins que acabi.

## Recomptes a la part superior, en majúscules

moderation-stat-members = Membres
moderation-stat-trusted = De confiança
moderation-stat-staff = Equip
moderation-stat-flagged = Marcats

## La llista de membres

moderation-filter-all = Tothom
moderation-filter-removing = Surten
moderation-filter-staying = Es queden
moderation-kept-note = Per defecte es queden tots. Desmarca algú perquè perdi l’accés la propera vegada que es renovin les claus.
moderation-no-match = Cap membre coincideix.
moderation-protected = Protegit
moderation-badge-owner = Propietari
moderation-badge-you = Tu
moderation-badge-staff = Equip
moderation-badge-regular = Habitual
moderation-badge-check = Per revisar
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
moderation-removing = <b>{ $count }</b> surten
moderation-banlist = llista de vetos { $count }/{ $max }
moderation-revoke = { $count ->
    [one] Revoca { $count } invitació
   *[other] Revoca { $count } invitacions
}
moderation-no-invites = No hi ha enllaços d’invitació
moderation-remove-rotate = Treu { $count } i renova les claus
moderation-rotate = Renova les claus
moderation-ban-rotate-count = Veta { $count } i renova les claus
moderation-ban-rotate = Veta i renova les claus
moderation-banlist-full = { $room ->
    [one] A la llista de vetos hi caben { $max } i només queda { $room } lloc lliure. Val més renovar les claus: no té límit.
   *[other] A la llista de vetos hi caben { $max } i només queden { $room } llocs lliures. Val més renovar les claus: no té límit.
}

## Confirmar una acció

moderation-revoke-title = Revoca tots els enllaços d’invitació
moderation-revoke-text = { $count ->
    [one] Vols revocar l’enllaç públic d’invitació? Qui el tingui ja no s’hi podrà unir. Als membres actuals no els afecta.
   *[other] Vols revocar els { $count } enllaços públics d’invitació? Qui en tingui un ja no s’hi podrà unir. Als membres actuals no els afecta.
}
moderation-remove-title = Treu membres i renova les claus
moderation-remove-text = { $count ->
    [one] Es traurà { $count } membre de la comunitat i es renovaran les claus, de manera que només les { $kept } persones restants podran continuar llegint. Desapareixerà de la llista de membres i perdrà l’accés, però sense cap veto.
   *[other] Es trauran { $count } membres de la comunitat i es renovaran les claus, de manera que només les { $kept } persones restants podran continuar llegint. Desapareixeran de la llista de membres i perdran l’accés, però sense cap veto.
}
moderation-remove-slow = Cal publicar una baixa per membre, així que amb { $count } trigarà una estona.
moderation-rotate-title = Renova les claus
moderation-rotate-text = Renova les claus per a tots els membres actuals. Fes-ho servir si s’ha filtrat un enllaç d’invitació, però tots els membres són de confiança.
moderation-links-live = { $count ->
    [one] Encara hi ha 1 enllaç d’invitació actiu. Qui el tingui podrà tornar a entrar just després d’això. Revoca’l abans.
   *[other] Encara hi ha { $count } enllaços d’invitació actius. Qui en tingui un podrà tornar a entrar just després d’això. Revoca’ls abans.
}
moderation-ban-title = Veta i renova les claus
moderation-ban-text = { $count ->
    [one] Es vetarà { $count } membre i es renovaran les claus sense incloure’l. Passarà a la llista de vetos, perdrà tots els rols i no podrà tornar a entrar fins que se li aixequi el veto.
   *[other] Es vetaran { $count } membres i es renovaran les claus sense incloure’ls. Passaran a la llista de vetos, perdran tots els rols i no podran tornar a entrar fins que se’ls aixequi el veto.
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
moderation-removing-progress = S’està traient { $done }/{ $total }
moderation-removing-percent = { $percent }% — deixa això obert fins que acabi.
moderation-rotating = S’estan renovant les claus…
moderation-banned = S’han vetat { $count } i s’han renovat les claus.
moderation-removed = S’han tret { $count } i s’han renovat les claus.
moderation-removed-refused = S’han tret { $count } i s’han renovat les claus. { $refused } no s’han pogut treure.
moderation-rotated = Claus renovades.
moderation-ban-failed = No s’ha pogut vetar
moderation-ban-unrotated = Veto aplicat, però les claus NO s’han renovat
moderation-ban-unrotated-text = { $count ->
    [one] El compte ({ $count }) està vetat i no pot escriure, però encara té la clau actual i pot LLEGIR fins que es renovin les claus. Fes servir «Renova les claus» per acabar.
   *[other] Els { $count } comptes estan vetats i no poden escriure, però encara tenen la clau actual i poden LLEGIR fins que es renovin les claus. Fes servir «Renova les claus» per acabar.
}
moderation-remove-failed = No s’ha pogut completar la baixa
moderation-no-data = No hi ha dades de moderació.
