### ml: machine-drafted, awaiting review by native speakers.

day-today = ഇന്ന്
day-yesterday = ഇന്നലെ

typing-dm = ടൈപ്പ് ചെയ്യുന്നു...

typing-group = { $count ->
    [1] { $first } ടൈപ്പ് ചെയ്യുന്നു...
    [2] { $first }, { $second } എന്നിവർ ടൈപ്പ് ചെയ്യുന്നു...
    [3] { $first }, { $second }, { $third } എന്നിവർ ടൈപ്പ് ചെയ്യുന്നു...
   *[other] പലരും ടൈപ്പ് ചെയ്യുന്നു...
}

typing-strip = { $count ->
    [1] <b>{ $first }</b> ടൈപ്പ് ചെയ്യുന്നു
    [2] <b>{ $first }</b>, <b>{ $second }</b> എന്നിവർ ടൈപ്പ് ചെയ്യുന്നു
    [3] <b>{ $first }</b>, <b>{ $second }</b>, <b>{ $third }</b> എന്നിവർ ടൈപ്പ് ചെയ്യുന്നു
   *[other] { $count } പേർ ടൈപ്പ് ചെയ്യുന്നു
}
doing-recording = <b>{ $name }</b> ഒരു വോയ്‌സ് സന്ദേശം റെക്കോർഡ് ചെയ്യുന്നു
doing-recording-short = <b>{ $name }</b> റെക്കോർഡ് ചെയ്യുന്നു
doing-sending-file = <b>{ $name }</b> ഒരു ഫയൽ അയയ്‌ക്കുന്നു
doing-sending-image = <b>{ $name }</b> ഒരു ചിത്രം അയയ്‌ക്കുന്നു
doing-sending-video = <b>{ $name }</b> ഒരു വീഡിയോ അയയ്‌ക്കുന്നു
doing-sending-audio = <b>{ $name }</b> ഒരു ഓഡിയോ ഫയൽ അയയ്‌ക്കുന്നു
doing-sending-voice = <b>{ $name }</b> ഒരു വോയ്‌സ് സന്ദേശം അയയ്‌ക്കുന്നു
doing-and-others = { $said }, { $count ->
    [one] മറ്റ് { $count } ആൾ ടൈപ്പ് ചെയ്യുന്നു
   *[other] മറ്റ് { $count } പേർ ടൈപ്പ് ചെയ്യുന്നു
}
doing-as-yapping = <b>{ $name }</b> ചളി അടിക്കുന്നു
doing-as-scribing = <b>{ $name }</b> കുത്തിക്കുറിക്കുന്നു
doing-as-pondering = <b>{ $name }</b> ഗാഢചിന്തയിൽ
doing-as-waffling = <b>{ $name }</b> കഥ പറയുന്നു
doing-as-spilling-tea = <b>{ $name }</b> പരദൂഷണത്തിൽ
doing-as-ranting = <b>{ $name }</b> കത്തിക്കയറുന്നു
doing-as-cooking = <b>{ $name }</b> മസാല ചേർക്കുന്നു
doing-as-scheming = <b>{ $name }</b> പ്ലാനിടുന്നു
doing-as-strongly-debating = <b>{ $name }</b> വാദത്തിൽ
doing-as-daydreaming = <b>{ $name }</b> ദിവാസ്വപ്നത്തിൽ
doing-as-overthinking = <b>{ $name }</b> ചിന്തിച്ചു കൂട്ടുന്നു
doing-as-typing-with-paws = <b>{ $name }</b> പൂച്ചക്കൈ ടൈപ്പിംഗ്
doing-words-typing = ടൈപ്പിംഗ്
doing-words-yapping = ചളി
doing-words-scribing = കുത്തിക്കുറിക്കൽ
doing-words-pondering = ഗാഢചിന്ത
doing-words-waffling = കഥാപ്രസംഗം
doing-words-spilling-tea = പരദൂഷണം
doing-words-ranting = കത്തിക്കയറൽ
doing-words-cooking = മസാല ചേർക്കൽ
doing-words-scheming = പ്ലാനിടൽ
doing-words-strongly-debating = പൊരിഞ്ഞ വാദം
doing-words-daydreaming = ദിവാസ്വപ്നം
doing-words-overthinking = ചിന്തിച്ചു കൂട്ടൽ
doing-words-typing-with-paws = പൂച്ചക്കൈ ടൈപ്പിംഗ്
doing-own-hint = പ്രതികാരം പ്ലാനിടുന്നു
doing-preview-recording = വോയ്‌സ് സന്ദേശം റെക്കോർഡ് ചെയ്യുന്നു...
doing-preview-file = ഫയൽ അയയ്‌ക്കുന്നു...
doing-preview-image = ചിത്രം അയയ്‌ക്കുന്നു...
doing-preview-video = വീഡിയോ അയയ്‌ക്കുന്നു...
doing-preview-audio = ഓഡിയോ ഫയൽ അയയ്‌ക്കുന്നു...
doing-preview-voice = വോയ്‌സ് സന്ദേശം അയയ്‌ക്കുന്നു...

hidden-blocked = ബ്ലോക്ക് ചെയ്‌ത സന്ദേശം
hidden-unauthorized = അനുമതിയില്ലാത്ത പോസ്റ്റർ
hidden-no-send = അയയ്‌ക്കാൻ അനുമതിയില്ലാത്തിടത്ത് പോസ്റ്റ് ചെയ്തു
hidden-timed-out = ടൈംഔട്ടിലിരിക്കെ അയച്ചത്
hidden-blocked-run = { $count ->
    [one] ബ്ലോക്ക് ചെയ്‌ത { $count } സന്ദേശം
   *[other] ബ്ലോക്ക് ചെയ്‌ത { $count } സന്ദേശങ്ങൾ
}
hidden-hide = { $what } · മറയ്‌ക്കുക

system-left = <b>{ $name }</b> പുറത്തുപോയി
system-joined = <b>{ $name }</b> ചേർന്നു
system-joined-via = <b>{ $name }</b> { $link } വഴി ചേർന്നു
system-removed = <b>{ $name }</b> നീക്കം ചെയ്യപ്പെട്ടു
system-wallpaper-changed = { $count ->
    [one] <b>{ $name }</b> വാൾപേപ്പർ മാറ്റി
   *[other] <b>{ $name }</b> { $count } തവണ വാൾപേപ്പർ മാറ്റി
}
system-wallpaper-removed = { $count ->
    [one] <b>{ $name }</b> വാൾപേപ്പർ നീക്കി
   *[other] <b>{ $name }</b> { $count } തവണ വാൾപേപ്പർ നീക്കി
}
system-pins-modified = { $count ->
    [one] <b>{ $name }</b> പിന്നുകൾ മാറ്റി
   *[other] <b>{ $name }</b> { $count } തവണ പിന്നുകൾ മാറ്റി
}
system-hide-title = { $count ->
    [one] ഈ സിസ്റ്റം സന്ദേശം മറയ്‌ക്കണോ?
   *[other] ഈ { $count } സിസ്റ്റം സന്ദേശങ്ങൾ മറയ്‌ക്കണോ?
}
system-hide-text = { $count ->
    [one] ഈ സിസ്റ്റം സന്ദേശം കമ്മ്യൂണിറ്റിയിലെ എല്ലാവർക്കും സ്ഥിരമായി മറയ്‌ക്കുക. ഇത് പഴയപടിയാക്കാനാകില്ല.
   *[other] ഈ സിസ്റ്റം സന്ദേശങ്ങൾ കമ്മ്യൂണിറ്റിയിലെ എല്ലാവർക്കും സ്ഥിരമായി മറയ്‌ക്കുക. ഇത് പഴയപടിയാക്കാനാകില്ല.
}
system-timer-set = <b>{ $name }</b> സ്വയം-നശീകരണ ടൈമർ സജ്ജമാക്കി: { $duration }
system-timer-off = <b>{ $name }</b> സ്വയം-നശീകരണ ടൈമർ ഓഫാക്കി
system-via-tip = { $name } എന്നയാളുടെ ക്ഷണ ലിങ്ക്

compose-lock-blocked = സന്ദേശം അയയ്‌ക്കാൻ അൺബ്ലോക്ക് ചെയ്യുക
compose-lock-dissolved = ഈ കമ്മ്യൂണിറ്റി പിരിച്ചുവിട്ടു.
compose-lock-no-permission = നിങ്ങൾക്ക് ഈ ചാനലിൽ സന്ദേശം അയയ്‌ക്കാനാവില്ല
compose-lock-key-pending = ഇവിടെ പോസ്റ്റ് ചെയ്യാനുള്ള നിങ്ങളുടെ കീ എത്തിക്കൊണ്ടിരിക്കുന്നു
compose-lock-timed-out = നിങ്ങളുടെ ടൈംഔട്ട് അവസാനിക്കുന്നത്: { $until }

chat-end-blocked = ബ്ലോക്ക് ചെയ്തു: അവരിൽനിന്ന് പുതിയ സന്ദേശങ്ങൾ ലഭിക്കില്ല
chat-end-dissolved = ഈ കമ്മ്യൂണിറ്റി ഉടമ പിരിച്ചുവിട്ടു.
chat-end-dissolved-named = { $name } ഉടമ പിരിച്ചുവിട്ടു.

wallpaper-remove-title = വാൾപേപ്പർ നീക്കണോ?
wallpaper-remove-text = വാൾപേപ്പർ നീക്കി സ്ഥിരസ്ഥിതി തീമിലേക്ക് മടങ്ങും. ഈ മാറ്റം നിങ്ങളുടെ കോൺടാക്റ്റിലേക്കും മറ്റ് ഉപകരണങ്ങളിലേക്കും സിങ്ക് ചെയ്യും.
wallpaper-uploading = അപ്‌ലോഡ് ചെയ്യുന്നു…
wallpaper-uploading-percent = അപ്‌ലോഡ് ചെയ്യുന്നു… { $percent }%

block-user-title = ഉപയോക്താവിനെ ബ്ലോക്ക് ചെയ്യുക
block-user-text = ഈ ഉപയോക്താവിനെ ബ്ലോക്ക് ചെയ്യണമെന്ന് ഉറപ്പാണോ? അവരിൽനിന്ന് ഇനി DM-കൾ ലഭിക്കില്ല.

chat-notify-failed = അറിയിപ്പ് ക്രമീകരണങ്ങൾ
chat-mute-failed = മ്യൂട്ട്

unread-jump-syncing = സിങ്ക് ചെയ്യുന്നു…
unread-jump-syncing-percent = സിങ്ക് ചെയ്യുന്നു… { $percent }%
unread-jump-unreachable = ആദ്യത്തെ വായിക്കാത്ത സന്ദേശത്തിൽ എത്താനായില്ല.

emoji-unavailable-title = ഇമോജി ലഭ്യമല്ല
emoji-unavailable-text = ഈ ഇമോജി ലോഡ് ചെയ്യാനായില്ല (ഹോസ്റ്റ് ഓഫ്‌ലൈനായിരിക്കാം, അല്ലെങ്കിൽ ഫയൽ നീക്കിയിരിക്കാം).
emoji-unavailable-why = ഈ ഇമോജി ലോഡ് ചെയ്യാനായില്ല ({ $why }).

block-user-done = ഉപയോക്താവിനെ ബ്ലോക്ക് ചെയ്തു
unblock-user-done = ഉപയോക്താവിനെ അൺബ്ലോക്ക് ചെയ്തു
unblock-user-title = ഉപയോക്താവിനെ അൺബ്ലോക്ക് ചെയ്യുക
unblock-user-text = { $name } എന്നയാളെ അൺബ്ലോക്ക് ചെയ്യണമെന്ന് ഉറപ്പാണോ?
request-accept-failed = സ്വീകരിക്കാനായില്ല
wallpaper-remove-failed = വാൾപേപ്പർ നീക്കിയില്ല
self-destruct-share-failed = സ്വയം-നശീകരണ ടൈമർ മാറിയില്ല
self-destruct-unshared = { $name } അയച്ച ഏറ്റവും പുതിയ സന്ദേശത്തിന് അപ്രത്യക്ഷമാകാൻ സമയം വെച്ചിട്ടില്ല. അവരുടെ ആപ്പ് ഇതുവരെ ടൈമർ പങ്കിടുന്നില്ലായിരിക്കാം.
wallpaper-processing = ചിത്രം പ്രോസസ് ചെയ്യുന്നു...
wallpaper-bad-image = ആ ചിത്രം ഉപയോഗിക്കാനായില്ല
wallpaper-edit-mode = എഡിറ്റ് മോഡ് ഓണാണ്.
wallpaper-static-title = നിശ്ചല വാൾപേപ്പറുകൾ മാത്രം
wallpaper-static-text = Vector വാൾപേപ്പറുകൾ ചലിക്കില്ല. പകരം ഉപയോഗിക്കാൻ നിങ്ങളുടെ ചിത്രത്തിന്റെ ആദ്യ ഫ്രെയിം എടുത്തു.
wallpaper-hidden-title = പശ്ചാത്തല വാൾപേപ്പർ
wallpaper-hidden-text = നിങ്ങളുടെ വാൾപേപ്പർ സജ്ജമാക്കി. അത് കാണണമെങ്കിൽ <b>ക്രമീകരണങ്ങൾ → ഡിസ്‌പ്ലേ → പശ്ചാത്തല വാൾപേപ്പർ</b> ഓണാക്കുക.
wallpaper-not-sent = വാൾപേപ്പർ അയച്ചില്ല

chat-notes = കുറിപ്പുകൾ
chat-notes-subtitle = സ്വന്തത്തിനുള്ള എൻക്രിപ്റ്റ് ചെയ്‌ത കുറിപ്പുകൾ
chat-call = വിളിക്കുക
chat-options = ചാറ്റ് ഓപ്ഷനുകൾ
chat-menu-self-destruct = സ്വയം-നശീകരണ ടൈമർ
chat-menu-auto-translate = സ്വയം വിവർത്തനം
chat-menu-edit-channel = ചാനൽ തിരുത്തുക
chat-menu-wallpaper-change = വാൾപേപ്പർ മാറ്റുക
chat-menu-wallpaper-remove = വാൾപേപ്പർ നീക്കുക

self-destruct-permanent = സ്ഥിരം
self-destruct-channel = ചാനൽ ടൈമർ ({ $duration })
self-destruct-years = { $count ->
    [one] { $count } വർഷം
   *[other] { $count } വർഷം
}
self-destruct-weeks = { $count ->
    [one] { $count } ആഴ്ച
   *[other] { $count } ആഴ്ച
}
self-destruct-days = { $count ->
    [one] { $count } ദിവസം
   *[other] { $count } ദിവസം
}
self-destruct-hours = { $count ->
    [one] { $count } മണിക്കൂർ
   *[other] { $count } മണിക്കൂർ
}
self-destruct-minutes = { $count ->
    [one] { $count } മിനിറ്റ്
   *[other] { $count } മിനിറ്റ്
}
self-destruct-seconds = { $count ->
    [one] { $count } സെക്കൻഡ്
   *[other] { $count } സെക്കൻഡ്
}

chat-timeline = സന്ദേശങ്ങൾ
day-divider = <b>{ $day }</b>, { $time }
history-loading = പഴയ സന്ദേശങ്ങൾ ലോഡ് ചെയ്യുന്നു…
history-failed = പഴയ സന്ദേശങ്ങൾ ലോഡ് ചെയ്യാനായില്ല
history-retry = വീണ്ടും ശ്രമിക്കുക
chat-unread-divider = പുതിയത്
chat-start-channel-title = #{ $name } ചാനലിലേക്ക് സ്വാഗതം
chat-start-channel = ഇത് ചാനലിന്റെ തുടക്കമാണ്.
chat-start-channel-alone = ഇത് ചാനലിന്റെ ഏറ്റവും ആദ്യമാണ്, ഒരു ഹലോ പറയൂ! 👋
chat-start-limited = ഇത് നിങ്ങളുടെ ചരിത്രത്തിന്റെ തുടക്കമാണ്.
chat-start-notes = ഇത് നിങ്ങളുടെ കുറിപ്പുകളുടെ തുടക്കമാണ്.
chat-start-dm = ഇത് നിങ്ങളുടെ സംഭാഷണത്തിന്റെ തുടക്കമാണ്.
unread-jump-lots = വായിക്കാത്ത ചരിത്രം ധാരാളമുണ്ട്: ലോഡ് ചെയ്യുന്നത് തുടരണോ?
unread-jump-count = { NUMBER($count) }+ പുതിയ സന്ദേശങ്ങൾ

request-title = സന്ദേശ അഭ്യർത്ഥന
request-load-pictures = മീഡിയയും പ്രൊഫൈലും ലോഡ് ചെയ്യാൻ സ്വീകരിക്കുക
request-load = മീഡിയ ലോഡ് ചെയ്യാൻ സ്വീകരിക്കുക
request-block = ബ്ലോക്ക് ചെയ്യുക
request-accept = സ്വീകരിക്കുക
emoji-why-cancelled = റദ്ദാക്കി
emoji-why-not-found = കണ്ടെത്തിയില്ല
emoji-why-invalid = അസാധുവായ ചിത്രം
emoji-why-too-large = ചിത്രം വളരെ വലുത്
emoji-why-no-cache = കാഷെ ഫോൾഡർ ഇല്ല
emoji-why-bad-url = അസാധുവായ ഇമോജി URL
emoji-why-integrity = ചിത്രം സമഗ്രതാ പരിശോധനയിൽ പരാജയപ്പെട്ടു
wallpaper-blur = മങ്ങൽ
wallpaper-brightness = തെളിച്ചം

react-by-1 = പ്രതികരിച്ചത്: { $a }
react-by-2 = പ്രതികരിച്ചത്: { $a }, { $b }
react-by-3 = പ്രതികരിച്ചത്: { $a }, { $b }, { $c }
react-by-more = { $count ->
    [one] പ്രതികരിച്ചത്: { $a }, { $b }, { $c }, മറ്റ് { $count } പേർ
   *[other] പ്രതികരിച്ചത്: { $a }, { $b }, { $c }, മറ്റ് { $count } പേർ
}
react-details = വിശദാംശങ്ങൾക്ക് വലത്-ക്ലിക്ക് ചെയ്യുക

jump-present = ഇപ്പോഴത്തേതിലേക്ക് പോകുക
jump-new = { $count ->
    [one] { $count } പുതിയ സന്ദേശം
   *[other] { $count } പുതിയ സന്ദേശങ്ങൾ
}
jump-new-many = 99+ പുതിയ സന്ദേശങ്ങൾ
share-choose-chat = ഫോർവേഡ് ചെയ്യാൻ ഒരു ചാറ്റ് തിരഞ്ഞെടുക്കുക
