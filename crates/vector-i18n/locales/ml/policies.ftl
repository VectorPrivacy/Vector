### ml: machine-drafted, awaiting review by native speakers.

policies-relaxed = അയഞ്ഞത്
    .desc = എന്തെങ്കിലും പറയുന്നതിന് മുമ്പ് ഒരു സന്ദേശത്തിൽ രണ്ട് പൊരുത്തങ്ങൾ, കുറഞ്ഞ ഉറപ്പോടെ.
policies-balanced = സന്തുലിതം
    .desc = ഈ ടെംപ്ലേറ്റിന്റെ സ്വന്തം ഉറപ്പിൽ, ഒരു പൊരുത്തം മതി.
policies-strict = കർശനം
    .desc = ഒരു പൊരുത്തം മതി, കൂടിയ ഉറപ്പോടെ.
policies-sensitivity = സംവേദനക്ഷമത
policies-sensitivity-intro = ഒരു നിയമം പ്രവർത്തിക്കാൻ എത്ര വേണം, ഫലം എത്രത്തോളം ഉറപ്പാണ് എന്ന് സംവേദനക്ഷമത നിശ്ചയിക്കുന്നു.
policies-sensitivity-relaxed = അയഞ്ഞത്: ഒരു സന്ദേശത്തിൽ രണ്ട് പൊരുത്തങ്ങൾ, കുറഞ്ഞ ഉറപ്പോടെ.
policies-sensitivity-balanced = സന്തുലിതം: ഒരു പൊരുത്തം, ടെംപ്ലേറ്റിന്റെ സ്വന്തം ഉറപ്പിൽ.
policies-sensitivity-strict = കർശനം: ഒരു പൊരുത്തം, കൂടിയ ഉറപ്പോടെ.
policies-not-ready = ഈ നയം ഇനിയും തയ്യാറായിട്ടില്ല.
policies-no-rules = പ്രിവ്യൂ ചെയ്യുന്നതിന് മുമ്പ് ഒരു നിയമമെങ്കിലും ചേർക്കുക.
policies-no-domains = നിങ്ങളുടെ ഒരു നിയമത്തിൽ ഡൊമെയ്‌നുകളില്ല.
policies-no-words = നിങ്ങളുടെ ഒരു നിയമത്തിൽ വാക്കുകളില്ല.
policies-invalid = ഈ നയം സാധുവല്ല.
policies-save-failed = നയം സേവ് ചെയ്യാനായില്ല
policies-builtin = Vector-ന്റെ സ്ഥിരസ്ഥിതികൾ
policies-builtin-running = റെയ്ഡ് തരംഗങ്ങൾ നിരീക്ഷിക്കുന്നു · പ്രവർത്തിക്കുന്നു
policies-builtin-replaced = താഴെയുള്ള നിങ്ങളുടെ സ്വന്തം പതിപ്പ് പകരമായി.
policies-inspect = നിയമങ്ങൾ കാണുക
policies-active = { $count ->
    [one] { $count } നിയമം · സജീവം
   *[other] { $count } നിയമങ്ങൾ · സജീവം
}
policies-paused = { $count ->
    [one] { $count } നിയമം · താൽക്കാലികമായി നിർത്തി
   *[other] { $count } നിയമങ്ങൾ · താൽക്കാലികമായി നിർത്തി
}
policies-not-running = പ്രവർത്തിക്കുന്നില്ല: { $reason }
policies-not-running-invalid = പ്രവർത്തിക്കുന്നില്ല: അസാധു
policies-templates = ഒരു ടെംപ്ലേറ്റിൽനിന്ന് തുടങ്ങുക
policies-catches = പിടികൂടുന്നത്: { $example }
policies-after-another = മറ്റൊരു നിയമം പ്രവർത്തിച്ചശേഷം മാത്രം
policies-no-channels = ഈ കമ്മ്യൂണിറ്റിയിൽ ചാനലുകളില്ല.
policies-loading-channels = ചാനലുകൾ ലോഡ് ചെയ്യുന്നു…
policies-words-placeholder = ഓരോ വരിയിൽ ഒരു വാക്ക്
policies-spoiler-placeholder = സ്പോയിലർ ഫിൽട്ടർ
policies-preview-failed = തയ്യാറല്ല: { $reason }
policies-preview-head = കഴിഞ്ഞ 7 ദിവസത്തിൽ ഇത് { $count ->
    [one] <b>{ $count }</b> അംഗത്തെ
   *[other] <b>{ $count }</b> അംഗങ്ങളെ
} ഫ്ലാഗ് ചെയ്യുകയും { $cited ->
    [one] <b>{ $cited }</b> സന്ദേശം
   *[other] <b>{ $cited }</b> സന്ദേശങ്ങൾ
} ഉദ്ധരിക്കുകയും ചെയ്യുമായിരുന്നു.
policies-preview-nothing = { $count ->
    [one] { $count } സന്ദേശം പരിശോധിച്ചു, ഈ നിയമം ഒന്നിലും പ്രവർത്തിച്ചില്ല. സാധാരണ നല്ല വാർത്തയാണ്, എങ്കിലും നിയമം പ്രവർത്തിക്കുമോ എന്ന് പ്രിവ്യൂവിന് പറയാനാവില്ലെന്നും അർത്ഥം. ആരെങ്കിലും ഉപയോഗിച്ചെന്ന് അറിയാവുന്ന ഒരു വാക്ക് ശ്രമിക്കുക.
   *[other] { $count } സന്ദേശങ്ങൾ പരിശോധിച്ചു, ഈ നിയമം ഒന്നിലും പ്രവർത്തിച്ചില്ല. സാധാരണ നല്ല വാർത്തയാണ്, എങ്കിലും നിയമം പ്രവർത്തിക്കുമോ എന്ന് പ്രിവ്യൂവിന് പറയാനാവില്ലെന്നും അർത്ഥം. ആരെങ്കിലും ഉപയോഗിച്ചെന്ന് അറിയാവുന്ന ഒരു വാക്ക് ശ്രമിക്കുക.
}
policies-shielded-name = { $count ->
    [one] { $name } ({ $count } സന്ദേശം)
   *[other] { $name } ({ $count } സന്ദേശങ്ങൾ)
}
policies-shielded = { $count ->
    [one] { $count } വിശ്വസ്ത അംഗവും ഈ നിയമവുമായി പൊരുത്തപ്പെട്ടു, അവരുടെ നില കൊണ്ട് മാത്രം ഒഴിവായി: { $names }. ഈ നിയമം റെയ്ഡർമാർക്കുള്ളതാണെങ്കിൽ, ഇത് സാധാരണ സംഭാഷണത്തെ പിടികൂടുന്നു.
   *[other] { $count } വിശ്വസ്ത അംഗങ്ങളും ഈ നിയമവുമായി പൊരുത്തപ്പെട്ടു, അവരുടെ നില കൊണ്ട് മാത്രം ഒഴിവായി: { $names }. ഈ നിയമം റെയ്ഡർമാർക്കുള്ളതാണെങ്കിൽ, ഇത് സാധാരണ സംഭാഷണത്തെ പിടികൂടുന്നു.
}
policies-unchecked = ഇവിടെ പരിശോധിച്ചില്ല: { $rules }
policies-suspected = { $score } · സംശയം
policies-provable = { $score } · തെളിയിക്കാവുന്നത്
policies-checking = യഥാർത്ഥ ചരിത്രം പരിശോധിക്കുന്നു…
policies-preview = യഥാർത്ഥ ചരിത്രത്തിൽ പ്രിവ്യൂ ചെയ്യുക
policies-enable = ഈ നയം പ്രവർത്തനക്ഷമമാക്കുക
policies-preview-first = പ്രവർത്തനക്ഷമമാക്കുന്നതിന് മുമ്പ് പ്രിവ്യൂ ചെയ്യുക
