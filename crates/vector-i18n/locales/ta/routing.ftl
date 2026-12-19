### ta: machine-drafted, awaiting review by native speakers.

routing-standard = நிலையானது
routing-in-use = பயன்பாட்டில்
routing-choose = Vector எப்படி இணைகிறது என்பதைத் தேர்ந்தெடுக்கவும்.
routing-missing = இந்தப் பதிப்பில் { $network } இல்லை.
routing-direct-note = ரிலேக்களுடனும் சேவையகங்களுடனும் நேரடியாக இணைகிறது.
routing-connected = இணைந்தது.
routing-bootstrapping-at = தொடங்குகிறது { $percent }%…
routing-bootstrapping = தொடங்குகிறது…
routing-failed = தொடங்க இயலவில்லை.
routing-starting = தொடங்குகிறது…
routing-connected-inside = I2P-க்குள் மட்டும் இணைந்துள்ளது.
routing-finding-router = உங்கள் ரூட்டரைத் தேடுகிறது…
routing-building-tunnels = சுரங்கங்களை உருவாக்குகிறது…
routing-not-in-use = பயன்பாட்டில் இல்லை.
routing-held-call = வலையமைப்பை மாற்ற அழைப்பை முடிக்கவும்.
routing-held-tor = Tor இணைந்து முடியும் வரை காத்திருக்கவும்.
routing-retrying-in = { $seconds } வி-இல் மீண்டும் முயலும்.
routing-retry-now = இப்போதே மீண்டும் முயல்
routing-retry = மீண்டும் முயல்
routing-choose-title = வலையமைப்பைத் தேர்ந்தெடுங்கள்
routing-tor-title = போக்குவரத்தை Tor வழியாக அனுப்பு
routing-direct-title = நேரடி இணைப்பு
routing-route-through = போக்குவரத்தை { $network } வழியாக அனுப்பு
routing-spoken-connected = { $network } இணைந்தது.
routing-spoken-failed = { $network } தொடங்க இயலவில்லை.
routing-spoken-connecting = { $network } இணைகிறது.
routing-visit-tor = torproject.org-ஐப் பார்வையிடு
routing-use = { $network }-ஐப் பயன்படுத்து

## Tor

routing-tor-external = இயங்கும் Tor-ஐப் பயன்படுத்து
routing-save = சேமி
routing-find = கண்டுபிடி
routing-port = போர்ட்
routing-found-tor-browser = போர்ட் { $port }-இல் Tor Browser கிடைத்தது.
routing-found-tor = போர்ட் { $port }-இல் Tor கிடைத்தது.
routing-no-tor = Tor கிடைக்கவில்லை. Tor Browser-ஐத் திறக்கவும் அல்லது tor-ஐத் தொடங்கவும்.
routing-bridges = பிரிட்ஜ்களைப் பயன்படுத்து
routing-multi-circuit = பல சுற்றுகள்
routing-bridges-none = பிரிட்ஜ்கள் அமைக்கப்படவில்லை.
routing-bridges-count = { $count ->
    [one] { $count } பிரிட்ஜ் அமைக்கப்பட்டுள்ளது
   *[other] { $count } பிரிட்ஜ்கள் அமைக்கப்பட்டுள்ளன
}
routing-obfs4-missing = obfs4 பிரிட்ஜ்களுக்கு obfs4proxy நிறுவப்பட்டிருக்க வேண்டும். அது கிடைக்கும் வரை சேமிப்பது தோல்வியுறும்.
routing-bridges-hint = ஒரு வரிக்கு ஒரு பிரிட்ஜ். obfs4 பரிந்துரைக்கப்படுகிறது (DPI-ஐத் தவிர்க்கும்). தனியார் பிரிட்ஜ்களுக்கு சாதாரண IP:port கைரேகையும் வேலை செய்யும்.
routing-bridges-get = பிரிட்ஜ்களை bridges.torproject.org-இல் பெறுங்கள்.
routing-apply-reconnect = பயன்படுத்தி மீண்டும் இணை
routing-circuit-new-tip = புதிய சுற்றை உருவாக்கு
routing-circuit-new = புதியது
routing-circuits = சுற்றுகள்
routing-circuit-active = செயலில் உள்ள சுற்று
routing-circuits-external = அந்த Tor சுற்றுகளை உருவாக்குகிறது. புதியது ஒவ்வொரு சேவையகத்துக்கும் புதிய சுற்றைத் தரும்.
routing-circuits-active = { $count ->
    [one] செயலில் உள்ள சுற்று
   *[other] செயலில் உள்ள சுற்றுகள்
}
routing-circuits-across = { $hosts ->
    [one] { $hosts } ஹோஸ்ட் முழுவதும். ஒவ்வொன்றின் சுற்றும் அதன் தகவலில் உள்ளது.
   *[other] { $hosts } ரிலேக்களும் சேவையகங்களும் முழுவதும். ஒவ்வொன்றின் சுற்றும் அதன் தகவலில் உள்ளது.
}
routing-circuit-building = சுற்றை உருவாக்குகிறது…
routing-circuit-failed = தோல்வி: { $error }
routing-circuit-none = செயலில் உள்ள சுற்று இல்லை.
routing-hop-guard = காவல்
routing-hop-middle = நடு
routing-hop-exit = வெளியேற்றம்
routing-hop-onion = Onion
routing-hop-rendezvous = சந்திப்பு
routing-hop-bridge = { $position } · பிரிட்ஜ்

## I2P

routing-connection = இணைப்பு
routing-test = சோதி
routing-router = ரூட்டர்
routing-signs-in-as = { $user } ஆக உள்நுழைகிறது.
routing-remove = நீக்கு
routing-sam-password = SAM கடவுச்சொல்
routing-username = பயனர்பெயர்
routing-password = கடவுச்சொல்
routing-add-sam-password = SAM கடவுச்சொல்லைச் சேர்
routing-address = முகவரி
routing-address-account = உங்கள் ரிலேக்கள்
routing-address-shared = பிற சேவையகங்கள்
routing-new-address = புதிய முகவரி
routing-renew = புதுப்பி
routing-i2p-only = I2P மட்டும்
routing-stranded = உங்கள் ரிலேக்கள் எதுவும் I2P-இல் இல்லை.
routing-open-network = திறந்த வலையமைப்பு
routing-only-note = I2P சேவையகங்களும் நீங்கள் சேர்த்த I2P முகவரிகளும் மட்டும்.
routing-outproxies = அவுட்ப்ராக்ஸிகள்
routing-reset = மீட்டமை
routing-move-up = மேலே நகர்த்து
routing-move-down = கீழே நகர்த்து
routing-stale = கடைசியாக அறிந்தது. I2P இணைக்கப்படவில்லை.
routing-on = இயக்கம்
routing-off = அணைப்பு
routing-name = பெயர்
routing-add-outproxy = அவுட்ப்ராக்ஸியைச் சேர்
routing-outproxies-max = அதிகபட்சம் { $count } அவுட்ப்ராக்ஸிகள் வரை சேர்க்கலாம்.
routing-foot = SAM இயக்கப்பட்ட i2pd அல்லது Java I2P உடன் செயல்படும்.
routing-health-untried = முயலவில்லை
routing-health-resting = { $minutes } நி ஓய்வு
routing-health-failing = தோல்வியுறுகிறது
routing-health-ok = சரி
routing-health-ok-except = சரி, போர்ட் { $ports } தவிர
routing-health-refuses = போர்ட் { $ports }-ஐ மறுக்கிறது
routing-health-unreached = இன்னும் அடையவில்லை

## The line over the chat list while the network holds traffic back.

routing-notice-router-unreachable = I2P ரூட்டர் பதிலளிக்கவில்லை.
routing-notice-sam-refused = அந்தப் போர்ட் I2P ரூட்டர் அல்ல.
routing-notice-sam-too-old = I2P ரூட்டர் Vector-க்குப் பழையது.
routing-notice-sam-auth-required = I2P ரூட்டர் கடவுச்சொல் கேட்கிறது.
routing-notice-sam-auth-failed = I2P ரூட்டர் கடவுச்சொல்லை மறுத்தது.
routing-notice-session-failed = I2P ரூட்டரால் அமர்வைத் திறக்க முடியவில்லை.
routing-notice-session-lost = I2P-உடன் மீண்டும் இணைகிறது.
routing-notice-tor-failed = Tor இணைய இயலவில்லை.
routing-notice-not-starting = { $network } தொடங்கவில்லை.
routing-notice-unnamed-not-starting = வலையமைப்பு தொடங்கவில்லை.
routing-notice-stranded = I2P மட்டும் இயக்கத்தில் உள்ளது, ஆனால் உங்கள் ரிலேக்கள் எதுவும் I2P-இல் இல்லை.
routing-notice-no-outproxy = இப்போது எந்த அவுட்ப்ராக்ஸியும் அணுகக்கூடியதாக இல்லை.

## Routing's popups, toasts and notes

routing-new-address-toast = புதிய I2P முகவரி பயன்பாட்டில் உள்ளது.
routing-port-auto = தானியங்கு
routing-i2p-only-ask = I2P மட்டும் என்பதை இயக்கவா?
routing-i2p-only-ask-text = உங்கள் ரிலேக்கள் எதுவும் I2P-இல் இல்லை. இருந்தாலும் I2P மட்டும் என்பதை இயக்கவா?
routing-i2p-only-ask-confirm = இயக்கு
routing-outproxy-remove-ask = { $name }-ஐ நீக்கவா?
routing-outproxy-remove-text = Vector இந்த அவுட்ப்ராக்ஸியைப் பயன்படுத்துவதை நிறுத்தும்.
routing-outproxies-reset-ask = உள்ளமைந்த அவுட்ப்ராக்ஸிகளைப் பயன்படுத்தவா?
routing-outproxies-reset-own = உங்கள் சொந்த அவுட்ப்ராக்ஸிகள் நீக்கப்படும்.
routing-outproxies-reset-order = உள்ளமைந்த வரிசை திரும்பும்.
routing-address-copied = முகவரி நகலெடுக்கப்பட்டது
routing-no-router = போர்ட் { $port }-இல் எந்த I2P ரூட்டரும் பதிலளிக்கவில்லை.
routing-switch-i2p-ask = I2P-க்கு மாறவா?
routing-switch-i2p-text = { $reason } இருந்தாலும் மாறவா?
routing-switch = மாறு
routing-keep-realtime-ask = உங்கள் மினி ஆப் அமர்வை வைத்திருக்கவா?
routing-keep-realtime-text = இது { $network }-க்கு வெளியே நேரடியாக இணைகிறது.
routing-keep-realtime-end = எல்லாவற்றையும் { $network }-இலேயே வைத்திருக்க இதை முடிக்கவும்.
routing-keep = வைத்திரு
routing-end = முடி
routing-bridges-add-apply = பிரிட்ஜ் வரிகளைச் சேர்த்து, பின் பயன்படுத்து என்பதை அழுத்தவும்.
routing-bridges-add-save = பிரிட்ஜ் வரிகளைச் சேர்த்து, பின் சேமி என்பதை அழுத்தவும்.
routing-bridges-enabling = பிரிட்ஜ்களை இயக்குகிறது, மீண்டும் இணைகிறது…
routing-bridges-disabling = பிரிட்ஜ்களை முடக்குகிறது, மீண்டும் இணைகிறது…
routing-bridges-applying = பயன்படுத்தி மீண்டும் இணைகிறது…
routing-bridges-saving = சேமிக்கிறது…
routing-bridges-enabled = பிரிட்ஜ்கள் இயக்கப்பட்டன. Tor மீண்டும் இணைந்தது.
routing-bridges-disabled = பிரிட்ஜ்கள் முடக்கப்பட்டன. Tor நேரடியாக மீண்டும் இணைந்தது.
routing-bridges-on = பிரிட்ஜ்கள் இயக்கத்தில். Tor அவற்றின் வழியாக இணையும்.
routing-bridges-off = பிரிட்ஜ்கள் அணைப்பில். Tor நேரடியாக இணையும்.
routing-bridges-saved = பிரிட்ஜ்கள் சேமிக்கப்பட்டன. Tor அவற்றைப் பயன்படுத்தும்.
routing-bridges-applied = பிரிட்ஜ்கள் பயன்படுத்தப்பட்டன. Tor மீண்டும் இணைந்தது.
routing-port-range = 1 முதல் 65535 வரையிலான போர்ட்டை உள்ளிடவும்.

## Why a network change was refused

routing-pref-not-loaded = வலையமைப்பு விருப்பம் ஏற்றப்படவில்லை.
routing-change-before-login = உள்நுழைவதற்கு முன் மட்டுமே இங்கே வலையமைப்பை மாற்ற முடியும்.
routing-finish-signer = முதலில் கையொப்பமிடுபவர் இணைப்பை முடிக்கவும் அல்லது ரத்து செய்யவும்.
routing-end-call = வலையமைப்பை மாற்ற அழைப்பை முடிக்கவும்.
routing-save-failed = வலையமைப்புத் தேர்வைச் சேமிக்க முடியவில்லை. Vector மறுதொடக்கம் ஆகும் வரை இது பொருந்தும்.
routing-alias-needs-network = இந்த முகவரியைச் சரிபார்க்க Tor அல்லது I2P-ஐப் பயன்படுத்தவும்.
routing-alias-own-relays = Vector இவற்றை உங்கள் சொந்த ரிலேக்களுக்கு மட்டுமே தேடும்.
routing-tor-before-login = உள்நுழைவதற்கு முன் மட்டுமே இங்கே Tor-க்கு மாற முடியும்.
routing-circuit-timeout = சுற்றை உருவாக்க/படிக்க நேரம் முடிந்தது (20வி)
