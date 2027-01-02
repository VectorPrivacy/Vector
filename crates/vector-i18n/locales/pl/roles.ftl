### pl: machine-drafted, awaiting review by native speakers.

## Sections. Each section's .keys are the words a search finds it by, separated by spaces.

roles-section-role-list = Lista ról
    .keys = role lista ról kolejność ranga utwórz uprawnienia roles role list order rank create permissions
roles-section-everyone-permissions = Uprawnienia
    .keys = wszyscy rola uprawnienia ban kick wyrzucenie zarządzanie everyone role permissions manage
roles-section-role-display = Wygląd
    .keys = rola nazwa kolor dostęp kanał zakres wygląd role name colour color access channel scope
roles-section-role-permissions = Uprawnienia
    .keys = rola uprawnienia ban kick wyrzucenie zarządzanie role permissions manage
roles-section-role-members = Członkowie
    .keys = rola członkowie posiadacze przypisz nadaj role members holders assign give

## Permissions a role can hold. Each has a name and, in .desc, what it allows.

roles-perm-manage-community = Zarządzanie społecznością
    .desc = Zmiana nazwy, ikony i opisu społeczności.
roles-perm-manage-channels = Zarządzanie kanałami
    .desc = Tworzenie, zmiana nazwy i usuwanie kanałów.
roles-perm-manage-roles = Zarządzanie rolami
    .desc = Tworzenie i edycja ról niższych od własnych oraz nadawanie ich członkom.
roles-perm-create-invites = Tworzenie zaproszeń
    .desc = Tworzenie linków zaproszeń i zapraszanie osób bezpośrednio.
roles-perm-view-audit-log = Podgląd dziennika audytu
    .desc = Wgląd w zapis działań moderacyjnych i zarządzania.
roles-perm-kick = Wyrzucanie członków
    .desc = Usuwanie członków o niższej randze. Wyrzucony członek może dołączyć ponownie.
roles-perm-ban = Banowanie członków
    .desc = Banowanie członków o niższej randze: odebranie im głosu i trwałe odcięcie.
roles-perm-manage-messages = Zarządzanie wiadomościami
    .desc = Ukrywanie wiadomości członków o niższej randze.
roles-perm-pin = Przypinanie wiadomości
    .desc = Przypinanie wiadomości do kanału, aby każdy je widział.
roles-perm-manage-threads = Zarządzanie wątkami
    .desc = Blokowanie postów, edytowanie tytułu i tagów dowolnego posta.
roles-perm-timeout = Zawieszanie członków
    .desc = Odbieranie głosu członkom o niższej randze na pewien czas.
roles-perm-manage-nicknames = Zarządzanie pseudonimami
    .desc = Zmiana pseudonimów członków o niższej randze.
roles-perm-view-channels = Podgląd kanałów
    .desc = Widzenie kanałów i czytanie tego, co w nich napisano.
roles-perm-view-channels-locks = Gdy to wyłączone, kanały stają się prywatne: czytać je mogą tylko role i członkowie dopuszczeni przez kanał.
roles-perm-send = Wysyłanie wiadomości
    .desc = Pisanie na kanałach.
roles-perm-threads = Wysyłanie w wątkach
    .desc = Odpowiadanie w wątkach.
roles-perm-attach = Dołączanie plików
    .desc = Udostępnianie obrazów, filmów i plików.
roles-perm-react = Dodawanie reakcji
    .desc = Reagowanie na wiadomości.
roles-perm-history = Czytanie historii wiadomości
    .desc = Czytanie tego, co napisano, zanim mogli zobaczyć kanał.
roles-perm-connect = Łączenie
    .desc = Dołączanie do połączeń.
roles-perm-speak = Mówienie
    .desc = Rozmowa w połączeniach.
roles-perm-video = Wideo
    .desc = Udostępnianie kamery lub ekranu w połączeniach.
roles-perm-priority = Głos priorytetowy
    .desc = Bycie słyszanym ponad innymi, gdy mówią.
roles-perm-mute = Wyciszanie członków
    .desc = Wyciszanie członków o niższej randze w połączeniach.
roles-perm-deafen = Wyłączanie dźwięku członkom
    .desc = Wyłączanie dźwięku członkom o niższej randze w połączeniach.
roles-perm-move = Przenoszenie członków
    .desc = Przenoszenie członków o niższej randze między połączeniami.
roles-perm-mention-everyone = Wzmianka @everyone
    .desc = Powiadamianie wszystkich naraz i wspominanie dowolnej roli.
roles-perm-change-nickname = Zmiana pseudonimu
    .desc = Wybór nazwy, pod którą występują w tej społeczności.

## The groups the permissions are listed under

roles-group-community = Społeczność
roles-group-moderation = Moderacja
roles-group-channels = Kanały
roles-group-voice = Głos
roles-group-chat = Czat

## The role list

roles-title = Role
roles-loading = Wczytywanie...
roles-private-channel = kanał prywatny
roles-owner = Właściciel
roles-none = Brak ról. Utwórz jedną, aby zacząć nadawać członkom uprawnienia.
roles-unnamed = Rola bez nazwy
roles-held = { $count ->
    [one] { $count } członek
    [few] { $count } członków
    [many] { $count } członków
   *[other] { $count } członka
}
roles-held-everyone = wszyscy członkowie
roles-upgrade-title = Dostępne są nowe role
roles-upgrade-text = @everyone, uprawnienia kanałów i głosu oraz role, które można usunąć. Każda rola zostaje, a kanały prywatne zachowują listę osób, które mogą je czytać.
roles-upgrade = Przełącz
roles-create = Utwórz rolę
roles-lede = Członkowie dostają uprawnienia każdej roli, którą mają. Rola może zarządzać tylko rolami poniżej niej, więc kolejność ma znaczenie: przeciągnij, aby ułożyć.
roles-count = { $max ->
    [one] { $count } z { $max } roli
    [few] { $count } z { $max } ról
    [many] { $count } z { $max } ról
   *[other] { $count } z { $max } roli
}

## One role's pages

roles-back = Wszystkie role
roles-everyone-lede = To, co ma każdy członek przed jakąkolwiek rolą. Rola może do tego dodać, nigdy odebrać.
roles-custom-colour = Własny kolor
roles-preview-unnamed = nowa rola
roles-new = Nowa rola
roles-read-only = Ta rola jest na twoim poziomie lub wyżej, więc możesz ją tylko przeglądać.
roles-name = Nazwa roli
roles-colour = Kolor roli
roles-display-separately = Pokazuj członków osobno
    .desc = Wyświetla jej członków pod nazwą roli na liście członków.
roles-mentionable = Pozwól każdemu wspominać tę rolę
    .desc = W przeciwnym razie powiadamiają ją tylko członkowie, którzy mogą wspominać @everyone.
roles-access = Dostęp
roles-access-every-channel = Każdy kanał
roles-access-only = tylko #{ $channel }
roles-access-hint = Rola ograniczona do kanału prywatnego jest jego listą dostępu: jej posiadanie pozwala czytać na nim. Nie można tego zmienić po utworzeniu roli.
roles-access-scoped = Tylko #{ $channel }. Posiadanie tej roli pozwala czytać ten kanał.
roles-access-everywhere = Każdy kanał.
roles-permissions-lede = Możesz włączyć tylko uprawnienia, które sam masz.
roles-all-hold = Wszyscy już mają tę rolę.
roles-no-matches = Brak wyników.
roles-cancel = Anuluj
roles-adding = Dodawanie...
roles-add = Dodaj
roles-add-count = Dodaj: { $count }
roles-nobody = Nikt jeszcze nie ma tej roli.
roles-remove = Usuń z roli
roles-members = Członkowie
roles-add-members = Dodaj członków
roles-delete = Usuń rolę

## Deleting a role, and switching a community to the new roles

roles-new-name = nowa rola
roles-this-role = ta rola
roles-delete-title = Usuń rolę
roles-delete-text = { $holders ->
    [0] Usunąć { $name }? Tego nie można cofnąć.
    [one] Usunąć { $name }? Członek, który ją ma, straci jej uprawnienia. Tego nie można cofnąć.
    [few] Usunąć { $name }? { $holders } członków, którzy ją mają, straci jej uprawnienia. Tego nie można cofnąć.
    [many] Usunąć { $name }? { $holders } członków, którzy ją mają, straci jej uprawnienia. Tego nie można cofnąć.
   *[other] Usunąć { $name }? { $holders } członków, którzy ją mają, straci jej uprawnienia. Tego nie można cofnąć.
}
roles-switch-title = Przełącz na nowe role
roles-switch-text = Dodaje @everyone, uprawnienia kanałów i usuwanie ról. Każda rola zostaje. Członkowie ze starszym Vectorem zachowują role sprzed przełączenia i nie zobaczą późniejszych zmian, dopóki nie zaktualizują aplikacji.
roles-switch = Przełącz
roles-name-required = Rola potrzebuje nazwy
roles-change-failed = Nie udało się zmienić ról
roles-holders-failed = Nie udało się zmienić, kto ma tę rolę
