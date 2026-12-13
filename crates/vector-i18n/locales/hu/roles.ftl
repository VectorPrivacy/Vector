### hu: machine-drafted, awaiting review by native speakers.

roles-section-role-list = Ranglista
    .keys = rangok ranglista sorrend rang létrehozás jogosultságok

roles-section-everyone-permissions = Jogosultságok
    .keys = mindenki rang jogosultságok kitiltás kirúgás kezelés

roles-section-role-display = Megjelenítés
    .keys = rang név szín hozzáférés csatorna hatókör

roles-section-role-permissions = Jogosultságok
    .keys = rang jogosultságok kitiltás kirúgás kezelés

roles-section-role-members = Tagok
    .keys = rang tagok birtokosok hozzárendelés adás

roles-perm-manage-community = Közösség kezelése
    .desc = A közösség nevének, ikonjának és leírásának módosítása.

roles-perm-manage-channels = Csatornák kezelése
    .desc = Csatornák létrehozása, átnevezése és törlése.

roles-perm-manage-roles = Rangok kezelése
    .desc = Rangok létrehozása és szerkesztése a sajátjuk alatt, és adásuk tagoknak.

roles-perm-create-invites = Meghívók létrehozása
    .desc = Meghívó linkek készítése és emberek közvetlen meghívása.

roles-perm-view-audit-log = Auditnapló megtekintése
    .desc = A moderációs és kezelési műveletek nyilvántartásának megtekintése.

roles-perm-kick = Tagok kirúgása
    .desc = Az alattuk lévő tagok eltávolítása. A kirúgott tag újra csatlakozhat.

roles-perm-ban = Tagok kitiltása
    .desc = Az alattuk lévő tagok kitiltása, elnémítása és végleges kizárása.

roles-perm-manage-messages = Üzenetek kezelése
    .desc = Az alattuk lévő tagok üzeneteinek elrejtése.

roles-perm-pin = Üzenetek kitűzése
    .desc = Üzenetek kitűzése egy csatornában, hogy mindenki lássa.

roles-perm-timeout = Tagok időkorlátozása
    .desc = Az alattuk lévő tagok elnémítása egy időre.

roles-perm-manage-nicknames = Becenevek kezelése
    .desc = Az alattuk lévő tagok becenevének módosítása.

roles-perm-view-channels = Csatornák megtekintése
    .desc = A csatornák látása és az ott posztoltak olvasása.

roles-perm-send = Üzenetek küldése
    .desc = Posztolás a csatornákban.

roles-perm-threads = Küldés szálakban
    .desc = Válaszolás szálakban.

roles-perm-attach = Fájlok csatolása
    .desc = Képek, videók és fájlok megosztása.

roles-perm-react = Reakciók hozzáadása
    .desc = Reagálás üzenetekre.

roles-perm-history = Üzenetelőzmények olvasása
    .desc = Annak elolvasása, ami azelőtt lett posztolva, hogy látták a csatornát.

roles-perm-connect = Csatlakozás
    .desc = Csatlakozás hívásokhoz.

roles-perm-speak = Beszéd
    .desc = Beszélgetés a hívásokban.

roles-perm-video = Videó
    .desc = Kamera vagy képernyő megosztása a hívásokban.

roles-perm-priority = Elsőbbségi beszélő
    .desc = Hallhatóvá válás mások beszéde közben is.

roles-perm-mute = Tagok némítása
    .desc = Az alattuk lévő tagok némítása a hívásokban.

roles-perm-deafen = Tagok süketítése
    .desc = Az alattuk lévő tagok süketítése a hívásokban.

roles-perm-move = Tagok áthelyezése
    .desc = Az alattuk lévő tagok áthelyezése hívások között.

roles-perm-mention-everyone = @everyone említése
    .desc = Mindenki egyszerre értesítése, és bármely rang említése.

roles-perm-change-nickname = Becenév módosítása
    .desc = Annak megválasztása, hogyan szerepelnek ebben a közösségben.

roles-group-community = Közösség

roles-group-moderation = Moderálás

roles-group-channels = Csatornák

roles-group-voice = Hang

roles-group-chat = Csevegés

roles-title = Rangok

roles-loading = Betöltés...

roles-private-channel = egy privát csatorna

roles-owner = Tulajdonos

roles-none = Még nincsenek rangok. Hozz létre egyet, hogy jogosultságokat adhass a tagoknak.

roles-unnamed = Névtelen rang

roles-held = { $count ->
    [one] { $count } tag
   *[other] { $count } tag
}

roles-held-everyone = minden tag

roles-upgrade-title = Új rangok érhetők el

roles-upgrade-text = @everyone, csatorna- és hangjogosultságok, és törölhető rangok. Minden rang átkerül, és a privát csatornák megtartják, kik olvashatják őket.

roles-upgrade = Váltás

roles-create = Rang létrehozása

roles-lede = A tagok minden általuk birtokolt rang jogosultságait megkapják. Egy rang csak a nála alacsonyabb rangokat kezelheti, ezért a sorrend számít: húzással rendezheted.

roles-count = { $max ->
    [one] { $count } / { $max } rang
   *[other] { $count } / { $max } rang
}

roles-back = Összes rang

roles-everyone-lede = Amit minden tag birtokol bármely rang előtt. Egy rang hozzáadhat, de soha nem vehet el belőle.

roles-custom-colour = Egyéni szín

roles-preview-unnamed = új rang

roles-new = Új rang

roles-read-only = Ez a rang a tiednél magasabban vagy azonos szinten van, ezért megtekintheted, de nem módosíthatod.

roles-name = Rang neve

roles-colour = Rang színe

roles-display-separately = Tagok külön megjelenítése
    .desc = A tagok listázása a rang neve alatt a taglistában.

roles-mentionable = Bárki említheti ezt a rangot
    .desc = Különben csak az @everyone-t említeni tudó tagok értesíthetik.

roles-access = Hozzáférés

roles-access-every-channel = Minden csatorna

roles-access-only = Csak #{ $channel }

roles-access-hint = A privát csatornára korlátozott rang a csatorna hozzáférési listája: a birtoklása teszi lehetővé az olvasást. Ez a rang létrehozása után nem módosítható.

roles-access-scoped = Csak #{ $channel }. Ennek a rangnak a birtoklása teszi lehetővé annak a csatornának az olvasását.

roles-access-everywhere = Minden csatorna.

roles-permissions-lede = Csak olyan jogosultságokat kapcsolhatsz be, amelyekkel te magad is rendelkezel.

roles-all-hold = Mindenki birtokolja már ezt a rangot.

roles-no-matches = Nincs találat.

roles-cancel = Mégse

roles-adding = Hozzáadás...

roles-add = Hozzáadás

roles-add-count = Hozzáadás: { $count }

roles-nobody = Még senki sem birtokolja ezt a rangot.

roles-remove = Eltávolítás a rangból

roles-members = Tagok

roles-add-members = Tagok hozzáadása

roles-delete = Rang törlése

roles-new-name = új rang

roles-this-role = ez a rang

roles-delete-title = Rang törlése

roles-delete-text = { $holders ->
    [0] Törlöd a(z) { $name } rangot? Ez nem vonható vissza.
    [one] Törlöd a(z) { $name } rangot? A birtokló tag elveszíti a jogosultságait. Ez nem vonható vissza.
   *[other] Törlöd a(z) { $name } rangot? A birtokló { $holders } tag elveszíti a jogosultságait. Ez nem vonható vissza.
}

roles-switch-title = Váltás az új rangokra

roles-switch-text = Hozzáadja az @everyone-t, a csatornajogosultságokat és a rangtörlést. Minden rang átkerül. A Vector régebbi verzióját használó tagok megtartják a váltás előtti rangokat, és a későbbi változásokat nem látják a frissítésig.

roles-switch = Váltás

roles-name-required = A rangnak nevet kell adni

roles-change-failed = A rangokat nem sikerült módosítani

roles-holders-failed = Nem sikerült módosítani, kik birtokolják ezt a rangot
