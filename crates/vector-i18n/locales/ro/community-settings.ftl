### ro: machine-drafted, awaiting review by native speakers.

community-settings-page-overview = Prezentare generală

community-settings-page-relays = Relee

community-settings-page-roles = Roluri

community-settings-page-bans = Banuri

community-settings-page-audit = Jurnal de audit

community-settings-section-identity = Pictogramă și nume
    .keys = pictogramă icon avatar logo poză imagine nume titlu redenumește

community-settings-section-banner = Banner
    .keys = banner copertă antet artă fundal poză imagine

community-settings-section-description = Descriere
    .keys = descriere despre bio rezumat

community-settings-section-system-messages = Mesaje de sistem
    .keys = mesaje sistem alăturare părăsire alăturat plecat bun venit canal

community-settings-section-landing-channel = Canal de întâmpinare
    .keys = canal întâmpinare primul start membri noi reguli bun venit verificare captcha integrare

community-settings-section-relay-list = Relee de găzduire
    .keys = relee servere găzduire rețea nostr

community-settings-section-voice-relays = Relee vocale
    .keys = relee vocale iroh apeluri audio

community-settings-section-ban-list = Membri cu ban
    .keys = ban banuri interzis scos ban deblocare blocat dat afară

community-settings-section-audit-list = Jurnal de audit
    .keys = audit jurnal istoric modificări acțiuni cine când înregistrare

community-settings-relay-invalid = Aceasta nu este o adresă de releu.

community-settings-relay-scheme = Folosește wss:// sau ws:// pentru o adresă .onion sau .i2p.

community-settings-relay-listed = Acest releu este deja în listă.

community-settings-voice-relay-scheme = Un releu vocal este o adresă https://.

community-settings-voice-relays-max = { $count ->
    [one] Cel mult { $count } releu vocal.
    [few] Cel mult { $count } relee vocale.
   *[other] Cel mult { $count } de relee vocale.
}

community-settings-new = Nou

community-settings-add-banner = Adaugă un banner

community-settings-no-banner = Fără banner

community-settings-change-icon = Schimbă pictograma

community-settings-change-banner = Schimbă bannerul

community-settings-remove = Elimină

community-settings-remove-banner = Elimină bannerul

community-settings-name = Numele comunității

community-settings-icon-hint = Pictograma apare în bara laterală și lângă fiecare invitație. Imaginile pătrate se decupează cel mai bine.

community-settings-description-hint = Despre ce este această comunitate

community-settings-system-messages = Mesaje de alăturare și părăsire

community-settings-system-messages-hint = Într-un canal privat, le văd doar membrii care îl pot citi.

community-settings-landing = Unde încep membrii noi

community-settings-landing-hint = Se deschide primul după alăturare, până aleg alt canal.

community-settings-landing-first = Primul canal pe care îl pot citi

community-settings-system-messages-off = Dezactivat

community-settings-auth-tip = Ce înseamnă AUTH

community-settings-add = Adaugă

community-settings-no-relays = Niciun releu înregistrat pentru această comunitate.

community-settings-iroh-relays = Se folosesc releele publice iroh, administrate de n0.

community-settings-learn-more = Află mai multe

community-settings-relays-lede = Fiecare mesaj, canal și listă de membri din această comunitate se află pe aceste relee, criptat integral (end-to-end).

community-settings-relays-hint = Un releu nou este verificat și primește întregul istoric al comunității înainte ca cineva să treacă la el, iar releele vechi le spun membrilor unde s-au mutat toți.

community-settings-relay-auth = Auth

community-settings-voice-relays-lede = Canalele vocale se conectează prin aceste relee, criptat integral (end-to-end). Fiecare releu vede de unde se conectează apelanții.

community-settings-no-matches = Nicio potrivire.

community-settings-no-bans = Nimeni nu are ban în această comunitate.

community-settings-select-all = Selectează tot ({ $count })

community-settings-deselect-all = Deselectează tot ({ $count })

community-settings-select-matches = Selectează potrivirile ({ $count })

community-settings-deselect-matches = Deselectează potrivirile ({ $count })

community-settings-bans-lede = Un membru cu ban nu mai poate scrie nicăieri în această comunitate și nu poate reveni până nu i se scoate banul.

community-settings-bans-count = { $count } din { $max }

community-settings-unban-all = Scoate toate banurile

community-settings-unban = Scoate banul ({ $count })

community-settings-unbanning = Se scot banurile ({ $count })...

community-settings-selected = { $count ->
    [one] { $count } membru selectat
    [few] { $count } membri selectați
   *[other] { $count } de membri selectați
}

community-settings-clear = Șterge selecția

community-settings-audit-reading = Se citește istoricul acestei comunități…

community-settings-audit-empty = Încă nu s-a întâmplat nimic aici.

community-settings-show-more = Arată mai multe

community-settings-audit-compacted = O parte din istoricul dinaintea unei reînnoiri a cheilor nu poate fi citită, pentru că acest dispozitiv nu era încă în comunitate.

community-settings-sync-report = Raport de sincronizare

community-settings-refresh = Reîmprospătează

community-settings-audit-lede = Fiecare modificare a acestei comunități, semnată de cine a făcut-o.

community-settings-saving-progress = Se salvează { $percent }%

community-settings-saving = Se salvează...

community-settings-save-before-closing = Salvează sau resetează modificările înainte de a închide

community-settings-unsaved = Ai modificări nesalvate

community-settings-reset = Resetează

community-settings-save = Salvează modificările

community-settings-unnamed = Comunitate

community-settings-report-reading = Se citește planul de control…

community-settings-report-flagged = Merită verificat

community-settings-report-full = Raport complet

community-settings-report-lede = Cum citește acest dispozitiv comunitatea. Doar versiuni și ID-uri scurte, sigur de distribuit.

community-settings-report-close = Închide

community-settings-report-copy = Copiază raportul

community-settings-not-deleted = Nu a fost ștearsă

community-settings-not-deleted-text = Numele nu s-a potrivit, deci nimic nu a fost modificat.

community-settings-delete-failed = Ștergerea a eșuat

community-settings-leave-failed = Părăsirea a eșuat

community-settings-auth-title = Acest releu folosește AUTH

community-settings-auth-text = Releele AUTH cer fiecărei aplicații să se autentifice cu cheia sa Nostr. Vector se autentifică ca tine, deci releul poate lega npub-ul tău de această comunitate la fiecare conectare. Fără AUTH, releul vede această comunitate doar prin cheile anonime Concord.
   

community-settings-relays-max = Cel mult { $max } relee.

community-settings-relays-checking = Se verifică releele noi

community-settings-relay-refused = Acest releu nu poate găzdui comunitatea

community-settings-relay-cant-hold = { $relay } nu poate găzdui această comunitate.

community-settings-move-title = Înainte ca această comunitate să se mute

community-settings-move-text = { $cautions }<br><br>Muți oricum?

community-settings-move-anyway = Mută oricum

community-settings-moving = Se mută pe relee noi

community-settings-moved = Toți vor urma comunitatea pe noile ei relee

community-settings-moved-gaps = Mutat, cu câteva goluri

community-settings-unban-failed = Banul nu a putut fi scos

community-settings-report-copied = Raport de sincronizare copiat

community-settings-report-unread = Raportul nu a putut fi citit.

community-settings-audit-unread = Jurnalul de audit nu a putut fi citit.

community-settings-caution-throttled = { $relays } a încetinit un scurt val de evenimente de test. O comunitate pe un releu cu limită de cereri poate pierde postări și se poate desincroniza când e aglomerat.

community-settings-caution-tor = Se poate ajunge la { $relays } doar prin Tor. Cine folosește Vector prin Standard sau I2P nu se va putea conecta.

community-settings-caution-tor-last = Se poate ajunge la { $relays } doar prin Tor. Cine folosește Vector prin Standard sau I2P nu se va putea conecta și, fără alt releu, ar pierde această comunitate.

community-settings-caution-i2p = Se poate ajunge la { $relays } doar prin I2P. Cine folosește Vector prin Standard sau Tor nu se va putea conecta.

community-settings-caution-i2p-last = Se poate ajunge la { $relays } doar prin I2P. Cine folosește Vector prin Standard sau Tor nu se va putea conecta și, fără alt releu, ar pierde această comunitate.

community-art-upload-stopped = Încărcarea s-a oprit

community-art-icon-failed = Pictograma nu a putut fi actualizată

community-art-pick-icon = Alege pictograma comunității

community-art-pick-image = Alege imaginea

community-art-unreadable = Acea imagine nu a putut fi citită
