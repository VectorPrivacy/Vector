### vi: machine-drafted, awaiting review by native speakers.

moderation-title = Kiểm duyệt
moderation-unnamed = Cộng đồng
moderation-epoch = Kỷ nguyên { $epoch }
moderation-close = Đóng
moderation-tab-members = Thành viên
moderation-tab-policies = Chính sách
moderation-search = Tìm thành viên...

moderation-ago-unknown = không rõ
moderation-ago-seconds = { $count }s
moderation-ago-minutes = { $count }p
moderation-ago-hours = { $count }h
moderation-ago-days = { $count }ng
moderation-ago-years = { NUMBER($count, minimumFractionDigits: 1, maximumFractionDigits: 1) } năm

moderation-raid = { $count ->
   *[other] Raid: { $count } tài khoản bị gắn cờ.
}
moderation-raid-cohort = { $count } tài khoản đăng “{ $sample }”.
moderation-raid-burst = { $count } tài khoản tham gia trong vòng { $span } của nhau.
moderation-raid-unticked = Họ bắt đầu ở trạng thái bỏ chọn, nên họ là những người sẽ bị xóa.
moderation-publishing = Đang đăng. Hãy để mở cho đến khi xong.

moderation-stat-members = Thành viên
moderation-stat-trusted = Tin cậy
moderation-stat-staff = Quản lý
moderation-stat-flagged = Bị gắn cờ

moderation-filter-all = Tất cả
moderation-filter-removing = Sẽ xóa
moderation-filter-staying = Sẽ ở lại
moderation-kept-note = Mặc định mọi người đều được giữ lại. Bỏ chọn ai đó để cắt họ ở lần xoay khóa tiếp theo.
moderation-no-match = Không có thành viên phù hợp.
moderation-protected = Được bảo vệ
moderation-badge-owner = Chủ sở hữu
moderation-badge-you = Bạn
moderation-badge-staff = Quản lý
moderation-badge-regular = Thường xuyên
moderation-badge-check = Kiểm tra
moderation-meta-here = đã ở đây <b>{ $age }</b>
moderation-meta-age-unknown = chưa rõ thời gian
moderation-meta-messages = <b>{ $count }</b> tin
moderation-meta-distinct = <b>{ $count }</b> khác nhau
moderation-meta-via = qua { $label }

moderation-staying = <b>{ $count }</b> ở lại
moderation-removing = <b>{ $count }</b> sẽ xóa
moderation-banlist = danh sách cấm { $count }/{ $max }
moderation-revoke = Thu hồi { $count } lời mời
moderation-no-invites = Không có liên kết mời
moderation-remove-rotate = Xóa { $count } và xoay khóa
moderation-rotate = Xoay khóa
moderation-ban-rotate-count = Cấm { $count } và xoay khóa
moderation-ban-rotate = Cấm và xoay khóa
moderation-banlist-full = { $room ->
   *[other] Danh sách cấm chứa tối đa { $max }; chỉ còn { $room } chỗ trống. Hãy xoay khóa thay thế: không có giới hạn.
}

moderation-revoke-title = Thu hồi mọi liên kết mời
moderation-revoke-text = { $count ->
   *[other] Gỡ { $count } liên kết mời công khai? Ai đang giữ liên kết sẽ không thể tham gia nữa. Thành viên hiện tại không bị ảnh hưởng.
}
moderation-remove-title = Xóa thành viên và xoay khóa
moderation-remove-text = { $count ->
   *[other] Xóa { $count } thành viên khỏi cộng đồng, rồi tạo kỷ nguyên mới mà chỉ { $kept } người còn lại theo được. Họ bị loại khỏi danh sách thành viên của mọi người và mất quyền truy cập, nhưng không bị cấm.
}
moderation-remove-slow = Việc này đăng một lệnh xóa cho mỗi thành viên, nên { $count } thành viên sẽ mất một lúc.
moderation-rotate-title = Xoay khóa
moderation-rotate-text = Tạo kỷ nguyên mới cho tất cả người đang ở trong cộng đồng. Dùng khi liên kết mời bị lộ nhưng mọi thành viên đều là thật.
moderation-links-live = { $count ->
   *[other] { $count } liên kết mời vẫn còn hiệu lực. Ai đang giữ liên kết có thể tham gia lại ngay sau đó. Hãy thu hồi trước.
}
moderation-ban-title = Cấm và xoay khóa
moderation-ban-text = { $count ->
   *[other] Cấm { $count } thành viên và xoay khóa xung quanh họ. Họ được thêm vào danh sách cấm, bị gỡ mọi vai trò và không thể tham gia lại cho đến khi được bỏ cấm.
}

moderation-revoking = Đang thu hồi liên kết mời…
moderation-revoked = Đã thu hồi { $count } liên kết mời
moderation-revoked-some = Đã thu hồi { $count }, { $failed } thất bại
moderation-revoke-failed = Không thể thu hồi
moderation-banning = Đang cấm { $count }…
moderation-removing-progress = Đang xóa { $done }/{ $total }
moderation-removing-percent = { $percent }% — hãy để mở cho đến khi xong.
moderation-rotating = Đang xoay khóa…
moderation-banned = Đã cấm { $count } và xoay khóa.
moderation-removed = Đã xóa { $count } và xoay khóa.
moderation-removed-refused = Đã xóa { $count } và xoay khóa. { $refused } từ chối.
moderation-rotated = Đã xoay khóa.
moderation-ban-failed = Không thể cấm
moderation-ban-unrotated = Đã cấm, nhưng khóa CHƯA được xoay
moderation-ban-unrotated-text = { $count ->
   *[other] { $count } tài khoản đã bị cấm và không thể đăng bài. Họ vẫn giữ khóa hiện tại và có thể ĐỌC cho đến khi xoay khóa xong. Dùng Xoay khóa để hoàn tất.
}
moderation-remove-failed = Không thể hoàn tất việc xóa
moderation-no-data = Không có dữ liệu kiểm duyệt.
