### ml: machine-drafted, awaiting review by native speakers.

moderation-title = മോഡറേഷൻ
moderation-unnamed = കമ്മ്യൂണിറ്റി
moderation-epoch = കാലഘട്ടം { $epoch }
moderation-close = അടയ്‌ക്കുക
moderation-tab-members = അംഗങ്ങൾ
moderation-tab-policies = നയങ്ങൾ
moderation-search = അംഗങ്ങളെ തിരയുക...
moderation-ago-unknown = അജ്ഞാതം
moderation-ago-seconds = { $count } സെ
moderation-ago-minutes = { $count } മി
moderation-ago-hours = { $count } മ
moderation-ago-days = { $count } ദി
moderation-ago-years = { NUMBER($count, minimumFractionDigits: 1, maximumFractionDigits: 1) } വ
moderation-raid = { $count ->
    [one] റെയ്ഡ്: { $count } അക്കൗണ്ട് ഫ്ലാഗ് ചെയ്തു.
   *[other] റെയ്ഡ്: { $count } അക്കൗണ്ടുകൾ ഫ്ലാഗ് ചെയ്തു.
}
moderation-raid-cohort = { $count } പേർ “{ $sample }” പോസ്റ്റ് ചെയ്തു.
moderation-raid-burst = { $count } പേർ പരസ്പരം { $span } ഇടവേളയ്‌ക്കുള്ളിൽ ചേർന്നു.
moderation-raid-unticked = അവർ ടിക്ക് ചെയ്യാതെ തുടങ്ങും, അതിനാൽ അവരെയാണ് നീക്കുന്നത്.
moderation-publishing = പ്രസിദ്ധീകരിക്കുന്നു. പൂർത്തിയാകുംവരെ ഇത് തുറന്നുവെക്കുക.
moderation-stat-members = അംഗങ്ങൾ
moderation-stat-trusted = വിശ്വസ്തർ
moderation-stat-staff = സ്റ്റാഫ്
moderation-stat-flagged = ഫ്ലാഗ് ചെയ്തവർ
moderation-filter-all = എല്ലാവരും
moderation-filter-removing = നീക്കുന്നവർ
moderation-filter-staying = തുടരുന്നവർ
moderation-kept-note = സ്ഥിരസ്ഥിതിയായി എല്ലാവരെയും നിലനിർത്തും. അടുത്ത കീ മാറ്റത്തിൽ വിച്ഛേദിക്കാൻ ഒരാളുടെ ടിക്ക് നീക്കുക.
moderation-no-match = പൊരുത്തപ്പെടുന്ന അംഗങ്ങളില്ല.
moderation-protected = സംരക്ഷിതം
moderation-badge-owner = ഉടമ
moderation-badge-you = നിങ്ങൾ
moderation-badge-staff = സ്റ്റാഫ്
moderation-badge-regular = സ്ഥിരം
moderation-badge-check = പരിശോധിക്കുക
moderation-meta-here = ഇവിടെ <b>{ $age }</b>
moderation-meta-age-unknown = പ്രായം അറിയില്ല
moderation-meta-messages = { $count ->
    [one] <b>{ $count }</b> സന്ദേശം
   *[other] <b>{ $count }</b> സന്ദേശങ്ങൾ
}
moderation-meta-distinct = <b>{ $count }</b> വ്യത്യസ്തം
moderation-meta-via = { $label } വഴി
moderation-staying = <b>{ $count }</b> തുടരുന്നു
moderation-removing = <b>{ $count }</b> നീക്കുന്നു
moderation-banlist = ബാൻ പട്ടിക { $count }/{ $max }
moderation-revoke = { $count ->
    [one] { $count } ക്ഷണം റദ്ദാക്കുക
   *[other] { $count } ക്ഷണങ്ങൾ റദ്ദാക്കുക
}
moderation-no-invites = ക്ഷണ ലിങ്കുകളില്ല
moderation-remove-rotate = { $count } പേരെ നീക്കി കീ മാറ്റുക
moderation-rotate = കീകൾ മാറ്റുക
moderation-ban-rotate-count = { $count } പേരെ ബാൻ ചെയ്ത് കീ മാറ്റുക
moderation-ban-rotate = ബാൻ ചെയ്ത് കീ മാറ്റുക
moderation-banlist-full = { $room ->
    [one] ബാൻ പട്ടികയിൽ { $max } സ്ഥാനങ്ങളുണ്ട്; { $room } സ്ഥാനം മാത്രമേ ഒഴിവുള്ളൂ. പകരം കീ മാറ്റുക: അതിന് പരിധിയില്ല.
   *[other] ബാൻ പട്ടികയിൽ { $max } സ്ഥാനങ്ങളുണ്ട്; { $room } സ്ഥാനങ്ങൾ മാത്രമേ ഒഴിവുള്ളൂ. പകരം കീ മാറ്റുക: അതിന് പരിധിയില്ല.
}
moderation-revoke-title = എല്ലാ ക്ഷണ ലിങ്കുകളും റദ്ദാക്കുക
moderation-revoke-text = { $count ->
    [one] പൊതു ക്ഷണ ലിങ്ക് പിൻവലിക്കണോ? അത് കൈവശമുള്ളവർക്ക് ഇനി ചേരാനാവില്ല. നിലവിലെ അംഗങ്ങളെ ബാധിക്കില്ല.
   *[other] എല്ലാ { $count } പൊതു ക്ഷണ ലിങ്കുകളും പിൻവലിക്കണോ? അവ കൈവശമുള്ളവർക്ക് ഇനി ചേരാനാവില്ല. നിലവിലെ അംഗങ്ങളെ ബാധിക്കില്ല.
}
moderation-remove-title = അംഗങ്ങളെ നീക്കി കീ മാറ്റുക
moderation-remove-text = { $count ->
    [one] { $count } അംഗത്തെ കമ്മ്യൂണിറ്റിയിൽനിന്ന് നീക്കി, ബാക്കിയുള്ള { $kept } പേർക്ക് മാത്രം പിന്തുടരാനാകുന്ന പുതിയ കാലഘട്ടം സൃഷ്ടിക്കും. അവരെ എല്ലാവരുടെയും അംഗ പട്ടികയിൽനിന്ന് ഒഴിവാക്കും, ആക്‌സസ് നഷ്ടമാകും, പക്ഷേ ബാൻ ചെയ്യില്ല.
   *[other] { $count } അംഗങ്ങളെ കമ്മ്യൂണിറ്റിയിൽനിന്ന് നീക്കി, ബാക്കിയുള്ള { $kept } പേർക്ക് മാത്രം പിന്തുടരാനാകുന്ന പുതിയ കാലഘട്ടം സൃഷ്ടിക്കും. അവരെ എല്ലാവരുടെയും അംഗ പട്ടികയിൽനിന്ന് ഒഴിവാക്കും, ആക്‌സസ് നഷ്ടമാകും, പക്ഷേ ബാൻ ചെയ്യില്ല.
}
moderation-remove-slow = ഇത് ഓരോ അംഗത്തിനും ഒരു നീക്കം വീതം പ്രസിദ്ധീകരിക്കുന്നു, അതിനാൽ { $count } പേർക്ക് കുറച്ച് സമയമെടുക്കും.
moderation-rotate-title = കീകൾ മാറ്റുക
moderation-rotate-text = ഇപ്പോൾ കമ്മ്യൂണിറ്റിയിലുള്ള എല്ലാവർക്കുമായി പുതിയ കാലഘട്ടം സൃഷ്ടിക്കുക. ക്ഷണ ലിങ്ക് ചോർന്നെങ്കിലും അംഗങ്ങളെല്ലാം യഥാർത്ഥമാണെങ്കിൽ ഇത് ഉപയോഗിക്കുക.
moderation-links-live = { $count ->
    [one] 1 ക്ഷണ ലിങ്ക് ഇപ്പോഴും സജീവമാണ്. അത് കൈവശമുള്ളവർക്ക് ഇതിന് തൊട്ടുപിന്നാലെ വീണ്ടും ചേരാം. ആദ്യം അത് റദ്ദാക്കുക.
   *[other] { $count } ക്ഷണ ലിങ്കുകൾ ഇപ്പോഴും സജീവമാണ്. അവ കൈവശമുള്ളവർക്ക് ഇതിന് തൊട്ടുപിന്നാലെ വീണ്ടും ചേരാം. ആദ്യം അവ റദ്ദാക്കുക.
}
moderation-ban-title = ബാൻ ചെയ്ത് കീ മാറ്റുക
moderation-ban-text = { $count ->
    [one] { $count } അംഗത്തെ ബാൻ ചെയ്ത്, അവരെ ഒഴിവാക്കി കീകൾ മാറ്റുക. അവരെ ബാൻ പട്ടികയിൽ ചേർക്കും, എല്ലാ റോളും എടുത്തുകളയും, ബാൻ നീക്കുംവരെ വീണ്ടും ചേരാനാവില്ല.
   *[other] { $count } അംഗങ്ങളെ ബാൻ ചെയ്ത്, അവരെ ഒഴിവാക്കി കീകൾ മാറ്റുക. അവരെ ബാൻ പട്ടികയിൽ ചേർക്കും, എല്ലാ റോളും എടുത്തുകളയും, ബാൻ നീക്കുംവരെ വീണ്ടും ചേരാനാവില്ല.
}
moderation-revoking = ക്ഷണ ലിങ്കുകൾ റദ്ദാക്കുന്നു…
moderation-revoked = { $count ->
    [one] { $count } ക്ഷണ ലിങ്ക് റദ്ദാക്കി
   *[other] { $count } ക്ഷണ ലിങ്കുകൾ റദ്ദാക്കി
}
moderation-revoked-some = റദ്ദാക്കിയവ: { $count }, പരാജയപ്പെട്ടവ: { $failed }
moderation-revoke-failed = റദ്ദാക്കാനായില്ല
moderation-banning = { $count } പേരെ ബാൻ ചെയ്യുന്നു…
moderation-removing-progress = നീക്കുന്നു { $done }/{ $total }
moderation-removing-percent = { $percent }% — പൂർത്തിയാകുംവരെ ഇത് തുറന്നുവെക്കുക.
moderation-rotating = കീകൾ മാറ്റുന്നു…
moderation-banned = { $count } പേരെ ബാൻ ചെയ്ത് കീ മാറ്റി.
moderation-removed = { $count } പേരെ നീക്കി കീ മാറ്റി.
moderation-removed-refused = { $count } പേരെ നീക്കി കീ മാറ്റി. നിരസിച്ചവ: { $refused }.
moderation-rotated = കീകൾ മാറ്റി.
moderation-ban-failed = ബാൻ ചെയ്യാനായില്ല
moderation-ban-unrotated = ബാൻ ചെയ്തു, പക്ഷേ കീകൾ മാറിയില്ല
moderation-ban-unrotated-text = { $count ->
    [one] { $count } അക്കൗണ്ട് ബാൻ ചെയ്തു, പോസ്റ്റ് ചെയ്യാനാവില്ല. എന്നാൽ നിലവിലെ കീ അതിന്റെ പക്കലുണ്ട്, കീ മാറുംവരെ വായിക്കാനാകും. പൂർത്തിയാക്കാൻ "കീകൾ മാറ്റുക" ഉപയോഗിക്കുക.
   *[other] { $count } അക്കൗണ്ടുകൾ ബാൻ ചെയ്തു, പോസ്റ്റ് ചെയ്യാനാവില്ല. എന്നാൽ നിലവിലെ കീ അവയുടെ പക്കലുണ്ട്, കീ മാറുംവരെ വായിക്കാനാകും. പൂർത്തിയാക്കാൻ "കീകൾ മാറ്റുക" ഉപയോഗിക്കുക.
}
moderation-remove-failed = നീക്കം ചെയ്യൽ പൂർത്തിയാക്കാനായില്ല
moderation-no-data = മോഡറേഷൻ ഡാറ്റ ഇല്ല.
