### th: machine-drafted, awaiting review by native speakers.

day-today = วันนี้
day-yesterday = เมื่อวาน

typing-dm = กำลังพิมพ์...

typing-group = { $count ->
    [1] { $first } กำลังพิมพ์...
    [2] { $first } และ { $second } กำลังพิมพ์...
    [3] { $first }, { $second } และ { $third } กำลังพิมพ์...
   *[other] หลายคนกำลังพิมพ์...
}

typing-strip = { $count ->
    [1] <b>{ $first }</b> กำลังพิมพ์
    [2] <b>{ $first }</b> และ <b>{ $second }</b> กำลังพิมพ์
    [3] <b>{ $first }</b>, <b>{ $second }</b> และ <b>{ $third }</b> กำลังพิมพ์
   *[other] { $count } คนกำลังพิมพ์
}
doing-recording = <b>{ $name }</b> กำลังอัดข้อความเสียง
doing-recording-short = <b>{ $name }</b> กำลังอัดเสียง
doing-sending-file = <b>{ $name }</b> กำลังส่งไฟล์
doing-sending-image = <b>{ $name }</b> กำลังส่งรูปภาพ
doing-sending-video = <b>{ $name }</b> กำลังส่งวิดีโอ
doing-sending-audio = <b>{ $name }</b> กำลังส่งไฟล์เสียง
doing-sending-voice = <b>{ $name }</b> กำลังส่งข้อความเสียง
doing-and-others = { $said } { $count ->
   *[other] และอีก { $count } คนกำลังพิมพ์
}
doing-as-yapping = <b>{ $name }</b> กำลังเม้าท์มอย
doing-as-scribing = <b>{ $name }</b> กำลังจารึก
doing-as-pondering = <b>{ $name }</b> กำลังครุ่นคิด
doing-as-waffling = <b>{ $name }</b> กำลังน้ำท่วมทุ่ง
doing-as-spilling-tea = <b>{ $name }</b> กำลังแฉ
doing-as-ranting = <b>{ $name }</b> กำลังบ่นยาว
doing-as-cooking = <b>{ $name }</b> กำลังปรุงของเด็ด
doing-as-scheming = <b>{ $name }</b> กำลังวางแผนลับ
doing-as-strongly-debating = <b>{ $name }</b> กำลังเถียงสุดพลัง
doing-as-daydreaming = <b>{ $name }</b> กำลังฝันกลางวัน
doing-as-overthinking = <b>{ $name }</b> กำลังคิดมาก
doing-as-typing-with-paws = <b>{ $name }</b> กำลังพิมพ์ด้วยอุ้งเท้า
doing-words-typing = กำลังพิมพ์
doing-words-yapping = กำลังเม้าท์มอย
doing-words-scribing = กำลังจารึก
doing-words-pondering = กำลังครุ่นคิด
doing-words-waffling = กำลังน้ำท่วมทุ่ง
doing-words-spilling-tea = กำลังแฉ
doing-words-ranting = กำลังบ่นยาว
doing-words-cooking = กำลังปรุงของเด็ด
doing-words-scheming = กำลังวางแผนลับ
doing-words-strongly-debating = กำลังเถียงสุดพลัง
doing-words-daydreaming = กำลังฝันกลางวัน
doing-words-overthinking = กำลังคิดมาก
doing-words-typing-with-paws = กำลังพิมพ์ด้วยอุ้งเท้า
doing-own-hint = กำลังวางแผนแก้แค้น
doing-preview-recording = กำลังอัดข้อความเสียง...
doing-preview-file = กำลังส่งไฟล์...
doing-preview-image = กำลังส่งรูปภาพ...
doing-preview-video = กำลังส่งวิดีโอ...
doing-preview-audio = กำลังส่งไฟล์เสียง...
doing-preview-voice = กำลังส่งข้อความเสียง...

hidden-blocked = ข้อความที่บล็อก
hidden-unauthorized = ผู้โพสต์ที่ไม่ได้รับอนุญาต
hidden-no-send = โพสต์ในที่ที่ส่งไม่ได้
hidden-timed-out = ส่งขณะถูกจำกัดชั่วคราว
hidden-blocked-run = { $count ->
   *[other] ข้อความที่บล็อก { $count } ข้อความ
}
hidden-hide = { $what } · ซ่อน

system-left = <b>{ $name }</b> ออกจากกลุ่มแล้ว
system-joined = <b>{ $name }</b> เข้าร่วมแล้ว
system-joined-via = <b>{ $name }</b> เข้าร่วมผ่าน { $link }
system-removed = <b>{ $name }</b> ถูกนำออก
system-wallpaper-changed = { $count ->
   *[other] <b>{ $name }</b> เปลี่ยนวอลเปเปอร์ { $count } ครั้ง
}
system-wallpaper-removed = { $count ->
   *[other] <b>{ $name }</b> ลบวอลเปเปอร์ { $count } ครั้ง
}
system-pins-modified = { $count ->
   *[other] <b>{ $name }</b> แก้ไขรายการปักหมุด { $count } ครั้ง
}
system-hide-title = { $count ->
   *[other] ซ่อนข้อความระบบ { $count } รายการนี้?
}
system-hide-text = { $count ->
   *[other] ซ่อนข้อความระบบนี้จากทุกคนในคอมมูนิตี้อย่างถาวร เลิกทำไม่ได้
}
system-timer-set = <b>{ $name }</b> ตั้งตัวตั้งเวลาทำลายตัวเองเป็น { $duration }
system-timer-off = <b>{ $name }</b> ปิดตัวตั้งเวลาทำลายตัวเอง
system-via-tip = ลิงก์เชิญของ { $name }

compose-lock-blocked = เลิกบล็อกเพื่อส่งข้อความ
compose-lock-dissolved = คอมมูนิตี้นี้ถูกยุบแล้ว
compose-lock-no-permission = คุณไม่มีสิทธิ์ส่งข้อความในช่องนี้
compose-lock-key-pending = คีย์สำหรับโพสต์ที่นี่ของคุณกำลังมา
compose-lock-timed-out = คุณถูกจำกัดชั่วคราวจนถึง { $until }

chat-end-blocked = บล็อกแล้ว: คุณจะไม่ได้รับข้อความใหม่จากผู้ใช้นี้
chat-end-dissolved = เจ้าของยุบคอมมูนิตี้นี้แล้ว
chat-end-dissolved-named = เจ้าของยุบ { $name } แล้ว

wallpaper-remove-title = ลบวอลเปเปอร์?
wallpaper-remove-text = วอลเปเปอร์จะถูกลบและกลับไปใช้ธีมเริ่มต้น การเปลี่ยนแปลงนี้จะซิงก์ไปยังรายชื่อติดต่อของคุณและอุปกรณ์อื่นของคุณ
wallpaper-uploading = กำลังอัปโหลด…
wallpaper-uploading-percent = กำลังอัปโหลด… { $percent }%

block-user-title = บล็อกผู้ใช้
block-user-text = แน่ใจหรือไม่ว่าต้องการบล็อกผู้ใช้นี้ คุณจะไม่ได้รับข้อความส่วนตัวจากผู้ใช้นี้อีก

chat-notify-failed = การตั้งค่าการแจ้งเตือน
chat-mute-failed = ปิดเสียง

unread-jump-syncing = กำลังซิงก์…
unread-jump-syncing-percent = กำลังซิงก์… { $percent }%
unread-jump-unreachable = ไปยังข้อความแรกที่ยังไม่ได้อ่านไม่ได้

emoji-unavailable-title = ไม่มีอีโมจิ
emoji-unavailable-text = โหลดอีโมจินี้ไม่ได้ (โฮสต์อาจออฟไลน์ หรือไฟล์ถูกลบแล้ว)
emoji-unavailable-why = โหลดอีโมจินี้ไม่ได้ ({ $why })

block-user-done = บล็อกผู้ใช้แล้ว
unblock-user-done = เลิกบล็อกผู้ใช้แล้ว
unblock-user-title = เลิกบล็อกผู้ใช้
unblock-user-text = แน่ใจหรือไม่ว่าต้องการเลิกบล็อก { $name }
request-accept-failed = ยอมรับไม่สำเร็จ
wallpaper-remove-failed = ไม่ได้ลบวอลเปเปอร์
self-destruct-share-failed = ไม่ได้เปลี่ยนตัวตั้งเวลาทำลายตัวเอง
self-destruct-unshared = ข้อความล่าสุดของ { $name } ไม่ได้ตั้งให้หายไป แอปของอีกฝ่ายอาจยังไม่แชร์ตัวตั้งเวลา
wallpaper-processing = กำลังประมวลผลรูปภาพ...
wallpaper-bad-image = ใช้รูปภาพนั้นไม่ได้
wallpaper-edit-mode = เปิดโหมดแก้ไขอยู่
wallpaper-static-title = รองรับเฉพาะวอลเปเปอร์ภาพนิ่ง
wallpaper-static-text = วอลเปเปอร์ของ Vector ไม่เคลื่อนไหว เราจึงใช้เฟรมแรกของรูปภาพของคุณแทน
wallpaper-hidden-title = วอลเปเปอร์พื้นหลัง
wallpaper-hidden-text = ตั้งวอลเปเปอร์ของคุณแล้ว หากต้องการให้มองเห็น โปรดเปิด <b>การตั้งค่า → การแสดงผล → วอลเปเปอร์พื้นหลัง</b>
wallpaper-not-sent = ไม่ได้ส่งวอลเปเปอร์

chat-notes = บันทึก
chat-notes-subtitle = บันทึกถึงตัวเองที่เข้ารหัส
chat-call = โทร
chat-options = ตัวเลือกแชท
chat-menu-self-destruct = ตัวตั้งเวลาทำลายตัวเอง
chat-menu-auto-translate = แปลอัตโนมัติ
chat-menu-edit-channel = แก้ไขช่อง
chat-menu-wallpaper-change = เปลี่ยนวอลเปเปอร์
chat-menu-wallpaper-remove = ลบวอลเปเปอร์

self-destruct-permanent = ถาวร
self-destruct-channel = ตัวตั้งเวลาของช่อง ({ $duration })
self-destruct-years = { $count ->
   *[other] { $count } ปี
}
self-destruct-weeks = { $count ->
   *[other] { $count } สัปดาห์
}
self-destruct-days = { $count ->
   *[other] { $count } วัน
}
self-destruct-hours = { $count ->
   *[other] { $count } ชั่วโมง
}
self-destruct-minutes = { $count ->
   *[other] { $count } นาที
}
self-destruct-seconds = { $count ->
   *[other] { $count } วินาที
}

chat-timeline = ข้อความ
day-divider = <b>{ $day }</b>, { $time }
history-loading = กำลังโหลดข้อความเก่ากว่า…
history-failed = โหลดข้อความเก่ากว่าไม่ได้
history-retry = ลองอีกครั้ง
chat-unread-divider = ใหม่
chat-start-channel-title = ยินดีต้อนรับสู่ #{ $name }
chat-start-channel = นี่คือจุดเริ่มต้นของช่อง
chat-start-channel-alone = นี่คือจุดเริ่มต้นของช่องเลย ลองทักทายกันดู! 👋
chat-start-limited = นี่คือจุดเริ่มต้นของประวัติของคุณ
chat-start-notes = นี่คือจุดเริ่มต้นของบันทึกของคุณ
chat-start-dm = นี่คือจุดเริ่มต้นของการสนทนาของคุณ
unread-jump-lots = มีประวัติที่ยังไม่ได้อ่านจำนวนมาก: โหลดต่อหรือไม่?
unread-jump-count = ข้อความใหม่ { NUMBER($count) }+ ข้อความ

request-title = คำขอข้อความ
request-load-pictures = ยอมรับเพื่อโหลดสื่อและโปรไฟล์
request-load = ยอมรับเพื่อโหลดสื่อ
request-block = บล็อก
request-accept = ยอมรับ
emoji-why-cancelled = ยกเลิกแล้ว
emoji-why-not-found = ไม่พบ
emoji-why-invalid = รูปภาพไม่ถูกต้อง
emoji-why-too-large = รูปภาพใหญ่เกินไป
emoji-why-no-cache = ไม่มีโฟลเดอร์แคช
emoji-why-bad-url = URL อีโมจิไม่ถูกต้อง
emoji-why-integrity = รูปภาพไม่ผ่านการตรวจสอบความสมบูรณ์
wallpaper-blur = ความเบลอ
wallpaper-brightness = ความสว่าง

react-by-1 = รีแอคชันโดย { $a }
react-by-2 = รีแอคชันโดย { $a } และ { $b }
react-by-3 = รีแอคชันโดย { $a }, { $b } และ { $c }
react-by-more = { $count ->
   *[other] รีแอคชันโดย { $a }, { $b }, { $c } และอีก { $count } คน
}
react-details = คลิกขวาเพื่อดูรายละเอียด

jump-present = ไปยังข้อความล่าสุด
jump-new = { $count ->
   *[other] ข้อความใหม่ { $count } ข้อความ
}
jump-new-many = ข้อความใหม่ 99+ ข้อความ
share-choose-chat = เลือกแชทที่จะส่งต่อ
