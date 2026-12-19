### de: machine-drafted, awaiting review by native speakers.

## Sections

roles-section-role-list = Rollenliste
    .keys = rollen rollenliste reihenfolge rang erstellen berechtigungen roles role list order rank create permissions
roles-section-everyone-permissions = Berechtigungen
    .keys = alle rolle berechtigungen rechte sperren rauswerfen verwalten everyone role permissions ban kick manage
roles-section-role-display = Darstellung
    .keys = rolle name farbe zugriff kanal bereich role name colour color access channel scope
roles-section-role-permissions = Berechtigungen
    .keys = rolle berechtigungen rechte sperren rauswerfen verwalten role permissions ban kick manage
roles-section-role-members = Mitglieder
    .keys = rolle mitglieder inhaber zuweisen vergeben role members holders assign give

## Permissions a role can hold

roles-perm-manage-community = Community verwalten
    .desc = Name, Symbol und Beschreibung der Community ändern.
roles-perm-manage-channels = Kanäle verwalten
    .desc = Kanäle erstellen, umbenennen und löschen.
roles-perm-manage-roles = Rollen verwalten
    .desc = Rollen unterhalb der eigenen erstellen und bearbeiten und an Mitglieder vergeben.
roles-perm-create-invites = Einladungen erstellen
    .desc = Einladungslinks erstellen und Leute direkt einladen.
roles-perm-view-audit-log = Audit-Protokoll ansehen
    .desc = Das Protokoll der Moderations- und Verwaltungsaktionen einsehen.
roles-perm-kick = Mitglieder rauswerfen
    .desc = Mitglieder unterhalb der eigenen Rolle entfernen. Rausgeworfene Mitglieder können wieder beitreten.
roles-perm-ban = Mitglieder sperren
    .desc = Mitglieder unterhalb der eigenen Rolle sperren, sodass sie verstummen und dauerhaft ausgeschlossen sind.
roles-perm-manage-messages = Nachrichten verwalten
    .desc = Nachrichten von Mitgliedern unterhalb der eigenen Rolle ausblenden.
roles-perm-pin = Nachrichten anheften
    .desc = Nachrichten in einem Kanal für alle sichtbar anheften.
roles-perm-timeout = Mitgliedern eine Auszeit geben
    .desc = Mitglieder unterhalb der eigenen Rolle für eine Weile stummschalten.
roles-perm-manage-nicknames = Spitznamen verwalten
    .desc = Spitznamen von Mitgliedern unterhalb der eigenen Rolle ändern.
roles-perm-view-channels = Kanäle ansehen
    .desc = Kanäle sehen und lesen, was darin gepostet wird.
roles-perm-send = Nachrichten senden
    .desc = In Kanälen schreiben.
roles-perm-threads = In Threads senden
    .desc = In Threads antworten.
roles-perm-attach = Dateien anhängen
    .desc = Bilder, Videos und Dateien teilen.
roles-perm-react = Reaktionen hinzufügen
    .desc = Auf Nachrichten reagieren.
roles-perm-history = Nachrichtenverlauf lesen
    .desc = Lesen, was gepostet wurde, bevor ein Kanal sichtbar war.
roles-perm-connect = Verbinden
    .desc = An Anrufen teilnehmen.
roles-perm-speak = Sprechen
    .desc = In Anrufen sprechen.
roles-perm-video = Video
    .desc = Kamera oder Bildschirm in Anrufen teilen.
roles-perm-priority = Vorrangiger Sprecher
    .desc = Während des Sprechens lauter als andere zu hören sein.
roles-perm-mute = Mitglieder stummschalten
    .desc = Mitglieder unterhalb der eigenen Rolle in Anrufen stummschalten.
roles-perm-deafen = Mitgliedern den Ton ausschalten
    .desc = Mitgliedern unterhalb der eigenen Rolle in Anrufen den Ton ausschalten.
roles-perm-move = Mitglieder verschieben
    .desc = Mitglieder unterhalb der eigenen Rolle zwischen Anrufen verschieben.
roles-perm-mention-everyone = @everyone erwähnen
    .desc = Alle auf einmal benachrichtigen und beliebige Rollen erwähnen.
roles-perm-change-nickname = Spitznamen ändern
    .desc = Den eigenen Namen in dieser Community festlegen.

## The groups the permissions are listed under

roles-group-community = Community
roles-group-moderation = Moderation
roles-group-channels = Kanäle
roles-group-voice = Sprache
roles-group-chat = Chat

## The role list

roles-title = Rollen
roles-loading = Wird geladen ...
roles-private-channel = ein privater Kanal
roles-owner = Eigentümer
roles-none = Noch keine Rollen. Erstelle eine, um Mitgliedern Berechtigungen zu geben.
roles-unnamed = Unbenannte Rolle
roles-held = { $count ->
    [one] { $count } Mitglied
   *[other] { $count } Mitglieder
}
roles-held-everyone = alle Mitglieder
roles-upgrade-title = Neue Rollen verfügbar
roles-upgrade-text = @everyone, Kanal- und Sprachberechtigungen sowie löschbare Rollen. Jede Rolle wird übernommen und private Kanäle behalten ihre Leseberechtigten.
roles-upgrade = Umstellen
roles-create = Rolle erstellen
roles-lede = Mitglieder erhalten die Berechtigungen aller Rollen, die sie haben. Eine Rolle kann nur die Rollen unter ihr verwalten, daher zählt die Reihenfolge: Ziehe zum Anordnen.
roles-count = { $max ->
    [one] { $count } von { $max } Rolle
   *[other] { $count } von { $max } Rollen
}

## One role's pages

roles-back = Alle Rollen
roles-everyone-lede = Was jedes Mitglied vor allen Rollen hat. Eine Rolle kann etwas hinzufügen, aber nie wegnehmen.
roles-custom-colour = Eigene Farbe
roles-preview-unnamed = neue Rolle
roles-new = Neue Rolle
roles-read-only = Diese Rolle steht auf oder über deiner eigenen, daher kannst du sie ansehen, aber nicht ändern.
roles-name = Rollenname
roles-colour = Rollenfarbe
roles-display-separately = Mitglieder separat anzeigen
    .desc = Die Mitglieder in der Mitgliederliste unter dem Namen der Rolle auflisten.
roles-mentionable = Jeder darf diese Rolle erwähnen
    .desc = Sonst benachrichtigen sie nur Mitglieder, die @everyone erwähnen dürfen.
roles-access = Zugriff
roles-access-every-channel = Jeder Kanal
roles-access-only = Nur #{ $channel }
roles-access-hint = Eine auf einen privaten Kanal beschränkte Rolle ist die Zugriffsliste dieses Kanals: Wer sie hat, darf dort lesen. Das lässt sich nach dem Erstellen der Rolle nicht mehr ändern.
roles-access-scoped = Nur #{ $channel }. Wer diese Rolle hat, darf diesen Kanal lesen.
roles-access-everywhere = Jeder Kanal.
roles-permissions-lede = Du kannst nur Berechtigungen aktivieren, die du selbst hast.
roles-all-hold = Alle haben diese Rolle bereits.
roles-no-matches = Keine Treffer.
roles-cancel = Abbrechen
roles-adding = Wird hinzugefügt ...
roles-add = Hinzufügen
roles-add-count = { $count } hinzufügen
roles-nobody = Noch niemand hat diese Rolle.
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
roles-switch-text = Fügt @everyone, Kanalberechtigungen und das Löschen von Rollen hinzu. Jede Rolle wird übernommen. Mitglieder mit einer älteren Vector-Version behalten die Rollen von vor der Umstellung und sehen spätere Änderungen erst nach einem Update.
roles-switch = Umstellen
roles-name-required = Eine Rolle braucht einen Namen
roles-change-failed = Die Rollen konnten nicht geändert werden
roles-holders-failed = Die Inhaber dieser Rolle konnten nicht geändert werden
