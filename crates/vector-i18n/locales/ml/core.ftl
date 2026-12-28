### ml: machine-drafted, awaiting review by native speakers.

core-upload-stalled-accepted-nothing-bytes = അപ്‌ലോഡ് സ്തംഭിച്ചു: { $server } { $seconds }s നേരത്തേക്ക് ഒന്നും സ്വീകരിച്ചില്ല ({ $sent } / { $total } ബൈറ്റ് അയച്ചു)
core-upload-stalled-received-all-bytes = അപ്‌ലോഡ് സ്തംഭിച്ചു: { $server } { $total } ബൈറ്റും സ്വീകരിച്ചു, പക്ഷേ { $seconds }s കഴിഞ്ഞിട്ടും മറുപടി തന്നില്ല
core-upload-request-failed = അപ്‌ലോഡ് അഭ്യർത്ഥന പരാജയപ്പെട്ടു: { $error }
core-upload-no-upload-attempts-were = അപ്‌ലോഡ് ശ്രമങ്ങളൊന്നും നടന്നില്ല
core-upload-accepted-upload-but-blob = { $server } അപ്‌ലോഡ് സ്വീകരിച്ചു, പക്ഷേ ബ്ലോബ് തിരികെ എടുക്കാനാവുന്നില്ല
core-upload-no-media-server-configured = മീഡിയ സെർവറൊന്നും സജ്ജമാക്കിയിട്ടില്ല.
core-upload-accept-files = { $host } { $kind } ഫയലുകൾ സ്വീകരിക്കുന്നില്ല.
core-upload-refused-files-before = { $host } { $size } വലുപ്പമുള്ള ഫയലുകൾ മുമ്പ് നിരസിച്ചിട്ടുണ്ട്.
core-upload-today-upload-allowance-used = { $host } സെർവറിലെ ഇന്നത്തെ { $limit } അപ്‌ലോഡ് പരിധി തീർന്നു (ഇതുവരെ { $used } അപ്‌ലോഡ് ചെയ്തു). അത് അർദ്ധരാത്രി UTC-ക്ക് പുതുക്കും.
core-upload-today-s-upload-allowance-on-is = { $host } സെർവറിലെ ഇന്നത്തെ അപ്‌ലോഡ് പരിധി തീർന്നു. അത് അർദ്ധരാത്രി UTC-ക്ക് പുതുക്കും.
core-upload-storage-full-delete-some = { $host } സെർവറിലെ നിങ്ങളുടെ സ്റ്റോറേജ് നിറഞ്ഞു ({ $used } / { $limit }). അവിടെ ചില ഫയലുകൾ ഇല്ലാതാക്കുക, അല്ലെങ്കിൽ മറ്റൊരു സെർവർ ഉപയോഗിക്കുക.
core-upload-storage-full = { $host } സെർവറിലെ നിങ്ങളുടെ സ്റ്റോറേജ് നിറഞ്ഞു.
core-upload-allows-files-up-account = { $host } നിങ്ങളുടെ അക്കൗണ്ടിന് { $limit } വരെയുള്ള ഫയലുകൾ അനുവദിക്കുന്നു.
core-upload-accept-file-large = { $host } ഇത്ര വലിയ ഫയൽ സ്വീകരിക്കില്ല.
core-upload-accept-kind-file = { $host } ഇത്തരം ഫയൽ സ്വീകരിക്കുന്നില്ല.
core-upload-only-takes-uploads-from = { $host } തിരിച്ചറിയുന്ന Vector അക്കൗണ്ടുകളിൽനിന്നുള്ള അപ്‌ലോഡുകൾ മാത്രമേ സ്വീകരിക്കൂ. { $detail }
core-upload-rate-limiting-try-again = { $host } നിങ്ങളെ നിരക്ക് പരിമിതിപ്പെടുത്തുന്നു; { $seconds }s കഴിഞ്ഞ് വീണ്ടും ശ്രമിക്കുക.
core-upload-is-rate-limiting-you-try-again = { $host } നിങ്ങളെ നിരക്ക് പരിമിതിപ്പെടുത്തുന്നു; അല്പം കഴിഞ്ഞ് വീണ്ടും ശ്രമിക്കുക.
core-upload-out-space = { $host } സെർവറിൽ സ്ഥലം തീർന്നു.
core-upload-blocked-file = { $host } ഈ ഫയൽ തടഞ്ഞിരിക്കുന്നു.
core-upload-vector-checking-time-relays = Vector നിങ്ങളുടെ റിലേകളുമായി സമയം പരിശോധിക്കുന്നു; അല്പം കഴിഞ്ഞ് വീണ്ടും ശ്രമിക്കുക.
core-upload-turn-decentralised-clock-settings = ക്രമീകരണങ്ങളിൽ വികേന്ദ്രീകൃത ക്ലോക്ക് ഓണാക്കുക, അല്ലെങ്കിൽ ഈ ഉപകരണത്തിന്റെ ക്ലോക്ക് സ്വയം പുതുക്കാൻ സജ്ജമാക്കുക.
core-upload-rejected-upload-signature-timestamp = { $host } അപ്‌ലോഡ് ഒപ്പിന്റെ ടൈംസ്റ്റാമ്പ് നിരസിച്ചു — ഈ ഉപകരണത്തിന്റെ ക്ലോക്ക് തെറ്റായിരിക്കാം.
core-upload-rejected-upload-authorization = { $host } അപ്‌ലോഡ് അനുമതി നിരസിച്ചു ({ $detail }).
core-upload-hit-internal-error = { $host } ആന്തരിക പിശക് നേരിട്ടു.
core-upload-refused-vector-upload-signature = { $host } Vector-ന്റെ അപ്‌ലോഡ് ഒപ്പ് നിരസിച്ചു ({ $detail }).
core-upload-having-trouble-http = { $host } പ്രശ്നത്തിലാണ് (HTTP { $status }).
core-upload-request-failed-short = അപ്‌ലോഡ് അഭ്യർത്ഥന പരാജയപ്പെട്ടു
core-upload-cancelled = അപ്‌ലോഡ് റദ്ദാക്കി
core-upload-stalled = അപ്‌ലോഡ് സ്തംഭിച്ചു
core-upload-stopped-accepting-file-mid = { $host } പാതിവഴിയിൽ ഫയൽ സ്വീകരിക്കുന്നത് നിർത്തി.
core-upload-could-not-reached = { $host } എന്നതിൽ എത്താനായില്ല.
core-upload-altered-file-instead-storing = { $host } ഫയൽ സൂക്ഷിക്കുന്നതിന് പകരം മാറ്റം വരുത്തി.
core-upload-no-media-server-is-configured-add = മീഡിയ സെർവറൊന്നും സജ്ജമാക്കിയിട്ടില്ല. ക്രമീകരണങ്ങൾ → നെറ്റ്‌വർക്ക് എന്നതിൽ ഒന്ന് ചേർക്കുക.
core-upload-no-media-server-accepted = ഒരു മീഡിയ സെർവറും ഫയൽ സ്വീകരിച്ചില്ല:
core-upload-i2p-only-media-servers = I2P മാത്രം ഓണാണ്, അതിനാൽ നിങ്ങളുടെ മീഡിയ സെർവറുകൾ ഓഫാണ്.
core-upload-take-uploads-from-account = { $host } ഈ അക്കൗണ്ടിൽനിന്നുള്ള അപ്‌ലോഡുകൾ സ്വീകരിക്കില്ല.
core-upload-allows-files-up = { $host } { $bytes } വരെയുള്ള ഫയലുകൾ അനുവദിക്കുന്നു.
core-upload-invalid-server-url = അസാധുവായ സെർവർ URL: { $error }
core-upload-clock-slow = ഈ ഉപകരണത്തിന്റെ ക്ലോക്ക് ഏകദേശം { $span } പിന്നിലാണെന്ന് { $host } പറയുന്നു. { $hint }
core-upload-clock-fast = ഈ ഉപകരണത്തിന്റെ ക്ലോക്ക് ഏകദേശം { $span } മുന്നിലാണെന്ന് { $host } പറയുന്നു. { $hint }
core-span-seconds = { $count ->
    [one] { $count } സെക്കൻഡ്
   *[other] { $count } സെക്കൻഡ്
}
core-span-minutes = { $count ->
    [one] { $count } മിനിറ്റ്
   *[other] { $count } മിനിറ്റ്
}
core-span-hours = { $count ->
    [one] { $count } മണിക്കൂർ
   *[other] { $count } മണിക്കൂർ
}
core-span-days = { $count ->
    [one] { $count } ദിവസം
   *[other] { $count } ദിവസം
}
core-media-server-url-cannot-empty = URL ശൂന്യമാകരുത്
core-media-server-url-must-use-https = URL https:// അല്ലെങ്കിൽ http:// ഉപയോഗിക്കണം
core-media-server-url-must-include-host = URL-ൽ ഒരു ഹോസ്റ്റ് ഉണ്ടായിരിക്കണം
core-media-server-invalid-url = അസാധുവായ URL: { $error }
core-reaction-message-reached-reaction-limit = ഈ സന്ദേശം പ്രതികരണ പരിധിയിലെത്തി
core-reaction-used-all-new-reactions = ഈ സന്ദേശത്തിൽ നിങ്ങളുടെ എല്ലാ പുതിയ പ്രതികരണങ്ങളും ഉപയോഗിച്ചു
core-call-calls-not-available = കോളുകൾ ലഭ്യമല്ല
core-call-voice-available-platform-yet = ഈ പ്ലാറ്റ്‌ഫോമിൽ വോയ്‌സ് ഇനിയും ലഭ്യമല്ല
core-call-not-available-platform = ഈ പ്ലാറ്റ്‌ഫോമിൽ ലഭ്യമല്ല
core-call-not-valid-npub = സാധുവായ npub അല്ല
core-call-leave-voice-channel-first = ആദ്യം വോയ്‌സ് ചാനൽ വിടുക
core-call-already-call = ഇതിനകം കോളിലാണ്
core-call-no-incoming-call-accept = സ്വീകരിക്കാൻ ഇൻകമിംഗ് കോൾ ഇല്ല
core-call-no-call = കോൾ ഇല്ല
core-call-they-cannot-receive-video = അവർക്ക് വീഡിയോ ലഭിക്കില്ല
core-call-their-vector-cannot-play = അവരുടെ Vector-ന് നിങ്ങളുടെ വീഡിയോ പ്ലേ ചെയ്യാനാകില്ല. പുതിയ പതിപ്പിൽ സാധിക്കും.
core-call-screen-recording-off-vector = സിസ്റ്റം ക്രമീകരണങ്ങളിൽ Vector-ന് സ്ക്രീൻ റെക്കോർഡിംഗ് ഓഫാണ്
core-voice-not-call = ഈ കോളിലല്ല
core-voice-unavailable = വോയ്‌സ് ലഭ്യമല്ല: { $error }
core-voice-end-call-first = ആദ്യം നിങ്ങളുടെ കോൾ അവസാനിപ്പിക്കുക
core-voice-channel = അത് വോയ്‌സ് ചാനൽ അല്ല
core-voice-channel-key-hasn-arrived = ഈ ചാനലിന്റെ കീ ഇനിയും എത്തിയിട്ടില്ല
core-voice-connect-channel = നിങ്ങൾക്ക് ഈ ചാനലിലേക്ക് കണക്റ്റ് ചെയ്യാനാവില്ല
core-voice-share-video-channel = ഈ ചാനലിൽ നിങ്ങൾക്ക് വീഡിയോ പങ്കിടാനാവില്ല
core-voice-not-in-that-call = ആ കോളിലല്ല
core-voice-moderator-muted-call = ഒരു മോഡറേറ്റർ ഈ കോളിൽ നിങ്ങളെ മ്യൂട്ട് ചെയ്തു
core-voice-moderator-deafened-call = ഒരു മോഡറേറ്റർ ഈ കോളിൽ നിങ്ങളെ ഡെഫൻ ചെയ്തു
core-voice-video-ready-call-yet = ഈ കോളിൽ വീഡിയോ ഇനിയും തയ്യാറായിട്ടില്ല
core-voice-they-share-video-here = അവർക്ക് ഇവിടെ വീഡിയോ പങ്കിടാനാവില്ല
core-voice-no-such-channel = അങ്ങനെയൊരു ചാനൽ ഇല്ല
core-preset-one-message = ഒരു സന്ദേശത്തിൽ { $count ->
    [one] { $count } പൊരുത്തം
   *[other] { $count } പൊരുത്തങ്ങൾ
}
core-preset-window = സമയപരിധിയിൽ { $count ->
    [one] { $count } പൊരുത്തം
   *[other] { $count } പൊരുത്തങ്ങൾ
}
core-preset-trips = പ്രവർത്തിക്കുന്നത്: { $thresholds }.
core-preset-list-matched-whole-words = { $count ->
    [one] പട്ടികയിൽ { $count } വാക്ക്
   *[other] പട്ടികയിൽ { $count } വാക്കുകൾ
}, * കൊണ്ട് പൊതിയാത്തപക്ഷം മുഴുവൻ വാക്കുകളായി ഒത്തുനോക്കും.
core-preset-link-domains = ലിങ്ക് ഡൊമെയ്‌നുകൾ
core-preset-blocked-subdomains-included = { $count ->
    [one] { $count } ഡൊമെയ്‌ൻ
   *[other] { $count } ഡൊമെയ്‌നുകൾ
} തടഞ്ഞു, സബ്ഡൊമെയ്‌നുകൾ ഉൾപ്പെടെ.
core-preset-same-message-repeated = ഒരേ സന്ദേശം ആവർത്തിക്കൽ
core-preset-one-account-posting-same = ഒരു അക്കൗണ്ട് { $minutes ->
    [one] { $minutes } മിനിറ്റിനുള്ളിൽ
   *[other] { $minutes } മിനിറ്റിനുള്ളിൽ
} ഒരേ കാര്യം വീണ്ടും വീണ്ടും പോസ്റ്റ് ചെയ്യുന്നു. വലിയ-ചെറിയ അക്ഷരങ്ങൾ, ചിഹ്നങ്ങൾ, അക്കങ്ങൾ എന്നിവ അവഗണിക്കും, അതിനാൽ അവ മാറ്റിയിട്ട് കാര്യമില്ല.
core-preset-one-account-posting-the-same-thing = ഒരു അക്കൗണ്ട് ഒരേ കാര്യം വീണ്ടും വീണ്ടും പോസ്റ്റ് ചെയ്യുന്നു. വലിയ-ചെറിയ അക്ഷരങ്ങൾ, ചിഹ്നങ്ങൾ, അക്കങ്ങൾ എന്നിവ അവഗണിക്കും, അതിനാൽ അവ മാറ്റിയിട്ട് കാര്യമില്ല.
core-preset-posting-too-fast = വളരെ വേഗത്തിൽ പോസ്റ്റ് ചെയ്യുന്നു
core-preset-one-account-messages-counted = ഒരു അക്കൗണ്ടിന്റെ സന്ദേശങ്ങൾ, എന്ത് പറഞ്ഞാലും, ഏത് { $seconds ->
    [one] { $seconds } സെക്കൻഡിലും
   *[other] { $seconds } സെക്കൻഡിലും
} എണ്ണുന്നു.
core-preset-mass-tagging = കൂട്ട ടാഗിംഗ്
core-preset-how-many-distinct-people = ഒരു സന്ദേശം എത്ര വ്യത്യസ്ത ആളുകളെ പരാമർശിക്കുന്നു. ഒരാളെ പലതവണ ടാഗ് ചെയ്താൽ ഒരു തവണയായി എണ്ണും.
core-preset-many-accounts-one-line = പല അക്കൗണ്ടുകൾ, ഒരേ വരി
core-preset-more-separate-accounts-posting = { $count } അല്ലെങ്കിൽ അതിലധികം വ്യത്യസ്ത അക്കൗണ്ടുകൾ ഒരേ സമയം ഒരേ വരി പോസ്റ്റ് ചെയ്യുന്നു. ഒരു റെയ്ഡിന്റെ രൂപം.
core-preset-join-flood = ചേരൽ പ്രളയം
core-preset-more-joins-within-minutes = { $minutes ->
    [one] { $minutes } മിനിറ്റിനുള്ളിൽ
   *[other] { $minutes } മിനിറ്റിനുള്ളിൽ
} { $count } അല്ലെങ്കിൽ അതിലധികം ചേരലുകൾ.
core-preset-new-account = പുതിയ അക്കൗണ്ട്
core-preset-joined-less-than-hours = ചേർന്നിട്ട് { $hours ->
    [one] { $hours } മണിക്കൂറിൽ
   *[other] { $hours } മണിക്കൂറിൽ
} താഴെ.
core-preset-barely-posted = കാര്യമായി പോസ്റ്റ് ചെയ്തിട്ടില്ല
core-preset-posted-most = പരമാവധി { $count ->
    [one] { $count } സന്ദേശം
   *[other] { $count } സന്ദേശങ്ങൾ
} മാത്രം പോസ്റ്റ് ചെയ്തു.
core-preset-someone-posts-word-from = ആരെങ്കിലും നിങ്ങളുടെ പട്ടികയിലെ ഒരു വാക്ക് പോസ്റ്റ് ചെയ്യുമ്പോൾ.
core-preset-words-catch = പിടികൂടേണ്ട വാക്കുകൾ
core-preset-one-per-line-use = ഓരോ വരിയിൽ ഒന്ന്. നീണ്ട വാക്കുകൾക്കുള്ളിൽ ഒത്തുനോക്കാൻ *word* ഉപയോഗിക്കുക.
core-preset-someone-posts-link-domain = ആരെങ്കിലും നിങ്ങളുടെ പട്ടികയിലെ ഡൊമെയ്‌നിലേക്കുള്ള ലിങ്ക് പോസ്റ്റ് ചെയ്യുമ്പോൾ.
core-preset-domains-block = തടയേണ്ട ഡൊമെയ്‌നുകൾ
core-preset-one-per-line-matches = ഓരോ വരിയിൽ ഒന്ന്. ഡൊമെയ്‌നും അതിന്റെ സബ്ഡൊമെയ്‌നുകളും ഒത്തുനോക്കും.
core-preset-one-account-posting-same-thing-over-over = ഒരു അക്കൗണ്ട് അര മണിക്കൂറിനുള്ളിൽ ഒരേ കാര്യം വീണ്ടും വീണ്ടും പോസ്റ്റ് ചെയ്യുന്നു. വലിയ-ചെറിയ അക്ഷരങ്ങൾ, ചിഹ്നങ്ങൾ, അക്കങ്ങൾ എന്നിവ അവഗണിക്കും, അതിനാൽ അവ മാറ്റിയിട്ട് കാര്യമില്ല.
core-preset-one-message-naming-crowd = ഒരു കൂട്ടം ആളുകളെ പരാമർശിക്കുന്ന ഒരു സന്ദേശം. വ്യത്യസ്ത ആളുകളെ എണ്ണുന്നു, അതിനാൽ ഒരാൾക്ക് ഇരുപത് പിംഗ് ഒരാളായി എണ്ണും — ശല്യമാണ്, പക്ഷേ റെയ്ഡ് അല്ല.
core-preset-one-account-posting-faster = ഒരാൾക്ക് സാധാരണ ടൈപ്പ് ചെയ്യാനാവുന്നതിലും വേഗത്തിൽ, എന്ത് പറഞ്ഞാലും, ഒരു അക്കൗണ്ട് പോസ്റ്റ് ചെയ്യുന്നു. ഓരോ തവണയും വ്യത്യസ്തമായി തോന്നാൻ ടെക്സ്റ്റ് അല്പം മാറ്റുന്ന സ്പാമറെ പിടികൂടും.
core-preset-over-how-many-seconds = എത്ര സെക്കൻഡിനുള്ളിൽ
core-preset-span-counts-within-10 = എണ്ണുന്ന സമയപരിധി. 10 പെട്ടെന്നുള്ള പൊട്ടിത്തെറി പിടികൂടും; 60 തുടർച്ചയായ പ്രളയം പിടികൂടും.
core-preset-separate-accounts-posting-same = വ്യത്യസ്ത അക്കൗണ്ടുകൾ ഒരേ സമയം ഒരേ വരി പോസ്റ്റ് ചെയ്യുന്നു. ഒരു റെയ്ഡിന്റെ രൂപം.
core-preset-vector-defaults = Vector-ന്റെ സ്ഥിരസ്ഥിതികൾ
core-preset-raid-detection-running-here = റെയ്ഡ് കണ്ടെത്തൽ, ഇവിടെ ഇതിനകം പ്രവർത്തിക്കുന്നു. എല്ലാ നിയമങ്ങളും വായിക്കാൻ തുറക്കുക, അല്ലെങ്കിൽ നിങ്ങളുടെ സ്വന്തം പതിപ്പ് സേവ് ചെയ്യുക.
core-preset-swarm-fresh-accounts-posting = ഒരേ വരി പോസ്റ്റ് ചെയ്യുന്ന പുതിയ അക്കൗണ്ടുകളുടെ കൂട്ടം
core-preset-built-anti-raid-policy = അന്തർനിർമ്മിത റെയ്ഡ്-വിരുദ്ധ നയം: റെയ്ഡുകൾ മുൻകൂട്ടി കണ്ടെത്തി, വേഗം കൈകാര്യം ചെയ്യാൻ സംശയിക്കുന്നവരുടെ പട്ടിക നൽകുന്നു.
core-preset-what-these-rules-do = ഈ നിയമങ്ങൾ എന്ത് ചെയ്യുന്നു
core-preset-every-rule-runs-here = ഇവിടെ പ്രവർത്തിക്കുന്ന എല്ലാ നിയമങ്ങളും, ക്രമത്തിൽ.
core-preset-how-much-takes-trip = ഒരു നിയമം പ്രവർത്തിക്കാൻ എത്ര വേണം, ഫലം എത്രത്തോളം ഉറപ്പാണ്.
core-preset-scam-links = തട്ടിപ്പ് ലിങ്കുകൾ
core-preset-blocks-link-shorteners-redirectors = തട്ടിപ്പുകൾ ഒളിഞ്ഞിരിക്കുന്ന ലിങ്ക് ഷോർട്ട്നറുകളും റീഡയറക്ടറുകളും തടയുന്നു.
core-preset-claim-airdrop-bit-ly = നിങ്ങളുടെ എയർഡ്രോപ്പ് bit.ly/… എന്നതിൽ കൈപ്പറ്റൂ
core-preset-only-catches-shorteners-bundled = കൂടെയുള്ള പട്ടികയിലെ ഷോർട്ട്നറുകളും നിങ്ങൾ ചേർക്കുന്ന ഡൊമെയ്‌നുകളും മാത്രമേ പിടികൂടൂ.
core-preset-also-block-these-domains = ഈ ഡൊമെയ്‌നുകളും തടയുക
core-preset-one-per-line-bundled = ഓരോ വരിയിൽ ഒന്ന്. കൂടെയുള്ള ഷോർട്ട്നർ പട്ടിക എപ്പോഴും ഉൾപ്പെടും.
core-preset-never-flag-these-domains = ഈ ഡൊമെയ്‌നുകൾ ഒരിക്കലും ഫ്ലാഗ് ചെയ്യരുത്
core-preset-own-links-docs-anything = നിങ്ങളുടെ സ്വന്തം ലിങ്കുകൾ, രേഖകൾ, നിങ്ങൾ വിശ്വസിക്കുന്ന എന്തും.
core-preset-no-spam = സ്പാം വേണ്ട
core-preset-same-message-over-over = ഒരു അക്കൗണ്ടിൽനിന്നോ പലതിൽനിന്നോ ഒരേ സന്ദേശം വീണ്ടും വീണ്ടും.
core-preset-same-pitch-twelve-times = ഒരേ പരസ്യം, പന്ത്രണ്ട് തവണ
core-preset-counts-shapes-not-words = വാക്കുകളല്ല, രൂപങ്ങളാണ് എണ്ണുന്നത്: വലിയ-ചെറിയ അക്ഷരങ്ങളോ ചിഹ്നങ്ങളോ അക്കങ്ങളോ മാറ്റുന്നത് സ്പാമർക്ക് സഹായിക്കില്ല.
core-preset-word-filter = വാക്ക് ഫിൽട്ടർ
core-preset-any-list-words-choose = നിങ്ങൾ തിരഞ്ഞെടുക്കുന്ന ഏത് വാക്കുകളുടെയും പട്ടിക, ചാനൽ തിരിച്ചുള്ള ഒഴിവാക്കലുകളോടെ.
core-preset-spoilers-slurs-scam-phrase = സ്പോയിലറുകൾ, അധിക്ഷേപ വാക്കുകൾ, അല്ലെങ്കിൽ ഒരു തട്ടിപ്പ് വാചകം
core-preset-whole-words-default-filtering = സ്ഥിരസ്ഥിതിയായി മുഴുവൻ വാക്കുകൾ, അതിനാൽ "art" ഫിൽട്ടർ ചെയ്താൽ "start" ബാധിക്കപ്പെടില്ല.
core-preset-allowed-these-channels = ഈ ചാനലുകളിൽ അനുവദനീയം
core-preset-filter-ignores-these-channels = ഫിൽട്ടർ ഈ ചാനലുകൾ പൂർണ്ണമായി അവഗണിക്കുന്നു.
core-preset-mass-tagging-name = കൂട്ട ടാഗിംഗ്
core-preset-one-message-names-crowd = ഒരാളെയല്ല, ഒരു കൂട്ടത്തെ പരാമർശിക്കുന്ന ഒരു സന്ദേശം.
core-preset-post-tagging-twelve-people = ഒരേസമയം പന്ത്രണ്ട് പേരെ ടാഗ് ചെയ്യുന്ന പോസ്റ്റ്
core-preset-counts-distinct-people-per = ഓരോ സന്ദേശത്തിലെയും വ്യത്യസ്ത ആളുകളെ എണ്ണുന്നു: ഒരാളെ ഇരുപത് തവണ പിംഗ് ചെയ്താൽ ഒന്നായി കണക്കാക്കും, അത് ഒന്നാണല്ലോ.
core-preset-announcement-channels-where-tagging = എല്ലാവരെയും ടാഗ് ചെയ്യുന്നതാണ് ഉദ്ദേശ്യമായ അറിയിപ്പ് ചാനലുകൾ.
core-preset-rate-limit = നിരക്ക് പരിധി
core-preset-too-many-messages-too = ഒരു അക്കൗണ്ടിൽനിന്ന് വളരെ വേഗം വളരെയധികം സന്ദേശങ്ങൾ, എന്ത് പറഞ്ഞാലും.
core-preset-twelve-messages-ten-seconds = പത്ത് സെക്കൻഡിൽ പന്ത്രണ്ട് സന്ദേശങ്ങൾ
core-preset-counts-messages-not-content = ഉള്ളടക്കമല്ല, സന്ദേശങ്ങളാണ് എണ്ണുന്നത്: സജീവ ചാനലിലെ വേഗം ടൈപ്പ് ചെയ്യുന്നയാൾ കുടുങ്ങിയേക്കാം, അതിനാൽ പ്രവർത്തനക്ഷമമാക്കുന്നതിന് മുമ്പ് പ്രിവ്യൂ ചെയ്യുക.
core-preset-start-from-scratch = ആദ്യം മുതൽ തുടങ്ങുക
core-preset-empty-policy-name-add = ശൂന്യമായ നയം. പേരിടുക, വേണ്ട നിയമങ്ങൾ ചേർക്കുക, എന്തെങ്കിലും പ്രവർത്തിക്കുന്നതിന് മുമ്പ് പ്രിവ്യൂ ചെയ്യുക.
core-preset-whatever-community-actually-needs = ഈ കമ്മ്യൂണിറ്റിക്ക് യഥാർത്ഥത്തിൽ വേണ്ടത് എന്തും
core-preset-policy-no-rules-catches = നിയമങ്ങളില്ലാത്ത നയം ഒന്നും പിടികൂടില്ല, പ്രിവ്യൂ അത് നിങ്ങളോട് പറയും.
core-preset-policy-name = നയത്തിന്റെ പേര്
core-preset-what-will-see-list = പട്ടികയിൽ നിങ്ങൾ കാണുന്നത്.
core-preset-add-many-like-any = ഇഷ്ടമുള്ളത്ര ചേർക്കുക. അവയിൽ ഏതിനും ഒറ്റയ്‌ക്ക് കുറ്റം തെളിയിക്കാം.
core-preset-these-channels-ignored-entirely = ഈ ചാനലുകൾ പൂർണ്ണമായി അവഗണിക്കും.
core-preset-new-policy = പുതിയ നയം
core-preset-words = വാക്കുകൾ
core-preset-patterns = പാറ്റേണുകൾ
core-preset-rules = നിയമങ്ങൾ
core-preset-expressions = ഓരോ സന്ദേശവുമായി { $count ->
    [one] { $count } എക്സ്പ്രഷൻ
   *[other] { $count } എക്സ്പ്രഷനുകൾ
} ഒത്തുനോക്കുന്നു.
core-preset-hits = { $count ->
    [one] { $count } പൊരുത്തം
   *[other] { $count } പൊരുത്തങ്ങൾ
}
core-preset-then = { $first }, പിന്നെ { $next }
core-policy-posted-same-message-other = മറ്റ് { $count } { $count ->
    [one] അംഗത്തിന്റെ
   *[other] അംഗങ്ങളുടെ
} അതേ സന്ദേശം പോസ്റ്റ് ചെയ്തു — “{ $quoted }”
core-policy-joined-burst = ഒരുമിച്ച് { $count } പേർ ചേർന്ന കൂട്ടത്തിൽ
core-policy-barely-posted = കാര്യമായി പോസ്റ്റ് ചെയ്തിട്ടില്ല
core-policy-repeated-one-message-times = ഒരു സന്ദേശം { $count ->
    [one] ഒരിക്കൽ
   *[other] { $count } തവണ
} ആവർത്തിച്ചു
core-policy-posted-flagged-link = { $count ->
    [one] { $count } ഫ്ലാഗ് ചെയ്‌ത ലിങ്ക്
   *[other] { $count } ഫ്ലാഗ് ചെയ്‌ത ലിങ്കുകൾ
} പോസ്റ്റ് ചെയ്തു
core-policy-posted-flagged-link-s = { $count ->
    [one] { $count } ഫ്ലാഗ് ചെയ്‌ത ലിങ്ക്
   *[other] { $count } ഫ്ലാഗ് ചെയ്‌ത ലിങ്കുകൾ
} പോസ്റ്റ് ചെയ്തു: { $domains }
core-policy-used-time = { $name } ഉപയോഗിച്ചു { $count ->
    [one] (ഒരിക്കൽ)
   *[other] ({ $count } തവണ)
}
core-policy-matched-rule = നിയമവുമായി പൊരുത്തപ്പെട്ടു: { $rule }
core-policy-long-standing-member = ദീർഘകാല അംഗം
core-policy-sent-messages = { $seconds }s-ൽ { $count ->
    [one] { $count } സന്ദേശം
   *[other] { $count } സന്ദേശങ്ങൾ
} അയച്ചു
core-raid-community-owner = കമ്മ്യൂണിറ്റി ഉടമ
core-raid-holds-role = ഒരു റോൾ ഉണ്ട്
core-raid-posted-same-message-other = മറ്റ് { $count } { $count ->
    [one] അംഗത്തിന്റെ
   *[other] അംഗങ്ങളുടെ
} അതേ സന്ദേശം പോസ്റ്റ് ചെയ്തു
core-raid-joined-last-24h = കഴിഞ്ഞ 24 മണിക്കൂറിൽ ചേർന്നു
core-raid-never-posted = ഒരിക്കലും പോസ്റ്റ് ചെയ്തിട്ടില്ല
core-raid-only-message = { $count ->
    [one] { $count } സന്ദേശം
   *[other] { $count } സന്ദേശങ്ങൾ
} മാത്രം
core-raid-repeats-one-message = ഒരു സന്ദേശം ആവർത്തിക്കുന്നു
core-raid-long-standing-active-member = ദീർഘകാല, സജീവ അംഗം
core-raid-varied-conversation-history = വൈവിധ്യമാർന്ന സംഭാഷണ ചരിത്രം
core-community-svg-supported-community-icons = കമ്മ്യൂണിറ്റി ഐക്കണുകൾക്കോ ബാനറുകൾക്കോ SVG പിന്തുണയില്ല
core-community-relay-stopped-answering = റിലേ മറുപടി നൽകുന്നത് നിർത്തി
core-community-still-connecting-wait-moment = { $network } ഇപ്പോഴും കണക്റ്റ് ചെയ്യുന്നു. അല്പം കാത്തിരുന്ന് വീണ്ടും ശ്രമിക്കുക.
core-community-none-community-relays-reachable = { $network } വഴി ഈ കമ്മ്യൂണിറ്റിയുടെ ഒരു റിലേയിലും എത്താനാവുന്നില്ല.
core-community-no-relay-accepted-event = ഒരു റിലേയും ഇവന്റ് സ്വീകരിച്ചില്ല
core-community-no-relay-accepted-the-event-within = { $seconds }s-നുള്ളിൽ ഒരു റിലേയും ഇവന്റ് സ്വീകരിച്ചില്ല
core-community-only-community-staff-hold = കമ്മ്യൂണിറ്റി സ്റ്റാഫിന് മാത്രമേ ഈ കമ്മ്യൂണിറ്റിയുടെ എഴുതൽ കീ ഉള്ളൂ; നിങ്ങളുടെ സ്ഥാനക്കയറ്റം വീണ്ടും അയയ്‌ക്കാൻ ഒരു അഡ്മിനോട് ആവശ്യപ്പെടുക
core-community-already-invite-link-labeled = “{ $label }” എന്ന് ലേബൽ ചെയ്‌ത ക്ഷണ ലിങ്ക് നിങ്ങൾക്ക് ഇതിനകമുണ്ട്. മറ്റൊരു ലേബൽ തിരഞ്ഞെടുക്കുക.
core-community-needs-permission = { $action }: { $permission } അനുമതി ആവശ്യമാണ്
core-community-category-needs-name = വിഭാഗത്തിന് ഒരു പേര് വേണം
core-community-holds-most-categories = കമ്മ്യൂണിറ്റിയിൽ പരമാവധി { $max } വിഭാഗങ്ങൾ
core-community-no-room-another-category = മറ്റൊരു വിഭാഗത്തിന് സ്ഥലമില്ല
core-community-no-room-between-those = ആ വിഭാഗങ്ങൾക്കിടയിൽ സ്ഥലമില്ല
core-community-no-room-between-those-channels = ആ ചാനലുകൾക്കിടയിൽ സ്ഥലമില്ല
core-community-category-sets-own-permissions = ഈ വിഭാഗം സ്വന്തം അനുമതികൾ സജ്ജമാക്കുന്നു, അതിനാൽ അതിലെ ചാനലിന് അവയുടെ മേൽ റോളുകൾ നിയന്ത്രിക്കുക അനുമതി വേണം
core-community-duplicate-private-channel-read = നിങ്ങൾക്ക് വായിക്കാനാവാത്ത സ്വകാര്യ ചാനലിന്റെ പകർപ്പ് ഉണ്ടാക്കാനാവില്ല
core-community-channel-permissions-set-above = ഈ ചാനലിൽ നിങ്ങളുടെ റോളുകൾക്ക് മുകളിൽ സജ്ജമാക്കിയ അനുമതികളുണ്ട്, അതിനാൽ നിങ്ങൾക്ക് മുകളിലുള്ളയാൾക്ക് മാത്രമേ പകർപ്പ് ഉണ്ടാക്കാനാകൂ
core-community-channel-made-but-not = ചാനൽ ഉണ്ടാക്കി, പക്ഷേ എല്ലാം അതിലേക്ക് പകർത്തിയില്ല: { $error }
core-community-no-room-order-these = ഇവ ക്രമീകരിക്കാൻ സ്ഥലമില്ല
core-community-making-channel-private-needs = ചാനൽ സ്വകാര്യമാക്കാൻ കമ്മ്യൂണിറ്റി പുതിയ റോളുകളിലായിരിക്കണം
core-community-only-edit-private-channel = നിങ്ങൾക്ക് വായിക്കാനാകുന്ന സ്വകാര്യ ചാനൽ മാത്രമേ തിരുത്താനാകൂ
core-community-turn-view-channel-back = ഈ ചാനൽ പൊതുവാക്കുന്നതിന് മുമ്പ് എല്ലാവർക്കും “ചാനൽ കാണുക” വീണ്ടും ഓണാക്കൂ
core-community-channel-public-every-member = ചാനൽ പൊതുവാണ്: എല്ലാ അംഗങ്ങളും ഇതിനകം അത് വായിക്കുന്നു
core-community-channel-is-public-every-member-already = ചാനൽ പൊതുവാണ് — എല്ലാ അംഗങ്ങളും ഇതിനകം അത് വായിക്കുന്നു
core-community-not-authorized-manage-channel = ഈ ചാനലിന്റെ ആക്‌സസ് നിയന്ത്രിക്കാൻ അനുമതിയില്ല
core-community-channel-no-permission-less = ചാനലിന് നൽകാൻ അനുമതികളില്ലാത്ത ആക്‌സസ് റോൾ ഇല്ല
core-community-channel-public-there-no = ചാനൽ പൊതുവാണ് — പിൻവലിക്കാൻ ആക്‌സസ് ഇല്ല
core-community-owner-supreme-cannot-removed = ഉടമ സർവ്വാധികാരിയാണ്, നീക്കം ചെയ്യാനാവില്ല
core-community-channel-access-role-not = ഈ ചാനലിന്റെ ആക്‌സസ് റോൾ ഇനിയും ചേർന്നിട്ടില്ല — കൺട്രോൾ പ്ലെയിൻ അത് നൽകുമ്പോൾ വീണ്ടും ശ്രമിക്കുക
core-community-we-hold-no-key = ഈ ചാനലിനുള്ള കീ ഞങ്ങളുടെ പക്കലില്ല, അതിനാൽ അത് മാറ്റാനാവില്ല
core-community-roster-read-whole-no = അംഗപട്ടിക പൂർണ്ണമായി വായിക്കാനായില്ല, അതിനാൽ ഒരു ചാനലിന്റെയും കീ ഇനിയും മാറ്റിയിട്ടില്ല
core-community-the-roster-couldn-t-be-read = അംഗപട്ടിക പൂർണ്ണമായി വായിക്കാനായില്ല, അതിനാൽ ഒരു ചാനലിന്റെയും കീ ഇനിയും മാറ്റിയിട്ടില്ല; അടുത്ത തവണ വീണ്ടും ശ്രമിക്കും
core-community-too-many-invite-links = സിങ്ക് ചെയ്യാൻ വളരെയധികം ക്ഷണ ലിങ്കുകൾ: ആദ്യം ചിലത് റദ്ദാക്കുക, അല്ലെങ്കിൽ കാലാവധി തീരാൻ അനുവദിക്കുക
core-community-private-channel-key-not = ഈ സ്വകാര്യ ചാനലിന്റെ കീ ഇനിയും എത്തിയിട്ടില്ല
core-community-copy-invite-list-read = നിങ്ങളുടെ ക്ഷണ പട്ടികയുടെ ഒരു പകർപ്പ് വായിക്കാനായില്ല, അതിനാൽ അത് മാറ്റിയെഴുതുന്നില്ല: { $error }
core-community-channel-pins-sealed-under = ഈ ചാനലിന്റെ പിന്നുകൾ നിങ്ങളുടെ പക്കലില്ലാത്ത കീ ഉപയോഗിച്ച് സീൽ ചെയ്തവയാണ്; പിൻ ചെയ്താൽ അവ മായും
core-community-channel-already-holds-pins = ഈ ചാനലിൽ ഇതിനകം { $max } പിന്നുകളുണ്ട്; ആദ്യം ഒന്ന് അൺപിൻ ചെയ്യുക
core-dm-already-holds-pins = ഈ ചാറ്റിൽ ഇതിനകം { $max } പിന്നുകളുണ്ട്. ആദ്യം ഒന്ന് അൺപിൻ ചെയ്യുക.
core-community-message-not-found-device = ഈ ഉപകരണത്തിന്റെ ചരിത്രത്തിൽ സന്ദേശം കണ്ടെത്തിയില്ല
core-community-message-wrap-no-longer = സന്ദേശത്തിന്റെ റാപ്പ് ഈ കമ്മ്യൂണിറ്റിയുടെ റിലേകൾ ഇനി നൽകുന്നില്ല
core-community-message-from-key-epoch = ആ സന്ദേശം ഈ ഉപകരണത്തിൽ ഇനി ഇല്ലാത്ത കീ കാലഘട്ടത്തിലേതാണ്
core-community-message-seal-form-cannot = ഈ സന്ദേശത്തിന്റെ സീൽ രൂപം പിൻ ചെയ്യാനാവില്ല
core-community-message-proof-did-not = ഈ സന്ദേശത്തിന്റെ തെളിവ് സ്ഥിരീകരിക്കാനായില്ല
core-community-message-from-root-epoch = ആ സന്ദേശം ഈ ഉപകരണത്തിൽ ഇനി ഇല്ലാത്ത റൂട്ട് കാലഘട്ടത്തിലേതാണ്
core-community-no-invite-list-found = പിൻവലിക്കാൻ ക്ഷണ പട്ടിക കണ്ടെത്തിയില്ല
core-community-control-plane-read-whole = കൺട്രോൾ പ്ലെയിൻ പൂർണ്ണമായി വായിക്കാനായില്ല
core-community-invite-expired = ഈ ക്ഷണത്തിന്റെ കാലാവധി തീർന്നു
core-community-invite-link-been-revoked = ഈ ക്ഷണ ലിങ്ക് റദ്ദാക്കി
core-community-invite-bundle-not-found = റിലേകളിൽ ക്ഷണ ബണ്ടിൽ കണ്ടെത്തിയില്ല
core-community-timed-out-here-until = ഇവിടെ നിങ്ങളുടെ ടൈംഔട്ട് അവസാനിക്കുന്നത്: { $time }
core-community-not-authorized-kick-member = ഈ അംഗത്തെ പുറത്താക്കാൻ അനുമതിയില്ല
core-community-only-time-out-members = അംഗങ്ങൾക്ക് ടൈംഔട്ട് നൽകുക അനുമതിയോടെ, നിങ്ങൾക്ക് താഴെയുള്ള അംഗങ്ങൾക്ക് മാത്രമേ ടൈംഔട്ട് നൽകാനാകൂ
core-community-nickname-hold-line-breaks = വിളിപ്പേരിൽ വരി മുറിക്കലുകളോ നിയന്ത്രണ അക്ഷരങ്ങളോ പാടില്ല
core-community-nickname-most-characters = വിളിപ്പേര് പരമാവധി { $max } അക്ഷരങ്ങൾ
core-community-change-nickname-here = നിങ്ങൾക്ക് ഇവിടെ വിളിപ്പേര് മാറ്റാനാവില്ല
core-community-only-change-nicknames-members = വിളിപ്പേരുകൾ നിയന്ത്രിക്കുക അനുമതിയോടെ, നിങ്ങൾക്ക് താഴെയുള്ള അംഗങ്ങളുടെ വിളിപ്പേരുകൾ മാത്രമേ മാറ്റാനാകൂ
core-community-do-not-outrank-member = നിങ്ങൾ ഈ അംഗത്തിന് മുകളിലല്ല
core-community-rescuing-stranded-members-requires = കുടുങ്ങിയ അംഗങ്ങളെ രക്ഷിക്കാൻ കീ മാറ്റാനുള്ള അധികാരം വേണം (ഉടമ അല്ലെങ്കിൽ BAN)
core-community-rescue-requires-split-community = രക്ഷാപ്രവർത്തനത്തിന് പിളർന്ന കമ്മ്യൂണിറ്റി വേണം (കൺട്രോൾ pk ഇല്ല)
core-community-dissolved-accepts-no-new = ഈ കമ്മ്യൂണിറ്റി പിരിച്ചുവിട്ടു — ഇത് പുതിയ മോഡറേഷൻ പ്രവർത്തനങ്ങളൊന്നും സ്വീകരിക്കില്ല
core-community-hide-message-channel = ഈ ചാനലിൽ ആ സന്ദേശം മറയ്‌ക്കാനാവില്ല
core-community-hide-system-channel = ഈ ചാനലിൽ സിസ്റ്റം സന്ദേശങ്ങൾ മറയ്‌ക്കാൻ നിങ്ങൾക്ക് കഴിയില്ല
core-community-only-owner-dissolve-community = ഉടമയ്‌ക്ക് മാത്രമേ കമ്മ്യൂണിറ്റി പിരിച്ചുവിടാനാകൂ
core-community-been-dissolved-cannot-founded = ഈ കമ്മ്യൂണിറ്റി പിരിച്ചുവിട്ടു; വീണ്ടും സ്ഥാപിക്കാനാവില്ല
core-community-founding-requires-ban-permission = വീണ്ടും സ്ഥാപിക്കാൻ അംഗങ്ങളെ ബാൻ ചെയ്യുക അനുമതിയും, നീക്കുന്ന എല്ലാ അംഗങ്ങൾക്കും മുകളിലായിരിക്കലും വേണം
core-community-control-plane-too-deep = കമ്മ്യൂണിറ്റിയുടെ കൺട്രോൾ പ്ലെയിൻ ഇപ്പോൾ പൂർണ്ണമായി വായിക്കാൻ കഴിയാത്തത്ര ആഴമുള്ളതാണ്; ഒരു അംഗവും പിന്നിലാകാതിരിക്കാൻ വീണ്ടും സ്ഥാപിക്കൽ നിർത്തി.
core-community-do-member = ഈ അംഗത്തോട് നിങ്ങൾക്ക് അത് ചെയ്യാനാവില്ല
core-community-move-them-voice-channel = അവരെ ഒരു വോയ്‌സ് ചാനലിലേക്ക് മാറ്റുക
core-community-banned-from-community = നിങ്ങളെ ഈ കമ്മ്യൂണിറ്റിയിൽനിന്ന് ബാൻ ചെയ്തിരിക്കുന്നു
core-community-fragment-would-not-open = ഒരു ഭാഗം തുറക്കാനായില്ല, അത് ഏറ്റവും പുതിയ പകർപ്പാകാം — എഴുതുന്നത് നിരസിക്കുന്നു
core-community-no-relay-we-write = ഞങ്ങൾ എഴുതുന്ന ഒരു റിലേയും വായനയ്‌ക്ക് മറുപടി നൽകിയില്ല
core-community-hold-fragments-refusing-rewrite = { $total } ഭാഗങ്ങളിൽ { $count } എണ്ണം മാത്രമേയുള്ളൂ — പൂർണ്ണമായി വായിക്കാത്ത ഒരു കൂട്ടം മാറ്റിയെഴുതാൻ വിസമ്മതിക്കുന്നു
core-community-tombstone-published-but-relays = ടൂംബ്സ്റ്റോൺ പ്രസിദ്ധീകരിച്ചു, പക്ഷേ റിലേകളിലില്ല
core-community-admin-rights-synced-device = നിങ്ങളുടെ അഡ്മിൻ അവകാശങ്ങൾ ഈ ഉപകരണത്തിൽ ഇനിയും സിങ്ക് ചെയ്തിട്ടില്ല — കമ്മ്യൂണിറ്റി വീണ്ടും തുറന്ന് ശ്രമിക്കുക
core-community-founded-mid-action-epoch = പ്രവർത്തനത്തിനിടെ കമ്മ്യൂണിറ്റി വീണ്ടും സ്ഥാപിക്കപ്പെട്ടു (കാലഘട്ടം { $old } -> { $new }); വീണ്ടും ശ്രമിക്കുക
core-community-hold-community-staff-write = ഈ കമ്മ്യൂണിറ്റിയുടെ സ്റ്റാഫ് എഴുതൽ കീ നിങ്ങളുടെ പക്കലില്ല, അതിനാൽ ഇനിയും സ്റ്റാഫിലേക്ക് ഉയർത്താനാവില്ല
core-community-held-staff-write-key = ഈ കമ്മ്യൂണിറ്റിയുടെ സൂക്ഷിച്ച സ്റ്റാഫ് എഴുതൽ കീ കേടാണ്; ഉയർത്തുന്നതിന് മുമ്പ് വീണ്ടും സിങ്ക് ചെയ്യുക
core-community-only-community-owner-grant = കമ്മ്യൂണിറ്റി ഉടമയ്‌ക്ക് മാത്രമേ @admin നൽകാനാകൂ
core-community-only-community-owner-revoke = കമ്മ്യൂണിറ്റി ഉടമയ്‌ക്ക് മാത്രമേ @admin പിൻവലിക്കാനാകൂ
core-community-managing-roles-needs-manage = റോളുകൾ കൈകാര്യം ചെയ്യാൻ റോളുകൾ നിയന്ത്രിക്കുക അനുമതി വേണം
core-community-role-current-state-could = ഈ റോളിന്റെ നിലവിലെ അവസ്ഥ ലഭ്യമാക്കാനായില്ല; റിലേകൾ കൺട്രോൾ പ്ലെയിൻ നൽകുമ്പോൾ വീണ്ടും ശ്രമിക്കുക
core-community-holds-most-roles = കമ്മ്യൂണിറ്റിയിൽ പരമാവധി { $max } റോളുകൾ
core-community-there-no-room-beneath = നിങ്ങളുടെ റോളിന് താഴെ പുതിയതിന് സ്ഥലമില്ല; ആദ്യം റോളുകൾ പുനഃക്രമീകരിക്കുക
core-community-give-role-permissions-hold = നിങ്ങൾക്കില്ലാത്ത അനുമതികൾ ഒരു റോളിന് നൽകാനാവില്ല
core-community-only-edit-roles-beneath = നിങ്ങളുടേതിന് താഴെയുള്ള റോളുകൾ മാത്രമേ തിരുത്താനാകൂ
core-community-role-channel-changed-once = സൃഷ്ടിച്ചുകഴിഞ്ഞാൽ റോളിന്റെ ചാനൽ മാറ്റാനാവില്ല
core-community-move-permissions-hold = "{ $role }" നീക്കാനാവില്ല: അതിൽ നിങ്ങൾക്കില്ലാത്ത അനുമതികളുണ്ട്
core-community-still-uses-legacy-roster = ഈ കമ്മ്യൂണിറ്റി ഇപ്പോഴും പഴയ അംഗപട്ടികയാണ് ഉപയോഗിക്കുന്നത്
core-community-roles-read-try-again = കമ്മ്യൂണിറ്റിയുടെ റോളുകൾ വായിക്കാനായില്ല; വീണ്ടും ശ്രമിക്കുക
core-community-no-room-left-bottom = താഴെ സ്ഥലം ബാക്കിയില്ല; ആദ്യം റോളുകൾ പുനഃക്രമീകരിക്കുക
core-community-only-move-roles-beneath = നിങ്ങളുടേതിന് താഴെയുള്ള റോളുകൾ, നിങ്ങളുടേതിന് താഴെയുള്ള സ്ഥാനത്തേക്ക് മാത്രമേ നീക്കാനാകൂ
core-community-no-room-between-those-roles-move = ആ റോളുകൾക്കിടയിൽ സ്ഥലമില്ല; ആദ്യം അടുത്തുള്ള ഒന്ന് നീക്കുക
core-community-moving-there-would-take = "{ $role }" അങ്ങോട്ട് നീക്കിയാൽ നിങ്ങൾക്ക് അത് നൽകാനാവാത്ത അംഗങ്ങളിൽനിന്ന് അത് എടുത്തുപോകും
core-community-only-delete-roles-beneath = നിങ്ങളുടേതിന് താഴെയുള്ള റോളുകൾ മാത്രമേ ഇല്ലാതാക്കാനാകൂ
core-community-give-everyone-permissions-hold = നിങ്ങൾക്കില്ലാത്ത അനുമതികൾ എല്ലാവർക്കും നൽകാനാവില്ല
core-community-only-channel-permissions-set = ചാനൽ അനുമതികൾ മാത്രമേ ഓരോ ചാനലിനും സജ്ജമാക്കാനാകൂ
core-community-no-such-channel-category = അങ്ങനെയൊരു ചാനലോ വിഭാഗമോ ഇല്ല
core-community-owner-holds-every-permission = ഉടമയ്‌ക്ക് എല്ലായിടത്തും എല്ലാ അനുമതികളുമുണ്ട്
core-community-only-set-permissions-hold = നിങ്ങൾക്കുള്ള അനുമതികൾ, നിങ്ങൾക്ക് താഴെയുള്ള റോളുകൾക്കും അംഗങ്ങൾക്കും മാത്രമേ സജ്ജമാക്കാനാകൂ
core-community-syncing-swaps-permissions-set = സിങ്ക് ചെയ്യുന്നത് നിങ്ങൾക്ക് സജ്ജമാക്കാനാവാത്ത അനുമതികൾ മാറ്റുന്നു; കഴിയുന്നവരോട് ചോദിക്കുക
core-community-change-who-see-private = ഈ സ്വകാര്യ ചാനൽ ആർക്ക് കാണാമെന്നത് മാറ്റാനാവില്ല: നിങ്ങൾക്ക് തന്നെ അതിലേക്ക് ആക്‌സസ് ഇല്ല.
core-community-device-hold-channel-key = ആ ചാനലിന്റെ കീ ഈ ഉപകരണത്തിലില്ല
core-community-active-signer-account = സജീവ സൈനർ ഈ അക്കൗണ്ടിന്റേതല്ല
core-community-roster-read-whole-no-key-delivered = അംഗപട്ടിക പൂർണ്ണമായി വായിക്കാനായില്ല; കീ എത്തിച്ചില്ല
core-community-only-owner-moves-community = ഉടമ മാത്രമാണ് കമ്മ്യൂണിറ്റിയെ പുതിയ റോളുകളിലേക്ക് മാറ്റുന്നത്
core-community-already-uses-new-roles = ഈ കമ്മ്യൂണിറ്റി ഇതിനകം പുതിയ റോളുകൾ ഉപയോഗിക്കുന്നു
core-community-moves-new-roles-most = പരമാവധി { $max } ചാനലുകളുള്ള കമ്മ്യൂണിറ്റി മാത്രമേ പുതിയ റോളുകളിലേക്ക് മാറൂ
core-community-too-many-roles-carry = കൊണ്ടുപോകാൻ വളരെയധികം റോളുകൾ
core-community-the-control-plane-couldn-t-be = കൺട്രോൾ പ്ലെയിൻ പൂർണ്ണമായി വായിക്കാനായില്ല; ഒന്നും മാറ്റിയില്ല
core-community-member-holds-permissions-their = ഈ അംഗത്തിന് നിങ്ങൾക്കില്ലാത്ത അനുമതികളുണ്ട്, അതിനാൽ അവരുടെ തീരുമാനങ്ങൾ നിലനിർത്താനാവില്ല; അവ ഉള്ളവരോട് ആവശ്യപ്പെടുക
core-community-member-decided-more-than = ഒരു രേഖയ്‌ക്ക് സൂക്ഷിക്കാനാകുന്നതിലധികം ഈ അംഗം തീരുമാനിച്ചിട്ടുണ്ട്; ഒന്നും മാറ്റിയില്ല
core-community-member-earlier-record-being = ഈ അംഗത്തിന്റെ മുൻ രേഖ ലഭ്യമാകുന്നില്ല; ഒന്നും മാറ്റിയില്ല, അല്പം കഴിഞ്ഞ് വീണ്ടും ശ്രമിക്കുക
core-community-only-owner-sets-owner = ഉടമ മാത്രമാണ് ഉടമയുടെ റോളുകൾ സജ്ജമാക്കുന്നത്
core-community-owner-holds-roles-only = പുതിയ റോളുകളിൽ മാത്രമേ ഉടമ റോളുകൾ വഹിക്കൂ
core-community-only-change-roles-members = നിങ്ങൾക്ക് താഴെയുള്ള അംഗങ്ങളുടെ റോളുകൾ മാത്രമേ മാറ്റാനാകൂ
core-community-grant-beneath-own-role = "{ $role }" നൽകാനാവില്ല: അത് നിങ്ങളുടെ സ്വന്തം റോളിന് താഴെയല്ല
core-community-remove-beneath-own-role = "{ $role }" നീക്കാനാവില്ല: അത് നിങ്ങളുടെ സ്വന്തം റോളിന് താഴെയല്ല
core-community-member-holds-most-roles = ഒരു അംഗത്തിന് പരമാവധി { $max } റോളുകൾ
core-community-give-opens-access-someone = നൽകാനാവില്ല: { $what }. അത് നിങ്ങൾക്ക് ആക്‌സസ് ഇല്ലാത്ത { $channels } തുറക്കുന്നു. ആക്‌സസ് ഉള്ളയാൾ അത് ചെയ്യണം, അല്ലെങ്കിൽ ആദ്യം ആക്‌സസ് നേടുക.
core-community-member-current-grant-could = ഈ അംഗത്തിന്റെ നിലവിലെ അനുമതി ലഭ്യമാക്കാനായില്ല; റിലേകൾ കൺട്രോൾ പ്ലെയിൻ നൽകുമ്പോൾ വീണ്ടും ശ്രമിക്കുക
core-community-editing-banlist-needs-ban = ബാൻ പട്ടിക തിരുത്താൻ അംഗങ്ങളെ ബാൻ ചെയ്യുക അനുമതി വേണം
core-community-you-do-not-outrank-a-member = ഈ ബാൻ ലക്ഷ്യമിടുന്ന ഒരു അംഗത്തിന് നിങ്ങൾ മുകളിലല്ല
core-community-private-channel-details-sealed = ഈ സ്വകാര്യ ചാനലിന്റെ വിവരങ്ങൾ ഈ ഉപകരണത്തിലില്ലാത്ത കീ ഉപയോഗിച്ച് സീൽ ചെയ്തവയാണ്
core-community-history-read-full-try = ഈ കമ്മ്യൂണിറ്റിയുടെ ചരിത്രം പൂർണ്ണമായി വായിക്കാനായില്ല; അല്പം കഴിഞ്ഞ് വീണ്ടും ശ്രമിക്കുക
core-move-relay-address = { $address } ഒരു റിലേ വിലാസമല്ല
core-move-community-needs-least-one = കമ്മ്യൂണിറ്റിക്ക് കുറഞ്ഞത് ഒരു റിലേ വേണം
core-move-community-lists-most-relays = കമ്മ്യൂണിറ്റി പരമാവധി { $max } റിലേകൾ പട്ടികപ്പെടുത്തും
core-move-answer = { $relay } മറുപടി നൽകിയില്ല
core-move-account-changed-during-move = മാറ്റുന്നതിനിടെ അക്കൗണ്ട് മാറി
core-move-accept-which-concord-community = Concord കമ്മ്യൂണിറ്റിക്ക് ആവശ്യമായ { $what } { $relay } സ്വീകരിക്കുന്നില്ല, അതിനാൽ ഒന്നും മാറ്റിയില്ല. അത് പറഞ്ഞത്: { $error }
core-move-rate-limiting-check-relay = അത് പരിശോധനയെ നിരക്ക് പരിമിതിപ്പെടുത്തുകയായിരുന്നു, ഭാരമുള്ളപ്പോൾ സ്വീകരിച്ചവ ഉപേക്ഷിക്കുന്ന റിലേ തിരക്കുള്ളപ്പോൾ ഈ കമ്മ്യൂണിറ്റിയുടെ പോസ്റ്റുകൾ നഷ്ടപ്പെടുത്തും.
core-move-said-saved-test-but = ഒരു പരീക്ഷണ { $what } സേവ് ചെയ്തെന്ന് { $relay } പറഞ്ഞു, പക്ഷേ തിരികെ നൽകുന്നില്ല, അതിനാൽ ഒന്നും മാറ്റിയില്ല.{ $load }
core-move-only-reached-over-device = { $relay } എന്നതിൽ { $kind } വഴി മാത്രമേ എത്താനാകൂ, ഈ ഉപകരണം ഇപ്പോൾ { $kind } ഉപയോഗിക്കുന്നില്ല, അതിനാൽ പരിശോധിക്കാനായില്ല, ഒന്നും മാറ്റിയില്ല.
core-move-checking = പരിശോധിക്കുന്നു: { $relay }
core-move-checking-relays = { $count ->
    [one] { $count } റിലേ പരിശോധിക്കുന്നു
   *[other] { $count } റിലേകൾ പരിശോധിക്കുന്നു
}
core-move-copying-message-history-far = സന്ദേശ ചരിത്രം പകർത്തുന്നു (ഇതുവരെ { $count })
core-move-refused-some-message-history = { $relay } ചില സന്ദേശ ചരിത്രം നിരസിച്ചു ({ $error })
core-move-catching-up-anything-posted = ഇതിനിടെ പോസ്റ്റ് ചെയ്തവ കൂടി ചേർക്കുന്നു
core-move-channel-histories-read-whole = { $count ->
    [one] { $count } ചാനൽ ചരിത്രം
   *[other] { $count } ചാനൽ ചരിത്രങ്ങൾ
} പഴയ റിലേകളിൽനിന്ന് പൂർണ്ണമായി വായിക്കാനായില്ല, അതിനാൽ ചില പഴയ പോസ്റ്റുകൾ പുതിയവയിൽ ഇല്ലാതിരിക്കാം
core-move-reading-community-from-relays = റിലേകളിൽനിന്ന് കമ്മ്യൂണിറ്റി വായിക്കുന്നു
core-move-none-relays-could-read = അതിന്റെ ഒരു റിലേയും വായിക്കാനായില്ല
core-move-read-end = { $relay } അവസാനം വരെ വായിക്കാനായില്ല
core-move-read-whole = അത് പൂർണ്ണമായി വായിക്കാനായില്ല
core-move-community-rules-read-full = ഈ കമ്മ്യൂണിറ്റിയുടെ നിയമങ്ങൾ പൂർണ്ണമായി വായിക്കാനായില്ല ({ $error }), അതിനാൽ ഒന്നും മാറ്റിയില്ല.
core-move-parts-community-history-read = പഴയ റിലേകളിൽനിന്ന് കമ്മ്യൂണിറ്റി ചരിത്രത്തിന്റെ { $count ->
    [one] { $count } ഭാഗം
   *[other] { $count } ഭാഗങ്ങൾ
} പൂർണ്ണമായി വായിക്കാനായില്ല
core-move-copying-community-structure = കമ്മ്യൂണിറ്റിയുടെ ഘടന പകർത്തുന്നു
core-move-accept-all-community-events = { $relay } കമ്മ്യൂണിറ്റിയുടെ എല്ലാ ഇവന്റുകളും സ്വീകരിച്ചില്ല, അതിനാൽ ഒന്നും മാറ്റിയില്ല. അത് പറഞ്ഞത്: { $error }
core-move-confirming-holds = { $relay } അത് സൂക്ഷിക്കുന്നെന്ന് സ്ഥിരീകരിക്കുന്നു
core-move-accepted-community-events-but = { $relay } കമ്മ്യൂണിറ്റിയുടെ ഇവന്റുകൾ സ്വീകരിച്ചു, പക്ഷേ എല്ലാം തിരികെ നൽകുന്നില്ല, അതിനാൽ ഒന്നും മാറ്റിയില്ല.
core-move-announcing-move = മാറ്റം അറിയിക്കുന്നു
core-move-community-no-longer-held = ഈ കമ്മ്യൂണിറ്റി ഇനി സൂക്ഷിക്കുന്നില്ല
core-move-community-relays-changed-while = ഈ മാറ്റം നടക്കുമ്പോൾ കമ്മ്യൂണിറ്റിയുടെ റിലേകൾ മാറി, അതിനാൽ ഒന്നും അറിയിച്ചില്ല; വീണ്ടും ശ്രമിക്കുക
core-move-none-current-relays-took = നിലവിലെ ഒരു റിലേയും അറിയിപ്പ് സ്വീകരിച്ചില്ല, അതിനാൽ അംഗങ്ങൾക്ക് മാറ്റം അറിയാനായില്ല, ഒന്നും മാറ്റിയില്ല ({ $error })
core-move-take-announcement = { $relay } അറിയിപ്പ് സ്വീകരിച്ചില്ല ({ $error })
core-move-updating-community-list = നിങ്ങളുടെ കമ്മ്യൂണിറ്റി പട്ടിക പുതുക്കുന്നു
core-channel-join-calls-channel = ഈ ചാനലിലെ കോളുകളിൽ നിങ്ങൾക്ക് ചേരാനാവില്ല
core-channel-only-channel-writers-post = ഈ ചാനലിലെ എഴുത്തുകാർക്ക് മാത്രമേ ഇവിടെ പോസ്റ്റ് ചെയ്യാനാകൂ
core-crypto-account-changed-before-write = എഴുതുന്നതിന് മുമ്പ് അക്കൗണ്ട് മാറി; അതിന്റെ കീ ഇനി അൺലോക്ക് അല്ല
core-crypto-decryption-failed-wrong-key = ഡീക്രിപ്ഷൻ പരാജയപ്പെട്ടു (തെറ്റായ കീ അല്ലെങ്കിൽ കേടായ ഡാറ്റ)
core-crypto-account-key-derivation-from = ഈ അക്കൗണ്ടിന്റെ കീ ഡെറിവേഷൻ പുതിയ Vector-ൽനിന്നുള്ളതാണ്; അൺലോക്ക് ചെയ്യാൻ അപ്‌ഡേറ്റ് ചെയ്യുക
core-crypto-account-key-derivation-record = ഈ അക്കൗണ്ടിന്റെ കീ ഡെറിവേഷൻ രേഖ കേടായി
core-crypto-account-encryption-changed-while = അൺലോക്ക് ചെയ്യുന്നതിനിടെ ഈ അക്കൗണ്ടിന്റെ എൻക്രിപ്ഷൻ മാറി; PIN വീണ്ടും നൽകുക
core-crypto-incorrect-password = തെറ്റായ പാസ്‌വേഡ്
core-crypto-encryption-failed = എൻക്രിപ്ഷൻ പരാജയപ്പെട്ടു: { $error }
core-crypto-file-too-large-encrypt = ഒരൊറ്റ അറ്റാച്ച്‌മെന്റായി എൻക്രിപ്റ്റ് ചെയ്യാൻ ഫയൽ വളരെ വലുതാണ് (64 GiB-ൽ കൂടുതൽ)
core-crypto-refusing-download-name-outside = ഡൗൺലോഡ് ഫോൾഡറിന് പുറത്തുള്ള ഡൗൺലോഡ് പേര് നിരസിക്കുന്നു
core-crypto-file-changed-while-being = അയയ്‌ക്കുന്നതിനിടെ ഫയൽ മാറി. അയയ്‌ക്കാൻ വീണ്ടും അറ്റാച്ച് ചെയ്യുക.
core-delete-account-changed-before-deletion = ഇല്ലാതാക്കൽ ഒപ്പിടുന്നതിന് മുമ്പ് അക്കൗണ്ട് മാറി
core-emoji-pack-not-found-any = ഒരു റിലേയിലും പായ്ക്ക് കണ്ടെത്തിയില്ല
core-emoji-equip-most-packs-remove = പരമാവധി { $max } പായ്ക്കുകൾ ധരിക്കാം. മറ്റൊന്ന് ചേർക്കാൻ ഒന്ന് നീക്കുക.
core-emoji-pack-hold-most-emojis = ഒരു പായ്ക്കിൽ പരമാവധി { $max } ഇമോജികൾ.
core-emoji-cannot-delete-pack-own = നിങ്ങളുടേതല്ലാത്ത പായ്ക്ക് ഇല്ലാതാക്കാനാവില്ല
core-emoji-account-swapped-during-reorder = പുനഃക്രമീകരണത്തിനിടെ അക്കൗണ്ട് മാറി — നിർത്തി
core-send-too-large-send-once = അയയ്‌ക്കാൻ വളരെ വലുതാണ്: എൻക്രിപ്റ്റ് ചെയ്താൽ { $size }, റിലേകൾ പരമാവധി 64 KB സ്വീകരിക്കും
core-send-read-file = ഫയൽ വായിക്കാനായില്ല: { $error }
core-send-upload-failed = അപ്‌ലോഡ് പരാജയപ്പെട്ടു:
core-send-upload-failed-error = അപ്‌ലോഡ് പരാജയപ്പെട്ടു: { $error }
core-send-no-relay-accepted-message = ഒരു റിലേയും സന്ദേശം സ്വീകരിച്ചില്ല.
core-send-failed-send-dm-after = { $max } ശ്രമങ്ങൾക്ക് ശേഷവും DM അയയ്‌ക്കാനായില്ല (ഒരു റിലേയും ഗിഫ്റ്റ്-റാപ്പ് സ്വീകരിച്ചില്ല)
core-send-invalid-npub = അസാധുവായ npub: { $error }
core-i2p-service-port-i2p-sam = { $port } പോർട്ടിലെ സേവനം ഒരു I2P SAM ബ്രിഡ്ജ് അല്ല.
core-i2p-sam-port = SAM { $version }, പോർട്ട് { $port }
core-i2p-not-answering = മറുപടിയില്ല
core-i2p-building = നിർമ്മിക്കുന്നു… { $seconds }s
core-i2p-off-i2p-only = ഓഫ് (I2P മാത്രം)
core-i2p-no-outproxy-answering = ഒരു ഔട്ട്പ്രോക്സിയും മറുപടി നൽകുന്നില്ല
core-i2p-through = { $name } വഴി
core-i2p-not-used-yet = ഇതുവരെ ഉപയോഗിച്ചിട്ടില്ല
core-i2p-reach-i2p-router-127 = 127.0.0.1:{ $port } എന്നതിലെ നിങ്ങളുടെ I2P റൂട്ടറിൽ എത്താനാവുന്നില്ല.
core-i2p-router-open-session = നിങ്ങളുടെ റൂട്ടറിന് സെഷൻ തുറക്കാനായില്ല: { $error }
core-i2p-lost-i2p-session-reconnecting = I2P സെഷൻ നഷ്ടപ്പെട്ടു. വീണ്ടും കണക്റ്റ് ചെയ്യുന്നു.
core-i2p-refused-port = പോർട്ട് { $port } നിരസിച്ചു ({ $code })
core-i2p-busy = തിരക്കിലാണ് ({ $code })
core-i2p-router-closed-session = റൂട്ടർ സെഷൻ അടച്ചു
core-i2p-router-closed-connection = റൂട്ടർ കണക്ഷൻ അടച്ചു
core-i2p-no-router-answered-port = { $port } പോർട്ടിൽ ഒരു റൂട്ടറും മറുപടി നൽകിയില്ല
core-i2p-found-router-sam = ഒരു റൂട്ടർ കണ്ടെത്തി. SAM { $version }.
core-i2p-no-router-answered-on-this-port = ഈ പോർട്ടിൽ ഒരു റൂട്ടറും മറുപടി നൽകിയില്ല.
core-i2p-port-sam-bridge = ഈ പോർട്ട് ഒരു SAM ബ്രിഡ്ജ് അല്ല.
core-i2p-router-asks-sam-username = നിങ്ങളുടെ റൂട്ടർ SAM ഉപയോക്തൃനാമവും പാസ്‌വേഡും ആവശ്യപ്പെടുന്നു.
core-i2p-router-turned-down-sam = നിങ്ങളുടെ റൂട്ടർ SAM ഉപയോക്തൃനാമമോ പാസ്‌വേഡോ നിരസിച്ചു.
core-i2p-router-sam-too-old = നിങ്ങളുടെ റൂട്ടറിന്റെ SAM വളരെ പഴയതാണ്. Vector-ന് 3.2 അല്ലെങ്കിൽ പുതിയത് വേണം.
core-i2p-router-speaks-sam-vector = നിങ്ങളുടെ റൂട്ടർ SAM { $version } ആണ് ഉപയോഗിക്കുന്നത്. Vector-ന് 3.2 അല്ലെങ്കിൽ പുതിയത് വേണം.
core-i2p-looking = തിരയുന്നു…
core-i2p-tunnels = ടണലുകൾ
core-i2p-ready = തയ്യാർ
core-i2p-waiting = കാത്തിരിക്കുന്നു…
core-image-svg-images-supported-use = SVG ചിത്രങ്ങൾ പിന്തുണയ്‌ക്കുന്നില്ല; PNG, JPEG, GIF അല്ലെങ്കിൽ WebP ഉപയോഗിക്കുക
core-image-not-image-vector-read = Vector-ന് വായിക്കാനാകുന്ന ചിത്രമല്ല (PNG, JPEG, GIF അല്ലെങ്കിൽ WebP)
core-image-read-strip-metadata = ഈ { $format } ഫയലിന്റെ മെറ്റാഡാറ്റ നീക്കാൻ അത് വായിക്കാനായില്ല
core-image-x-too-many-pixels = ഈ ചിത്രം { $width }x{ $height } ആണ്: വീണ്ടും എൻകോഡ് ചെയ്യാൻ പിക്സലുകൾ വളരെയധികം
core-image-brought-under-kb = ഈ ചിത്രം { $size } KB-യിൽ താഴെയാക്കാനാവില്ല
core-image-gif-declares-x-canvas = ഈ GIF { $width }x{ $height } ക്യാൻവാസ് പ്രഖ്യാപിക്കുന്നു; പരമാവധി 4096x4096
core-inbox-i2p-only-their-inbox = I2P മാത്രം ഓണാണ്, അതിനാൽ അവരുടെ ഇൻബോക്സ് റിലേകൾ ഓഫാണ്.
core-inbox-their-inbox-relays-only = അവരുടെ ഇൻബോക്സ് റിലേകളിൽ { $network } വഴി മാത്രമേ എത്താനാകൂ.
core-inbox-none-their-inbox-relays = ഈ നെറ്റ്‌വർക്കിൽ അവരുടെ ഒരു ഇൻബോക്സ് റിലേയിലും എത്താനാവില്ല.
core-inbox-i2p-only-vector-find = I2P മാത്രം ഓണാണ്, അതിനാൽ Vector-ന് അവരുടെ ഇൻബോക്സ് റിലേകൾ കണ്ടെത്താനാവില്ല.
core-inbox-vector-find-their-inbox = ഈ നെറ്റ്‌വർക്കിൽ Vector-ന് അവരുടെ ഇൻബോക്സ് റിലേകൾ കണ്ടെത്താനാവില്ല.
core-app-dms-no-per-message = DM-കളിൽ ഓരോ സന്ദേശത്തിനും കാലാവധി ഇല്ല
core-app-only-own-author-withdraw = പ്രതികരണം അത് ചെയ്തയാൾക്ക് മാത്രമേ പിൻവലിക്കാനാകൂ
core-app-empty-image-file = ശൂന്യമായ ചിത്ര ഫയൽ
core-app-no-blossom-servers-configured = Blossom സെർവറുകളൊന്നും സജ്ജമാക്കിയിട്ടില്ല
core-app-not-vector-invite-link = Vector ക്ഷണ ലിങ്ക് അല്ല
core-app-community-been-dissolved-invite = ഈ കമ്മ്യൂണിറ്റി പിരിച്ചുവിട്ടു — ക്ഷണം നീക്കി
core-app-npub-hex-pubkey = { $bot } ഒരു npub-ഓ hex pubkey-യോ അല്ല
core-app-empty-file = ശൂന്യമായ ഫയൽ
core-app-community-been-dissolved = ഈ കമ്മ്യൂണിറ്റി പിരിച്ചുവിട്ടു
core-app-reacted-message-not-found = പ്രതികരിച്ച സന്ദേശം കണ്ടെത്തിയില്ല
core-app-message-not-found-already = സന്ദേശം കണ്ടെത്തിയില്ല (ഇതിനകം ഇല്ലാതാക്കിയോ?)
core-app-no-such-channel-community = ഈ കമ്മ്യൂണിറ്റിയിൽ അങ്ങനെയൊരു ചാനൽ ഇല്ല
core-app-private-channel-no-key = ഈ സ്വകാര്യ ചാനലിന് ഇനിയും കീ ഇല്ല (പുതിയ കീ എത്താൻ കാത്തിരിക്കുന്നു)
core-app-moderation-tools-require-concord = മോഡറേഷൻ ടൂളുകൾക്ക് Concord v2 കമ്മ്യൂണിറ്റി വേണം
core-app-policies-require-concord-v2 = നയങ്ങൾക്ക് Concord v2 കമ്മ്യൂണിറ്റി വേണം
core-app-policy-exceeds-maximum-document = നയം പരമാവധി ഡോക്യുമെന്റ് വലുപ്പം കവിയുന്നു
core-app-none-relays-answered = നിങ്ങളുടെ ഒരു റിലേയും മറുപടി നൽകിയില്ല
core-app-founding-requires-concord-v2 = വീണ്ടും സ്ഥാപിക്കാൻ Concord v2 കമ്മ്യൂണിറ്റി വേണം
core-app-kicking-requires-concord-v2 = പുറത്താക്കാൻ Concord v2 കമ്മ്യൂണിറ്റി വേണം
core-app-pins-only-available-concord = പിന്നുകൾ Concord v2 കമ്മ്യൂണിറ്റികളിൽ മാത്രമേ ഉള്ളൂ
core-app-message-not-pinned = ആ സന്ദേശം പിൻ ചെയ്തിട്ടില്ല
core-app-pin-carries-no-attachment = ഈ പിന്നിൽ അറ്റാച്ച്‌മെന്റ് ഇല്ല
core-app-roles-need-concord-v2 = റോളുകൾക്ക് Concord v2 കമ്മ്യൂണിറ്റി വേണം
core-app-new-roles-channel-access = പുതിയ റോളുകളിൽ, ചാനൽ ആക്‌സസ് ചാനലിൽ തന്നെ സജ്ജമാക്കുന്നു
core-app-needs-concord-v2-community = ഇതിന് Concord v2 കമ്മ്യൂണിറ്റി വേണം
core-app-rescuing-requires-concord-v2 = രക്ഷാപ്രവർത്തനത്തിന് Concord v2 കമ്മ്യൂണിറ്റി വേണം
core-app-community-image-url-refused = കമ്മ്യൂണിറ്റി ചിത്ര URL നിരസിച്ചു: { $error }
core-app-community-image-too-large = കമ്മ്യൂണിറ്റി ചിത്രം വളരെ വലുതാണ്
core-app-community-image-failed-integrity = കമ്മ്യൂണിറ്റി ചിത്രം സമഗ്രതാ പരിശോധനയിൽ പരാജയപ്പെട്ടു
core-app-relay-address = { $relay } ഒരു റിലേ വിലാസമല്ല
core-app-voice-relay-https-address = { $relay }: വോയ്‌സ് റിലേ ഒരു https:// വിലാസമാണ്
core-app-most-voice-relays = പരമാവധി { $max } വോയ്‌സ് റിലേകൾ
core-app-join-leave-messages-go = ചേരൽ, വിടൽ സന്ദേശങ്ങൾ ഒരു ചാറ്റ് ചാനലിലേക്കാണ് പോകുന്നത്
core-app-new-members-start-public = പുതിയ അംഗങ്ങൾ പൊതു ടെക്സ്റ്റ് അല്ലെങ്കിൽ ഫോറം ചാനലിൽ തുടങ്ങുന്നു
core-app-send-uncompressed-share = { $error }; അതേപടി പങ്കിടാൻ കംപ്രസ് ചെയ്യാതെ അയയ്‌ക്കുക
core-app-invalid-nsec = അസാധുവായ nsec: { $error }
core-media-file-changed-while-being = അകത്തേക്ക് മാറ്റുന്നതിനിടെ ഫയൽ മാറി
core-media-keep-file = ഫയൽ സൂക്ഷിക്കാനായില്ല: { $error }
core-net-only-http-urls-allowed = HTTP(S) URL-കൾ മാത്രമേ അനുവദിക്കൂ
core-net-private-internal-ip-addresses = സ്വകാര്യ/ആന്തരിക IP വിലാസങ്ങൾ അനുവദനീയമല്ല
core-net-local-hostnames-not-allowed = ലോക്കൽ ഹോസ്റ്റ്നാമങ്ങൾ അനുവദനീയമല്ല
core-net-vector-open-local-proxy = Vector-ന് അതിന്റെ ലോക്കൽ പ്രോക്സി തുറക്കാനായില്ല.
core-net-network-changed = നെറ്റ്‌വർക്ക് മാറി.
core-embed-not-post-article-video = പോസ്റ്റ്, ലേഖനം, വീഡിയോ എന്നിവയിലേക്കുള്ള റഫറൻസ് അല്ല
core-embed-not-found-any-relay = ഒരു റിലേയിലും കണ്ടെത്തിയില്ല
core-embed-repost-say-what-reposted = എന്താണ് റീപോസ്റ്റ് ചെയ്തതെന്ന് ഈ റീപോസ്റ്റ് പറയുന്നില്ല
core-embed-reposted-post-wasn-found = റീപോസ്റ്റ് ചെയ്‌ത പോസ്റ്റ് കണ്ടെത്തിയില്ല
core-embed-unsupported-nostr-event-kind = പിന്തുണയില്ലാത്ത Nostr ഇവന്റ് (തരം { $kind })
core-notify-sent-message = ഒരു സന്ദേശം അയച്ചു
core-notify-sent-you-a-message = നിങ്ങൾക്ക് ഒരു സന്ദേശം അയച്ചു
core-notify-new-message = പുതിയ സന്ദേശം
core-notify-received-message = നിങ്ങൾക്ക് ഒരു സന്ദേശം ലഭിച്ചു
core-pins-pin-up-chats-unpin = { $max } ചാറ്റുകൾ വരെ പിൻ ചെയ്യാം — ആദ്യം ഒന്ന് അൺപിൻ ചെയ്യുക
core-pins-chat-not-pinned = ആ ചാറ്റ് പിൻ ചെയ്തിട്ടില്ല
core-profile-relays-one-vector-read = റിലേകളിലെ നിങ്ങളുടെ പ്രൊഫൈൽ Vector-ന് വായിക്കാനാകുന്ന ഒന്നല്ല, അതിനാൽ അത് അതേപടി വിട്ടു
core-profile-find-profile-relays = നിങ്ങളുടെ റിലേകളിൽ പ്രൊഫൈൽ കണ്ടെത്താനായില്ല
core-profile-read-profile-from-relays = നിങ്ങളുടെ റിലേകളിൽനിന്ന് പ്രൊഫൈൽ വായിക്കാനായില്ല
core-rail-arranged-newer-version-vector = ഈ റെയിൽ Vector-ന്റെ പുതിയ പതിപ്പാണ് ക്രമീകരിച്ചത്
core-rail-holds-most-folders = റെയിലിൽ പരമാവധി { $max } ഫോൾഡറുകൾ
core-rail-no-such-folder = അങ്ങനെയൊരു ഫോൾഡർ ഇല്ല
core-rail-no-such-row = അങ്ങനെയൊരു വരി ഇല്ല
core-rail-no-such-community = അങ്ങനെയൊരു കമ്മ്യൂണിറ്റി ഇല്ല
core-download-file-exceeds-maximum-download = ഫയൽ പരമാവധി ഡൗൺലോഡ് വലുപ്പം കവിയുന്നു
core-download-cancelled = ഡൗൺലോഡ് റദ്ദാക്കി
core-download-failed-prepare-download = ഡൗൺലോഡ് ഒരുക്കാനായില്ല
core-download-failed-save-download = ഡൗൺലോഡ് സേവ് ചെയ്യാനായില്ല
core-expiry-message-already-expired = ആ സന്ദേശത്തിന്റെ കാലാവധി ഇതിനകം തീർന്നു
core-signer-network-changed-try-again = നെറ്റ്‌വർക്ക് മാറി. വീണ്ടും ശ്രമിക്കുക.
core-signer-connected-yet = നിങ്ങളുടെ സൈനർ ഇനിയും കണക്റ്റ് ആയിട്ടില്ല.
core-signer-invalid-bunker-url = അസാധുവായ bunker URL: { $error }
core-start-pinned = അത് പിൻ ചെയ്യാനാവില്ല
core-start-pins-were-arranged-newer = നിങ്ങളുടെ പിന്നുകൾ പുതിയ Vector ആണ് ക്രമീകരിച്ചത്; മാറ്റാൻ അപ്‌ഡേറ്റ് ചെയ്യുക
core-start-holds-up-pins = സ്റ്റാർട്ടിൽ പരമാവധി { $max } പിന്നുകൾ
core-sync-archive-full-chats = ആർക്കൈവ് നിറഞ്ഞു ({ $max } ചാറ്റുകൾ)
core-sync-still-syncing-settings-try = നിങ്ങളുടെ ക്രമീകരണങ്ങൾ ഇപ്പോഴും സിങ്ക് ചെയ്യുന്നു, അല്പം കഴിഞ്ഞ് വീണ്ടും ശ്രമിക്കുക
core-sync-list-full-would-no = ഈ പട്ടിക നിറഞ്ഞു: ഇത് ഇനി ഒരു ഇവന്റിൽ ഒതുങ്ങില്ല
core-tor-exit-timed-out-reaching = ഈ സെർവറിൽ എത്തുന്നതിനിടെ Tor എക്സിറ്റ് സമയം കഴിഞ്ഞു.
core-tor-timed-out-building-path = പാത നിർമ്മിക്കുന്നതിനിടെ Tor സമയം കഴിഞ്ഞു. വീണ്ടും ശ്രമിക്കുക.
core-tor-server-refused-connection-from = ഈ സെർവർ Tor-ൽനിന്നുള്ള കണക്ഷൻ നിരസിച്ചു.
core-tor-no-tor-exit-allows = ഒരു Tor എക്സിറ്റും ഈ പോർട്ട് അനുവദിക്കുന്നില്ല.
core-tor-exit-find-server = Tor എക്സിറ്റിന് ഈ സെർവർ കണ്ടെത്താനായില്ല.
core-tor-exit-reach-server = Tor എക്സിറ്റിന് ഈ സെർവറിൽ എത്താനായില്ല.
core-tor-server-closed-connection = ഈ സെർവർ കണക്ഷൻ അടച്ചു.
core-tor-relays-busy-try-again = Tor റിലേകൾ തിരക്കിലാണ്. വീണ്ടും ശ്രമിക്കുക.
core-tor-onion-service-found = ഈ ഒനിയൻ സേവനം കണ്ടെത്താനാവില്ല.
core-tor-onion-service-online-right = ഈ ഒനിയൻ സേവനം ഇപ്പോൾ ഓൺലൈനല്ല.
core-tor-reach-onion-service = ഈ ഒനിയൻ സേവനത്തിൽ എത്താനായില്ല.
core-tor-onion-service-answered-incorrectly = ഈ ഒനിയൻ സേവനം തെറ്റായി മറുപടി നൽകി.
core-tor-onion-service-needs-key = ഈ ഒനിയൻ സേവനത്തിന് Vector-ന്റെ പക്കലില്ലാത്ത ഒരു കീ വേണം.
core-tor-onion-address-valid = ആ ഒനിയൻ വിലാസം സാധുവല്ല.
core-tor-reach-server = Tor-ന് ഈ സെർവറിൽ എത്താനായില്ല.
core-tor-needs-data-directories = Tor-ന് അതിന്റെ ഡാറ്റ ഫോൾഡറുകൾ വേണം.
core-tor-timed-out-after = { $seconds }s കഴിഞ്ഞ് Tor സമയം കഴിഞ്ഞു.
core-tor-closed-connection = Tor കണക്ഷൻ അടച്ചു.
core-tor-program-port-tor = ഈ പോർട്ടിലെ പ്രോഗ്രാം Tor അല്ല.
core-tor-refused-vector-connection = Tor Vector-ന്റെ കണക്ഷൻ നിരസിച്ചു.
core-tor-answered-incorrectly = Tor തെറ്റായി മറുപടി നൽകി.
core-tor-exit-policy-refused-connection = Tor-ന്റെ എക്സിറ്റ് നയം ഈ കണക്ഷൻ നിരസിച്ചു.
core-tor-exit-reach-server-network = Tor എക്സിറ്റിന് ഈ സെർവറിന്റെ നെറ്റ്‌വർക്കിൽ എത്താനായില്ല.
core-tor-onion-service-descriptor-invalid = ഈ ഒനിയൻ സേവനത്തിന്റെ ഡിസ്ക്രിപ്റ്റർ അസാധുവാണ്.
core-tor-waiting-tor-port-open = { $port } പോർട്ടിൽ Tor-നായി കാത്തിരിക്കുന്നു. Tor Browser തുറക്കുക അല്ലെങ്കിൽ tor തുടങ്ങുക.
core-tor-waiting-tor-open-tor = Tor-നായി കാത്തിരിക്കുന്നു. Tor Browser തുറക്കുക അല്ലെങ്കിൽ tor തുടങ്ങുക.
core-tor-vector-built-without-tor = Vector `tor` ഫീച്ചർ ഇല്ലാതെയാണ് നിർമ്മിച്ചത്.
core-tor-install-via-brew-install = `brew install obfs4proxy` വഴി ഇൻസ്റ്റാൾ ചെയ്യുക.
core-tor-install-via-apt-install = `apt install obfs4proxy` വഴി (അല്ലെങ്കിൽ നിങ്ങളുടെ ഡിസ്ട്രോയുടെ പാക്കേജ് മാനേജർ വഴി) ഇൻസ്റ്റാൾ ചെയ്യുക.
core-tor-download-obfs4proxy-exe-from = torproject.org-ൽനിന്ന് `obfs4proxy.exe` ഡൗൺലോഡ് ചെയ്ത് PATH-ൽ ചേർക്കുക.
core-tor-obfs4-supported-android-yet = Android-ൽ Obfs4 ഇനിയും പിന്തുണയ്‌ക്കുന്നില്ല.
core-tor-install-obfs4proxy-platform-add = നിങ്ങളുടെ പ്ലാറ്റ്‌ഫോമിനുള്ള `obfs4proxy` ഇൻസ്റ്റാൾ ചെയ്ത് PATH-ൽ ചേർക്കുക.
core-tor-obfs4-bridges-configured-but = Obfs4 ബ്രിഡ്ജുകൾ സജ്ജമാക്കി, പക്ഷേ `obfs4proxy` (അല്ലെങ്കിൽ `lyrebird`) കണ്ടെത്തിയില്ല. { $hint }
core-tor-not-running = Tor പ്രവർത്തിക്കുന്നില്ല
core-transfer-code-look-right-number = ആ കോഡ് ശരിയല്ലെന്ന് തോന്നുന്നു. അത് ഒരു സംഖ്യയും മൂന്ന് വാക്കുകളുമാണ്, 7-orbit-lemon-stage പോലെ.
core-transfer-one-code-words-check = "{ $word }" കോഡ് വാക്കുകളിൽ ഒന്നല്ല. അക്ഷരവിന്യാസം പരിശോധിക്കുക.
core-transfer-account-no-key-device = മാറ്റാൻ ഈ അക്കൗണ്ടിന് ഈ ഉപകരണത്തിൽ കീ ഇല്ല
core-transfer-newer-transfer-replaced-one = പുതിയ ഒരു കൈമാറ്റം ഇതിന് പകരമായി
core-transfer-no-transfer-running = കൈമാറ്റമൊന്നും നടക്കുന്നില്ല
core-transfer-codes-match-check-code = കോഡുകൾ പൊരുത്തപ്പെട്ടില്ല. കോഡ് പരിശോധിച്ച് വീണ്ടും ശ്രമിക്കുക.
core-transfer-another-device-tried-use = മറ്റൊരു ഉപകരണം ഈ കോഡ് ഉപയോഗിക്കാൻ ശ്രമിച്ചു, അതിനാൽ കൈമാറ്റം നിർത്തി. പുതിയ കോഡ് ഉപയോഗിച്ച് വീണ്ടും തുടങ്ങുക.
core-transfer-both-devices-signed-new = രണ്ട് ഉപകരണങ്ങളും സൈൻ ഇൻ ചെയ്തിരിക്കുന്നു. പുതിയ ഉപകരണത്തിൽ, സൈൻ ഇൻ സ്ക്രീനിൽ "മറ്റൊരു ഉപകരണം ഉപയോഗിച്ച് സൈൻ ഇൻ ചെയ്യുക" തിരഞ്ഞെടുക്കുക.
core-transfer-neither-device-signed-signed = രണ്ട് ഉപകരണവും സൈൻ ഇൻ ചെയ്തിട്ടില്ല. സൈൻ ഇൻ ചെയ്‌ത ഉപകരണത്തിൽ ക്രമീകരണങ്ങൾ തുറന്ന് "മറ്റൊരു ഉപകരണത്തിൽ സൈൻ ഇൻ ചെയ്യുക" തിരഞ്ഞെടുക്കുക.
core-transfer-other-device-running-different = മറ്റേ ഉപകരണത്തിൽ Vector-ന്റെ വ്യത്യസ്ത പതിപ്പാണ്. രണ്ടും അപ്‌ഡേറ്റ് ചെയ്ത് വീണ്ടും ശ്രമിക്കുക.
core-transfer-declined-other-device = നിങ്ങളുടെ മറ്റേ ഉപകരണത്തിൽ കൈമാറ്റം നിരസിച്ചു.
core-transfer-account-arrive-intact-nothing = അക്കൗണ്ട് കേടുകൂടാതെ എത്തിയില്ല, അതിനാൽ ഒന്നും സേവ് ചെയ്തില്ല. വീണ്ടും ശ്രമിക്കുക.
core-transfer-number-entered-wrong-too = സംഖ്യ പലതവണ തെറ്റായി നൽകി. വീണ്ടും തുടങ്ങുക.
core-transfer-something-went-wrong-between = ഉപകരണങ്ങൾക്കിടയിൽ എന്തോ പിഴച്ചു. വീണ്ടും ശ്രമിക്കുക.
core-transfer-both-devices-same-side = രണ്ട് ഉപകരണങ്ങളും കൈമാറ്റത്തിന്റെ ഒരേ വശത്താണ്. ഒന്ന് സൈൻ ഇൻ ചെയ്തതും മറ്റേത് പുതിയതുമാകണം.
core-transfer-the-number-was-entered-wrong-too = നിങ്ങളുടെ മറ്റേ ഉപകരണത്തിൽ സംഖ്യ പലതവണ തെറ്റായി നൽകി. വീണ്ടും തുടങ്ങുക.
core-transfer-other-device-stopped-waiting = നിങ്ങളുടെ മറ്റേ ഉപകരണം കാത്തിരിക്കുന്നത് നിർത്തി. വീണ്ടും തുടങ്ങുക.
core-transfer-cancelled-other-device = നിങ്ങളുടെ മറ്റേ ഉപകരണത്തിൽ കൈമാറ്റം റദ്ദാക്കി.
core-transfer-lost-connection-relays-check = റിലേകളുമായുള്ള കണക്ഷൻ നഷ്ടപ്പെട്ടു. കണക്ഷനും ഉപകരണത്തിന്റെ ക്ലോക്കും ശരിയാണോ എന്ന് പരിശോധിക്കുക.
core-transfer-nothing-happened-while-transfer = കുറച്ചുനേരം ഒന്നും സംഭവിച്ചില്ല, അതിനാൽ കൈമാറ്റം നിർത്തി. തയ്യാറാകുമ്പോൾ വീണ്ടും തുടങ്ങുക.
core-transfer-code-expired-start-again = കോഡിന്റെ കാലാവധി തീർന്നു. പുതിയതിനായി വീണ്ടും തുടങ്ങുക.
core-transfer-reach-relays-check-connection = റിലേകളിൽ എത്താനായില്ല. കണക്ഷൻ പരിശോധിച്ച് വീണ്ടും ശ്രമിക്കുക.
core-network-valid-server-address = അത് സാധുവായ സെർവർ വിലാസമല്ല.
core-network-enter-b32-i2p-address = ഒരു .b32.i2p വിലാസം നൽകുക.
core-network-enter-onion-address = ഒരു .onion വിലാസം നൽകുക.
core-network-addresses-supported-yet = { $kind } വിലാസങ്ങൾ ഇനിയും പിന്തുണയ്‌ക്കുന്നില്ല.
core-network-already-running = ഒരു നെറ്റ്‌വർക്ക് ഇതിനകം പ്രവർത്തിക്കുന്നു.
core-network-add-up-8-outproxies = 8 ഔട്ട്പ്രോക്സികൾ വരെ ചേർക്കാം.
core-network-enter-name-up-32 = 32 അക്ഷരങ്ങൾ വരെയുള്ള പേര് നൽകുക.
core-network-enter-b32-i2p-i2p = ഒരു .b32.i2p അല്ലെങ്കിൽ .i2p വിലാസം നൽകുക.
core-network-outproxy-already-list = ഈ ഔട്ട്പ്രോക്സി ഇതിനകം പട്ടികയിലുണ്ട്.
core-network-keep-one-outproxy-turn = ഒരു ഔട്ട്പ്രോക്സി ഓണാക്കി വെക്കുക, അല്ലെങ്കിൽ I2P മാത്രം ഓണാക്കുക.
core-network-save-applies-until-vector = ഇത് സേവ് ചെയ്യാനായില്ല. Vector പുനരാരംഭിക്കുംവരെ ബാധകം.
core-network-vector-still-connecting = Vector ഇപ്പോഴും കണക്റ്റ് ചെയ്യുന്നു.
core-network-still-connecting = { $network } ഇപ്പോഴും കണക്റ്റ് ചെയ്യുന്നു.
core-network-cant-reach-tor = 127.0.0.1:{ $port } എന്നതിൽ Tor-ൽ എത്താനാവുന്നില്ല.
core-network-i2p-name-router-address = ഈ I2P പേര് നിങ്ങളുടെ റൂട്ടറിന്റെ വിലാസ പുസ്തകത്തിൽ ഇല്ല. അതിന്റെ .b32.i2p വിലാസം ഉപയോഗിക്കുക.
core-network-i2p-address-online-right = ഈ I2P വിലാസം ഇപ്പോൾ ഓൺലൈനല്ല.
core-network-outproxy-reach-server = { $name } ഔട്ട്പ്രോക്സിക്ക് ഈ സെർവറിൽ എത്താനായില്ല.
core-network-no-outproxy-here-allows = ഇവിടെയുള്ള ഒരു ഔട്ട്പ്രോക്സിയും { $port } പോർട്ട് അനുവദിക്കുന്നില്ല.
core-network-timed-out = സമയം കഴിഞ്ഞു.
core-network-use-wss-ws-i2p = wss:// ഉപയോഗിക്കുക, .i2p അല്ലെങ്കിൽ .onion വിലാസത്തിന് ws://.
core-network-relay-url-must-include = റിലേ URL-ൽ ഒരു ഹോസ്റ്റ് ഉണ്ടായിരിക്കണം
core-network-server-only-reachable-over = ഈ സെർവറിൽ { $network } വഴി മാത്രമേ എത്താനാകൂ.
core-network-vector-reach-addresses-yet = Vector-ന് { $network } വിലാസങ്ങളിൽ ഇനിയും എത്താനാവില്ല.
core-network-i2p-only-server-off = I2P മാത്രം ഓണാണ്, അതിനാൽ ഈ സെർവർ ഓഫാണ്.
core-network-i2p-reach-bare-ip = I2P-ക്ക് വെറും IP വിലാസത്തിൽ എത്താനാവില്ല.
core-network-local-addresses-reachable-over = ലോക്കൽ വിലാസങ്ങളിൽ I2P വഴി എത്താനാവില്ല.
core-network-blocked = തടഞ്ഞു: { $detail }
core-network-inside = { $network } ഉള്ളിൽ
core-network-through-onion-address = അതിന്റെ ഒനിയൻ വിലാസം വഴി
core-network-through-i2p-address = അതിന്റെ I2P വിലാസം വഴി
core-network-through-tor = Tor വഴി
core-network-through-outproxy = { $name } ഔട്ട്പ്രോക്സി വഴി
core-network-through-an-outproxy = ഒരു ഔട്ട്പ്രോക്സി വഴി
core-network-build-include = ഈ ബിൽഡിൽ { $network } ഉൾപ്പെടുത്തിയിട്ടില്ല.
core-network-look-up-i2p-only = I2P മാത്രം മോഡിൽ ഇത് തിരയാനാവില്ല.
core-network-relay-no-onion-address = ഈ റിലേ ഒനിയൻ വിലാസം നൽകിയിട്ടില്ല.
core-network-relay-no-i2p-address = ഈ റിലേ I2P വിലാസം നൽകിയിട്ടില്ല.
core-network-relay-onion-address = ഈ റിലേ ഒരു ഒനിയൻ വിലാസം നൽകിയിട്ടുണ്ട്.
core-network-relay-i2p-address = ഈ റിലേ ഒരു I2P വിലാസം നൽകിയിട്ടുണ്ട്.
core-network-checked-serves = പരിശോധിച്ചു. ഇത് { $host } നൽകുന്നു.
core-network-address-serve-vector-use = ഈ വിലാസം { $host } നൽകുന്നില്ല. Vector ഇത് ഉപയോഗിക്കില്ല.
core-network-connect-check-address = ഈ വിലാസം പരിശോധിക്കാൻ { $network } എന്നതിലേക്ക് കണക്റ്റ് ചെയ്യുക.
core-network-server-no-onion-address = ഈ സെർവറിന് ഇതുവരെ ഒനിയൻ വിലാസം ഇല്ല.
core-network-server-no-i2p-address = ഈ സെർവറിന് ഇതുവരെ I2P വിലാസം ഇല്ല.
core-network-cancelled = റദ്ദാക്കി.
core-wallpaper-image-too-large-mb = ചിത്രം വളരെ വലുതാണ് ({ $size } MB). വാൾപേപ്പറുകൾ പരമാവധി { $max } MB.
core-wallpaper-wallpapers-must-image-files = വാൾപേപ്പറുകൾ ചിത്ര ഫയലുകളായിരിക്കണം.
core-wallpaper-svg-too-complex-use = ആ SVG വാൾപേപ്പറായി ഉപയോഗിക്കാൻ വളരെ സങ്കീർണ്ണമാണ്.
core-wallpaper-no-wallpaper-preview-publish = പ്രസിദ്ധീകരിക്കാൻ വാൾപേപ്പർ പ്രിവ്യൂ ഇല്ല. ആദ്യം ഒരു ചിത്രം തിരഞ്ഞെടുക്കുക.
core-wallpaper-upload-failed = വാൾപേപ്പർ അപ്‌ലോഡ് പരാജയപ്പെട്ടു: { $error }
core-wallpaper-send-wallpaper-check-relays = വാൾപേപ്പർ അയയ്‌ക്കാനായില്ല. നിങ്ങളും കോൺടാക്റ്റും പങ്കിടുന്ന റിലേകളിൽ എത്താനാകുന്നുണ്ടോ എന്ന് പരിശോധിച്ച് വീണ്ടും ശ്രമിക്കുക. ({ $error })
core-wallpaper-download-failed = വാൾപേപ്പർ ഡൗൺലോഡ് പരാജയപ്പെട്ടു: { $error }
core-wallpaper-remove-wallpaper-check-relays = വാൾപേപ്പർ നീക്കാനായില്ല. നിങ്ങളും കോൺടാക്റ്റും പങ്കിടുന്ന റിലേകളിൽ എത്താനാകുന്നുണ്ടോ എന്ന് പരിശോധിച്ച് വീണ്ടും ശ്രമിക്കുക. ({ $error })
core-permission-read-clipboard = ക്ലിപ്പ്ബോർഡ് വായിക്കുക
core-permission-write-clipboard = ക്ലിപ്പ്ബോർഡിൽ എഴുതുക
core-permission-autoplay-media = മീഡിയ സ്വയം പ്ലേ ചെയ്യുക
core-permission-screen-capture = സ്ക്രീൻ ക്യാപ്ചർ
core-permission-midi-devices = MIDI ഉപകരണങ്ങൾ
core-permission-keep-screen = സ്ക്രീൻ ഓണാക്കി വെക്കുക
core-permission-speaker-selection = സ്പീക്കർ തിരഞ്ഞെടുക്കൽ
core-permission-light-sensor = ലൈറ്റ് സെൻസർ
core-permission-access-microphone-voice-chat = വോയ്‌സ് ചാറ്റിനോ റെക്കോർഡിംഗിനോ നിങ്ങളുടെ മൈക്രോഫോൺ ഉപയോഗിക്കുക
core-permission-access-camera-video-calls = വീഡിയോ കോളുകൾക്കോ ഫോട്ടോകൾക്കോ നിങ്ങളുടെ ക്യാമറ ഉപയോഗിക്കുക
core-permission-access-device-location = നിങ്ങളുടെ ഉപകരണത്തിന്റെ സ്ഥാനം അറിയുക
core-permission-read-text-from-clipboard = നിങ്ങളുടെ ക്ലിപ്പ്ബോർഡിലെ ടെക്സ്റ്റ് വായിക്കുക
core-permission-copy-text-clipboard = നിങ്ങളുടെ ക്ലിപ്പ്ബോർഡിലേക്ക് ടെക്സ്റ്റ് പകർത്തുക
core-permission-enter-fullscreen-mode = പൂർണ്ണസ്ക്രീൻ മോഡിൽ പ്രവേശിക്കുക
core-permission-automatically-play-audio-video = ഓഡിയോയും വീഡിയോയും സ്വയം പ്ലേ ചെയ്യുക
core-permission-capture-screen-window = നിങ്ങളുടെ സ്ക്രീനോ വിൻഡോയോ ക്യാപ്ചർ ചെയ്യുക
core-permission-connect-midi-instruments-controllers = MIDI ഉപകരണങ്ങളിലും കൺട്രോളറുകളിലും കണക്റ്റ് ചെയ്യുക
core-permission-play-video-floating-window = ഫ്ലോട്ടിംഗ് വിൻഡോയിൽ വീഡിയോ പ്ലേ ചെയ്യുക
core-permission-prevent-screen-from-sleeping = സ്ക്രീൻ ഉറങ്ങുന്നത് തടയുക
core-permission-choose-which-speaker-use = ഓഡിയോയ്‌ക്ക് ഏത് സ്പീക്കർ വേണമെന്ന് തിരഞ്ഞെടുക്കുക
core-permission-detect-device-acceleration-movement = ഉപകരണത്തിന്റെ ത്വരണവും ചലനവും കണ്ടെത്തുക
core-permission-detect-device-rotation-orientation = ഉപകരണത്തിന്റെ ഭ്രമണവും ദിശയും കണ്ടെത്തുക
core-permission-access-compass-magnetic-field = കോമ്പസും കാന്തികക്ഷേത്ര വിവരങ്ങളും ഉപയോഗിക്കുക
core-permission-detect-ambient-light-levels = ചുറ്റുമുള്ള വെളിച്ചത്തിന്റെ അളവ് കണ്ടെത്തുക
core-permission-connect-bluetooth-devices = Bluetooth ഉപകരണങ്ങളിൽ കണക്റ്റ് ചെയ്യുക
core-permission-camera = ക്യാമറ
core-permission-location = സ്ഥാനം
core-permission-fullscreen = പൂർണ്ണസ്ക്രീൻ
core-permission-accelerometer = ആക്‌സിലറോമീറ്റർ
core-permission-gyroscope = ഗൈറോസ്കോപ്പ്
core-permission-magnetometer = മാഗ്നെറ്റോമീറ്റർ
core-permission-bluetooth = Bluetooth
core-miniapp-listing-keeps-app-id = ലിസ്റ്റിംഗ് അതിന്റെ App ID നിലനിർത്തുന്നു
core-miniapp-only-publisher-edit-listing = അതിന്റെ പ്രസാധകന് മാത്രമേ ഈ ലിസ്റ്റിംഗ് തിരുത്താനാകൂ
core-miniapp-realtime-unavailable = തത്സമയം ലഭ്യമല്ല: { $error }
core-miniapp-not-community-channel = കമ്മ്യൂണിറ്റി ചാനൽ അല്ല
core-miniapp-invalid-mini-app = അസാധുവായ Mini App: { $error }
core-miniapp-invalid-manifest-too-large = അസാധുവായ മാനിഫെസ്റ്റ്: വളരെ വലുത്
core-miniapp-invalid-manifest = അസാധുവായ മാനിഫെസ്റ്റ്: { $error }
core-search-prepare-failed = തിരയൽ ചോദ്യം ഒരുക്കാനായില്ല: { $error }
core-search-query-failed = തിരയൽ ചോദ്യം പ്രവർത്തിപ്പിക്കാനായില്ല: { $error }
core-signer-not-answering = നിങ്ങളുടെ സൈനർ പ്രതികരിക്കുന്നില്ല. അത് തുറന്നിട്ടുണ്ടെന്നും ഓൺലൈനാണെന്നും പരിശോധിക്കുക.
core-signer-undecided = നിങ്ങളുടെ സൈനറിന് സമയത്ത് മറുപടി ലഭിച്ചില്ല. അവിടെ അഭ്യർത്ഥന അനുവദിച്ച് വീണ്ടും ശ്രമിക്കുക.
core-signer-relays-unreachable = നിങ്ങളുടെ സൈനറിന്റെ ഒരു റിലേയിലും എത്താനായില്ല. കണക്ഷൻ പരിശോധിക്കുക.
core-signer-declined = നിങ്ങളുടെ സൈനർ ഇത് നിരസിച്ചു.
core-signer-dismissed = മറുപടി നൽകുന്നതിന് മുമ്പ് നിങ്ങളുടെ സൈനർ അടച്ചു.
core-signer-needs-foreground = നിങ്ങളുടെ സൈനറിന് നിങ്ങളുടെ അനുമതി വേണം. Vector തുറന്ന് വീണ്ടും ശ്രമിക്കുക.
core-signer-missing = നിങ്ങളുടെ സൈനർ ആപ്പ് ഇപ്പോൾ ഇൻസ്റ്റാൾ ചെയ്തിട്ടില്ല. വീണ്ടും ഇൻസ്റ്റാൾ ചെയ്ത് ശ്രമിക്കുക.
