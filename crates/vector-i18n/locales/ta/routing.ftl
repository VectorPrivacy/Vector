### ta: machine-drafted, awaiting review by native speakers.

routing-standard = வழக்கமானது
routing-in-use = பயன்பாட்டில்
routing-choose = Vector எப்படி இணைய வேண்டும் என்று தேர்ந்தெடுங்கள்.
routing-missing = இந்தப் பதிப்பில் { $network } இல்லை.
routing-direct-note = ரிலேக்களுடனும் சர்வர்களுடனும் நேரடியாக இணையும்.
routing-connected = இணைந்தது.
routing-bootstrapping-at = தொடங்குகிறது: { $percent }%…
routing-bootstrapping = தொடங்குகிறது…
routing-failed = தொடங்க முடியவில்லை.
routing-starting = தொடங்குகிறது…
routing-connected-inside = I2P-க்குள் மட்டும் இணைந்துள்ளது.
routing-finding-router = உங்கள் ரவுட்டரைத் தேடுகிறது…
routing-building-tunnels = டனல்களை உருவாக்குகிறது…
routing-not-in-use = பயன்பாட்டில் இல்லை.
routing-held-call = நெட்வொர்க்கை மாற்ற, அழைப்பை முடியுங்கள்.
routing-held-tor = Tor இணைந்து முடியும் வரை காத்திருங்கள்.
routing-retrying-in = { $seconds } விநாடியில் மீண்டும் முயலும்.
routing-retry-now = இப்போதே மீண்டும் முயல்
routing-retry = மீண்டும் முயல்
routing-choose-title = நெட்வொர்க்கைத் தேர்ந்தெடுங்கள்
routing-tor-title = எல்லா இணைப்புகளையும் Tor வழியாக அனுப்பு
routing-direct-title = நேரடி இணைப்பு
routing-route-through = எல்லா இணைப்புகளையும் { $network } வழியாக அனுப்பு
routing-spoken-connected = { $network } இணைந்தது.
routing-spoken-failed = { $network }-ஐத் தொடங்க முடியவில்லை.
routing-spoken-connecting = { $network } இணைகிறது.
routing-visit-tor = torproject.org-க்குப் போ
routing-use = { $network }-ஐப் பயன்படுத்து

## Tor

routing-tor-external = இயங்கிக்கொண்டிருக்கும் Tor-ஐப் பயன்படுத்து
routing-save = சேமி
routing-find = தேடு
routing-port = போர்ட்
routing-found-tor-browser = போர்ட் { $port }-இல் Tor Browser கிடைத்தது.
routing-found-tor = போர்ட் { $port }-இல் Tor கிடைத்தது.
routing-no-tor = Tor கிடைக்கவில்லை. Tor Browser-ஐத் திறங்கள் அல்லது tor-ஐத் தொடங்குங்கள்.
routing-bridges = பிரிட்ஜ்களைப் பயன்படுத்து
routing-multi-circuit = பல சர்க்யூட்கள்
routing-bridges-none = பிரிட்ஜ்கள் எதுவும் சேர்க்கவில்லை.
routing-bridges-count = { $count ->
    [one] { $count } பிரிட்ஜ் சேர்க்கப்பட்டுள்ளது
   *[other] { $count } பிரிட்ஜ்கள் சேர்க்கப்பட்டுள்ளன
}
routing-obfs4-missing = obfs4 பிரிட்ஜ்களுக்கு obfs4proxy நிறுவியிருக்க வேண்டும். அது இருந்தால்தான் சேமிக்க முடியும்.
routing-bridges-hint = ஒரு வரிக்கு ஒரு பிரிட்ஜ். obfs4 நல்லது (DPI-ஐத் தாண்டும்). தனிப்பட்ட பிரிட்ஜ்களுக்குச் சாதாரண IP:port fingerprint வடிவமும் வேலை செய்யும்.
routing-bridges-get = பிரிட்ஜ்கள் bridges.torproject.org தளத்தில் கிடைக்கும்.
routing-apply-reconnect = பயன்படுத்தி மீண்டும் இணை
routing-circuit-new-tip = புதிய சர்க்யூட்டை உருவாக்கு
routing-circuit-new = புதியது
routing-circuits = சர்க்யூட்கள்
routing-circuit-active = இப்போதைய சர்க்யூட்
routing-circuits-external = சர்க்யூட்களை அந்த Tor-தான் உருவாக்குகிறது. “புதியது” என்பது ஒவ்வொரு சர்வருக்கும் புதிய சர்க்யூட்டைத் தரும்.
routing-circuits-active = { $count ->
    [one] செயலில் உள்ள சர்க்யூட்
   *[other] செயலில் உள்ள சர்க்யூட்கள்
}
routing-circuits-across = { $hosts ->
    [one] { $hosts } சர்வருக்கு. ஒவ்வொன்றின் சர்க்யூட்டும் அதன் தகவலில் இருக்கும்.
   *[other] { $hosts } ரிலேக்களுக்கும் சர்வர்களுக்கும். ஒவ்வொன்றின் சர்க்யூட்டும் அதன் தகவலில் இருக்கும்.
}
routing-circuit-building = சர்க்யூட்டை உருவாக்குகிறது…
routing-circuit-failed = முடியவில்லை: { $error }
routing-circuit-none = செயலில் உள்ள சர்க்யூட் இல்லை.
routing-hop-guard = கார்டு
routing-hop-middle = நடு
routing-hop-exit = எக்ஸிட்
routing-hop-onion = Onion
routing-hop-rendezvous = சந்திப்புப் புள்ளி
routing-hop-bridge = { $position } · பிரிட்ஜ்

## I2P

routing-connection = இணைப்பு
routing-test = சோதி
routing-router = ரவுட்டர்
routing-signs-in-as = { $user } என்ற பெயரில் உள்நுழைகிறது.
routing-remove = நீக்கு
routing-sam-password = SAM கடவுச்சொல்
routing-username = பயனர்பெயர்
routing-password = கடவுச்சொல்
routing-add-sam-password = SAM கடவுச்சொல்லைச் சேர்
routing-address = முகவரி
routing-address-account = உங்கள் ரிலேக்கள்
routing-address-shared = மற்ற சர்வர்கள்
routing-new-address = புதிய முகவரி
routing-renew = புதுப்பி
routing-i2p-only = I2P மட்டும்
routing-stranded = உங்கள் ரிலேக்களில் எதுவும் I2P-இல் இல்லை.
routing-open-network = திறந்த நெட்வொர்க்
routing-only-note = I2P சர்வர்களும் நீங்கள் சேர்த்த I2P முகவரிகளும் மட்டும்.
routing-outproxies = அவுட்ப்ராக்ஸிகள்
routing-reset = பழையபடி மாற்று
routing-move-up = மேலே நகர்த்து
routing-move-down = கீழே நகர்த்து
routing-stale = கடைசியாகத் தெரிந்தது. I2P இணையவில்லை.
routing-on = ஆன்
routing-off = ஆஃப்
routing-name = பெயர்
routing-add-outproxy = அவுட்ப்ராக்ஸியைச் சேர்
routing-outproxies-max = { $count } அவுட்ப்ராக்ஸிகள் வரை சேர்க்கலாம்.
routing-foot = SAM ஆனில் உள்ள i2pd அல்லது Java I2P உடன் வேலை செய்யும்.
routing-health-untried = இன்னும் முயலவில்லை
routing-health-resting = { $minutes } நிமிட இடைவேளை
routing-health-failing = வேலை செய்யவில்லை
routing-health-ok = சரி
routing-health-ok-except = சரி, போர்ட் { $ports } தவிர
routing-health-refuses = போர்ட் { $ports }-ஐ ஏற்கவில்லை
routing-health-unreached = இன்னும் அணுகவில்லை

## The line over the chat list while the network holds traffic back.

routing-notice-router-unreachable = I2P ரவுட்டர் பதிலளிக்கவில்லை.
routing-notice-sam-refused = அந்தப் போர்ட்டில் இருப்பது I2P ரவுட்டர் இல்லை.
routing-notice-sam-too-old = இந்த I2P ரவுட்டர் மிகப் பழையது, Vector-இல் வேலை செய்யாது.
routing-notice-sam-auth-required = I2P ரவுட்டர் கடவுச்சொல் கேட்கிறது.
routing-notice-sam-auth-failed = I2P ரவுட்டர் கடவுச்சொல்லை ஏற்கவில்லை.
routing-notice-session-failed = I2P ரவுட்டரால் செஷனைத் திறக்க முடியவில்லை.
routing-notice-session-lost = I2P-உடன் மீண்டும் இணைகிறது.
routing-notice-tor-failed = Tor-ஆல் இணைய முடியவில்லை.
routing-notice-not-starting = { $network } தொடங்கவில்லை.
routing-notice-unnamed-not-starting = நெட்வொர்க் தொடங்கவில்லை.
routing-notice-stranded = “I2P மட்டும்” ஆனில் உள்ளது, ஆனால் உங்கள் ரிலேக்களில் எதுவும் I2P-இல் இல்லை.
routing-notice-no-outproxy = இப்போது எந்த அவுட்ப்ராக்ஸியையும் அணுக முடியவில்லை.

## Routing's popups, toasts and notes

routing-new-address-toast = புதிய I2P முகவரி பயன்பாட்டில் உள்ளது.
routing-port-auto = தானாக
routing-i2p-only-ask = “I2P மட்டும்” என்பதை ஆன் செய்யவா?
routing-i2p-only-ask-text = உங்கள் ரிலேக்களில் எதுவும் I2P-இல் இல்லை. இருந்தாலும் “I2P மட்டும்” என்பதை ஆன் செய்யவா?
routing-i2p-only-ask-confirm = ஆன் செய்
routing-outproxy-remove-ask = { $name } என்பதை நீக்கவா?
routing-outproxy-remove-text = Vector இனி இந்த அவுட்ப்ராக்ஸியைப் பயன்படுத்தாது.
routing-outproxies-reset-ask = Vector-இலேயே உள்ள அவுட்ப்ராக்ஸிகளைப் பயன்படுத்தவா?
routing-outproxies-reset-own = நீங்கள் சேர்த்த அவுட்ப்ராக்ஸிகள் நீக்கப்படும்.
routing-outproxies-reset-order = பழைய வரிசை திரும்ப வரும்.
routing-address-copied = முகவரி நகலெடுக்கப்பட்டது
routing-no-router = போர்ட் { $port }-இல் எந்த I2P ரவுட்டரும் பதிலளிக்கவில்லை.
routing-switch-i2p-ask = I2P-க்கு மாறவா?
routing-switch-i2p-text = { $reason } இருந்தாலும் மாறவா?
routing-switch = மாறு
routing-keep-realtime-ask = மினி ஆப்பை அப்படியே இயங்க விடவா?
routing-keep-realtime-text = இது { $network } வழியாக இல்லாமல் நேரடியாக இணைகிறது.
routing-keep-realtime-end = எல்லாமே { $network } வழியாகப் போக வேண்டுமென்றால் இதை முடியுங்கள்.
routing-keep = இருக்கட்டும்
routing-end = முடி
routing-bridges-add-apply = பிரிட்ஜ் வரிகளைச் சேர்த்துவிட்டு “பயன்படுத்து” என்பதை அழுத்துங்கள்.
routing-bridges-add-save = பிரிட்ஜ் வரிகளைச் சேர்த்துவிட்டு “சேமி” என்பதை அழுத்துங்கள்.
routing-bridges-enabling = பிரிட்ஜ்களை ஆன் செய்து மீண்டும் இணைகிறது…
routing-bridges-disabling = பிரிட்ஜ்களை ஆஃப் செய்து மீண்டும் இணைகிறது…
routing-bridges-applying = மாற்றங்களுடன் மீண்டும் இணைகிறது…
routing-bridges-saving = சேமிக்கிறது…
routing-bridges-enabled = பிரிட்ஜ்கள் ஆனில் உள்ளன. Tor மீண்டும் இணைந்தது.
routing-bridges-disabled = பிரிட்ஜ்கள் ஆஃபில் உள்ளன. Tor நேரடியாக மீண்டும் இணைந்தது.
routing-bridges-on = பிரிட்ஜ்கள் ஆனில் உள்ளன. Tor அவற்றின் வழியாக இணையும்.
routing-bridges-off = பிரிட்ஜ்கள் ஆஃபில் உள்ளன. Tor நேரடியாக இணையும்.
routing-bridges-saved = பிரிட்ஜ்கள் சேமிக்கப்பட்டன. Tor அவற்றைப் பயன்படுத்தும்.
routing-bridges-applied = பிரிட்ஜ்கள் பயன்பாட்டுக்கு வந்தன. Tor மீண்டும் இணைந்தது.
routing-port-range = 1 முதல் 65535 வரை ஒரு போர்ட்டை டைப் செய்யுங்கள்.

## Why a network change was refused

routing-pref-not-loaded = நெட்வொர்க் அமைப்பு இன்னும் ஏறவில்லை.
routing-change-before-login = உள்நுழைவதற்கு முன் மட்டுமே இங்கே நெட்வொர்க்கை மாற்ற முடியும்.
routing-finish-signer = முதலில் சைனர் இணைப்பை முடியுங்கள் அல்லது ரத்து செய்யுங்கள்.
routing-end-call = நெட்வொர்க்கை மாற்ற, அழைப்பை முடியுங்கள்.
routing-save-failed = நீங்கள் தேர்ந்தெடுத்த நெட்வொர்க்கைச் சேமிக்க முடியவில்லை. Vector-ஐ மீண்டும் தொடங்கும் வரை மட்டுமே இது இருக்கும்.
routing-alias-needs-network = இந்த முகவரியைச் சரிபார்க்க Tor அல்லது I2P பயன்படுத்துங்கள்.
routing-alias-own-relays = உங்கள் சொந்த ரிலேக்களுக்கு மட்டுமே Vector இவற்றைத் தேடும்.
routing-tor-before-login = உள்நுழைவதற்கு முன் மட்டுமே இங்கே Tor-ஐ மாற்ற முடியும்.
routing-circuit-timeout = சர்க்யூட்டை உருவாக்க அல்லது படிக்க அதிக நேரம் ஆகிவிட்டது (20 விநாடி)
