### th: machine-drafted, awaiting review by native speakers.
### A community's settings: its pages and their sections.

## Pages

community-settings-page-overview = ภาพรวม
community-settings-page-relays = รีเลย์
community-settings-page-roles = บทบาท
community-settings-page-bans = การแบน
community-settings-page-audit = บันทึกการตรวจสอบ

## Sections inside the pages. Each section's .keys are the words a search finds it by, separated by spaces.

community-settings-section-identity = ไอคอนและชื่อ
    .keys = ไอคอน อวตาร โลโก้ รูปภาพ รูป ชื่อ เปลี่ยนชื่อ icon avatar logo picture image name title rename
community-settings-section-banner = แบนเนอร์
    .keys = แบนเนอร์ ปก ส่วนหัว ภาพพื้นหลัง รูปภาพ banner cover header art background picture image
community-settings-section-description = คำอธิบาย
    .keys = คำอธิบาย เกี่ยวกับ ประวัติ สรุป description about bio summary
community-settings-section-system-messages = ข้อความระบบ
    .keys = ข้อความระบบ เข้าร่วม ออก ต้อนรับ ช่อง system messages join leave joined left welcome channel
community-settings-section-landing-channel = ช่องแรกที่เข้า
    .keys = ช่องแรก เริ่มต้น สมาชิกใหม่ กฎ ต้อนรับ ยืนยัน landing channel first start new members rules welcome verify captcha onboarding
community-settings-section-relay-list = รีเลย์ที่โฮสต์
    .keys = รีเลย์ เซิร์ฟเวอร์ โฮสต์ เครือข่าย relays servers hosting network nostr
community-settings-section-voice-relays = รีเลย์เสียง
    .keys = รีเลย์เสียง การโทร เสียง voice relays iroh calls audio
community-settings-section-ban-list = สมาชิกที่ถูกแบน
    .keys = แบน ถูกแบน ปลดแบน บล็อก ถูกลบ bans banned unban blocked removed
community-settings-section-audit-list = บันทึกการตรวจสอบ
    .keys = บันทึกการตรวจสอบ ประวัติ การเปลี่ยนแปลง การกระทำ ใคร เมื่อไร audit log history changes actions who when record

## Checking a relay address as it's added

community-settings-relay-invalid = นั่นไม่ใช่ที่อยู่รีเลย์
community-settings-relay-scheme = ใช้ wss:// หรือ ws:// สำหรับที่อยู่ .onion หรือ .i2p
community-settings-relay-listed = รีเลย์นั้นอยู่ในรายการแล้ว
community-settings-voice-relay-scheme = รีเลย์เสียงคือที่อยู่ https://
# $count is the most voice relays a community can list.
community-settings-voice-relays-max = รีเลย์เสียงได้สูงสุด { $count } ตัว

## Overview

# A tag on an icon or banner picked but not saved yet
community-settings-new = ใหม่
community-settings-add-banner = เพิ่มแบนเนอร์
community-settings-no-banner = ไม่มีแบนเนอร์
community-settings-change-icon = เปลี่ยนไอคอน
community-settings-change-banner = เปลี่ยนแบนเนอร์
community-settings-remove = ลบ
community-settings-remove-banner = ลบแบนเนอร์
community-settings-name = ชื่อคอมมูนิตี้
community-settings-icon-hint = ไอคอนแสดงบนแถบและข้างคำเชิญทุกรายการ รูปสี่เหลี่ยมจัตุรัสครอบได้ดีที่สุด
community-settings-description-hint = คอมมูนิตี้นี้เกี่ยวกับอะไร
community-settings-system-messages = ข้อความเข้าร่วมและออก
community-settings-system-messages-hint = ในช่องส่วนตัว เฉพาะสมาชิกที่อ่านช่องได้เท่านั้นที่เห็น
community-settings-landing = ที่ที่สมาชิกใหม่เริ่มต้น
community-settings-landing-hint = ช่องนี้จะเปิดก่อนหลังเข้าร่วม จนกว่าพวกเขาจะเลือกช่องอื่น
community-settings-landing-first = ช่องแรกที่พวกเขาอ่านได้
community-settings-system-messages-off = ปิด

## Relays

community-settings-auth-tip = AUTH หมายถึงอะไร
community-settings-add = เพิ่ม
community-settings-no-relays = ไม่มีรีเลย์ที่บันทึกไว้สำหรับคอมมูนิตี้นี้
community-settings-iroh-relays = ใช้รีเลย์สาธารณะของ iroh ที่ดำเนินการโดย n0
community-settings-learn-more = ดูเพิ่มเติม
community-settings-relays-lede = ทุกข้อความ ช่อง และรายชื่อสมาชิกในคอมมูนิตี้นี้อยู่บนรีเลย์เหล่านี้ เข้ารหัสแบบต้นทางถึงปลายทาง
community-settings-relays-hint = รีเลย์ใหม่จะถูกตรวจสอบและได้รับประวัติทั้งหมดของคอมมูนิตี้นี้ก่อนที่ใครจะย้ายไป และรีเลย์เก่าจะบอกสมาชิกว่าทุกคนย้ายไปที่ไหน
# Tag on a relay that asks members to sign in before reading. Shown in capitals.
community-settings-relay-auth = Auth
community-settings-voice-relays-lede = ช่องเสียงเชื่อมต่อผ่านรีเลย์เหล่านี้ เข้ารหัสแบบต้นทางถึงปลายทาง รีเลย์แต่ละตัวเห็นว่าผู้โทรเชื่อมต่อมาจากที่ใด

## Bans

community-settings-no-matches = ไม่พบรายการที่ตรงกัน
community-settings-no-bans = ไม่มีใครถูกแบนจากคอมมูนิตี้นี้
# $count is how many banned members the list shows.
community-settings-select-all = เลือกทั้งหมด ({ $count })
# $count is how many banned members the list shows.
community-settings-deselect-all = ยกเลิกเลือกทั้งหมด ({ $count })
# $count is how many banned members match the search.
community-settings-select-matches = เลือกที่ตรงกัน ({ $count })
# $count is how many banned members match the search.
community-settings-deselect-matches = ยกเลิกเลือกที่ตรงกัน ({ $count })
community-settings-bans-lede = สมาชิกที่ถูกแบนจะถูกปิดปากทั่วทั้งคอมมูนิตี้นี้และเข้าร่วมใหม่ไม่ได้จนกว่าจะถูกปลดแบน
# How full the ban list is. $count is how many are banned, $max the most it holds.
community-settings-bans-count = { $count } จาก { $max }
community-settings-unban-all = ปลดแบนทั้งหมด
# $count is how many selected members the button unbans.
community-settings-unban = ปลดแบน { $count }
# $count is how many members are being unbanned.
community-settings-unbanning = กำลังปลดแบน { $count }...
# $count is how many banned members are selected.
community-settings-selected = เลือกสมาชิกแล้ว { $count } คน
community-settings-clear = ล้าง

## Audit Log

community-settings-audit-reading = กำลังอ่านประวัติของคอมมูนิตี้นี้…
community-settings-audit-empty = ยังไม่มีอะไรเกิดขึ้นที่นี่
community-settings-show-more = แสดงเพิ่มเติม
community-settings-audit-compacted = ประวัติบางส่วนก่อนการหมุนเวียนคีย์ที่อุปกรณ์เครื่องนี้ไม่ได้อยู่ร่วมด้วยอ่านย้อนหลังไม่ได้
community-settings-sync-report = รายงานการซิงก์
community-settings-refresh = รีเฟรช
community-settings-audit-lede = ทุกการเปลี่ยนแปลงในคอมมูนิตี้นี้ ลงนามโดยผู้ที่ทำ

## The save bar

# $percent is how much of an upload has gone.
community-settings-saving-progress = กำลังบันทึก { $percent }%
community-settings-saving = กำลังบันทึก...
community-settings-save-before-closing = บันทึกหรือรีเซ็ตการเปลี่ยนแปลงก่อนปิด
community-settings-unsaved = คุณมีการเปลี่ยนแปลงที่ยังไม่ได้บันทึก
community-settings-reset = รีเซ็ต
community-settings-save = บันทึกการเปลี่ยนแปลง

# The title over the pages when the community has no name
community-settings-unnamed = คอมมูนิตี้

## Sync Report, an Advanced-mode diagnostic. Its findings stay in English, as in the copied report.

community-settings-report-reading = กำลังอ่าน control plane…
community-settings-report-flagged = ควรดู
community-settings-report-full = รายงานฉบับเต็ม
community-settings-report-lede = อุปกรณ์เครื่องนี้อ่านคอมมูนิตี้อย่างไร เฉพาะเวอร์ชันและ ID แบบสั้น แชร์ได้อย่างปลอดภัย
community-settings-report-close = ปิด
community-settings-report-copy = คัดลอกรายงาน

## Leaving or deleting a community

community-settings-not-deleted = ไม่ได้ลบ
community-settings-not-deleted-text = ชื่อไม่ตรงกัน จึงไม่มีการเปลี่ยนแปลงใดๆ
community-settings-delete-failed = ลบไม่สำเร็จ
community-settings-leave-failed = ออกไม่สำเร็จ

## Relays

community-settings-auth-title = รีเลย์นี้ใช้ AUTH
community-settings-auth-text = รีเลย์ AUTH ขอให้ทุกแอปลงชื่อเข้าใช้ด้วยคีย์ Nostr ของตน Vector ลงชื่อเข้าใช้ในนามของคุณ รีเลย์จึงเชื่อม npub ของคุณกับคอมมูนิตี้นี้ได้ทุกครั้งที่เชื่อมต่อ หากไม่มี AUTH รีเลย์จะเห็นคอมมูนิตี้นี้ผ่านคีย์นิรนามของ Concord เท่านั้น

    เพื่อการเชื่อมต่อที่เร็วขึ้นและความเป็นส่วนตัวที่มากขึ้น ให้ใช้รีเลย์ที่ไม่มี AUTH
# $max is the most relays a community can have.
community-settings-relays-max = รีเลย์ได้สูงสุด { $max } ตัว
community-settings-relays-checking = กำลังตรวจสอบรีเลย์ใหม่
community-settings-relay-refused = รีเลย์นี้โฮสต์คอมมูนิตี้ไม่ได้
# $relay is the relay's address.
community-settings-relay-cant-hold = { $relay } เก็บคอมมูนิตี้นี้ไม่ได้
community-settings-move-title = ก่อนย้ายคอมมูนิตี้นี้
# <br> is a line break. $cautions is each caution, already set out as paragraphs.
community-settings-move-text = { $cautions }<br><br>ย้ายต่อไปหรือไม่?
community-settings-move-anyway = ย้ายต่อไป
community-settings-moving = กำลังย้ายไปรีเลย์ใหม่
community-settings-moved = ทุกคนจะตามคอมมูนิตี้ไปยังรีเลย์ใหม่
community-settings-moved-gaps = ย้ายแล้ว แต่มีช่องว่างบางส่วน
community-settings-unban-failed = ปลดแบนไม่สำเร็จ
community-settings-report-copied = คัดลอกรายงานการซิงก์แล้ว
community-settings-report-unread = อ่านรายงานไม่ได้
community-settings-audit-unread = อ่านบันทึกการตรวจสอบไม่ได้

## What could go wrong moving to these relays. $relays is a list of relay addresses and
## $count how many there are.

# $relays lists the relays, in bold.
community-settings-caution-throttled = { $relays } ชะลอการรับอีเวนต์ทดสอบที่ส่งมาติดกันในช่วงสั้นๆ คอมมูนิตี้บนรีเลย์ที่จำกัดอัตราอาจทำให้โพสต์หายและซิงก์ไม่ทันเมื่อมีการใช้งานหนาแน่น
# $relays lists the relays and $count is how many.
community-settings-caution-tor = { $relays } เข้าถึงได้ผ่าน Tor เท่านั้น สมาชิกที่ใช้ Vector ผ่านแบบมาตรฐานหรือ I2P จะเข้าถึงไม่ได้
# $relays lists the relays and $count is how many. Every relay is Tor-only.
community-settings-caution-tor-last = { $relays } เข้าถึงได้ผ่าน Tor เท่านั้น สมาชิกที่ใช้ Vector ผ่านแบบมาตรฐานหรือ I2P จะเข้าถึงไม่ได้ และเมื่อไม่มีรีเลย์อื่นเหลือ พวกเขาจะสูญเสียคอมมูนิตี้นี้
# $relays lists the relays and $count is how many.
community-settings-caution-i2p = { $relays } เข้าถึงได้ผ่าน I2P เท่านั้น สมาชิกที่ใช้ Vector ผ่านแบบมาตรฐานหรือ Tor จะเข้าถึงไม่ได้
# $relays lists the relays and $count is how many. Every relay is I2P-only.
community-settings-caution-i2p-last = { $relays } เข้าถึงได้ผ่าน I2P เท่านั้น สมาชิกที่ใช้ Vector ผ่านแบบมาตรฐานหรือ Tor จะเข้าถึงไม่ได้ และเมื่อไม่มีรีเลย์อื่นเหลือ พวกเขาจะสูญเสียคอมมูนิตี้นี้

## Changing a community's icon or banner

community-art-upload-stopped = การอัปโหลดหยุดลง
community-art-icon-failed = อัปเดตไอคอนไม่สำเร็จ
community-art-pick-icon = เลือกไอคอนคอมมูนิตี้
community-art-pick-image = เลือกรูปภาพ
community-art-unreadable = อ่านรูปภาพนั้นไม่ได้
