### Xifratge local (PIN o contrasenya) i com mostrar les claus privades.

## Les dues maneres de protegir les dades locals

security-pin = PIN
security-password = Contrasenya
security-pin-desc = Un codi de 6 dígits. Ràpid i còmode.
security-password-desc = Una contrasenya de text. Més segura, però més lenta d’introduir.
security-continue = Continua

## Comprovació del PIN o la contrasenya

security-checking-pin = Comprovant el PIN…
security-checking-password = Comprovant la contrasenya…
security-incorrect-pin = PIN incorrecte, torna-ho a provar.
security-incorrect-password = Contrasenya incorrecta, torna-ho a provar.
security-locked-minutes = Massa intents fallits. Torna-ho a provar d’aquí a { $count } min.
security-locked-seconds = Massa intents fallits. Torna-ho a provar d’aquí a { $count } s.
security-verify-failed = No s’ha pogut verificar

## Triar un PIN o contrasenya nous

security-pin-rules = Introdueix un PIN de 6 dígits.
security-password-rules = Introdueix una contrasenya (mínim 4 caràcters).
security-password-short = Massa curta. Usa almenys 4 caràcters.
security-create-pin = Crea un PIN
security-create-password = Crea una contrasenya
security-confirm-pin = Confirma el PIN
security-confirm-password = Confirma la contrasenya
security-reenter-pin = Torna a introduir el PIN.
security-reenter-password = Torna a introduir la contrasenya.
security-mismatch-pin = Els PIN no coincideixen. Torna-ho a provar.
security-mismatch-password = Les contrasenyes no coincideixen. Torna-ho a provar.

## Activar el xifratge

security-enable-title = Configura el xifratge
security-enable-text = Tria com protegir les teves dades locals. Si ho oblides, no hi ha manera de recuperar-ho!
security-enabling = Activant el xifratge
security-enabled = Xifratge activat
security-enable-failed = El xifratge ha fallat
security-enable-failed-text = No s’ha pogut activar el xifratge: { $error }

## Desactivar el xifratge

security-disable-title = Desactivar el xifratge?
security-disable-text = Es desxifraran totes les teves dades locals i se’n traurà la protecció amb PIN.<br><br><b>Els teus missatges i claus es desaran sense xifrar.</b><br><br>Això serveix per iniciar l’aplicació més de pressa en dispositius personals, però redueix la seguretat si perds el dispositiu o te’l roben.
security-disable-enter-pin = Introdueix el PIN
security-disable-enter-password = Introdueix la contrasenya
security-disable-lead-pin = Introdueix el PIN per desactivar el xifratge local.
security-disable-lead-password = Introdueix la contrasenya per desactivar el xifratge local.
security-disabling = Desactivant el xifratge
security-disabled = Xifratge desactivat
security-disable-failed = El desxifratge ha fallat
security-disable-failed-text = No s’ha pogut desactivar el xifratge: { $error }

## Canviar el PIN o la contrasenya

security-current-pin = Introdueix el PIN actual
security-current-password = Introdueix la contrasenya actual
security-current-lead-pin = Introdueix el PIN actual per continuar.
security-current-lead-password = Introdueix la contrasenya actual per continuar.
security-change-pin = Canvia el PIN
security-change-password = Canvia la contrasenya
security-change-text = Tria un tipus de protecció nou i un PIN o una contrasenya nous.
security-changing = Canviant el mètode de desbloqueig
security-changed = Mètode de desbloqueig actualitzat
security-change-failed = No s’han pogut tornar a xifrar les dades
security-change-failed-text = No s’ha pogut canviar el mètode de desbloqueig: { $error }

## Mentre es xifren o desxifren les dades

security-preparing = Preparant...
security-phase-decrypting = Desxifrant missatges... { $done } / { $total }
security-phase-encrypting = Xifrant missatges... { $done } / { $total }
security-phase-rekeying = Tornant a xifrar missatges... { $done } / { $total }
security-phase-finalizing = Acabant...
security-dont-close = No tanquis l’aplicació durant aquest procés

## Mostrar les claus privades

security-keys-ask = Mostrar les claus privades?
security-keys-title = Les teves claus
security-keys-enter = Mostra les claus privades
security-keys-lead-pin = Introdueix el PIN per mostrar les teves claus.
security-keys-lead-password = Introdueix la contrasenya per mostrar les teves claus.
security-keys-transfer = Inicia la sessió en un altre dispositiu
security-keys-transfer-hint = Per usar Vector en un altre dispositiu, fes servir <b>{ $button }</b>. És més ràpid, i les teves claus no surten mai d’aquest dispositiu d’una forma que algú altre pugui llegir.
security-keys-warning = Mostra les claus només per fer-ne una còpia fora de línia o per usar-les en una altra aplicació de Nostr. Qualsevol que les vegi pot llegir els teus missatges i actuar com si fossis tu.
security-keys-proceed = Mostra les claus igualment
security-keys-lead = Les teves claus són el teu compte. Qui les tingui pot llegir els teus missatges i parlar en nom teu. <b>Apunta-les en paper i no les comparteixis mai.</b>
security-keys-seed = Frase de recuperació
security-keys-nsec = Clau privada
security-keys-copy = Copia
security-keys-reveal = Toca per mostrar
security-keys-done = Fet
security-keys-moving = Et canvies de dispositiu? Inicia-hi la sessió amb un codi
security-export-failed = No s’ha pogut exportar

## Per què s’ha rebutjat un canvi de xifratge o una exportació

security-migration-running = Ja hi ha un canvi de xifratge en curs
security-wait-for-change = Espera que acabi el canvi de xifratge
security-not-enabled = El xifratge local no està activat
security-already-enabled = El xifratge ja està activat
security-account-changed = El compte ha canviat, no s’ha modificat res
security-export-external = Aquest és un compte amb signador extern. La teva clau d’identitat és a l’aplicació signadora i mai en aquest dispositiu, així que aquí no hi ha res per exportar.
security-export-account-changed = El compte ha canviat, així que no s’ha exportat res

## Canviar com es xifra el compte

security-rekey-starting = Començant...
security-rekey-keep-open = No tanquis l’aplicació durant aquest procés

## L’empremta o el bloqueig de pantalla del telèfon com a única credencial

security-biometric-offer-title = Protegir amb biometria?
security-biometric-offer-text = Desbloqueja Vector amb l’empremta, la cara o el PIN del dispositiu. No cal recordar cap PIN de Vector.<br><br>Tria Cancel·la per configurar un PIN o una contrasenya.
security-use-biometrics = Usa biometria
security-biometric-warning-title = Abans de continuar
security-biometric-warning-text = Vector quedarà protegit pel bloqueig de pantalla del dispositiu: empremta, cara o PIN del dispositiu.<br><br><b>No treguis el bloqueig de pantalla del telèfon sense desactivar abans el xifratge local a Vector</b>; si no, aquest dispositiu perdrà l’accés a les dades xifrades i hauràs de tornar a iniciar la sessió amb les teves claus.<br><br>Canviar el PIN o afegir empremtes sempre és segur.
security-biometric-rejected = El maquinari biomètric ha rebutjat la clau, torna-ho a provar
security-biometric-failed = No s’ha pogut activar la biometria
security-switch-credential-title = Canvia a PIN o contrasenya
security-switch-credential-text = Tria el PIN o la contrasenya que desbloquejarà Vector a partir d’ara. Si l’oblides, no hi ha manera de recuperar-ho!
security-switch-biometric-lead-pin = Introdueix el PIN actual per passar al desbloqueig biomètric.
security-switch-biometric-lead-password = Introdueix la contrasenya actual per passar al desbloqueig biomètric.
security-now-biometric = Ara es desbloqueja amb biometria
security-switch-failed = No s’ha pogut canviar
