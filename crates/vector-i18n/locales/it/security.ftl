### it: machine-drafted, awaiting review by native speakers.

security-pin = PIN
security-password = Password
security-pin-desc = Un codice di 6 cifre. Rapido e comodo.
security-password-desc = Una password di testo. Più sicura, ma più lenta da inserire.
security-continue = Continua

security-checking-pin = Verifica del PIN…
security-checking-password = Verifica della password…
security-incorrect-pin = PIN errato, riprova.
security-incorrect-password = Password errata, riprova.
security-locked-minutes = Troppi tentativi errati. Riprova tra { $count } min.
security-locked-seconds = Troppi tentativi errati. Riprova tra { $count } s.
security-verify-failed = Verifica non riuscita

security-pin-rules = Inserisci un PIN di 6 cifre.
security-password-rules = Inserisci una password (almeno 4 caratteri).
security-password-short = Troppo corta. Usa almeno 4 caratteri.
security-create-pin = Crea PIN
security-create-password = Crea password
security-confirm-pin = Conferma PIN
security-confirm-password = Conferma password
security-reenter-pin = Reinserisci il PIN.
security-reenter-password = Reinserisci la password.
security-mismatch-pin = I PIN non coincidono. Riprova.
security-mismatch-password = Le password non coincidono. Riprova.

security-enable-title = Configura la crittografia
security-enable-text = Scegli come proteggere i tuoi dati locali. Se te lo dimentichi, non c'è modo di recuperarlo!
security-enabling = Attivazione della crittografia
security-enabled = Crittografia attivata
security-enable-failed = Crittografia non riuscita
security-enable-failed-text = Impossibile attivare la crittografia: { $error }

security-disable-title = Disattivare la crittografia?
security-disable-text = Verranno decifrati tutti i tuoi dati locali e rimossa la protezione con PIN.<br><br><b>I tuoi messaggi e le tue chiavi verranno salvati in chiaro.</b><br><br>Può servire per avviare l'app più in fretta su dispositivi personali, ma riduce la sicurezza se il dispositivo viene perso o rubato.
security-disable-enter-pin = Inserisci il PIN
security-disable-enter-password = Inserisci la password
security-disable-lead-pin = Inserisci il PIN per disattivare la crittografia locale.
security-disable-lead-password = Inserisci la password per disattivare la crittografia locale.
security-disabling = Disattivazione della crittografia
security-disabled = Crittografia disattivata
security-disable-failed = Decifratura non riuscita
security-disable-failed-text = Impossibile disattivare la crittografia: { $error }

security-current-pin = Inserisci il PIN attuale
security-current-password = Inserisci la password attuale
security-current-lead-pin = Inserisci il PIN attuale per continuare.
security-current-lead-password = Inserisci la password attuale per continuare.
security-change-pin = Cambia PIN
security-change-password = Cambia password
security-change-text = Scegli un nuovo tipo di protezione e un nuovo PIN o una nuova password.
security-changing = Cambio del metodo di sblocco
security-changed = Metodo di sblocco aggiornato
security-change-failed = Impossibile cifrare di nuovo i dati
security-change-failed-text = Impossibile cambiare il metodo di sblocco: { $error }

security-preparing = Preparazione…
security-phase-decrypting = Decifratura dei messaggi… { $done } / { $total }
security-phase-encrypting = Cifratura dei messaggi… { $done } / { $total }
security-phase-rekeying = Ricifratura dei messaggi… { $done } / { $total }
security-phase-finalizing = Completamento…
security-dont-close = Non chiudere l'app durante questa operazione

security-keys-ask = Mostrare le chiavi private?
security-keys-title = Le tue chiavi
security-keys-enter = Mostra chiavi private
security-keys-lead-pin = Inserisci il PIN per mostrare le tue chiavi.
security-keys-lead-password = Inserisci la password per mostrare le tue chiavi.
security-keys-transfer = Accedi su un altro dispositivo
security-keys-transfer-hint = Per usare Vector su un altro dispositivo, usa invece <b>{ $button }</b>. È più veloce, e le tue chiavi non lasciano mai questo dispositivo in una forma leggibile da altri.
security-keys-warning = Mostra le chiavi solo per salvarne una copia offline o per usarle in un'altra app Nostr. Chiunque le veda può leggere i tuoi messaggi e agire a tuo nome.
security-keys-proceed = Mostra comunque
security-keys-lead = Le tue chiavi sono il tuo account. Chiunque le abbia può leggere i tuoi messaggi e scrivere a tuo nome. <b>Scrivile su carta, offline, e non condividerle mai.</b>
security-keys-seed = Frase di recupero
security-keys-nsec = Chiave privata
security-keys-copy = Copia
security-keys-reveal = Tocca per mostrare
security-keys-done = Fatto
security-keys-moving = Cambi dispositivo? Accedi lì con un codice

security-export-failed = Esportazione non riuscita

security-migration-running = È già in corso una modifica della crittografia
security-wait-for-change = Attendi che la modifica della crittografia finisca
security-not-enabled = La crittografia locale non è attiva
security-already-enabled = La crittografia è già attiva
security-account-changed = Account cambiato, nulla è stato modificato
security-export-external = Questo è un account con firmatario esterno. La tua chiave di identità sta nell'app del firmatario, mai su questo dispositivo, quindi qui non c'è nulla da esportare.
security-export-account-changed = L'account è cambiato, quindi non è stato esportato nulla

security-rekey-starting = Avvio…
security-rekey-keep-open = Non chiudere l'app durante questa operazione

security-biometric-offer-title = Proteggere con la biometria?
security-biometric-offer-text = Sblocca Vector con impronta, volto o PIN del dispositivo. Nessun PIN di Vector da ricordare.<br><br>Scegli Annulla per impostare invece un PIN o una password.
security-use-biometrics = Usa biometria
security-biometric-warning-title = Prima di continuare
security-biometric-warning-text = Vector sarà protetto dal blocco schermo del dispositivo: impronta, volto o PIN del dispositivo.<br><br><b>Non rimuovere il blocco schermo del telefono senza prima disattivare la crittografia locale in Vector</b>, altrimenti questo dispositivo perde l'accesso ai suoi dati cifrati e dovrai accedere di nuovo con le tue chiavi.<br><br>Cambiare il PIN o aggiungere impronte è sempre sicuro.
security-biometric-rejected = L'hardware biometrico ha rifiutato la chiave, riprova
security-biometric-failed = Impossibile attivare la biometria
security-switch-credential-title = Passa a PIN o password
security-switch-credential-text = Scegli il PIN o la password che sbloccherà Vector d'ora in poi. Se te li dimentichi, non c'è modo di recuperarli!
security-switch-biometric-lead-pin = Inserisci il PIN attuale per passare allo sblocco biometrico.
security-switch-biometric-lead-password = Inserisci la password attuale per passare allo sblocco biometrico.
security-now-biometric = Ora si sblocca con la biometria
security-switch-failed = Impossibile passare
