### La configuració d’una comunitat: pàgines i seccions.

## Pàgines

community-settings-page-overview = Resum
community-settings-page-relays = Relés
community-settings-page-roles = Rols
community-settings-page-bans = Vetos
community-settings-page-audit = Registre d’auditoria

## Seccions

community-settings-section-identity = Icona i nom
    .keys = icona avatar logotip imatge foto nom títol canviar nom
community-settings-section-banner = Bàner
    .keys = bàner portada capçalera art fons imatge foto
community-settings-section-description = Descripció
    .keys = descripció sobre bio resum
community-settings-section-system-messages = Missatges del sistema
    .keys = missatges del sistema unió sortida s’ha unit ha marxat benvinguda canal
community-settings-section-landing-channel = Canal d’entrada
    .keys = canal d’entrada primer inici nous membres normes benvinguda verificar captcha incorporació
community-settings-section-relay-list = Relés d’allotjament
    .keys = relés servidors allotjament xarxa nostr
community-settings-section-voice-relays = Relés de veu
    .keys = relés de veu iroh trucades àudio
community-settings-section-ban-list = Membres vetats
    .keys = vetos vetats desvetar bloquejats expulsats
community-settings-section-audit-list = Registre d’auditoria
    .keys = auditoria registre historial canvis accions qui quan

## Comprovació d’una adreça de relé

community-settings-relay-invalid = Aquesta no és una adreça de relé.
community-settings-relay-scheme = Usa wss://, o ws:// per a una adreça .onion o .i2p.
community-settings-relay-listed = Aquest relé ja és a la llista.
community-settings-voice-relay-scheme = Un relé de veu és una adreça https://.
community-settings-voice-relays-max = { $count ->
    [one] Com a màxim { $count } relé de veu.
   *[other] Com a màxim { $count } relés de veu.
}

## Resum

community-settings-new = Nou
community-settings-add-banner = Afegeix un bàner
community-settings-no-banner = Sense bàner
community-settings-change-icon = Canvia la icona
community-settings-change-banner = Canvia el bàner
community-settings-remove = Treu
community-settings-remove-banner = Treu el bàner
community-settings-name = Nom de la comunitat
community-settings-icon-hint = La icona es mostra a la barra lateral i al costat de cada invitació. Les imatges quadrades es retallen millor.
community-settings-description-hint = De què va aquesta comunitat
community-settings-system-messages = Missatges d’unió i sortida
community-settings-system-messages-hint = En un canal privat, només els veuen els membres que el poden llegir.
community-settings-landing = On comencen els membres nous
community-settings-landing-hint = S’obre primer en unir-s’hi, fins que trien un altre canal.
community-settings-landing-first = Primer canal que poden llegir
community-settings-system-messages-off = Desactivat

## Relés

community-settings-auth-tip = Què vol dir AUTH
community-settings-add = Afegeix
community-settings-no-relays = No hi ha relés registrats per a aquesta comunitat.
community-settings-iroh-relays = Usant els relés públics d’iroh, gestionats per n0.
community-settings-learn-more = Més informació
community-settings-relays-lede = Tots els missatges, canals i llistes de membres d’aquesta comunitat són en aquests relés, xifrats d’extrem a extrem.
community-settings-relays-hint = Un relé nou es comprova i rep tot l’historial de la comunitat abans que ningú hi passi, i els relés antics diuen als membres on ha anat tothom.
community-settings-relay-auth = Auth
community-settings-voice-relays-lede = Els canals de veu es connecten a través d’aquests relés, xifrats d’extrem a extrem. Cada relé veu des d’on es connecta cada participant.

## Vetos

community-settings-no-matches = Cap resultat.
community-settings-no-bans = No hi ha ningú vetat d’aquesta comunitat.
community-settings-select-all = Selecciona-ho tot ({ $count })
community-settings-deselect-all = Desselecciona-ho tot ({ $count })
community-settings-select-matches = Selecciona els resultats ({ $count })
community-settings-deselect-matches = Desselecciona els resultats ({ $count })
community-settings-bans-lede = Un membre vetat és silenciat a tota la comunitat i no hi pot tornar a entrar fins que se li aixequi el veto.
community-settings-bans-count = { $count } de { $max }
community-settings-unban-all = Aixeca tots els vetos
community-settings-unban = Aixeca el veto a { $count }
community-settings-unbanning = Aixecant el veto a { $count }...
community-settings-selected = { $count ->
    [one] { $count } membre seleccionat
   *[other] { $count } membres seleccionats
}
community-settings-clear = Neteja

## Registre d’auditoria

community-settings-audit-reading = Llegint l’historial d’aquesta comunitat…
community-settings-audit-empty = Encara no ha passat res aquí.
community-settings-show-more = Mostra’n més
community-settings-audit-compacted = Una part de l’historial d’abans d’una renovació de claus no es pot llegir, perquè aquest dispositiu encara no era a la comunitat.
community-settings-sync-report = Informe de sincronització
community-settings-refresh = Actualitza
community-settings-audit-lede = Cada canvi en aquesta comunitat, signat per qui el va fer.

## La barra de desar

community-settings-saving-progress = Desant { $percent }%
community-settings-saving = Desant...
community-settings-save-before-closing = Desa o restableix els canvis abans de tancar
community-settings-unsaved = Tens canvis sense desar
community-settings-reset = Restableix
community-settings-save = Desa els canvis

community-settings-unnamed = Comunitat

## Informe de sincronització

community-settings-report-reading = Llegint el pla de control…
community-settings-report-flagged = Val la pena mirar-ho
community-settings-report-full = Informe complet
community-settings-report-lede = Com llegeix aquest dispositiu la comunitat. Només versions i ID curts, es poden compartir sense risc.
community-settings-report-close = Tanca
community-settings-report-copy = Copia l’informe

## Sortir d’una comunitat o eliminar-la

community-settings-not-deleted = No s’ha eliminat
community-settings-not-deleted-text = El nom no coincidia, així que no s’ha canviat res.
community-settings-delete-failed = No s’ha pogut eliminar
community-settings-leave-failed = No s’ha pogut sortir

## Relés

community-settings-auth-title = Aquest relé usa AUTH
community-settings-auth-text = Els relés AUTH demanen que cada aplicació iniciï la sessió amb la seva clau de Nostr. Vector l’inicia com tu, així que el relé pot vincular el teu npub amb aquesta comunitat cada vegada que et connectes. Sense AUTH, el relé només veu aquesta comunitat a través de les claus anònimes de Concord.

    Per a connexions més ràpides i més privadesa, usa relés sense AUTH.
community-settings-relays-max = Com a màxim { $max } relés.
community-settings-relays-checking = Comprovant els relés nous
community-settings-relay-refused = Aquest relé no pot allotjar la comunitat
community-settings-relay-cant-hold = { $relay } no pot allotjar aquesta comunitat.
community-settings-move-title = Abans de moure aquesta comunitat
community-settings-move-text = { $cautions }<br><br>Vols moure-la igualment?
community-settings-move-anyway = Mou-la igualment
community-settings-moving = Movent-se a relés nous
community-settings-moved = Tothom seguirà la comunitat als seus relés nous
community-settings-moved-gaps = Moguda, amb alguns buits
community-settings-unban-failed = No s’ha pogut aixecar el veto
community-settings-report-copied = Informe de sincronització copiat
community-settings-report-unread = No s’ha pogut llegir l’informe.
community-settings-audit-unread = No s’ha pogut llegir el registre d’auditoria.

## Què pot anar malament en moure’s a aquests relés

community-settings-caution-throttled = { $relays } ha alentit una breu ràfega d’esdeveniments de prova. Una comunitat en un relé amb límit de peticions pot perdre publicacions i desincronitzar-se quan hi ha molta activitat.
community-settings-caution-tor = { $count ->
    [one] A { $relays } només s’hi pot arribar per Tor. Els membres que usin Vector per Estàndard o I2P no hi arribaran.
   *[other] A { $relays } només s’hi pot arribar per Tor. Els membres que usin Vector per Estàndard o I2P no hi arribaran.
}
community-settings-caution-tor-last = { $count ->
    [one] A { $relays } només s’hi pot arribar per Tor. Els membres que usin Vector per Estàndard o I2P no hi arribaran i, sense cap altre relé, perdrien aquesta comunitat.
   *[other] A { $relays } només s’hi pot arribar per Tor. Els membres que usin Vector per Estàndard o I2P no hi arribaran i, sense cap altre relé, perdrien aquesta comunitat.
}
community-settings-caution-i2p = { $count ->
    [one] A { $relays } només s’hi pot arribar per I2P. Els membres que usin Vector per Estàndard o Tor no hi arribaran.
   *[other] A { $relays } només s’hi pot arribar per I2P. Els membres que usin Vector per Estàndard o Tor no hi arribaran.
}
community-settings-caution-i2p-last = { $count ->
    [one] A { $relays } només s’hi pot arribar per I2P. Els membres que usin Vector per Estàndard o Tor no hi arribaran i, sense cap altre relé, perdrien aquesta comunitat.
   *[other] A { $relays } només s’hi pot arribar per I2P. Els membres que usin Vector per Estàndard o Tor no hi arribaran i, sense cap altre relé, perdrien aquesta comunitat.
}

## Canviar la icona o el bàner d’una comunitat

community-art-upload-stopped = La pujada s’ha aturat
community-art-icon-failed = No s’ha pogut actualitzar la icona
community-art-pick-icon = Tria la icona de la comunitat
community-art-pick-image = Tria una imatge
community-art-unreadable = No s’ha pogut llegir aquesta imatge
