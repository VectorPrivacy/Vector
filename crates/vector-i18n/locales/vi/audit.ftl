### vi: machine-drafted, awaiting review by native speakers.
### A community's Audit Log: each entry as a sentence, the details it opens to, and the filter.

## The filter

audit-family-all = Tất cả hành động
audit-family-community = Cộng đồng
audit-family-roles = Vai trò
audit-family-members = Thành viên
audit-family-channels = Kênh
audit-family-messages = Tin nhắn
audit-family-voice = Thoại

## Names standing in for what can't be named

audit-someone = Ai đó
audit-deleted-role = một vai trò đã xóa
audit-private-channel = một kênh riêng tư
audit-unknown-category = một danh mục
audit-permission-unknown = Quyền { $bit }

## Sentences

audit-community-create = { $actor } đã tạo cộng đồng
audit-community-update = { $actor } đã cập nhật cộng đồng
audit-roles-activate = { $actor } đã chuyển cộng đồng sang hệ thống vai trò mới
audit-everyone-update = { $actor } đã thay đổi quyền của vai trò { $role }
audit-role-create = { $actor } đã tạo vai trò { $role }
audit-role-update = { $actor } đã cập nhật vai trò { $role }
audit-role-delete = { $actor } đã xóa vai trò { $role }
audit-member-role-give = { $actor } đã cấp vai trò { $role } cho { $member }
audit-member-role-take = { $actor } đã gỡ vai trò { $role } của { $member }
audit-member-roles-update = { $actor } đã thay đổi vai trò của { $member }
audit-member-ban = { $actor } đã cấm { $member }
audit-member-unban = { $actor } đã bỏ cấm { $member }
audit-banlist-update = { $actor } đã cập nhật danh sách cấm
audit-member-kick = { $actor } đã đuổi { $member }
audit-member-timeout = { $actor } đã tạm cấm chat { $member }
audit-member-timeout-until = { $actor } đã tạm cấm chat { $member } đến { $until }
audit-member-timeout-remove = { $actor } đã gỡ tạm cấm chat cho { $member }
audit-nick-set-own = { $actor } đã đổi biệt danh của mình thành { $nick }
audit-nick-set = { $actor } đã đổi biệt danh của { $member } thành { $nick }
audit-nick-remove-own = { $actor } đã xóa biệt danh của mình
audit-nick-remove = { $actor } đã xóa biệt danh của { $member }
audit-channel-create = { $actor } đã tạo kênh { $channel }
audit-channel-create-private = { $actor } đã tạo kênh riêng tư { $channel }
audit-channel-create-voice = { $actor } đã tạo kênh thoại { $channel }
audit-channel-create-private-voice = { $actor } đã tạo kênh thoại riêng tư { $channel }
audit-channel-update = { $actor } đã cập nhật { $channel }
audit-channel-delete = { $actor } đã xóa kênh { $channel }
audit-category-create = { $actor } đã tạo danh mục { $category }
audit-category-update = { $actor } đã cập nhật danh mục { $category }
audit-category-delete = { $actor } đã xóa danh mục { $category }
audit-overwrite-create = { $actor } đã đặt quyền cho { $target } trong { $channel }
audit-overwrite-update = { $actor } đã thay đổi quyền của { $target } trong { $channel }
audit-overwrite-delete = { $actor } đã bỏ các quyền riêng của { $target } trong { $channel }
audit-channel-sync = { $actor } đã đồng bộ { $channel } với { $category }
audit-channel-unsync = { $actor } đã ngừng đồng bộ { $channel } với danh mục
audit-message-pin = { $actor } đã ghim một tin nhắn của { $author } trong { $channel }
audit-message-unpin = { $actor } đã bỏ ghim một tin nhắn của { $author } trong { $channel }
audit-pins-update = { $actor } đã thay đổi tin nhắn ghim trong { $channel }
audit-message-delete = { $actor } đã xóa một tin nhắn của { $author } trong { $channel }
audit-invite-create = { $count ->
    [1] { $actor } đã tạo một liên kết mời
   *[other] { $actor } đã tạo { $count } liên kết mời
}
audit-invite-delete = { $count ->
    [1] { $actor } đã thu hồi một liên kết mời
   *[other] { $actor } đã thu hồi { $count } liên kết mời
}
audit-keys-lockdown = { $actor } đã khóa khẩn cấp cộng đồng và đổi khóa
audit-keys-rotate = { $actor } đã đổi khóa của cộng đồng
audit-voice-mute = { $actor } đã tắt mic của { $member } trong { $channel }
audit-voice-unmute = { $actor } đã bật lại mic của { $member } trong { $channel }
audit-voice-deafen = { $actor } đã tắt âm thanh của { $member } trong { $channel }
audit-voice-undeafen = { $actor } đã bật lại âm thanh của { $member } trong { $channel }
audit-voice-move = { $actor } đã chuyển { $member } sang { $channel }
audit-voice-disconnect = { $actor } đã ngắt kết nối { $member } khỏi { $channel }
audit-unknown = { $actor } đã thực hiện một thay đổi

## Details, one line each

audit-view-chat = Văn bản
audit-view-voice = Thoại
audit-view-forum = Diễn đàn
audit-colour-none = không có
audit-detail-rename = Tên: { $old } → { $new }
audit-detail-name = Tên: { $new }
audit-detail-description = Đã thay đổi mô tả
audit-detail-description-removed = Đã xóa mô tả
audit-detail-topic = Chủ đề: { $topic }
audit-detail-topic-removed = Đã xóa chủ đề
audit-detail-icon-added = Đã thêm biểu tượng
audit-detail-icon-removed = Đã xóa biểu tượng
audit-detail-icon-changed = Đã đổi biểu tượng
audit-detail-banner-added = Đã thêm ảnh bìa
audit-detail-banner-removed = Đã xóa ảnh bìa
audit-detail-banner-changed = Đã đổi ảnh bìa
audit-detail-landing = Thành viên mới sẽ vào { $channel } trước tiên
audit-detail-landing-default = Thành viên mới sẽ vào kênh mặc định trước tiên
audit-detail-system-off = Đã tắt thông báo tham gia và rời đi
audit-detail-system = Thông báo tham gia và rời đi được gửi vào { $channel }
audit-detail-system-default = Thông báo tham gia và rời đi được gửi vào kênh mặc định
audit-detail-relay-added = Đã thêm relay { $relay }
audit-detail-relay-removed = Đã xóa relay { $relay }
audit-detail-voice-relay-added = Đã thêm relay thoại { $relay }
audit-detail-voice-relay-removed = Đã xóa relay thoại { $relay }
audit-detail-recolour = Màu: { $old } → { $new }
audit-detail-colour = Màu: { $new }
audit-detail-permissions = Quyền: { $list }
audit-detail-granted = Đã cấp: { $list }
audit-detail-revoked = Đã gỡ: { $list }
audit-detail-allowed = Cho phép: { $list }
audit-detail-unallowed = Không còn cho phép: { $list }
audit-detail-denied = Từ chối: { $list }
audit-detail-undenied = Không còn từ chối: { $list }
audit-detail-position = Đã đổi vị trí trong danh sách
audit-detail-display = Hiện thành nhóm riêng trong danh sách thành viên
audit-detail-display-off = Không còn hiện thành nhóm riêng trong danh sách thành viên
audit-detail-mentionable = Ai cũng nhắc đến được
audit-detail-mentionable-off = Không còn cho mọi người nhắc đến
audit-detail-view = Loại: { $old } → { $new }
audit-detail-private = Đã chuyển sang riêng tư
audit-detail-moved = Đã chuyển sang { $category }
audit-detail-uncategorised = Đã chuyển ra khỏi danh mục
audit-detail-role-added = Đã thêm { $role }
audit-detail-role-removed = Đã gỡ { $role }
audit-detail-no-roles = Không có vai trò nào
audit-detail-roles = Có { $roles }
audit-detail-renick = Biệt danh: { $old } → { $new }
audit-detail-nick-removed = Trước đó là { $old }
audit-detail-no-bans = Không ai bị cấm
audit-detail-bans = Bị cấm: { $members }
audit-detail-partial = Các thay đổi trước đó đã được gộp lại khi cộng đồng đổi khóa, nên không biết mục này đã thay đổi gì.

## When an entry happened

audit-just-now = Vừa xong
audit-minutes-ago = { $count ->
    [1] 1 phút trước
   *[other] { $count } phút trước
}
audit-today-at = Hôm nay lúc { $time }
audit-yesterday-at = Hôm qua lúc { $time }
