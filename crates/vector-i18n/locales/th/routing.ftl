### th: machine-drafted, awaiting review by native speakers.
### Settings > Privacy > Routing: a pill per network, the card of the one on view, then that
### network's own settings. Tor and I2P are names and stay as they are.

routing-standard = มาตรฐาน
routing-in-use = กำลังใช้
routing-choose = เลือกวิธีที่ Vector เชื่อมต่อ
# $network is the network's name, like Tor or I2P.
routing-missing = บิลด์นี้ไม่มี { $network }
routing-direct-note = เชื่อมต่อตรงกับรีเลย์และเซิร์ฟเวอร์
routing-connected = เชื่อมต่อแล้ว
# $percent is a whole number from 0 to 100.
routing-bootstrapping-at = กำลังเริ่มต้น { $percent }%…
routing-bootstrapping = กำลังเริ่มต้น…
routing-failed = เริ่มไม่สำเร็จ
routing-starting = กำลังเริ่ม…
routing-connected-inside = เชื่อมต่อภายใน I2P เท่านั้น
routing-finding-router = กำลังค้นหาเราเตอร์ของคุณ…
routing-building-tunnels = กำลังสร้างอุโมงค์…
routing-not-in-use = ไม่ได้ใช้
routing-held-call = วางสายเพื่อเปลี่ยนเครือข่าย
routing-held-tor = รอให้ Tor เชื่อมต่อให้เสร็จ
# $seconds is a whole number of seconds.
routing-retrying-in = จะลองใหม่ใน { $seconds } วินาที
routing-retry-now = ลองใหม่ตอนนี้
routing-retry = ลองใหม่
routing-choose-title = เลือกเครือข่าย
routing-tor-title = ส่งทราฟฟิกผ่าน Tor
routing-direct-title = การเชื่อมต่อโดยตรง
# $network is the network's name, like I2P.
routing-route-through = ส่งทราฟฟิกผ่าน { $network }
# Read out by screen readers. $network is the network's name, like Tor or I2P, or the word for Standard.
routing-spoken-connected = { $network } เชื่อมต่อแล้ว
# Read out by screen readers. $network is the network's name, like Tor or I2P, or the word for Standard.
routing-spoken-failed = { $network } เริ่มไม่สำเร็จ
# Read out by screen readers. $network is the network's name, like Tor or I2P, or the word for Standard.
routing-spoken-connecting = { $network } กำลังเชื่อมต่อ
routing-visit-tor = ไปที่ torproject.org
# $network is the network's name, like Tor or I2P, or the word for Standard.
routing-use = ใช้ { $network }

## Tor

routing-tor-external = ใช้ Tor ที่กำลังทำงาน
routing-save = บันทึก
routing-find = ค้นหา
routing-port = พอร์ต
# $port is a port number.
routing-found-tor-browser = พบ Tor Browser บนพอร์ต { $port }
# $port is a port number.
routing-found-tor = พบ Tor บนพอร์ต { $port }
routing-no-tor = ไม่พบ Tor เปิด Tor Browser หรือเริ่ม tor
routing-bridges = ใช้บริดจ์
routing-multi-circuit = หลายวงจร
routing-bridges-none = ไม่ได้ตั้งค่าบริดจ์
# $count is how many bridges are saved.
routing-bridges-count = ตั้งค่าบริดจ์แล้ว { $count } ตัว
routing-obfs4-missing = บริดจ์ obfs4 ต้องติดตั้ง obfs4proxy การบันทึกจะล้มเหลวจนกว่าจะพร้อมใช้
routing-bridges-hint = หนึ่งบริดจ์ต่อบรรทัด แนะนำ obfs4 (หลบ DPI) รูปแบบ IP:พอร์ต ลายนิ้วมือ แบบธรรมดาก็ใช้ได้กับบริดจ์ส่วนตัว
routing-bridges-get = รับบริดจ์ได้ที่ bridges.torproject.org
routing-apply-reconnect = ใช้และเชื่อมต่อใหม่
routing-circuit-new-tip = สร้างวงจรใหม่
routing-circuit-new = ใหม่
routing-circuits = วงจร
routing-circuit-active = วงจรที่ใช้งาน
routing-circuits-external = Tor ตัวนั้นเป็นผู้สร้างวงจร "ใหม่" จะให้วงจรใหม่แก่ทุกเซิร์ฟเวอร์
# Under the number of open circuits, which shows larger beside it. $count is that number.
routing-circuits-active = วงจรที่ใช้งาน
# $hosts is how many relays and servers the circuits serve.
routing-circuits-across = ครอบคลุม { $hosts } รีเลย์และเซิร์ฟเวอร์ วงจรของแต่ละตัวอยู่ในข้อมูลของมัน
routing-circuit-building = กำลังสร้างวงจร…
# $error is the reason, as the network gave it.
routing-circuit-failed = ล้มเหลว: { $error }
routing-circuit-none = ไม่มีวงจรที่ใช้งาน
routing-hop-guard = Guard
routing-hop-middle = Middle
routing-hop-exit = Exit
routing-hop-onion = Onion
routing-hop-rendezvous = Rendezvous
# A circuit hop that is also a bridge. $position is the hop's name, like Guard.
routing-hop-bridge = { $position } · บริดจ์

## I2P

routing-connection = การเชื่อมต่อ
routing-test = ทดสอบ
routing-router = เราเตอร์
# $user is the user name the router knows Vector by.
routing-signs-in-as = ลงชื่อเข้าใช้ในชื่อ { $user }
routing-remove = ลบ
routing-sam-password = รหัสผ่าน SAM
routing-username = ชื่อผู้ใช้
routing-password = รหัสผ่าน
routing-add-sam-password = เพิ่มรหัสผ่าน SAM
routing-address = ที่อยู่
routing-address-account = รีเลย์ของคุณ
routing-address-shared = เซิร์ฟเวอร์อื่น
routing-new-address = ที่อยู่ใหม่
routing-renew = ต่ออายุ
routing-i2p-only = เฉพาะ I2P
routing-stranded = ไม่มีรีเลย์ของคุณอยู่บน I2P
routing-open-network = เครือข่ายเปิด
routing-only-note = เฉพาะเซิร์ฟเวอร์ I2P และที่อยู่ I2P ที่คุณเพิ่ม
routing-outproxies = เอาต์พร็อกซี
routing-reset = รีเซ็ต
routing-move-up = เลื่อนขึ้น
routing-move-down = เลื่อนลง
routing-stale = ค่าล่าสุดที่ทราบ I2P ไม่ได้เชื่อมต่ออยู่
routing-on = เปิด
routing-off = ปิด
routing-name = ชื่อ
routing-add-outproxy = เพิ่มเอาต์พร็อกซี
# $count is the most outproxies allowed.
routing-outproxies-max = คุณเพิ่มเอาต์พร็อกซีได้สูงสุด { $count } ตัว
routing-foot = ใช้ได้กับ i2pd หรือ Java I2P ที่เปิด SAM ไว้
routing-health-untried = ยังไม่ได้ลอง
# $minutes is a whole number of minutes.
routing-health-resting = พัก { $minutes } นาที
routing-health-failing = ล้มเหลว
routing-health-ok = ปกติ
# $ports is a list of port numbers, like "80, 443".
routing-health-ok-except = ปกติ ยกเว้นพอร์ต { $ports }
# $ports is a list of port numbers, like "80, 443".
routing-health-refuses = ปฏิเสธพอร์ต { $ports }
routing-health-unreached = ยังเข้าถึงไม่ได้

## The line over the chat list while the network holds traffic back. The pane is narrow, so
## these are short.

routing-notice-router-unreachable = เราเตอร์ I2P ไม่ตอบสนอง
routing-notice-sam-refused = พอร์ตนั้นไม่ใช่เราเตอร์ I2P
routing-notice-sam-too-old = เราเตอร์ I2P เก่าเกินไปสำหรับ Vector
routing-notice-sam-auth-required = เราเตอร์ I2P ขอรหัสผ่าน
routing-notice-sam-auth-failed = เราเตอร์ I2P ปฏิเสธรหัสผ่าน
routing-notice-session-failed = เราเตอร์ I2P เปิดเซสชันไม่ได้
routing-notice-session-lost = กำลังเชื่อมต่อ I2P ใหม่
routing-notice-tor-failed = Tor เชื่อมต่อไม่ได้
# $network is the network's name, like Tor or I2P.
routing-notice-not-starting = { $network } ไม่เริ่มทำงาน
routing-notice-unnamed-not-starting = เครือข่ายไม่เริ่มทำงาน
routing-notice-stranded = เปิดเฉพาะ I2P อยู่ แต่ไม่มีรีเลย์ของคุณอยู่บน I2P
routing-notice-no-outproxy = ตอนนี้ไม่มีเอาต์พร็อกซีที่เข้าถึงได้

## Routing's popups, toasts and notes

routing-new-address-toast = ใช้ที่อยู่ I2P ใหม่แล้ว
routing-port-auto = อัตโนมัติ
routing-i2p-only-ask = เปิดเฉพาะ I2P หรือไม่?
routing-i2p-only-ask-text = ไม่มีรีเลย์ของคุณอยู่บน I2P เปิดเฉพาะ I2P ต่อไปหรือไม่?
routing-i2p-only-ask-confirm = เปิด
# $name is the outproxy's name.
routing-outproxy-remove-ask = ลบ { $name } หรือไม่?
routing-outproxy-remove-text = Vector จะเลิกใช้เอาต์พร็อกซีนี้
routing-outproxies-reset-ask = ใช้เอาต์พร็อกซีในตัวหรือไม่?
routing-outproxies-reset-own = เอาต์พร็อกซีของคุณเองจะถูกลบ
routing-outproxies-reset-order = ลำดับในตัวจะกลับมา
routing-address-copied = คัดลอกที่อยู่แล้ว
# $port is a port number.
routing-no-router = ไม่มีเราเตอร์ I2P ตอบบนพอร์ต { $port }
routing-switch-i2p-ask = สลับไปใช้ I2P หรือไม่?
# $reason is why the router check failed, in one or more sentences.
routing-switch-i2p-text = { $reason } สลับต่อไปหรือไม่?
routing-switch = สลับ
routing-keep-realtime-ask = คงเซสชันมินิแอปของคุณไว้หรือไม่?
# $network is the network's name, like Tor or I2P.
routing-keep-realtime-text = มันเชื่อมต่อโดยตรง นอก { $network }
# $network is the network's name, like Tor or I2P.
routing-keep-realtime-end = จบเซสชันเพื่อให้ทุกอย่างอยู่บน { $network }
routing-keep = คงไว้
routing-end = จบ
routing-bridges-add-apply = เพิ่มบรรทัดบริดจ์ แล้วกดใช้
routing-bridges-add-save = เพิ่มบรรทัดบริดจ์ แล้วกดบันทึก
routing-bridges-enabling = กำลังเปิดบริดจ์ และเชื่อมต่อใหม่…
routing-bridges-disabling = กำลังปิดบริดจ์ และเชื่อมต่อใหม่…
routing-bridges-applying = กำลังใช้และเชื่อมต่อใหม่…
routing-bridges-saving = กำลังบันทึก…
routing-bridges-enabled = เปิดบริดจ์แล้ว Tor เชื่อมต่อใหม่แล้ว
routing-bridges-disabled = ปิดบริดจ์แล้ว Tor เชื่อมต่อใหม่โดยตรงแล้ว
routing-bridges-on = เปิดบริดจ์แล้ว Tor จะเชื่อมต่อผ่านบริดจ์
routing-bridges-off = ปิดบริดจ์แล้ว Tor จะเชื่อมต่อโดยตรง
routing-bridges-saved = บันทึกบริดจ์แล้ว Tor จะใช้บริดจ์เหล่านั้น
routing-bridges-applied = ใช้บริดจ์แล้ว Tor เชื่อมต่อใหม่แล้ว
routing-port-range = ใส่พอร์ตตั้งแต่ 1 ถึง 65535

## Why a network change was refused

routing-pref-not-loaded = ยังไม่ได้โหลดค่ากำหนดเครือข่าย
routing-change-before-login = เปลี่ยนเครือข่ายที่นี่ได้เฉพาะก่อนลงชื่อเข้าใช้
routing-finish-signer = ทำการเชื่อมต่อผู้ลงนามให้เสร็จหรือยกเลิกก่อน
routing-end-call = วางสายเพื่อเปลี่ยนเครือข่าย
routing-save-failed = บันทึกตัวเลือกเครือข่ายไม่สำเร็จ ตัวเลือกนี้มีผลจนกว่า Vector จะรีสตาร์ท
routing-alias-needs-network = ใช้ Tor หรือ I2P เพื่อตรวจสอบที่อยู่นี้
routing-alias-own-relays = Vector ค้นหาสิ่งเหล่านี้เฉพาะสำหรับรีเลย์ของคุณเอง
routing-tor-before-login = สลับ Tor ที่นี่ได้เฉพาะก่อนลงชื่อเข้าใช้
routing-circuit-timeout = Timed out building/reading circuit (20s)
