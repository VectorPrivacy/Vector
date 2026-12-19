### vi: machine-drafted, awaiting review by native speakers.
### Vietnamese strings for the chat view.

## Date dividers in the message timeline

day-today = Hôm nay
day-yesterday = Hôm qua

## Typing

typing-dm = Đang nhập...
typing-group = { $count ->
    [1] { $first } đang nhập...
    [2] { $first } và { $second } đang nhập...
    [3] { $first }, { $second } và { $third } đang nhập...
   *[other] Nhiều người đang nhập...
}
typing-strip = { $count ->
    [1] <b>{ $first }</b> đang nhập
    [2] <b>{ $first }</b> và <b>{ $second }</b> đang nhập
    [3] <b>{ $first }</b>, <b>{ $second }</b> và <b>{ $third }</b> đang nhập
   *[other] Nhiều người đang nhập
}

## Messages shown collapsed

hidden-blocked = Tin nhắn đã chặn
hidden-unauthorized = Người đăng không được phép
hidden-no-send = Đăng ở nơi họ không thể gửi
hidden-timed-out = Gửi khi đang bị tạm khóa chat
hidden-blocked-run = { $count ->
   *[other] { $count } tin nhắn đã chặn
}
hidden-hide = { $what } · Ẩn

## Membership and chat events

system-left = <b>{ $name }</b> đã rời đi
system-joined = <b>{ $name }</b> đã tham gia
system-joined-via = <b>{ $name }</b> đã tham gia qua { $link }
system-removed = <b>{ $name }</b> đã bị xóa
system-wallpaper-changed = { $count ->
    [1] <b>{ $name }</b> đã đổi hình nền
   *[other] <b>{ $name }</b> đã đổi hình nền { $count } lần
}
system-wallpaper-removed = { $count ->
    [1] <b>{ $name }</b> đã xóa hình nền
   *[other] <b>{ $name }</b> đã xóa hình nền { $count } lần
}
system-pins-modified = { $count ->
    [1] <b>{ $name }</b> đã chỉnh sửa các ghim
   *[other] <b>{ $name }</b> đã chỉnh sửa các ghim { $count } lần
}
system-timer-set = <b>{ $name }</b> đặt Hẹn giờ tự hủy thành { $duration }
system-timer-off = <b>{ $name }</b> đã tắt Hẹn giờ tự hủy
system-via-tip = Liên kết mời của { $name }

## Why the composer can't send

compose-lock-blocked = Bỏ chặn để gửi tin nhắn
compose-lock-dissolved = Cộng đồng này đã bị giải tán.
compose-lock-no-permission = Bạn không thể gửi tin nhắn trong kênh này
compose-lock-key-pending = Khóa đăng bài ở đây đang được gửi đến bạn
compose-lock-timed-out = Bạn bị tạm khóa chat đến { $until }

## What closes the timeline

chat-end-blocked = Đã chặn: bạn sẽ không nhận tin nhắn mới từ họ
chat-end-dissolved = Cộng đồng này đã bị chủ sở hữu giải tán.
chat-end-dissolved-named = { $name } đã bị chủ sở hữu giải tán.

## A chat's wallpaper

wallpaper-remove-title = Xóa hình nền?
wallpaper-remove-text = Thao tác này sẽ xóa hình nền và quay về giao diện mặc định. Thay đổi được đồng bộ tới liên hệ của bạn và các thiết bị khác của bạn.
wallpaper-uploading = Đang tải lên…
wallpaper-uploading-percent = Đang tải lên… { $percent }%

## Blocking someone from a chat

block-user-title = Chặn người dùng
block-user-text = Bạn có chắc muốn chặn người dùng này không? Bạn sẽ không nhận được tin nhắn riêng từ họ nữa.

## Titles of the popup when a notification setting couldn't be saved

chat-notify-failed = Cài đặt thông báo
chat-mute-failed = Tắt tiếng

## Jumping to the first unread message

unread-jump-syncing = Đang đồng bộ…
unread-jump-syncing-percent = Đang đồng bộ… { $percent }%
unread-jump-unreachable = Không thể đến tin nhắn chưa đọc đầu tiên.

## A custom emoji that didn't load

emoji-unavailable-title = Emoji không khả dụng
emoji-unavailable-text = Không thể tải emoji này (máy chủ có thể đang ngoại tuyến, hoặc tệp đã bị xóa).
emoji-unavailable-why = Không thể tải emoji này ({ $why }).

## Blocking and unblocking

block-user-done = Đã chặn người dùng
unblock-user-done = Đã bỏ chặn người dùng
unblock-user-title = Bỏ chặn người dùng
unblock-user-text = Bạn có chắc muốn bỏ chặn { $name } không?
request-accept-failed = Chấp nhận không thành công
wallpaper-remove-failed = Chưa xóa được hình nền
wallpaper-processing = Đang xử lý hình ảnh...
wallpaper-bad-image = Không thể dùng hình ảnh đó
wallpaper-edit-mode = Chế độ chỉnh sửa đang bật.
wallpaper-static-title = Chỉ hỗ trợ hình nền tĩnh
wallpaper-static-text = Hình nền của Vector không chuyển động. Chúng tôi đã lấy khung hình đầu tiên của ảnh bạn chọn để dùng thay thế.
wallpaper-hidden-title = Hình nền chat
wallpaper-hidden-text = Hình nền của bạn đã được đặt. Nếu muốn nhìn thấy, hãy bật <b>Cài đặt → Hiển thị → Hình nền chat</b>.
wallpaper-not-sent = Chưa gửi được hình nền

## A chat's header

chat-notes = Ghi chú
chat-notes-subtitle = Ghi chú mã hóa cho chính bạn
chat-call = Gọi
chat-options = Tùy chọn chat
chat-menu-self-destruct = Hẹn giờ tự hủy
chat-menu-auto-translate = Tự động dịch
chat-menu-edit-channel = Chỉnh sửa kênh
chat-menu-wallpaper-change = Đổi hình nền
chat-menu-wallpaper-remove = Xóa hình nền

## How long new messages last

self-destruct-permanent = Vĩnh viễn
self-destruct-channel = Hẹn giờ của kênh ({ $duration })
self-destruct-years = { $count ->
   *[other] { $count } năm
}
self-destruct-weeks = { $count ->
   *[other] { $count } tuần
}
self-destruct-days = { $count ->
   *[other] { $count } ngày
}
self-destruct-hours = { $count ->
   *[other] { $count } giờ
}
self-destruct-minutes = { $count ->
   *[other] { $count } phút
}
self-destruct-seconds = { $count ->
   *[other] { $count } giây
}

## The timeline

chat-timeline = Tin nhắn
day-divider = <b>{ $day }</b>, { $time }
history-loading = Đang tải tin nhắn cũ hơn…
history-failed = Không thể tải tin nhắn cũ hơn
history-retry = Thử lại
chat-unread-divider = Mới
chat-start-channel-title = Chào mừng đến với #{ $name }
chat-start-channel = Đây là phần đầu của kênh.
chat-start-channel-alone = Đây là phần đầu tiên của kênh, hãy chào mọi người nhé! 👋
chat-start-limited = Đây là phần đầu lịch sử của bạn.
chat-start-notes = Đây là phần đầu ghi chú của bạn.
chat-start-dm = Đây là phần đầu cuộc trò chuyện của bạn.
unread-jump-lots = Có rất nhiều lịch sử chưa đọc: tiếp tục tải?
unread-jump-count = { NUMBER($count) }+ tin nhắn mới

## A message request

request-title = Yêu cầu tin nhắn
request-load-pictures = Chấp nhận để tải media và hồ sơ
request-load = Chấp nhận để tải media
request-block = Chặn
request-accept = Chấp nhận
emoji-why-cancelled = Đã hủy
emoji-why-not-found = Không tìm thấy
emoji-why-invalid = Hình ảnh không hợp lệ
emoji-why-too-large = Hình ảnh quá lớn
emoji-why-no-cache = Không có thư mục bộ nhớ đệm
emoji-why-bad-url = URL emoji không hợp lệ
emoji-why-integrity = Hình ảnh không qua được bước kiểm tra toàn vẹn
wallpaper-blur = Làm mờ
wallpaper-brightness = Độ sáng

## Who reacted

react-by-1 = được { $a } thả biểu cảm
react-by-2 = được { $a } và { $b } thả biểu cảm
react-by-3 = được { $a }, { $b } và { $c } thả biểu cảm
react-by-more = { $count ->
   *[other] được { $a }, { $b }, { $c } và { $count } người khác thả biểu cảm
}
react-details = Nhấp chuột phải để xem chi tiết

## The button back to the newest message

jump-present = Về tin nhắn mới nhất
jump-new = { $count ->
   *[other] { $count } tin nhắn mới
}
jump-new-many = 99+ tin nhắn mới
share-choose-chat = Chọn chat để chuyển tiếp
