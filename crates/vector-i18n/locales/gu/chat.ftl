### gu: machine-drafted, awaiting review by native speakers.
day-today = આજે
day-yesterday = ગઈકાલે
typing-dm = ટાઇપ કરે છે...
typing-group = { $count ->
    [1] { $first } ટાઇપ કરે છે...
    [2] { $first } અને { $second } ટાઇપ કરે છે...
    [3] { $first }, { $second } અને { $third } ટાઇપ કરે છે...
   *[other] ઘણા લોકો ટાઇપ કરે છે...
}
typing-strip = { $count ->
    [1] <b>{ $first }</b> ટાઇપ કરે છે
    [2] <b>{ $first }</b> અને <b>{ $second }</b> ટાઇપ કરે છે
    [3] <b>{ $first }</b>, <b>{ $second }</b> અને <b>{ $third }</b> ટાઇપ કરે છે
   *[other] { $count } લોકો ટાઇપ કરે છે
}
doing-recording = <b>{ $name }</b> વૉઇસ મેસેજ રેકોર્ડ કરે છે
doing-recording-short = <b>{ $name }</b> રેકોર્ડ કરે છે
doing-sending-file = <b>{ $name }</b> ફાઇલ મોકલે છે
doing-sending-image = <b>{ $name }</b> ફોટો મોકલે છે
doing-sending-video = <b>{ $name }</b> વીડિયો મોકલે છે
doing-sending-audio = <b>{ $name }</b> ઑડિયો ફાઇલ મોકલે છે
doing-sending-voice = <b>{ $name }</b> વૉઇસ મેસેજ મોકલે છે
doing-and-others = { $said }, { $count ->
    [one] બીજી { $count } વ્યક્તિ ટાઇપ કરે છે
   *[other] બીજા { $count } લોકો ટાઇપ કરે છે
}
doing-as-yapping = <b>{ $name }</b> બડબડ કરે છે
doing-as-scribing = <b>{ $name }</b> કલમ ઘસે છે
doing-as-pondering = <b>{ $name }</b> વિચારમાં ડૂબ્યા
doing-as-waffling = <b>{ $name }</b> વાતોનાં વડાં કરે
doing-as-spilling-tea = <b>{ $name }</b> ગૉસિપ પીરસે છે
doing-as-ranting = <b>{ $name }</b> બળાપો કાઢે છે
doing-as-cooking = <b>{ $name }</b> કંઈક રાંધે છે
doing-as-scheming = <b>{ $name }</b> પેંતરા ઘડે છે
doing-as-strongly-debating = <b>{ $name }</b> જોરદાર દલીલમાં
doing-as-daydreaming = <b>{ $name }</b> હવાઈ કિલ્લા બાંધે
doing-as-overthinking = <b>{ $name }</b> બહુ વિચારે છે
doing-as-typing-with-paws = <b>{ $name }</b> પંજાથી લખે છે
doing-words-typing = ટાઇપિંગ
doing-words-yapping = બડબડ
doing-words-scribing = કલમ ઘસાય
doing-words-pondering = ઊંડો વિચાર
doing-words-waffling = વાતોનાં વડાં
doing-words-spilling-tea = ગૉસિપ
doing-words-ranting = બળાપો
doing-words-cooking = કંઈક રંધાય છે
doing-words-scheming = પેંતરાબાજી
doing-words-strongly-debating = જોરદાર દલીલ
doing-words-daydreaming = હવાઈ કિલ્લા
doing-words-overthinking = વધુ પડતો વિચાર
doing-words-typing-with-paws = પંજાથી ટાઇપિંગ
doing-own-hint = બદલાનો પ્લાન
doing-preview-recording = વૉઇસ મેસેજ રેકોર્ડ થાય છે...
doing-preview-file = ફાઇલ મોકલાય છે...
doing-preview-image = ફોટો મોકલાય છે...
doing-preview-video = વીડિયો મોકલાય છે...
doing-preview-audio = ઑડિયો ફાઇલ મોકલાય છે...
doing-preview-voice = વૉઇસ મેસેજ મોકલાય છે...
hidden-blocked = બ્લૉક કરેલો મેસેજ
hidden-unauthorized = પરવાનગી વગર પોસ્ટ
hidden-no-send = મોકલવાની છૂટ નથી ત્યાં પોસ્ટ કર્યું
hidden-timed-out = ટાઇમઆઉટ દરમિયાન મોકલેલું
hidden-blocked-run = { $count ->
    [one] { $count } બ્લૉક કરેલો મેસેજ
   *[other] { $count } બ્લૉક કરેલા મેસેજ
}
hidden-hide = { $what } · છુપાવો
system-left = <b>{ $name }</b> કમ્યુનિટી છોડી ગયા
system-joined = <b>{ $name }</b> જોડાયા
system-joined-via = <b>{ $name }</b> આ લિંકથી જોડાયા: { $link }
system-removed = <b>{ $name }</b> ને દૂર કરવામાં આવ્યા
system-wallpaper-changed = { $count ->
    [one] <b>{ $name }</b> એ વૉલપેપર બદલ્યું
   *[other] <b>{ $name }</b> એ { $count } વાર વૉલપેપર બદલ્યું
}
system-wallpaper-removed = { $count ->
    [one] <b>{ $name }</b> એ વૉલપેપર દૂર કર્યું
   *[other] <b>{ $name }</b> એ { $count } વાર વૉલપેપર દૂર કર્યું
}
system-pins-modified = { $count ->
    [one] <b>{ $name }</b> એ પિન કરેલા મેસેજ બદલ્યા
   *[other] <b>{ $name }</b> એ પિન કરેલા મેસેજ { $count } વાર બદલ્યા
}
system-hide-title = { $count ->
    [one] આ સિસ્ટમ મેસેજ છુપાવવો છે?
   *[other] આ { $count } સિસ્ટમ મેસેજ છુપાવવા છે?
}
system-hide-text = { $count ->
    [one] આ સિસ્ટમ મેસેજ કમ્યુનિટીમાં બધા માટે કાયમ માટે છુપાઈ જશે. આ પાછું લાવી શકાશે નહીં.
   *[other] આ સિસ્ટમ મેસેજ કમ્યુનિટીમાં બધા માટે કાયમ માટે છુપાઈ જશે. આ પાછા લાવી શકાશે નહીં.
}
system-timer-set = <b>{ $name }</b> એ સેલ્ફ-ડિસ્ટ્રક્ટ ટાઇમર સેટ કર્યું: { $duration }
system-timer-off = <b>{ $name }</b> એ સેલ્ફ-ડિસ્ટ્રક્ટ ટાઇમર બંધ કર્યું
system-via-tip = { $name } ની આમંત્રણ લિંક
compose-lock-blocked = મેસેજ મોકલવા અનબ્લૉક કરો
compose-lock-dissolved = આ કમ્યુનિટી કાયમ માટે બંધ કરી દેવાઈ છે.
compose-lock-no-permission = તમે આ ચૅનલમાં મેસેજ મોકલી શકતા નથી
compose-lock-key-pending = અહીં પોસ્ટ કરવા માટેની તમારી કી આવી રહી છે
compose-lock-timed-out = તમને { $until } સુધી ટાઇમઆઉટ મળ્યો છે
chat-end-blocked = બ્લૉક કરેલ છે: તમને તેમના નવા મેસેજ નહીં મળે
chat-end-dissolved = માલિકે આ કમ્યુનિટી કાયમ માટે બંધ કરી દીધી.
chat-end-dissolved-named = માલિકે આ કમ્યુનિટી કાયમ માટે બંધ કરી દીધી: { $name }
wallpaper-remove-title = વૉલપેપર દૂર કરવું છે?
wallpaper-remove-text = વૉલપેપર દૂર થઈને ડિફૉલ્ટ થીમ પાછી આવશે. આ ફેરફાર સામેની વ્યક્તિ અને તમારાં બીજાં ડિવાઇસ પર પણ થશે.
wallpaper-uploading = અપલોડ થાય છે…
wallpaper-uploading-percent = અપલોડ થાય છે… { $percent }%
block-user-title = વપરાશકર્તાને બ્લૉક કરો
block-user-text = આ વપરાશકર્તાને બ્લૉક કરવા છે? તે પછી તમને તેમના DM નહીં મળે.
chat-notify-failed = નોટિફિકેશન સેટિંગ્સ
chat-mute-failed = મ્યૂટ
unread-jump-syncing = સિંક થાય છે…
unread-jump-syncing-percent = સિંક થાય છે… { $percent }%
unread-jump-unreachable = પહેલા ન વાંચેલા મેસેજ સુધી પહોંચી ન શકાયું.
emoji-unavailable-title = ઇમોજી ઉપલબ્ધ નથી
emoji-unavailable-text = આ ઇમોજી લોડ ન થઈ શક્યું (કદાચ સર્વર ઑફલાઇન છે અથવા ફાઇલ કાઢી નખાઈ છે).
emoji-unavailable-why = આ ઇમોજી લોડ ન થઈ શક્યું ({ $why }).
block-user-done = વપરાશકર્તાને બ્લૉક કર્યા
unblock-user-done = વપરાશકર્તાને અનબ્લૉક કર્યા
unblock-user-title = વપરાશકર્તાને અનબ્લૉક કરો
unblock-user-text = { $name } ને અનબ્લૉક કરવા છે?
request-accept-failed = સ્વીકારી ન શકાયું
wallpaper-remove-failed = વૉલપેપર દૂર ન થઈ શક્યું
self-destruct-share-failed = સેલ્ફ-ડિસ્ટ્રક્ટ ટાઇમર બદલી ન શકાયું
self-destruct-unshared = { $name } નો સૌથી નવો મેસેજ આપમેળે ડિલીટ થાય તેમ સેટ નથી. કદાચ તેમની ઍપ હજી ટાઇમર મોકલતી નથી.
wallpaper-processing = છબી તૈયાર થાય છે...
wallpaper-bad-image = આ છબી વાપરી ન શકાઈ
wallpaper-edit-mode = એડિટ મોડ ચાલુ છે.
wallpaper-static-title = ફક્ત સ્થિર વૉલપેપર
wallpaper-static-text = Vector માં હલતાં વૉલપેપર ચાલતાં નથી. એટલે તમારી છબીની પહેલી ફ્રેમ વાપરી છે.
wallpaper-hidden-title = પૃષ્ઠભૂમિ વૉલપેપર
wallpaper-hidden-text = તમારું વૉલપેપર સેટ થઈ ગયું છે. તે જોવા માટે <b>સેટિંગ્સ → ડિસ્પ્લે → પૃષ્ઠભૂમિ વૉલપેપર</b> ચાલુ કરો.
wallpaper-not-sent = વૉલપેપર મોકલી ન શકાયું
chat-notes = નોંધ
chat-notes-subtitle = પોતાના માટે એન્ક્રિપ્ટેડ નોંધ
chat-call = કૉલ
chat-options = ચૅટ વિકલ્પો
chat-menu-self-destruct = સેલ્ફ-ડિસ્ટ્રક્ટ ટાઇમર
chat-menu-auto-translate = આપમેળે અનુવાદ
chat-menu-edit-channel = ચૅનલ એડિટ કરો
chat-menu-wallpaper-change = વૉલપેપર બદલો
chat-menu-wallpaper-remove = વૉલપેપર દૂર કરો
self-destruct-permanent = કાયમી
self-destruct-channel = ચૅનલ ટાઇમર ({ $duration })
self-destruct-years = { $count ->
    [one] { $count } વર્ષ
   *[other] { $count } વર્ષ
}
self-destruct-weeks = { $count ->
    [one] { $count } અઠવાડિયું
   *[other] { $count } અઠવાડિયાં
}
self-destruct-days = { $count ->
    [one] { $count } દિવસ
   *[other] { $count } દિવસ
}
self-destruct-hours = { $count ->
    [one] { $count } કલાક
   *[other] { $count } કલાક
}
self-destruct-minutes = { $count ->
    [one] { $count } મિનિટ
   *[other] { $count } મિનિટ
}
self-destruct-seconds = { $count ->
    [one] { $count } સેકન્ડ
   *[other] { $count } સેકન્ડ
}
chat-timeline = મેસેજ
day-divider = <b>{ $day }</b>, { $time }
history-loading = જૂના મેસેજ લોડ થાય છે…
history-failed = જૂના મેસેજ લોડ ન થઈ શક્યા
history-retry = ફરી પ્રયાસ કરો
chat-unread-divider = નવા
chat-start-channel-title = #{ $name } માં તમારું સ્વાગત છે
chat-start-channel = અહીંથી આ ચૅનલ શરૂ થાય છે.
chat-start-channel-alone = અહીંથી આ ચૅનલ શરૂ થાય છે, કેમ છો કહો! 👋
chat-start-limited = અહીંથી તમારો ઇતિહાસ શરૂ થાય છે.
chat-start-notes = અહીંથી તમારી નોંધ શરૂ થાય છે.
chat-start-dm = અહીંથી તમારી વાતચીત શરૂ થાય છે.
unread-jump-lots = ન વાંચેલા મેસેજ ઘણા છે: લોડ કરતા રહીએ?
unread-jump-count = { NUMBER($count) }+ નવા મેસેજ
request-title = મેસેજ વિનંતી
request-load-pictures = મીડિયા અને પ્રોફાઇલ જોવા સ્વીકારો
request-load = મીડિયા જોવા સ્વીકારો
request-block = બ્લૉક કરો
request-accept = સ્વીકારો
emoji-why-cancelled = રદ થયું
emoji-why-not-found = મળ્યું નહીં
emoji-why-invalid = અમાન્ય છબી
emoji-why-too-large = છબી ખૂબ મોટી છે
emoji-why-no-cache = કૅશ ફોલ્ડર નથી
emoji-why-bad-url = અમાન્ય ઇમોજી URL
emoji-why-integrity = છબીની ફાઇલ બગડેલી છે કે બદલાઈ ગઈ છે
wallpaper-blur = બ્લર
wallpaper-brightness = બ્રાઇટનેસ
react-by-1 = { $a } એ રિએક્શન આપ્યું
react-by-2 = { $a } અને { $b } એ રિએક્શન આપ્યું
react-by-3 = { $a }, { $b } અને { $c } એ રિએક્શન આપ્યું
react-by-more = { $count ->
    [one] { $a }, { $b }, { $c } અને બીજા { $count } જણે રિએક્શન આપ્યું
   *[other] { $a }, { $b }, { $c } અને બીજા { $count } લોકોએ રિએક્શન આપ્યું
}
react-details = વિગતો માટે રાઇટ-ક્લિક કરો
jump-present = નવા મેસેજ પર જાઓ
jump-new = { $count ->
    [one] { $count } નવો મેસેજ
   *[other] { $count } નવા મેસેજ
}
jump-new-many = 99+ નવા મેસેજ
share-choose-chat = ફૉરવર્ડ કરવા ચૅટ પસંદ કરો
