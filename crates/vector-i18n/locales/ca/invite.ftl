### Convidar gent a una comunitat: els seus enllaços i com fer-la privada.

## Posar nom a un enllaç d’invitació nou

invite-label-title = Etiqueta aquest enllaç
invite-label-text = Opcional. Una etiqueta et deixa veure per quin enllaç s’uneix la gent (p. ex. «Reddit», «Twitter»). Deixa-ho en blanc per ometre-ho.
invite-label-create = Crea l’enllaç
invite-label-placeholder = Etiqueta (opcional)

## Progrés

invite-creating = Creant l’enllaç...
invite-revoking = Revocant…
invite-privatizing = Fent privada la comunitat
invite-privatized = La comunitat ja és privada
invite-privatize-failed = No s’ha pogut fer privada

## Fer una comunitat pública o privada mitjançant els enllaços

invite-public-title = Fer pública la comunitat?
invite-public-text = Crear un enllaç d’invitació fa <b>pública</b> aquesta comunitat: qualsevol amb l’enllaç s’hi pot unir. Pots tornar-la a fer privada més endavant revocant tots els enllaços.
invite-public-confirm = Fes-la pública
invite-private-title = Fer privada la comunitat?
invite-private-text = Revocar l’últim enllaç d’invitació torna a fer <b>privada</b> aquesta comunitat. Pot trigar uns segons.
invite-private-confirm = Fes-la privada

## Convidar gent directament

invite-sending = { $count ->
    [one] Convidant { $count } persona…
   *[other] Convidant { $count } persones…
}
invite-sent = { $count ->
    [one] S’ha convidat { $count } persona!
   *[other] S’han convidat { $count } persones!
}
invite-partial = S’han convidat { $ok }; { $failed } han fallat.

## L’etiqueta de visibilitat d’un enllaç de comunitat. Es mostra en majúscules.

invite-public = Pública
invite-private = Privada

## La pantalla d’invitació

invite-public-tip = Qualsevol amb un enllaç s’hi pot unir
invite-private-tip = Només amb invitació — sense enllaços públics
invite-view-others = { $count ->
    [one] Mostra { $count } altra invitació
   *[other] Mostra { $count } altres invitacions
}
invite-member-links = { $count ->
    [one] { $name } té { $count } enllaç d’invitació actiu
   *[other] { $name } té { $count } enllaços d’invitació actius
}
invite-none-yet = Encara no hi ha enllaços actius. Crea’n un per començar a convidar.
invite-none-own = Encara no tens cap enllaç propi. Crea’n un per començar a convidar.
invite-links-title = Enllaços d’invitació
invite-links-text = Qualsevol amb un enllaç s’hi pot unir. Revoca tots els enllaços per tornar a ser privada.
invite-link-unlabelled = Invitació · { $tail }
invite-link-joins = { $count ->
    [one] { $count } membre s’ha unit amb aquest enllaç
   *[other] { $count } membres s’han unit amb aquest enllaç
}
invite-copy-link = Copia l’enllaç
invite-revoke-link = Revoca l’enllaç
invite-creating-short = Creant…
invite-create-link = Crea un enllaç d’invitació
invite-title = Convida a { $name }
invite-lead = Fes entrar gent a la teva comunitat.
invite-direct-title = Invitacions directes
invite-direct-text = Tria contactes per convidar o enganxa un npub per afegir algú de nou.
invite-send = Convida { $count }
invite-done = Fet
