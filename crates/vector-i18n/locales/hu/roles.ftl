### hu: machine-drafted, awaiting review by native speakers.

roles-section-role-list = Ranglista
    .keys = rangok rang lista sorrend létrehozás jogosultságok

roles-section-everyone-permissions = Jogosultságok
    .keys = mindenki everyone rang jogosultságok kitiltás kirúgás kezelés

roles-section-role-display = Megjelenítés
    .keys = rang név szín hozzáférés csatorna

roles-section-role-permissions = Jogosultságok
    .keys = rang jogosultságok kitiltás kirúgás kezelés

roles-section-role-members = Tagok
    .keys = rang tagok kinek van hozzárendelés adás

roles-perm-manage-community = Közösség kezelése
    .desc = Módosíthatja a közösség nevét, ikonját és leírását.

roles-perm-manage-channels = Csatornák kezelése
    .desc = Létrehozhat, átnevezhet és törölhet csatornákat.

roles-perm-manage-roles = Rangok kezelése
    .desc = Létrehozhat és szerkeszthet a sajátjánál alacsonyabb rangokat, és a tagoknak adhatja őket.

roles-perm-create-invites = Meghívók létrehozása
    .desc = Létrehozhat meghívólinkeket, és közvetlenül is meghívhat másokat.

roles-perm-view-audit-log = Eseménynapló megtekintése
    .desc = Láthatja a moderálási és kezelési műveletek naplóját.

roles-perm-kick = Tagok kirúgása
    .desc = Eltávolíthatja a nála alacsonyabb rangú tagokat. A kirúgott tag visszatérhet.

roles-perm-ban = Tagok kitiltása
    .desc = Kitilthatja a nála alacsonyabb rangú tagokat. Nem írhatnak többé, és végleg elveszítik a hozzáférésüket.

roles-perm-manage-messages = Üzenetek kezelése
    .desc = Elrejtheti a nála alacsonyabb rangú tagok üzeneteit.

roles-perm-pin = Üzenetek kitűzése
    .desc = Kitűzhet üzeneteket a csatornákban, hogy mindenki lássa őket.
roles-perm-manage-threads = Szálak kezelése
    .desc = Posztokat zárolhat, és bármelyik poszt címét és címkéit szerkesztheti.

roles-perm-timeout = Tagok felfüggesztése
    .desc = Egy időre elnémíthatja a nála alacsonyabb rangú tagokat.

roles-perm-manage-nicknames = Becenevek kezelése
    .desc = Módosíthatja a nála alacsonyabb rangú tagok becenevét.

roles-perm-view-channels = Csatornák megtekintése
    .desc = Láthatja a csatornákat, és olvashatja a tartalmukat.
roles-perm-view-channels-locks = Kikapcsolva a csatornák priváttá válnak: csak azok a rangok és tagok olvashatják őket, akiknek a csatorna engedi.

roles-perm-send = Üzenetek küldése
    .desc = Írhat a csatornákba.

roles-perm-threads = Üzenetek küldése szálakban
    .desc = Válaszolhat a szálakban.

roles-perm-attach = Fájlok csatolása
    .desc = Képeket, videókat és fájlokat oszthat meg.

roles-perm-react = Reakciók hozzáadása
    .desc = Reagálhat az üzenetekre.

roles-perm-history = Üzenetelőzmények olvasása
    .desc = Olvashatja azokat az üzeneteket is, amelyek a hozzáférése előtt íródtak.

roles-perm-connect = Csatlakozás
    .desc = Csatlakozhat a hívásokhoz.

roles-perm-speak = Beszéd
    .desc = Beszélhet a hívásokban.

roles-perm-video = Videó
    .desc = Megoszthatja a kameráját vagy a képernyőjét a hívásokban.

roles-perm-priority = Elsőbbségi beszélő
    .desc = Amíg beszél, a többiek lehalkulnak.

roles-perm-mute = Tagok némítása
    .desc = Elnémíthatja a hívásokban a nála alacsonyabb rangú tagokat.

roles-perm-deafen = Tagok süketítése
    .desc = Süketítheti a hívásokban a nála alacsonyabb rangú tagokat.

roles-perm-move = Tagok áthelyezése
    .desc = Áthelyezheti a nála alacsonyabb rangú tagokat egyik hívásból a másikba.

roles-perm-mention-everyone = Az @everyone megemlítése
    .desc = Egyszerre értesíthet mindenkit, és bármelyik rangot megemlítheti.

roles-perm-change-nickname = Becenév módosítása
    .desc = Megválaszthatja, milyen néven szerepel ebben a közösségben.

roles-group-community = Közösség

roles-group-moderation = Moderálás

roles-group-channels = Csatornák

roles-group-voice = Hang

roles-group-chat = Csevegés

roles-title = Rangok

roles-loading = Betöltés...

roles-private-channel = egy privát csatorna

roles-owner = Tulajdonos

roles-none = Még nincs rang. Hozz létre egyet, hogy jogosultságokat adhass a tagoknak.

roles-unnamed = Névtelen rang

roles-held = { $count ->
    [one] { $count } tag
   *[other] { $count } tag
}

roles-held-everyone = minden tag

roles-upgrade-title = Új rangrendszer érhető el

roles-upgrade-text = @everyone, csatornánkénti és hangjogosultságok, törölhető rangok. Minden rang megmarad, és a privát csatornákat továbbra is ugyanazok olvashatják.

roles-upgrade = Bekapcsolás

roles-create = Rang létrehozása

roles-lede = A tagok minden rangjuk jogosultságait megkapják. Egy rang csak a nála alacsonyabbakat kezelheti, ezért számít a sorrend: húzással rendezheted őket.

roles-count = { $max ->
    [one] { $count } / { $max } rang
   *[other] { $count } / { $max } rang
}

roles-back = Összes rang

roles-everyone-lede = Ennyi jogosultsága van minden tagnak, rang nélkül is. A rangok csak hozzáadhatnak ehhez, elvenni nem tudnak belőle.

roles-custom-colour = Egyéni szín

roles-preview-unnamed = új rang

roles-new = Új rang

roles-read-only = Ez a rang legalább olyan magas, mint a tiéd, ezért csak megnézheted, nem módosíthatod.

roles-name = Rang neve

roles-colour = Rang színe

roles-display-separately = Tagok külön csoportban
    .desc = A taglistán a rang neve alatt jelennek meg a tagjai.

roles-mentionable = Bárki megemlítheti ezt a rangot
    .desc = Ha ki van kapcsolva, csak azok értesíthetik, akik az @everyone-t is megemlíthetik.

roles-access = Hozzáférés

roles-access-every-channel = Minden csatorna

roles-access-only = Csak #{ $channel }

roles-access-hint = Ha egy rang egyetlen privát csatornához tartozik, azzal lehet bejutni: a csatornát csak az olvashatja, akinek ez a rangja megvan. Ez a rang létrehozása után már nem módosítható.

roles-access-scoped = Csak #{ $channel }. A csatornát az olvashatja, akinek megvan ez a rangja.

roles-access-everywhere = Minden csatorna.

roles-permissions-lede = Csak olyan jogosultságot kapcsolhatsz be, amely neked is megvan.

roles-all-hold = Már mindenkinek megvan ez a rang.

roles-no-matches = Nincs találat.

roles-cancel = Mégse

roles-adding = Hozzáadás...

roles-add = Hozzáadás

roles-add-count = Hozzáadás ({ $count })

roles-nobody = Még senkinek sincs meg ez a rang.

roles-remove = Rang elvétele

roles-members = Tagok

roles-add-members = Tagok hozzáadása

roles-delete = Rang törlése

roles-new-name = új rang

roles-this-role = ez a rang

roles-delete-title = Rang törlése

roles-delete-text = { $holders ->
    [0] Törlöd ezt a rangot: { $name }? Ez nem vonható vissza.
    [one] Törlöd ezt a rangot: { $name }? Akinek megvan, elveszíti a vele járó jogosultságokat. Ez nem vonható vissza.
   *[other] Törlöd ezt a rangot: { $name }? Most { $holders } tagnak van meg, ők elveszítik a vele járó jogosultságokat. Ez nem vonható vissza.
}

roles-switch-title = Áttérés az új rangokra

roles-switch-text = Bevezeti az @everyone-t, a csatornánkénti jogosultságokat és a rangok törlését. Minden rang megmarad. Akik régebbi Vectort használnak, azoknál a váltás előtti rangok maradnak érvényben, és a későbbi változásokat csak frissítés után látják.

roles-switch = Bekapcsolás

roles-name-required = Adj nevet a rangnak

roles-change-failed = Nem sikerült módosítani a rangokat

roles-holders-failed = Nem sikerült módosítani, kinek van meg ez a rang
