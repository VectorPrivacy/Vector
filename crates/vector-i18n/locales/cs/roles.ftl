### cs: machine-drafted, awaiting review by native speakers.

roles-section-role-list = Seznam rolí
    .keys = role seznam rolí pořadí hodnost vytvořit oprávnění

roles-section-everyone-permissions = Oprávnění
    .keys = všichni everyone role oprávnění ban vyhodit spravovat

roles-section-role-display = Zobrazení
    .keys = role název barva přístup kanál rozsah

roles-section-role-permissions = Oprávnění
    .keys = role oprávnění ban vyhodit spravovat

roles-section-role-members = Členové
    .keys = role členové držitelé přiřadit přidělit

roles-perm-manage-community = Spravovat komunitu
    .desc = Měnit název, ikonu a popis komunity.

roles-perm-manage-channels = Spravovat kanály
    .desc = Vytvářet, přejmenovávat a mazat kanály.

roles-perm-manage-roles = Spravovat role
    .desc = Vytvářet a upravovat role pod vlastní a přidělovat je členům.

roles-perm-create-invites = Vytvářet pozvánky
    .desc = Vytvářet odkazy s pozvánkou a zvát lidi přímo.

roles-perm-view-audit-log = Zobrazit audit log
    .desc = Vidět záznam moderátorských a správcovských akcí.

roles-perm-kick = Vyhazovat členy
    .desc = Odebírat členy pod sebou. Vyhozený člen se může vrátit.

roles-perm-ban = Banovat členy
    .desc = Banovat členy pod sebou, umlčet je a trvale je odříznout.

roles-perm-manage-messages = Spravovat zprávy
    .desc = Skrývat zprávy členů pod sebou.

roles-perm-pin = Připínat zprávy
    .desc = Připínat zprávy do kanálu, aby je všichni viděli.
roles-perm-manage-threads = Spravovat vlákna
    .desc = Zamykat příspěvky, upravovat název a štítky kteréhokoli příspěvku.

roles-perm-timeout = Dávat členům timeout
    .desc = Na čas umlčet členy pod sebou.

roles-perm-manage-nicknames = Spravovat přezdívky
    .desc = Měnit přezdívky členů pod sebou.

roles-perm-view-channels = Zobrazit kanály
    .desc = Vidět kanály a číst, co se v nich píše.
roles-perm-view-channels-locks = Dokud je to vypnuté, kanály jsou soukromé: číst je mohou jen role a členové, kterým to kanál povolí.

roles-perm-send = Posílat zprávy
    .desc = Psát v kanálech.

roles-perm-threads = Psát ve vláknech
    .desc = Odpovídat ve vláknech.

roles-perm-attach = Přikládat soubory
    .desc = Sdílet obrázky, videa a soubory.

roles-perm-react = Přidávat reakce
    .desc = Reagovat na zprávy.

roles-perm-history = Číst historii zpráv
    .desc = Číst, co bylo napsáno dřív, než kanál mohli vidět.

roles-perm-connect = Připojit se
    .desc = Připojovat se k hovorům.

roles-perm-speak = Mluvit
    .desc = Mluvit v hovorech.

roles-perm-video = Video
    .desc = Sdílet kameru nebo obrazovku v hovorech.

roles-perm-priority = Prioritní mluvčí
    .desc = Být slyšet přes ostatní, když mluví.

roles-perm-mute = Ztlumit členy
    .desc = Ztlumit členy pod sebou v hovorech.

roles-perm-deafen = Vypnout členům poslech
    .desc = Vypnout poslech členům pod sebou v hovorech.

roles-perm-move = Přesouvat členy
    .desc = Přesouvat členy pod sebou mezi hovory.

roles-perm-mention-everyone = Zmínit @everyone
    .desc = Upozornit všechny najednou a zmínit jakoukoli roli.

roles-perm-change-nickname = Změnit přezdívku
    .desc = Zvolit, jak se v této komunitě jmenují.

roles-group-community = Komunita

roles-group-moderation = Moderace

roles-group-channels = Kanály

roles-group-voice = Hlas

roles-group-chat = Chat

roles-title = Role

roles-loading = Načítám...

roles-private-channel = soukromý kanál

roles-owner = Vlastník

roles-none = Zatím žádné role. Vytvoř jednu a začni členům dávat oprávnění.

roles-unnamed = Nepojmenovaná role

roles-held = { $count ->
    [one] { $count } člen
    [few] { $count } členové
    [many] { $count } člena
   *[other] { $count } členů
}

roles-held-everyone = všichni členové

roles-upgrade-title = Jsou dostupné nové role

roles-upgrade-text = @everyone, oprávnění kanálů a hlasu a role, které lze smazat. Všechny role se přenesou a soukromé kanály si zachovají, kdo je může číst.

roles-upgrade = Přepnout

roles-create = Vytvořit roli

roles-lede = Členové dostávají oprávnění všech rolí, které mají. Role může spravovat jen role pod sebou, takže záleží na pořadí: přetažením je seřaď.

roles-count = { $max ->
    [one] { $count } z { $max } role
    [few] { $count } z { $max } rolí
    [many] { $count } z { $max } role
   *[other] { $count } z { $max } rolí
}

roles-back = Všechny role

roles-everyone-lede = Co má každý člen ještě před jakoukoli rolí. Role to může rozšířit, nikdy ne odebrat.

roles-custom-colour = Vlastní barva

roles-preview-unnamed = nová role

roles-new = Nová role

roles-read-only = Tato role je na úrovni tvé role nebo výše, takže ji můžeš zobrazit, ale ne měnit.

roles-name = Název role

roles-colour = Barva role

roles-display-separately = Zobrazovat členy samostatně
    .desc = Vypíše její členy pod názvem role v seznamu členů.

roles-mentionable = Povolit komukoli zmiňovat tuto roli
    .desc = Jinak ji upozorní jen členové, kteří mohou zmínit @everyone.

roles-access = Přístup

roles-access-every-channel = Každý kanál

roles-access-only = Jen #{ $channel }

roles-access-hint = Role omezená na soukromý kanál je přístupovým seznamem tohoto kanálu: kdo ji má, může tam číst. Po vytvoření role to nelze změnit.

roles-access-scoped = Jen #{ $channel }. Kdo má tuto roli, může číst v tomto kanálu.

roles-access-everywhere = Každý kanál.

roles-permissions-lede = Zapnout můžeš jen oprávnění, která máš sám(sama).

roles-all-hold = Tuto roli už má každý.

roles-no-matches = Nic nenalezeno.

roles-cancel = Zrušit

roles-adding = Přidávám...

roles-add = Přidat

roles-add-count = Přidat { $count }

roles-nobody = Tuto roli zatím nikdo nemá.

roles-remove = Odebrat z role

roles-members = Členové

roles-add-members = Přidat členy

roles-delete = Smazat roli

roles-new-name = nová role

roles-this-role = tuto roli

roles-delete-title = Smazat roli

roles-delete-text = { $holders ->
    [0] Smazat { $name }? Nelze vrátit zpět.
    [one] Smazat { $name }? Člen, který ji má, přijde o její oprávnění. Nelze vrátit zpět.
    [few] Smazat { $name }? { $holders } členové, kteří ji mají, přijdou o její oprávnění. Nelze vrátit zpět.
    [many] Smazat { $name }? { $holders } člena, kteří ji mají, přijdou o její oprávnění. Nelze vrátit zpět.
   *[other] Smazat { $name }? { $holders } členů, kteří ji mají, přijde o její oprávnění. Nelze vrátit zpět.
}

roles-switch-title = Přepnout na nové role

roles-switch-text = Přidá @everyone, oprávnění kanálů a mazání rolí. Všechny role se přenesou. Členové se starším Vectorem si ponechají role z doby před přepnutím a pozdější změny neuvidí, dokud neaktualizují.

roles-switch = Přepnout

roles-name-required = Role potřebuje název

roles-change-failed = Role se nepodařilo změnit

roles-holders-failed = Nepodařilo se změnit, kdo tuto roli má
