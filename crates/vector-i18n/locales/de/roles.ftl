### de: machine-drafted, awaiting review by native speakers.

## Sections

roles-section-role-list = Rollenliste
    .keys = rollen rollenliste reihenfolge rang erstellen berechtigungen roles role list order rank create permissions
roles-section-everyone-permissions = Berechtigungen
    .keys = alle rolle berechtigungen rechte bannen kicken sperren rauswerfen verwalten everyone role permissions ban kick manage
roles-section-role-display = Darstellung
    .keys = rolle name farbe zugriff kanal bereich role name colour color access channel scope
roles-section-role-permissions = Berechtigungen
    .keys = rolle berechtigungen rechte bannen kicken sperren rauswerfen verwalten role permissions ban kick manage
roles-section-role-members = Mitglieder
    .keys = rolle mitglieder inhaber zuweisen vergeben role members holders assign give

## Permissions a role can hold

roles-perm-manage-community = Community verwalten
    .desc = Name, Symbol und Beschreibung der Community ändern.
roles-perm-manage-channels = Kanäle verwalten
    .desc = Kanäle erstellen, umbenennen und löschen.
roles-perm-manage-roles = Rollen verwalten
    .desc = Rollen unter der eigenen erstellen, bearbeiten und an Mitglieder vergeben.
roles-perm-create-invites = Einladungen erstellen
    .desc = Einladungslinks erstellen und Leute direkt einladen.
roles-perm-view-audit-log = Audit-Log ansehen
    .desc = Nachsehen, wer was moderiert oder verwaltet hat.
roles-perm-kick = Mitglieder kicken
    .desc = Mitglieder mit niedrigerem Rang entfernen. Wer gekickt wurde, kann wieder beitreten.
roles-perm-ban = Mitglieder bannen
    .desc = Mitglieder mit niedrigerem Rang bannen. Sie können nichts mehr schreiben und sind dauerhaft ausgeschlossen.
roles-perm-manage-messages = Nachrichten verwalten
    .desc = Nachrichten von Mitgliedern mit niedrigerem Rang ausblenden.
roles-perm-pin = Nachrichten anheften
    .desc = Nachrichten im Kanal so anheften, dass alle sie sehen.
roles-perm-manage-threads = Threads verwalten
    .desc = Beiträge sperren und Titel und Tags aller Beiträge bearbeiten.
roles-perm-timeout = Timeouts vergeben
    .desc = Mitgliedern mit niedrigerem Rang für eine Weile das Schreiben sperren.
roles-perm-manage-nicknames = Spitznamen verwalten
    .desc = Spitznamen von Mitgliedern mit niedrigerem Rang ändern.
roles-perm-view-channels = Kanäle ansehen
    .desc = Kanäle sehen und lesen, was darin gepostet wird.
roles-perm-view-channels-locks = Solange dies aus ist, werden Kanäle privat: Nur die Rollen und Mitglieder, die ein Kanal erlaubt, können ihn lesen.
roles-perm-send = Nachrichten senden
    .desc = In Kanälen schreiben.
roles-perm-threads = In Threads senden
    .desc = In Threads antworten.
roles-perm-attach = Dateien anhängen
    .desc = Bilder, Videos und Dateien teilen.
roles-perm-react = Reaktionen hinzufügen
    .desc = Auf Nachrichten reagieren.
roles-perm-history = Nachrichtenverlauf lesen
    .desc = Lesen, was gepostet wurde, bevor man den Kanal sehen konnte.
roles-perm-connect = Verbinden
    .desc = An Anrufen teilnehmen.
roles-perm-speak = Sprechen
    .desc = In Anrufen sprechen.
roles-perm-video = Video
    .desc = Kamera oder Bildschirm in Anrufen teilen.
roles-perm-priority = Vorrang beim Sprechen
    .desc = Beim Sprechen lauter zu hören sein als andere.
roles-perm-mute = Mitglieder stummschalten
    .desc = Mitglieder mit niedrigerem Rang in Anrufen stummschalten.
roles-perm-deafen = Mitgliedern den Ton ausschalten
    .desc = Mitgliedern mit niedrigerem Rang in Anrufen den Ton ausschalten.
roles-perm-move = Mitglieder verschieben
    .desc = Mitglieder mit niedrigerem Rang in andere Anrufe verschieben.
roles-perm-mention-everyone = @everyone erwähnen
    .desc = Alle auf einmal benachrichtigen und jede Rolle erwähnen.
roles-perm-change-nickname = Spitznamen ändern
    .desc = Selbst festlegen, wie man in dieser Community heißt.

## The groups the permissions are listed under

roles-group-community = Community
roles-group-moderation = Moderation
roles-group-channels = Kanäle
roles-group-voice = Sprachkanäle
roles-group-chat = Chat

## The role list

roles-title = Rollen
roles-loading = Wird geladen…
roles-private-channel = ein privater Kanal
roles-owner = Owner
roles-none = Noch keine Rollen. Erstelle eine, um Mitgliedern Berechtigungen zu geben.
roles-unnamed = Rolle ohne Namen
roles-held = { $count ->
    [one] { $count } Mitglied
   *[other] { $count } Mitglieder
}
roles-held-everyone = alle Mitglieder
roles-upgrade-title = Es gibt neue Rollen
roles-upgrade-text = @everyone, Berechtigungen für Kanäle und Sprache und Rollen, die sich löschen lassen. Alle Rollen werden übernommen, und wer private Kanäle lesen kann, bleibt gleich.
roles-upgrade = Umstellen
roles-create = Rolle erstellen
roles-lede = Mitglieder haben die Berechtigungen aller ihrer Rollen zusammen. Eine Rolle kann nur Rollen verwalten, die unter ihr stehen, deshalb kommt es auf die Reihenfolge an: Zieh sie dir zurecht.
roles-count = { $max ->
    [one] { $count } von { $max } Rolle
   *[other] { $count } von { $max } Rollen
}

## One role's pages

roles-back = Alle Rollen
roles-everyone-lede = Was jedes Mitglied auch ohne Rolle darf. Rollen können etwas hinzufügen, aber nie etwas wegnehmen.
roles-custom-colour = Eigene Farbe
roles-preview-unnamed = neue Rolle
roles-new = Neue Rolle
roles-read-only = Diese Rolle steht gleich hoch oder höher als deine. Du kannst sie dir ansehen, aber nicht ändern.
roles-name = Rollenname
roles-colour = Rollenfarbe
roles-display-separately = Mitglieder separat anzeigen
    .desc = Ihre Mitglieder stehen in der Mitgliederliste unter dem Namen der Rolle.
roles-mentionable = Alle dürfen diese Rolle erwähnen
    .desc = Sonst löst eine Erwähnung nur dann eine Benachrichtigung aus, wenn man auch @everyone erwähnen darf.
roles-access = Zugriff
roles-access-every-channel = Alle Kanäle
roles-access-only = Nur #{ $channel }
roles-access-hint = Gehört eine Rolle zu einem privaten Kanal, dann ist sie dessen Zugangsliste: Nur wer sie hat, kann dort lesen. Nach dem Erstellen lässt sich das nicht mehr ändern.
roles-access-scoped = Nur #{ $channel }. Wer diese Rolle hat, kann diesen Kanal lesen.
roles-access-everywhere = Alle Kanäle.
roles-permissions-lede = Du kannst nur Berechtigungen einschalten, die du selbst hast.
roles-all-hold = Alle haben diese Rolle bereits.
roles-no-matches = Keine Treffer.
roles-cancel = Abbrechen
roles-adding = Wird hinzugefügt…
roles-add = Hinzufügen
roles-add-count = { $count } hinzufügen
roles-nobody = Noch hat niemand diese Rolle.
roles-remove = Aus Rolle entfernen
roles-members = Mitglieder
roles-add-members = Mitglieder hinzufügen
roles-delete = Rolle löschen

## Deleting a role, and switching a community to the new roles

roles-new-name = neue Rolle
roles-this-role = diese Rolle
roles-delete-title = Rolle löschen
roles-delete-text = { $holders ->
    [0] { $name } löschen? Das kann nicht rückgängig gemacht werden.
    [one] { $name } löschen? Das Mitglied mit dieser Rolle verliert deren Berechtigungen. Das kann nicht rückgängig gemacht werden.
   *[other] { $name } löschen? Die { $holders } Mitglieder mit dieser Rolle verlieren deren Berechtigungen. Das kann nicht rückgängig gemacht werden.
}
roles-switch-title = Auf die neuen Rollen umstellen
roles-switch-text = Damit kommen @everyone, Kanalberechtigungen und löschbare Rollen. Alle Rollen werden übernommen. Mitglieder mit einer älteren Vector-Version behalten die Rollen von vorher und sehen spätere Änderungen erst nach einem Update.
roles-switch = Umstellen
roles-name-required = Eine Rolle braucht einen Namen
roles-change-failed = Die Rollen konnten nicht geändert werden
roles-holders-failed = Die Mitglieder dieser Rolle konnten nicht geändert werden
