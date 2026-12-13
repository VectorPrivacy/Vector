### Enviar aquest compte a un altre dispositiu

## Aprovar la transferència amb el PIN o la contrasenya

transfer-approve-title = Aprova la transferència
transfer-approve-pin = Introdueix el teu PIN per enviar aquest compte al dispositiu nou.
transfer-approve-password = Introdueix la teva contrasenya per enviar aquest compte al dispositiu nou.

## El títol de la targeta a cada pas

transfer-title-match = Comprova el número
transfer-title-approve = Vols iniciar la sessió en un dispositiu nou?
transfer-title-finishing = Iniciant la sessió
transfer-title-sent = Enviat
transfer-title-done = Tot a punt
transfer-title-stopped = Transferència aturada
transfer-title-send = Inicia la sessió en un altre dispositiu
transfer-title-receive = Inicia la sessió amb un altre dispositiu

## Escanejar el codi de l’altre dispositiu

transfer-pick-lead = Al teu dispositiu amb la sessió iniciada, obre Configuració i tria Inicia la sessió en un altre dispositiu. Després escaneja el codi QR que mostra.
transfer-scan = Escaneja el codi QR
transfer-text-instead = Usa un codi de text
transfer-scan-other-instead = Escaneja l’altre dispositiu
transfer-scan-instead = Escaneja

## Mostrar un codi

transfer-unnamed = Compte sense nom
transfer-code-lead-send = Al dispositiu nou, toca Inicia la sessió, després Inicia la sessió amb un altre dispositiu, i escaneja això o escriu el codi.
transfer-code-lead-receive = Al teu dispositiu amb la sessió iniciada, obre Configuració i tria Inicia la sessió en un altre dispositiu, i després escaneja això o escriu el codi.
transfer-copy = Copia
transfer-code-copied = Codi copiat
transfer-expires = Caduca d’aquí a { $clock }
transfer-expired = Caducat
transfer-new-code = Obtén un codi nou
transfer-type-instead = Escriu el codi de l’altre dispositiu

## Escriure un codi

transfer-enter-lead = Escriu el codi que es mostra a l’altre dispositiu. És un número i tres paraules.
transfer-connect = Connecta
transfer-connecting = Connectant…
transfer-show-instead = Mostra un codi en aquest dispositiu

## Fer coincidir el número

transfer-match-lead = A l’altre dispositiu, escriu aquest número per aprovar.
transfer-signing-in-as = Iniciant la sessió com a
transfer-approve-warning = Estàs donant el control total i permanent d’aquest compte a un altre dispositiu. <b>Continua només si ara mateix estàs configurant el teu propi dispositiu.</b> Vector mai no demana això per verificar, desbloquejar ni unir-se a res.
transfer-number-label = Número que mostra el dispositiu nou
transfer-approve = Aprova
transfer-deny = Denega
transfer-wrong-number = { $count ->
    [one] Aquest no és el número del dispositiu nou. Et queda { $count } intent.
   *[other] Aquest no és el número del dispositiu nou. Et queden { $count } intents.
}

## Enviar i acabar

transfer-sending = Enviant el teu compte…
transfer-sent-unconfirmed = El teu compte és en camí. Mira el dispositiu nou per acabar d’iniciar la sessió.
transfer-sent = El teu dispositiu nou està iniciant la sessió. Els teus xats i comunitats es sincronitzaran allà tot sols.
transfer-done = Fet
transfer-signing-in = Iniciant la sessió…
transfer-try-again = Torna-ho a provar

## Quan s’atura

transfer-stopped-early = La transferència s’ha aturat abans de començar
transfer-ended = La transferència ha acabat
transfer-stopped = La transferència s’ha aturat.
transfer-arrival-expired = El compte que ha arribat ha caducat. Torna a començar.
transfer-finish-failed = No s’ha pogut acabar d’iniciar la sessió: { $error }

## Per què s’ha rebutjat una transferència de compte

transfer-not-waiting = La transferència ja no espera aprovació
transfer-signer-account = La clau d’aquest compte és a la teva aplicació signadora, així que no hi ha res per enviar des d’aquí. Inicia la sessió amb el teu signador a l’altre dispositiu.
transfer-sign-in-first = Primer inicia la sessió
transfer-account-changed = El compte ha canviat, així que no s’ha enviat res
transfer-key-mismatch = La clau desada en aquest dispositiu no coincideix amb el compte, així que no s’ha enviat res
