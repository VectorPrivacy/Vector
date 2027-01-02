### th: machine-drafted, awaiting review by native speakers.
## A media server's dialog: its state, this device's speeds to it, the plan it puts this
## account on, and what uploads have taught Vector it accepts.

server-notice-offline = Vector เข้าถึงเซิร์ฟเวอร์นี้ไม่ได้เมื่อเร็วๆ นี้ การอัปโหลดจะถูกส่งไปที่อื่นจนกว่าจะตอบสนองอีกครั้ง
server-notice-maxed = โควตาบนเซิร์ฟเวอร์นี้ใช้หมดแล้ว การอัปโหลดจะถูกส่งไปที่อื่นจนกว่าจะว่างอีกครั้ง
server-notice-no-access = เซิร์ฟเวอร์นี้ไม่รับอัปโหลดจากบัญชีของคุณ
server-notice-disabled = ปิดใช้งาน — การอัปโหลดจะไม่ถูกส่งมาที่นี่
server-remove = ลบ
server-add-failed = เพิ่มเซิร์ฟเวอร์ไม่ได้
server-disable = ปิดใช้งาน
server-enable = เปิดใช้งาน
server-latency = ความหน่วง
server-upload = อัปโหลด
server-best = ดีที่สุด
server-unit-ms = ms
server-unit-mbits = Mbit/s
# $speed is a number of megabits a second.
server-mbits = { $speed } Mbit/s
# $count is how many files this device has uploaded there.
server-uploads = อัปโหลด { $count } ครั้ง
# $count is how many of the latest uploads the chart shows.
server-speed-of-last = ความเร็วของการอัปโหลด { $count } ครั้งล่าสุด
# A meter's limit. $size is an amount of data, like "4.2 GB".
server-meter-of = จาก { $size }
# $size is a file size, like "100 MB".
server-accepts-up-to = รับไฟล์ขนาดไม่เกิน { $size }
server-no-access = ไม่มีสิทธิ์เข้าถึง
server-member = สมาชิก
server-your-plan = แพ็กเกจของคุณ
server-per-file = ต่อไฟล์
server-storage = พื้นที่เก็บข้อมูล
# $count is how many files are stored there.
server-files = { $count } ไฟล์
server-today = วันนี้
server-resets = รีเซ็ต 00:00 UTC
server-caps-title = สิ่งที่เรียนรู้มา
server-caps-blurb = เซิร์ฟเวอร์นี้ไม่ได้บอกว่ารับอะไร Vector จึงเรียนรู้ระหว่างที่คุณส่ง: ไฟล์ที่ใหญ่ที่สุดที่รับไว้ของแต่ละชนิด และชนิดที่ปฏิเสธ การอัปโหลดจะถูกส่งไปยังเซิร์ฟเวอร์ที่เหมาะที่สุดโดยอัตโนมัติ
server-caps-loading = กำลังโหลด…
server-caps-error = โหลดข้อมูลความสามารถไม่ได้
server-caps-none = ยังไม่มีข้อมูลความสามารถ Vector เรียนรู้ข้อจำกัดชนิดไฟล์และขนาดของแต่ละเซิร์ฟเวอร์เมื่อคุณส่งไฟล์
server-caps-accepts = รับ
server-caps-limited = จำกัดขนาด
server-caps-rejects = ปฏิเสธ
server-cap-encrypted = เข้ารหัส
    .tip = ทดสอบกับข้อมูลแชทที่เข้ารหัส
server-cap-public = สาธารณะ
    .tip = ทดสอบกับการอัปโหลดสาธารณะ (อวตาร แบนเนอร์ ฯลฯ)
# $size is a file size, like "25 MB".
server-cap-max = สูงสุด { $size }
# $size is a file size, like "25 MB".
server-cap-rejects-from = ปฏิเสธ ≥ { $size }

## Why a media server couldn't be added or changed

server-exists = มีเซิร์ฟเวอร์นี้อยู่แล้ว
server-not-found = ไม่พบเซิร์ฟเวอร์
server-is-default = เพิ่มเซิร์ฟเวอร์เริ่มต้นเป็นเซิร์ฟเวอร์กำหนดเองไม่ได้
