### vi: machine-drafted, awaiting review by native speakers.

moderation-title = Kiểm duyệt
moderation-unnamed = Cộng đồng
moderation-epoch = Thế hệ khóa { $epoch }
moderation-close = Đóng
moderation-tab-members = Thành viên
moderation-tab-policies = Quy tắc
moderation-search = Tìm thành viên...

moderation-ago-unknown = không rõ
moderation-ago-seconds = { $count } giây
moderation-ago-minutes = { $count } phút
moderation-ago-hours = { $count } giờ
moderation-ago-days = { $count } ngày
moderation-ago-years = { NUMBER($count, minimumFractionDigits: 1, maximumFractionDigits: 1) } năm

moderation-raid = Raid: { $count } tài khoản bị gắn cờ.
moderation-raid-cohort = { $count } tài khoản đã đăng “{ $sample }”.
moderation-raid-burst = { $count } tài khoản vào cộng đồng cách nhau chưa đến { $span }.
moderation-raid-unticked = Những người này đã được bỏ chọn sẵn, tức là họ sẽ bị xóa.
moderation-publishing = Đang gửi lên mạng. Hãy để nguyên màn hình này cho đến khi xong.

moderation-stat-members = Thành viên
moderation-stat-trusted = Đáng tin cậy
moderation-stat-staff = Quản lý
moderation-stat-flagged = Bị gắn cờ

moderation-filter-all = Tất cả
moderation-filter-removing = Sẽ xóa
moderation-filter-staying = Ở lại
moderation-kept-note = Mặc định ai cũng được giữ lại. Bỏ chọn một người để loại họ ra ở lần đổi khóa tới.
moderation-no-match = Không có thành viên nào phù hợp.
moderation-protected = Được bảo vệ
moderation-badge-owner = Chủ sở hữu
moderation-badge-you = Bạn
moderation-badge-staff = Quản lý
moderation-badge-regular = Thành viên quen
moderation-badge-check = Cần kiểm tra
moderation-meta-here = đã tham gia <b>{ $age }</b>
moderation-meta-age-unknown = không rõ tham gia từ khi nào
moderation-meta-messages = <b>{ $count }</b> tin
moderation-meta-distinct = <b>{ $count }</b> tin khác nhau
moderation-meta-via = qua { $label }

moderation-staying = <b>{ $count }</b> ở lại
moderation-removing = <b>{ $count }</b> sẽ xóa
moderation-banlist = danh sách cấm { $count }/{ $max }
moderation-revoke = Thu hồi { $count } lời mời
moderation-no-invites = Không có liên kết mời nào
moderation-remove-rotate = Xóa { $count } người và đổi khóa
moderation-rotate = Đổi khóa
moderation-ban-rotate-count = Cấm { $count } người và đổi khóa
moderation-ban-rotate = Cấm và đổi khóa
moderation-banlist-full = Danh sách cấm chứa tối đa { $max } người, hiện chỉ còn { $room } chỗ. Hãy dùng cách đổi khóa: không giới hạn số người.

moderation-revoke-title = Thu hồi tất cả liên kết mời
moderation-revoke-text = Thu hồi { $count } liên kết mời công khai? Ai đang giữ liên kết sẽ không vào được nữa. Thành viên hiện tại không bị ảnh hưởng.
moderation-remove-title = Xóa thành viên và đổi khóa
moderation-remove-text = Xóa { $count } thành viên khỏi cộng đồng, rồi tạo bộ khóa mới mà chỉ { $kept } người còn lại nhận được. Những người bị xóa sẽ biến mất khỏi danh sách thành viên và mất quyền truy cập, nhưng không bị cấm.
moderation-remove-slow = Mỗi thành viên cần một lệnh xóa riêng, nên xử lý { $count } người sẽ mất một lúc.
moderation-rotate-title = Đổi khóa
moderation-rotate-text = Tạo bộ khóa mới cho tất cả những người đang ở trong cộng đồng. Hãy dùng khi liên kết mời bị lộ nhưng mọi thành viên đều là người thật.
moderation-links-live = Vẫn còn { $count } liên kết mời dùng được. Ai đang giữ liên kết có thể vào lại ngay sau khi bạn làm việc này. Hãy thu hồi trước.
moderation-ban-title = Cấm và đổi khóa
moderation-ban-text = Cấm { $count } thành viên và đổi khóa để loại họ ra. Họ sẽ vào danh sách cấm, mất mọi vai trò và không thể tham gia lại cho đến khi được bỏ cấm.

moderation-revoking = Đang thu hồi liên kết mời…
moderation-revoked = Đã thu hồi { $count } liên kết mời
moderation-revoked-some = Đã thu hồi { $count }, { $failed } không thu hồi được
moderation-revoke-failed = Không thu hồi được
moderation-banning = Đang cấm { $count } người…
moderation-removing-progress = Đang xóa { $done }/{ $total }
moderation-removing-percent = { $percent }%. Hãy để nguyên màn hình này cho đến khi xong.
moderation-rotating = Đang đổi khóa…
moderation-banned = Đã cấm { $count } người và đổi khóa.
moderation-removed = Đã xóa { $count } người và đổi khóa.
moderation-removed-refused = Đã xóa { $count } người và đổi khóa. { $refused } trường hợp bị từ chối.
moderation-rotated = Đã đổi khóa.
moderation-ban-failed = Không cấm được
moderation-ban-unrotated = Đã cấm, nhưng khóa CHƯA được đổi
moderation-ban-unrotated-text = { $count } tài khoản đã bị cấm và không nhắn tin được. Tuy vậy, họ vẫn giữ khóa hiện tại và ĐỌC được tin nhắn cho đến khi khóa được đổi. Hãy dùng Đổi khóa để hoàn tất.
moderation-remove-failed = Không xóa xong được
moderation-no-data = Không có dữ liệu kiểm duyệt.
