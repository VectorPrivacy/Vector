### ha: machine-drafted, awaiting review by native speakers.

day-today = Yau

day-yesterday = Jiya

typing-dm = Yana rubutu...

typing-group = { $count ->
    [1] { $first } yana rubutu...
    [2] { $first } da { $second } suna rubutu...
    [3] { $first }, { $second }, da { $third } suna rubutu...
   *[other] Mutane da yawa suna rubutu...
}

typing-strip = { $count ->
    [1] <b>{ $first }</b> na rubutu
    [2] <b>{ $first }</b> da <b>{ $second }</b> na rubutu
    [3] <b>{ $first }</b>, <b>{ $second }</b> da <b>{ $third }</b> na rubutu
   *[other] Mutane { $count } na rubutu
}
doing-recording = <b>{ $name }</b> na naɗar saƙon murya
doing-recording-short = <b>{ $name }</b> na naɗa
doing-sending-file = <b>{ $name }</b> na aika fayil
doing-sending-image = <b>{ $name }</b> na aika hoto
doing-sending-video = <b>{ $name }</b> na aika bidiyo
doing-sending-audio = <b>{ $name }</b> na aika fayil ɗin sauti
doing-sending-voice = <b>{ $name }</b> na aika saƙon murya
doing-and-others = { $said }, { $count ->
    [one] wani mutum { $count } na rubutu
   *[other] wasu { $count } na rubutu
}
doing-as-yapping = <b>{ $name }</b> na surutu
doing-as-scribing = <b>{ $name }</b> na rubuce-rubuce
doing-as-pondering = <b>{ $name }</b> na nazari
doing-as-waffling = <b>{ $name }</b> na shirme
doing-as-spilling-tea = <b>{ $name }</b> na baza gulma
doing-as-ranting = <b>{ $name }</b> na ƙorafi
doing-as-cooking = <b>{ $name }</b> na dafa wani abu
doing-as-scheming = <b>{ $name }</b> na ƙulle-ƙulle
doing-as-strongly-debating = <b>{ $name }</b> na gardama
doing-as-daydreaming = <b>{ $name }</b> na mafarki
doing-as-overthinking = <b>{ $name }</b> na zurfin tunani
doing-as-typing-with-paws = <b>{ $name }</b> na bugu da farata
doing-words-typing = rubutu
doing-words-yapping = surutu
doing-words-scribing = rubuce-rubuce
doing-words-pondering = nazari
doing-words-waffling = shirme
doing-words-spilling-tea = baza gulma
doing-words-ranting = ƙorafi
doing-words-cooking = dafa wani abu
doing-words-scheming = ƙulle-ƙulle
doing-words-strongly-debating = gardama
doing-words-daydreaming = mafarki
doing-words-overthinking = zurfin tunani
doing-words-typing-with-paws = bugu da farata
doing-own-hint = shirin ramuwa
doing-preview-recording = Ana naɗar saƙon murya...
doing-preview-file = Ana aika fayil...
doing-preview-image = Ana aika hoto...
doing-preview-video = Ana aika bidiyo...
doing-preview-audio = Ana aika fayil ɗin sauti...
doing-preview-voice = Ana aika saƙon murya...

hidden-blocked = Saƙon da aka toshe

hidden-unauthorized = Mai wallafawa ba tare da izini ba

hidden-no-send = An wallafa a inda ba zai iya aikawa ba

hidden-timed-out = An aika lokacin dakatarwa

hidden-blocked-run = { $count ->
    [one] saƙon da aka toshe { $count }
   *[other] saƙonnin da aka toshe { $count }
}

hidden-hide = { $what } · Ɓoye

system-left = <b>{ $name }</b> ya fita

system-joined = <b>{ $name }</b> ya shiga

system-joined-via = <b>{ $name }</b> ya shiga ta { $link }

system-removed = An cire <b>{ $name }</b>

system-wallpaper-changed = { $count ->
    [one] <b>{ $name }</b> ya canza fuskar bango
   *[other] <b>{ $name }</b> ya canza fuskar bango sau { $count }
}

system-wallpaper-removed = { $count ->
    [one] <b>{ $name }</b> ya cire fuskar bango
   *[other] <b>{ $name }</b> ya cire fuskar bango sau { $count }
}

system-pins-modified = { $count ->
    [one] <b>{ $name }</b> ya gyara Maƙallai
   *[other] <b>{ $name }</b> ya gyara Maƙallai sau { $count }
}
system-hide-title = { $count ->
    [one] A ɓoye wannan saƙon tsarin?
   *[other] A ɓoye waɗannan saƙonnin tsarin { $count }?
}
system-hide-text = { $count ->
    [one] A ɓoye wannan saƙon tsarin har abada ga kowa a al'ummar. Ba za a iya mayar da shi ba.
   *[other] A ɓoye waɗannan saƙonnin tsarin har abada ga kowa a al'ummar. Ba za a iya mayar da su ba.
}

system-timer-set = <b>{ $name }</b> ya saita Lokacin Gogewa ta Kai zuwa { $duration }

system-timer-off = <b>{ $name }</b> ya kashe Lokacin Gogewa ta Kai

system-via-tip = Mahaɗin gayyata na { $name }

compose-lock-blocked = Cire toshewa don aika saƙonni

compose-lock-dissolved = An rushe wannan al'umma.

compose-lock-no-permission = Ba za ka iya aika saƙonni a wannan tasha ba

compose-lock-key-pending = Maɓallinka na wallafawa a nan yana kan hanya

compose-lock-timed-out = An dakatar da kai har zuwa { $until }

chat-end-blocked = An toshe: ba za ka karɓi sababbin saƙonni daga gare shi ba

chat-end-dissolved = Mamallaki ya rushe wannan al'umma.

chat-end-dissolved-named = Mamallaki ya rushe { $name }.

wallpaper-remove-title = Cire fuskar bango?

wallpaper-remove-text = Wannan zai cire fuskar bango ya koma jigon da aka saba. Ana daidaita wannan canji da abokin hirarka da sauran na'urorinka.

wallpaper-uploading = Ana ɗorawa…

wallpaper-uploading-percent = Ana ɗorawa… { $percent }%

block-user-title = Toshe Mai Amfani

block-user-text = Ka tabbata kana so ka toshe wannan mai amfani? Ba za ka sake karɓar DM daga gare shi ba.

chat-notify-failed = Saitunan Sanarwa

chat-mute-failed = Yi shiru

unread-jump-syncing = Ana daidaitawa…

unread-jump-syncing-percent = Ana daidaitawa… { $percent }%

unread-jump-unreachable = Ba a iya isa ga saƙon farko da ba a karanta ba.

emoji-unavailable-title = Emoji ba ya samuwa

emoji-unavailable-text = Ba a iya loda wannan emoji ba (wataƙila host ɗin ba ya kan layi, ko an cire fayil ɗin).

emoji-unavailable-why = Ba a iya loda wannan emoji ba ({ $why }).

block-user-done = An Toshe Mai Amfani

unblock-user-done = An Cire Toshe Mai Amfani

unblock-user-title = Cire Toshe Mai Amfani

unblock-user-text = Ka tabbata kana so ka cire toshe { $name }?

request-accept-failed = An kasa karɓa

wallpaper-remove-failed = Ba a cire fuskar bango ba
self-destruct-share-failed = Ba a canza Lokacin Gogewa ta Kai ba
self-destruct-unshared = Sabon saƙon { $name } ba a saita shi ya ɓace ba. Wataƙila manhajarsu ba ta aika lokacin gogewa tukuna.

wallpaper-processing = Ana sarrafa hoto...

wallpaper-bad-image = Ba a iya amfani da wannan hoton ba

wallpaper-edit-mode = An kunna Yanayin Gyara.

wallpaper-static-title = Fuskokin bango marasa motsi kawai

wallpaper-static-text = Fuskokin bangon Vector ba sa motsi. Mun ɗauki frame na farko na hotonka don amfani maimakon haka.

wallpaper-hidden-title = Fuskar Bango ta Baya

wallpaper-hidden-text = An saita fuskar bangonka. Idan kana so ka gan ta, don Allah ka kunna <b>Saituna → Nuni → Fuskar Bangon Baya</b>.

wallpaper-not-sent = Ba a aika fuskar bango ba

chat-notes = Bayanan kula

chat-notes-subtitle = Bayanan Kula na Kai da aka Ɓoye

chat-call = Kira

chat-options = Zaɓuɓɓukan Hira

chat-menu-self-destruct = Lokacin Gogewa ta Kai

chat-menu-auto-translate = Fassara ta Kai Tsaye

chat-menu-edit-channel = Gyara Tasha

chat-menu-wallpaper-change = Canza Fuskar Bango

chat-menu-wallpaper-remove = Cire Fuskar Bango

self-destruct-permanent = Na dindindin

self-destruct-channel = Lokacin Tasha ({ $duration })

self-destruct-years = { $count ->
    [one] Shekara { $count }
   *[other] Shekaru { $count }
}

self-destruct-weeks = { $count ->
    [one] Mako { $count }
   *[other] Makonni { $count }
}

self-destruct-days = { $count ->
    [one] Kwana { $count }
   *[other] Kwanaki { $count }
}

self-destruct-hours = { $count ->
    [one] Awa { $count }
   *[other] Awanni { $count }
}

self-destruct-minutes = { $count ->
    [one] Minti { $count }
   *[other] Mintuna { $count }
}

self-destruct-seconds = { $count ->
    [one] Daƙiƙa { $count }
   *[other] Daƙiƙu { $count }
}

chat-timeline = Saƙonni

day-divider = <b>{ $day }</b>, { $time }

history-loading = Ana loda tsofaffin saƙonni…

history-failed = Ba a iya loda tsofaffin saƙonni ba

history-retry = Sake gwadawa

chat-unread-divider = Sabo

chat-start-channel-title = Barka da zuwa #{ $name }

chat-start-channel = Wannan shi ne farkon tashar.

chat-start-channel-alone = Wannan shi ne ainihin farkon tashar, ka yi sallama! 👋

chat-start-limited = Wannan shi ne farkon tarihinka.

chat-start-notes = Wannan shi ne farkon bayanan kulanka.

chat-start-dm = Wannan shi ne farkon tattaunawarku.

unread-jump-lots = Tarihin da ba a karanta ba da yawa: a ci gaba da loda?

unread-jump-count = { NUMBER($count) }+ sababbin saƙonni

request-title = Buƙatar saƙo

request-load-pictures = Karɓa don loda kafofin watsa labarai & bayanan martaba

request-load = Karɓa don loda kafofin watsa labarai

request-block = Toshe

request-accept = Karɓa

emoji-why-cancelled = An soke

emoji-why-not-found = Ba a samu ba

emoji-why-invalid = Hoto mara inganci

emoji-why-too-large = Hoton ya yi girma da yawa

emoji-why-no-cache = Babu directory na cache

emoji-why-bad-url = URL na emoji mara inganci

emoji-why-integrity = Hoton ya kasa cin gwajin amincinsa

wallpaper-blur = Duhuntawa

wallpaper-brightness = Haske

react-by-1 = { $a } ya yi martani

react-by-2 = { $a } da { $b } sun yi martani

react-by-3 = { $a }, { $b }, da { $c } sun yi martani

react-by-more = { $count ->
    [one] { $a }, { $b }, { $c }, da wani { $count } sun yi martani
   *[other] { $a }, { $b }, { $c }, da wasu { $count } sun yi martani
}

react-details = Danna dama don cikakkun bayanai

jump-present = Tsallaka zuwa na yanzu

jump-new = { $count ->
    [one] sabon saƙo { $count }
   *[other] sababbin saƙonni { $count }
}

jump-new-many = sababbin saƙonni 99+

share-choose-chat = Zaɓi hirar da za a tura zuwa
