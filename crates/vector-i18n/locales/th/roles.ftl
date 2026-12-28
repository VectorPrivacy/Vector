### th: machine-drafted, awaiting review by native speakers.
### Community roles: the role list, and one role's pages.

## Sections. Each section's .keys are the words a search finds it by, separated by spaces.

roles-section-role-list = รายการบทบาท
    .keys = บทบาท รายการบทบาท ลำดับ ยศ สร้าง สิทธิ์ roles role list order rank create permissions
roles-section-everyone-permissions = สิทธิ์
    .keys = ทุกคน บทบาท สิทธิ์ แบน เตะ จัดการ everyone role permissions ban kick manage
roles-section-role-display = การแสดงผล
    .keys = บทบาท ชื่อ สี การเข้าถึง ช่อง ขอบเขต role name colour color access channel scope
roles-section-role-permissions = สิทธิ์
    .keys = บทบาท สิทธิ์ แบน เตะ จัดการ role permissions ban kick manage
roles-section-role-members = สมาชิก
    .keys = บทบาท สมาชิก ผู้ถือ มอบหมาย ให้ role members holders assign give

## Permissions a role can hold. Each has a name and, in .desc, what it allows.

roles-perm-manage-community = จัดการคอมมูนิตี้
    .desc = เปลี่ยนชื่อ ไอคอน และคำอธิบายของคอมมูนิตี้
roles-perm-manage-channels = จัดการช่อง
    .desc = สร้าง เปลี่ยนชื่อ และลบช่อง
roles-perm-manage-roles = จัดการบทบาท
    .desc = สร้างและแก้ไขบทบาทที่ต่ำกว่าบทบาทของตน และมอบให้สมาชิก
roles-perm-create-invites = สร้างคำเชิญ
    .desc = สร้างลิงก์เชิญและเชิญผู้คนโดยตรง
roles-perm-view-audit-log = ดูบันทึกการตรวจสอบ
    .desc = ดูบันทึกการดำเนินการด้านการดูแลและการจัดการ
roles-perm-kick = เตะสมาชิกออก
    .desc = นำสมาชิกที่ต่ำกว่าออก สมาชิกที่ถูกเตะออกเข้าร่วมใหม่ได้
roles-perm-ban = แบนสมาชิก
    .desc = แบนสมาชิกที่ต่ำกว่า ปิดปากและตัดขาดพวกเขาถาวร
roles-perm-manage-messages = จัดการข้อความ
    .desc = ซ่อนข้อความของสมาชิกที่ต่ำกว่า
roles-perm-pin = ปักหมุดข้อความ
    .desc = ปักหมุดข้อความไว้ในช่องให้ทุกคนเห็น
roles-perm-manage-threads = จัดการเธรด
    .desc = ล็อกโพสต์ และแก้ไขชื่อเรื่องกับแท็กของโพสต์ใดก็ได้
roles-perm-timeout = จำกัดสมาชิกชั่วคราว
    .desc = ปิดปากสมาชิกที่ต่ำกว่าชั่วระยะหนึ่ง
roles-perm-manage-nicknames = จัดการชื่อเล่น
    .desc = เปลี่ยนชื่อเล่นของสมาชิกที่ต่ำกว่า
roles-perm-view-channels = ดูช่อง
    .desc = เห็นช่องและอ่านสิ่งที่โพสต์ในช่อง
roles-perm-view-channels-locks = เมื่อปิดอยู่ ช่องจะกลายเป็นช่องส่วนตัว: อ่านได้เฉพาะบทบาทและสมาชิกที่ช่องอนุญาต
roles-perm-send = ส่งข้อความ
    .desc = โพสต์ในช่อง
roles-perm-threads = ส่งในเธรด
    .desc = ตอบกลับในเธรด
roles-perm-attach = แนบไฟล์
    .desc = แชร์รูปภาพ วิดีโอ และไฟล์
roles-perm-react = เพิ่มรีแอคชัน
    .desc = ส่งรีแอคชันต่อข้อความ
roles-perm-history = อ่านประวัติข้อความ
    .desc = อ่านสิ่งที่โพสต์ก่อนที่จะเห็นช่องได้
roles-perm-connect = เชื่อมต่อ
    .desc = เข้าร่วมการโทร
roles-perm-speak = พูด
    .desc = พูดในการโทร
roles-perm-video = วิดีโอ
    .desc = แชร์กล้องหรือหน้าจอในการโทร
roles-perm-priority = ผู้พูดสำคัญ
    .desc = ให้ได้ยินเหนือคนอื่นขณะพูด
roles-perm-mute = ปิดเสียงสมาชิก
    .desc = ปิดเสียงสมาชิกที่ต่ำกว่าในการโทร
roles-perm-deafen = ปิดการได้ยินของสมาชิก
    .desc = ปิดการได้ยินของสมาชิกที่ต่ำกว่าในการโทร
roles-perm-move = ย้ายสมาชิก
    .desc = ย้ายสมาชิกที่ต่ำกว่าระหว่างการโทร
roles-perm-mention-everyone = กล่าวถึง @everyone
    .desc = แจ้งทุกคนพร้อมกัน และกล่าวถึงบทบาทใดก็ได้
roles-perm-change-nickname = เปลี่ยนชื่อเล่น
    .desc = เลือกชื่อที่ใช้ในคอมมูนิตี้นี้

## The groups the permissions are listed under

roles-group-community = คอมมูนิตี้
roles-group-moderation = การดูแล
roles-group-channels = ช่อง
roles-group-voice = เสียง
roles-group-chat = แชท

## The role list

roles-title = บทบาท
roles-loading = กำลังโหลด...
# Stands in for a channel whose name isn't known
roles-private-channel = ช่องส่วนตัว
# Marks the community's owner at the top of the role list
roles-owner = เจ้าของ
roles-none = ยังไม่มีบทบาท สร้างหนึ่งบทบาทเพื่อเริ่มมอบสิทธิ์ให้สมาชิก
roles-unnamed = บทบาทที่ไม่มีชื่อ
# $count is how many members hold the role.
roles-held = สมาชิก { $count } คน
# Beside @everyone, in place of a count
roles-held-everyone = สมาชิกทั้งหมด
roles-upgrade-title = มีบทบาทแบบใหม่แล้ว
roles-upgrade-text = @everyone สิทธิ์ของช่องและเสียง และบทบาทที่ลบได้ ทุกบทบาทจะย้ายไปด้วย และช่องส่วนตัวยังคงกำหนดว่าใครอ่านได้
roles-upgrade = สลับ
roles-create = สร้างบทบาท
roles-lede = สมาชิกได้รับสิทธิ์ของทุกบทบาทที่ถือ บทบาทหนึ่งจัดการได้เฉพาะบทบาทที่ต่ำกว่า ลำดับจึงสำคัญ: ลากเพื่อจัดเรียง
# $count is how many roles the community has, $max the most it can.
roles-count = { $count } จาก { $max } บทบาท

## One role's pages

roles-back = บทบาททั้งหมด
roles-everyone-lede = สิ่งที่สมาชิกทุกคนมีก่อนมีบทบาทใดๆ บทบาทเพิ่มให้ได้ แต่ลดไม่ได้
roles-custom-colour = สีกำหนดเอง
# The preview of a role that has no name yet
roles-preview-unnamed = บทบาทใหม่
roles-new = บทบาทใหม่
roles-read-only = บทบาทนี้อยู่ที่ระดับเดียวกับหรือสูงกว่าของคุณ คุณจึงดูได้แต่แก้ไขไม่ได้
roles-name = ชื่อบทบาท
roles-colour = สีบทบาท
roles-display-separately = แสดงสมาชิกแยกต่างหาก
    .desc = แสดงสมาชิกของบทบาทนี้ใต้ชื่อบทบาทในรายชื่อสมาชิก
roles-mentionable = ให้ทุกคนกล่าวถึงบทบาทนี้ได้
    .desc = มิฉะนั้นเฉพาะสมาชิกที่กล่าวถึง @everyone ได้เท่านั้นที่แจ้งบทบาทนี้ได้
roles-access = การเข้าถึง
roles-access-every-channel = ทุกช่อง
# A choice scoping a new role to one private channel. $channel is its name, after its # sign.
roles-access-only = เฉพาะ #{ $channel }
roles-access-hint = บทบาทที่จำกัดขอบเขตไว้กับช่องส่วนตัวคือรายชื่อผู้เข้าถึงของช่องนั้น การถือบทบาทนี้คือสิ่งที่ทำให้อ่านในช่องนั้นได้ เปลี่ยนไม่ได้หลังสร้างบทบาทแล้ว
# $channel is the private channel's name, after its # sign.
roles-access-scoped = เฉพาะ #{ $channel } การถือบทบาทนี้คือสิ่งที่ทำให้อ่านช่องนั้นได้
roles-access-everywhere = ทุกช่อง
roles-permissions-lede = คุณเปิดได้เฉพาะสิทธิ์ที่คุณถืออยู่เอง
roles-all-hold = ทุกคนถือบทบาทนี้อยู่แล้ว
roles-no-matches = ไม่พบรายการที่ตรงกัน
roles-cancel = ยกเลิก
roles-adding = กำลังเพิ่ม...
roles-add = เพิ่ม
# $count is how many picked members the button adds.
roles-add-count = เพิ่ม { $count }
roles-nobody = ยังไม่มีใครถือบทบาทนี้
roles-remove = นำออกจากบทบาท
roles-members = สมาชิก
roles-add-members = เพิ่มสมาชิก
roles-delete = ลบบทบาท

## Deleting a role, and switching a community to the new roles

# A new role's name until it's given one.
roles-new-name = บทบาทใหม่
# Stands in for a role with no name in roles-delete-text.
roles-this-role = บทบาทนี้
roles-delete-title = ลบบทบาท
# $name is the role's name; $holders is how many members hold it.
roles-delete-text = { $holders ->
    [0] ลบ { $name } หรือไม่? การกระทำนี้ย้อนกลับไม่ได้
   *[other] ลบ { $name } หรือไม่? สมาชิก { $holders } คนที่ถือบทบาทนี้จะสูญเสียสิทธิ์ของบทบาท การกระทำนี้ย้อนกลับไม่ได้
}
roles-switch-title = สลับไปใช้บทบาทแบบใหม่
roles-switch-text = เพิ่ม @everyone สิทธิ์ของช่อง และการลบบทบาท ทุกบทบาทจะย้ายไปด้วย สมาชิกที่ใช้ Vector รุ่นเก่าจะคงบทบาทแบบก่อนสลับ และจะไม่เห็นการเปลี่ยนแปลงภายหลังจนกว่าจะอัปเดต
roles-switch = สลับ
roles-name-required = บทบาทต้องมีชื่อ
roles-change-failed = เปลี่ยนบทบาทไม่สำเร็จ
roles-holders-failed = เปลี่ยนผู้ถือบทบาทนี้ไม่สำเร็จ
