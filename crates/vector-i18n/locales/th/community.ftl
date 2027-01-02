### th: machine-drafted, awaiting review by native speakers.
### A community's own view: its banner, channel list and member list.

community-hide-banner = ซ่อนแบนเนอร์
community-show-banner = แสดงแบนเนอร์

## The community's menu

community-invite = เชิญผู้คน
community-nickname = เปลี่ยนชื่อเล่น
community-settings = การตั้งค่าคอมมูนิตี้
community-moderation = การดูแล
# Beside Moderation during a raid. $count is how many members are flagged.
community-flagged = ถูกติดธง { $count }
community-delete = ลบคอมมูนิตี้
community-leave = ออกจากคอมมูนิตี้

## A channel's or category's menu

channel-menu-delete = ลบช่อง
channel-menu-edit-category = แก้ไขหมวดหมู่
channel-menu-delete-category = ลบหมวดหมู่

## Leaving or deleting a community

community-delete-title = ลบคอมมูนิตี้นี้หรือไม่?
# <b> is bold, <br> a line break. $name is the community's name.
community-delete-text = การกระทำนี้จะยุติ "<b>{ $name }</b>" ถาวรสำหรับทุกคน รวมถึงคุณ จะส่งข้อความใหม่ไม่ได้และไม่มีใครเข้าร่วมใหม่ได้ ผู้คนยังลบข้อความเก่าของตัวเองได้ การกระทำนี้ย้อนกลับไม่ได้<br><br>พิมพ์ชื่อคอมมูนิตี้เพื่อยืนยัน:
# <b> is bold. $name is the community's name.
community-leave-text = ออกจาก "<b>{ $name }</b>" หรือไม่? คุณจะต้องมีคำเชิญใหม่เพื่อเข้าร่วมอีกครั้ง

## A member posting without a membership on record, on clicking their mark

community-departed-title = สมาชิกที่ออกไปแล้ว
community-departed-text = พวกเขาออกไปหรือถูกนำออก แต่ยังโพสต์อยู่ อาจน่าสงสัย ควรจับตาดู
community-unannounced-title = สมาชิกที่ไม่ได้ประกาศ
community-unannounced-text = พวกเขาเข้าร่วมและโพสต์โดยไม่เคยเผยแพร่อีเวนต์การเข้าร่วม อาจน่าสงสัย ควรจับตาดู

# A private channel whose name this device can't read.
community-private-channel = ช่องส่วนตัว
# The community name field's and description field's placeholders.
community-name-placeholder = ชื่อคอมมูนิตี้
community-description-placeholder = บอกผู้คนว่าอะไรทำให้ทุกคนมารวมกันที่นี่

## Setting a nickname in a community

community-nickname-title = เปลี่ยนชื่อเล่น
# $name is the member's name.
community-nickname-title-other = เปลี่ยนชื่อเล่นของ { $name }
community-nickname-placeholder = ชื่อเล่น
community-nickname-text-mine = ทุกคนในคอมมูนิตี้นี้จะเห็น เว้นว่างไว้เพื่อใช้ชื่อของคุณเอง
community-nickname-text-theirs = ทุกคนในคอมมูนิตี้นี้จะเห็น เว้นว่างไว้เพื่อใช้ชื่อของพวกเขาเอง
community-nickname-failed = ตั้งชื่อเล่นไม่สำเร็จ

## Joining

community-invalid-invite = คำเชิญไม่ถูกต้อง
community-invalid-invite-text = โหลดลิงก์คำเชิญนี้ไม่ได้
# $error is why, as the relays gave it.
community-invalid-invite-why = โหลดลิงก์คำเชิญนี้ไม่ได้

    { $error }
community-invite-loading = กำลังโหลดคำเชิญเข้าคอมมูนิตี้…
# $name is the community's name.
community-join-title = เข้าร่วม { $name } หรือไม่?
# $name is the community's name.
community-join-text = คุณได้รับเชิญให้เข้าร่วม { $name }
# $name is the community's name.
community-joining = กำลังเข้าร่วม { $name }…
community-join-failed = เข้าร่วมไม่สำเร็จ
community-join-refused = เข้าร่วมไม่ได้
community-removed-by-admin = คุณถูกผู้ดูแลนำออกจากคอมมูนิตี้นี้
community-move-failed = ย้ายไม่สำเร็จ

## Opening a go link

go-broken = ลิงก์นั้นใช้ไม่ได้
go-not-member = คุณไม่ได้อยู่ในคอมมูนิตี้นี้
go-channel-unavailable = คุณเข้าถึงช่องนั้นไม่ได้
go-message-deleted = ข้อความนั้นถูกลบแล้ว
go-message-not-yet = ข้อความนั้นยังไม่อยู่ในอุปกรณ์เครื่องนี้
go-message-missing = ข้อความนั้นไม่อยู่ในอุปกรณ์เครื่องนี้

## A channel row's buttons, and the header's

community-channel-invite = เชิญผู้คน
community-channel-edit = แก้ไขช่อง
community-channel-chat = เปิดแชท
# $category is the category's name.
community-add-channel-to = เพิ่มช่องใน { $category }
community-chat-options = ตัวเลือกแชท
community-details-hide = ซ่อนรายละเอียด
community-details-show = แสดงรายละเอียด
# $count is how many members the community has.
community-member-count = สมาชิก { $count } คน

## A quiet hint at the top or bottom edge of the channel list: unread channels are scrolled
## out of view (or inside a folded category) that way. Tapping it scrolls to the next one.

community-unread-messages = ข้อความที่ยังไม่ได้อ่าน
# Shown instead when one of those channels mentions you.
community-unread-mentions = การกล่าวถึงที่ยังไม่ได้อ่าน

community-no-access-title = ยังไม่มีสิทธิ์เข้าถึง
community-no-access-text = คุณยังมองไม่เห็นช่องใดที่นี่ ช่องจะปรากฏเมื่อคุณได้รับบทบาทที่เปิดช่องนั้น
community-keys-wait-title = กำลังปลดล็อกช่องของคุณ
community-keys-wait-text = คุณได้รับอนุญาตให้เข้าแล้ว ช่องจะปรากฏเมื่อกุญแจของช่องมาถึงอุปกรณ์นี้
community-no-channels-title = ยังไม่มีช่อง
community-no-channels-wait = คอมมูนิตี้นี้ไม่มีช่อง เมื่อมีคนเพิ่มช่องจะแสดงที่นี่
community-no-channels-create = สร้างช่องแรก เพื่อให้ผู้คนมีที่พูดคุยกัน

## The member list. Section headings are shown in capitals.

community-section-admin = ผู้ดูแลระบบ
community-section-members = สมาชิก
community-owner = เจ้าของ
community-bot = บอต
community-departed = โพสต์หลังออกไปแล้ว
community-unannounced = ไม่เคยประกาศการเข้าร่วม
community-members-loading = กำลังโหลดสมาชิก…
community-members-quiet = ยังไม่มีใครพูด สมาชิกจะปรากฏที่นี่เมื่อโพสต์
community-members-no-matches = ไม่พบรายการที่ตรงกัน

## An invite to a community

community-invite-card = คำเชิญเข้าคอมมูนิตี้
community-invite-accept = ตอบรับคำเชิญ
community-invite-decline = ปฏิเสธคำเชิญ
community-invite-from = จาก
community-invite-owner = เจ้าของ
community-invite-sent = ส่งแล้ว
community-invite-received = ได้รับแล้ว
community-invite-expires = หมดอายุ
community-invite-accept-short = ตอบรับ
community-invite-decline-short = ปฏิเสธ

## Why a community step failed

community-not-found = ไม่พบคอมมูนิตี้
community-unknown-channel = ไม่รู้จักช่องคอมมูนิตี้
community-channel-not-found = ไม่พบช่องในคอมมูนิตี้
community-channel-needs-name = ช่องต้องมีชื่อ
community-no-relays = ไม่มีรีเลย์ให้โฮสต์คอมมูนิตี้
community-no-media-servers = ไม่ได้ตั้งค่าเซิร์ฟเวอร์ Blossom
community-first-channel = ลบช่องแรกของคอมมูนิตี้ไม่ได้
community-empty-attachment = ไฟล์แนบว่างเปล่า
# $error is why.
community-signer-unavailable = ผู้ลงนามใช้งานไม่ได้: { $error }
# $error is why.
community-upload-failed = อัปโหลดไม่สำเร็จ: { $error }
