### it: machine-drafted, awaiting review by native speakers.

roles-section-role-list = Elenco dei ruoli
    .keys = ruoli elenco ordine grado crea permessi roles role list order rank create permissions
roles-section-everyone-permissions = Permessi
    .keys = tutti ruolo permessi banna espelli gestisci everyone role permissions ban kick manage
roles-section-role-display = Aspetto
    .keys = ruolo nome colore accesso canale ambito role name colour color access channel scope
roles-section-role-permissions = Permessi
    .keys = ruolo permessi banna espelli gestisci role permissions ban kick manage
roles-section-role-members = Membri
    .keys = ruolo membri titolari assegna dai role members holders assign give

roles-perm-manage-community = Gestisci community
    .desc = Cambia nome, icona e descrizione della community.
roles-perm-manage-channels = Gestisci canali
    .desc = Crea, rinomina ed elimina canali.
roles-perm-manage-roles = Gestisci ruoli
    .desc = Crea e modifica ruoli inferiori al proprio e li assegna ai membri.
roles-perm-create-invites = Crea inviti
    .desc = Crea link di invito e invita direttamente le persone.
roles-perm-view-audit-log = Vedi registro di controllo
    .desc = Vede la cronologia delle azioni di moderazione e gestione.
roles-perm-kick = Espelli membri
    .desc = Rimuove i membri di grado inferiore. Un membro espulso può rientrare.
roles-perm-ban = Banna membri
    .desc = Banna i membri di grado inferiore: non possono più scrivere e restano fuori per sempre.
roles-perm-manage-messages = Gestisci messaggi
    .desc = Nasconde i messaggi dei membri di grado inferiore.
roles-perm-pin = Fissa messaggi
    .desc = Fissa messaggi in un canale perché tutti li vedano.
roles-perm-manage-threads = Gestire i thread
    .desc = Bloccare i post e modificare titolo e tag di qualsiasi post.
roles-perm-timeout = Metti in timeout i membri
    .desc = Mette in timeout per un po' i membri di grado inferiore.
roles-perm-manage-nicknames = Gestisci soprannomi
    .desc = Cambia i soprannomi dei membri di grado inferiore.
roles-perm-view-channels = Vedi canali
    .desc = Vede i canali e legge ciò che vi viene scritto.
roles-perm-view-channels-locks = Finché è disattivato, i canali diventano privati: possono leggerli solo i ruoli e i membri autorizzati dal canale.
roles-perm-send = Invia messaggi
    .desc = Scrive nei canali.
roles-perm-threads = Scrivi nei thread
    .desc = Risponde nei thread.
roles-perm-attach = Allega file
    .desc = Condivide immagini, video e file.
roles-perm-react = Aggiungi reazioni
    .desc = Reagisce ai messaggi.
roles-perm-history = Leggi la cronologia dei messaggi
    .desc = Legge ciò che è stato scritto prima di poter vedere un canale.
roles-perm-connect = Connetti
    .desc = Entra nelle chiamate.
roles-perm-speak = Parla
    .desc = Parla nelle chiamate.
roles-perm-video = Video
    .desc = Condivide la fotocamera o lo schermo nelle chiamate.
roles-perm-priority = Priorità di parola
    .desc = Si fa sentire sopra gli altri mentre parla.
roles-perm-mute = Silenzia membri
    .desc = Silenzia i membri di grado inferiore nelle chiamate.
roles-perm-deafen = Disattiva audio ai membri
    .desc = Disattiva l'audio in ingresso ai membri di grado inferiore nelle chiamate.
roles-perm-move = Sposta membri
    .desc = Sposta i membri di grado inferiore tra le chiamate.
roles-perm-mention-everyone = Menziona @everyone
    .desc = Avvisa tutti insieme e menziona qualsiasi ruolo.
roles-perm-change-nickname = Cambia soprannome
    .desc = Sceglie come farsi chiamare in questa community.

roles-group-community = Community
roles-group-moderation = Moderazione
roles-group-channels = Canali
roles-group-voice = Voce
roles-group-chat = Chat

roles-title = Ruoli
roles-loading = Caricamento...
roles-private-channel = un canale privato
roles-owner = Proprietario
roles-none = Ancora nessun ruolo. Creane uno per iniziare a dare permessi ai membri.
roles-unnamed = Ruolo senza nome
roles-held = { $count ->
    [one] { $count } membro
    [many] { $count } di membri
   *[other] { $count } membri
}
roles-held-everyone = tutti i membri
roles-upgrade-title = Sono disponibili nuovi ruoli
roles-upgrade-text = @everyone, permessi per canali e voce e ruoli eliminabili. Ogni ruolo viene mantenuto e i canali privati conservano chi può leggerli.
roles-upgrade = Passa
roles-create = Crea ruolo
roles-lede = I membri ottengono i permessi di ogni ruolo che hanno. Un ruolo può gestire solo i ruoli inferiori, quindi l'ordine conta: trascina per disporli.
roles-count = { $max ->
    [one] { $count } ruolo su { $max }
    [many] { $count } ruoli su { $max }
   *[other] { $count } ruoli su { $max }
}

roles-back = Tutti i ruoli
roles-everyone-lede = Ciò che ogni membro ha prima di qualsiasi ruolo. Un ruolo può aggiungere, mai togliere.
roles-custom-colour = Colore personalizzato
roles-preview-unnamed = nuovo ruolo
roles-new = Nuovo ruolo
roles-read-only = Questo ruolo è pari o superiore al tuo, quindi puoi vederlo ma non modificarlo.
roles-name = Nome del ruolo
roles-colour = Colore del ruolo
roles-display-separately = Mostra i membri separatamente
    .desc = Elenca i suoi membri sotto il nome del ruolo nella lista dei membri.
roles-mentionable = Consenti a chiunque di menzionare questo ruolo
    .desc = Altrimenti lo avvisano solo i membri che possono menzionare @everyone.
roles-access = Accesso
roles-access-every-channel = Ogni canale
roles-access-only = Solo #{ $channel }
roles-access-hint = Un ruolo di un canale privato ne controlla l'accesso: solo chi ha il ruolo può leggerlo. Non si può cambiare dopo aver creato il ruolo.
roles-access-scoped = Solo #{ $channel }: chi ha questo ruolo può leggere il canale.
roles-access-everywhere = Ogni canale.
roles-permissions-lede = Puoi attivare solo i permessi che hai anche tu.
roles-all-hold = Tutti hanno già questo ruolo.
roles-no-matches = Nessun risultato.
roles-cancel = Annulla
roles-adding = Aggiunta...
roles-add = Aggiungi
roles-add-count = Aggiungi { $count }
roles-nobody = Nessuno ha ancora questo ruolo.
roles-remove = Rimuovi dal ruolo
roles-members = Membri
roles-add-members = Aggiungi membri
roles-delete = Elimina ruolo

roles-new-name = nuovo ruolo
roles-this-role = questo ruolo
roles-delete-title = Elimina ruolo
roles-delete-text = { $holders ->
    [0] Eliminare { $name }? L'azione non può essere annullata.
    [one] Eliminare { $name }? Il membro che lo ha ne perde i permessi. L'azione non può essere annullata.
   *[other] Eliminare { $name }? I { $holders } membri che lo hanno ne perdono i permessi. L'azione non può essere annullata.
}
roles-switch-title = Passa ai nuovi ruoli
roles-switch-text = Aggiunge @everyone, i permessi dei canali e l'eliminazione dei ruoli. Ogni ruolo viene mantenuto. I membri con un Vector più vecchio conservano i ruoli precedenti al passaggio e non vedranno le modifiche successive finché non aggiornano.
roles-switch = Passa
roles-name-required = Un ruolo ha bisogno di un nome
roles-change-failed = Impossibile modificare i ruoli
roles-holders-failed = Impossibile cambiare chi ha questo ruolo
