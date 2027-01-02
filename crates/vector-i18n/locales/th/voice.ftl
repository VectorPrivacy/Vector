### th: machine-drafted, awaiting review by native speakers.
voice-mute-for-me = ปิดเสียงสำหรับฉัน
voice-unmute-for-me = เปิดเสียงสำหรับฉัน
voice-volume = ระดับเสียง
voice-server-mute = ปิดเสียงทั่วเซิร์ฟเวอร์
voice-server-unmute = เปิดเสียงทั่วเซิร์ฟเวอร์
voice-server-deafen = ปิดการได้ยินทั่วเซิร์ฟเวอร์
voice-server-undeafen = เปิดการได้ยินทั่วเซิร์ฟเวอร์
voice-move-to = ย้ายไป { $channel }
voice-disconnect = ตัดการเชื่อมต่อ
voice-sharing-their-screen = กำลังแชร์หน้าจอ
voice-camera-on = เปิดกล้องอยู่
voice-muted = ปิดเสียงอยู่
voice-muted-by-mod = ถูกผู้ดูแลปิดเสียง
voice-deafened = ปิดการได้ยินอยู่
voice-deafened-by-mod = ถูกผู้ดูแลปิดการได้ยิน
voice-live = สด
voice-you = คุณ
voice-stage-compact = แสดงเฉพาะใบหน้า
voice-stage-minimise = ย่อเหลือแถวเดียว
voice-stage-expand = แสดงทั้งการโทร
voice-note-elsewhere = แอปอื่น
voice-note-connecting = กำลังเชื่อมต่อ
voice-elsewhere-tip = อยู่ในสายนี้บนแอปอื่น: คุณทั้งสองจะไม่ได้ยินกัน
voice-path-direct = { $ms } ms สูญหาย { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }% โดยตรง
voice-path-relay = { $ms } ms สูญหาย { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }% ผ่านรีเลย์
voice-path-usual-direct = { $ms } ms (ปกติ { $usual } ms) สูญหาย { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }% โดยตรง
voice-path-usual-relay = { $ms } ms (ปกติ { $usual } ms) สูญหาย { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }% ผ่านรีเลย์
voice-link-loss = สูญหาย { $percent }%
voice-hide-their-screen = ซ่อนหน้าจอของเขา
voice-show-their-screen = แสดงหน้าจอของเขา
voice-mute-key = ปิดเสียง ({ $key })
voice-unmute-key = เปิดเสียง ({ $key })
voice-deafen-key = ปิดการได้ยิน ({ $key })
voice-undeafen-key = เปิดการได้ยิน ({ $key })
voice-camera-turn-off = ปิดกล้องของคุณ
voice-camera-turn-on = เปิดกล้องของคุณ
voice-screen-stop = หยุดแชร์หน้าจอของคุณ
voice-screen-share = แชร์หน้าจอของคุณ
voice-leave = ออกจากการโทร
voice-join = เข้าร่วมเสียง
voice-joining = กำลังเข้าร่วม…
voice-your-screen = หน้าจอของคุณ
voice-their-screen = หน้าจอของ { $name }
voice-smaller = เล็กลง
voice-bigger = ใหญ่ขึ้น
voice-hide = ซ่อน
voice-nobody = ยังไม่มีใครอยู่ที่นี่
voice-in-call = { $count ->
   *[other] { $count } คนในสาย
}
voice-sharing = กำลังแชร์หน้าจอของคุณ
voice-sharing-watched = { $count ->
   *[other] กำลังแชร์หน้าจอของคุณ · { $count } คนกำลังดู
}
voice-no-mic = ไม่มีสิทธิ์ใช้ไมโครโฟน: คนอื่นจะไม่ได้ยินคุณ
voice-unstable = การเชื่อมต่อของคุณไม่เสถียร
voice-unstable-tip = การเชื่อมต่อส่วนใหญ่ของคุณช้าหรือแพ็กเก็ตสูญหาย
voice-no-audio = ไม่มีเสียง
voice-waiting = กำลังรอคนอื่น · { $time }
voice-in-call-time = { $count ->
   *[other] { $count } คนในสาย · { $time }
}
voice-fallback-name = เสียง
voice-here-you = คุณอยู่ในสายเสียงที่นี่
voice-here-someone = มีคนอยู่ในสายเสียง
voice-restore = กลับไปที่ช่อง (Esc)
