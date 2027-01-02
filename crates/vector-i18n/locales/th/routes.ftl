### th: machine-drafted, awaiting review by native speakers.
## How each relay and server is reached on the network in use, in the lists and their dialogs,
## and the address a server keeps inside Tor or I2P. Tor and I2P are names.

route-connecting = กำลังเชื่อมต่อ
route-blocked = ถูกบล็อก
route-off-i2p-only = ปิดในโหมดเฉพาะ I2P
route-unreachable = เข้าถึงไม่ได้
# $network is the network's name, like Tor or I2P.
route-needs = ต้องใช้ { $network }
route-badge-onion = Onion
route-onion-failed = ที่อยู่ Onion ล้มเหลว
route-i2p-failed = ที่อยู่ I2P ล้มเหลว
route-connection = การเชื่อมต่อ
route-waiting = กำลังรอให้เครือข่ายเชื่อมต่อ
# $network is the network's name, like Tor or I2P.
route-waiting-for = กำลังรอให้ { $network } เชื่อมต่อ
route-alias-onion = ที่อยู่ Onion
route-alias-i2p = ที่อยู่ I2P
route-no-443-onion = เซิร์ฟเวอร์นี้ไม่ได้ใช้พอร์ต 443 จึงใช้ที่อยู่ onion ไม่ได้
route-no-443-i2p = เซิร์ฟเวอร์นี้ไม่ได้ใช้พอร์ต 443 จึงใช้ที่อยู่ I2P ไม่ได้
route-no-443-saved = เซิร์ฟเวอร์นี้ไม่ได้ใช้พอร์ต 443 จึงไม่ใช้ที่อยู่นี้
route-built-in = มาพร้อมใน Vector
# $host is the server's address, like relay.example.com.
route-checked = ตรวจสอบแล้ว ให้บริการ { $host }
# $host is the server's address, like relay.example.com.
route-check-failed = ที่อยู่นี้ไม่ได้ให้บริการ { $host } Vector จะไม่ใช้
# $network is the network's name, like Tor or I2P.
route-unchecked = ยังไม่ได้ตรวจสอบ Vector จะตรวจสอบเมื่อ { $network } เชื่อมต่อ
route-save = บันทึก
route-remove = ลบ
route-find = ค้นหา
route-check = ตรวจสอบ
route-found-checked = พบและตรวจสอบแล้ว บันทึกเพื่อใช้
route-found = พบแล้ว บันทึกเพื่อใช้
