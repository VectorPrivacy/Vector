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
   *[other] { $count } người đang nhập
}
doing-recording = <b>{ $name }</b> đang ghi âm tin nhắn thoại
doing-recording-short = <b>{ $name }</b> đang ghi âm
doing-sending-file = <b>{ $name }</b> đang gửi tệp
doing-sending-image = <b>{ $name }</b> đang gửi ảnh
doing-sending-video = <b>{ $name }</b> đang gửi video
doing-sending-audio = <b>{ $name }</b> đang gửi tệp âm thanh
doing-sending-voice = <b>{ $name }</b> đang gửi tin nhắn thoại
doing-and-others = { $said }, { $count ->
   *[other] thêm { $count } người đang nhập
}
doing-as-yapping = <b>{ $name }</b> đang lải nhải
doing-as-scribing = <b>{ $name }</b> đang viết sớ
doing-as-pondering = <b>{ $name }</b> đang trầm ngâm
doing-as-waffling = <b>{ $name }</b> đang lan man
doing-as-spilling-tea = <b>{ $name }</b> đang hóng drama
doing-as-ranting = <b>{ $name }</b> đang xả giận
doing-as-cooking = <b>{ $name }</b> đang xào nấu
doing-as-scheming = <b>{ $name }</b> đang bày mưu
doing-as-strongly-debating = <b>{ $name }</b> đang cãi hăng
doing-as-daydreaming = <b>{ $name }</b> đang mơ mộng
doing-as-overthinking = <b>{ $name }</b> đang nghĩ quá
doing-as-typing-with-paws = <b>{ $name }</b> gõ bằng chân mèo
doing-words-typing = đang nhập
doing-words-yapping = đang lải nhải
doing-words-scribing = đang viết sớ
doing-words-pondering = đang trầm ngâm
doing-words-waffling = đang lan man
doing-words-spilling-tea = đang hóng drama
doing-words-ranting = đang xả giận
doing-words-cooking = đang xào nấu
doing-words-scheming = đang bày mưu
doing-words-strongly-debating = đang cãi hăng
doing-words-daydreaming = đang mơ mộng
doing-words-overthinking = đang nghĩ quá
doing-words-typing-with-paws = gõ bằng chân mèo
doing-own-hint = đang tính chuyện trả thù
doing-preview-recording = Đang ghi âm tin nhắn thoại...
doing-preview-file = Đang gửi tệp...
doing-preview-image = Đang gửi ảnh...
doing-preview-video = Đang gửi video...
doing-preview-audio = Đang gửi tệp âm thanh...
doing-preview-voice = Đang gửi tin nhắn thoại...

## Messages shown collapsed

hidden-blocked = Tin nhắn đã chặn
hidden-unauthorized = Người đăng không có quyền
hidden-no-send = Đăng ở nơi không được phép
hidden-timed-out = Gửi khi đang bị tạm cấm chat
hidden-blocked-run = { $count ->
   *[other] { $count } tin nhắn đã chặn
}
hidden-hide = { $what } · Ẩn

## Membership and chat events

system-left = <b>{ $name }</b> đã rời đi
system-joined = <b>{ $name }</b> đã tham gia
system-joined-via = <b>{ $name }</b> đã tham gia qua { $link }
system-removed = <b>{ $name }</b> đã bị đưa ra khỏi cộng đồng
system-wallpaper-changed = { $count ->
    [1] <b>{ $name }</b> đã đổi hình nền
   *[other] <b>{ $name }</b> đã đổi hình nền { $count } lần
}
system-wallpaper-removed = { $count ->
    [1] <b>{ $name }</b> đã xóa hình nền
   *[other] <b>{ $name }</b> đã xóa hình nền { $count } lần
}
system-pins-modified = { $count ->
    [1] <b>{ $name }</b> đã thay đổi tin nhắn ghim
   *[other] <b>{ $name }</b> đã thay đổi tin nhắn ghim { $count } lần
}
system-hide-title = { $count ->
    [1] Ẩn tin nhắn hệ thống này?
   *[other] Ẩn { $count } tin nhắn hệ thống này?
}
system-hide-text = { $count ->
    [1] Ẩn vĩnh viễn tin nhắn hệ thống này với mọi người trong cộng đồng. Không thể hoàn tác.
   *[other] Ẩn vĩnh viễn các tin nhắn hệ thống này với mọi người trong cộng đồng. Không thể hoàn tác.
}
system-timer-set = <b>{ $name }</b> đã đặt Hẹn giờ tự hủy thành { $duration }
system-timer-off = <b>{ $name }</b> đã tắt Hẹn giờ tự hủy
system-via-tip = Liên kết mời của { $name }

## Why the composer can't send

compose-lock-blocked = Bỏ chặn để gửi tin nhắn
compose-lock-dissolved = Cộng đồng này đã giải tán.
compose-lock-no-permission = Bạn không có quyền gửi tin nhắn trong kênh này
compose-lock-key-pending = Đang chờ khóa để bạn đăng được ở đây
compose-lock-timed-out = Bạn bị tạm cấm chat đến { $until }

## What closes the timeline

chat-end-blocked = Đã chặn: bạn sẽ không nhận được tin nhắn mới từ người này
chat-end-dissolved = Cộng đồng này đã bị chủ sở hữu giải tán.
chat-end-dissolved-named = { $name } đã bị chủ sở hữu giải tán.

## A chat's wallpaper

wallpaper-remove-title = Xóa hình nền?
wallpaper-remove-text = Hình nền sẽ bị xóa và trở về giao diện mặc định. Người trò chuyện cùng bạn và các thiết bị khác của bạn cũng sẽ thấy thay đổi này.
wallpaper-uploading = Đang tải lên…
wallpaper-uploading-percent = Đang tải lên… { $percent }%

## Blocking someone from a chat

block-user-title = Chặn người dùng
block-user-text = Bạn có chắc muốn chặn người dùng này không? Bạn sẽ không nhận được tin nhắn riêng từ họ nữa.

## Titles of the popup when a notification setting couldn't be saved

chat-notify-failed = Cài đặt thông báo
chat-mute-failed = Tắt thông báo

## Jumping to the first unread message

unread-jump-syncing = Đang đồng bộ…
unread-jump-syncing-percent = Đang đồng bộ… { $percent }%
unread-jump-unreachable = Không chuyển đến được tin nhắn chưa đọc đầu tiên.

## A custom emoji that didn't load

emoji-unavailable-title = Không xem được emoji
emoji-unavailable-text = Không tải được emoji này (có thể máy chủ đang ngoại tuyến hoặc tệp đã bị xóa).
emoji-unavailable-why = Không tải được emoji này ({ $why }).

## Blocking and unblocking

block-user-done = Đã chặn người dùng
unblock-user-done = Đã bỏ chặn người dùng
unblock-user-title = Bỏ chặn người dùng
unblock-user-text = Bạn có chắc muốn bỏ chặn { $name } không?
request-accept-failed = Không chấp nhận được
wallpaper-remove-failed = Chưa xóa được hình nền
self-destruct-share-failed = Chưa đổi được Hẹn giờ tự hủy
self-destruct-unshared = Tin nhắn mới nhất của { $name } không được đặt tự hủy. Có thể ứng dụng của họ chưa hỗ trợ Hẹn giờ tự hủy.
wallpaper-processing = Đang xử lý ảnh...
wallpaper-bad-image = Không dùng được ảnh đó
wallpaper-edit-mode = Đang ở chế độ chỉnh sửa.
wallpaper-static-title = Chỉ hỗ trợ hình nền tĩnh
wallpaper-static-text = Hình nền trong Vector không chuyển động, nên khung hình đầu tiên của ảnh sẽ được dùng thay thế.
wallpaper-hidden-title = Hình nền chat
wallpaper-hidden-text = Đã đặt hình nền. Để nhìn thấy hình nền, hãy bật <b>Cài đặt → Hiển thị → Hình nền chat</b>.
wallpaper-not-sent = Chưa gửi được hình nền

## A chat's header

chat-notes = Ghi chú
chat-notes-subtitle = Ghi chú mã hóa cho riêng bạn
chat-call = Gọi
chat-options = Tùy chọn chat
chat-menu-self-destruct = Hẹn giờ tự hủy
chat-menu-auto-translate = Tự động dịch
chat-menu-edit-channel = Sửa kênh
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
history-failed = Không tải được tin nhắn cũ hơn
history-retry = Thử lại
chat-unread-divider = Mới
chat-start-channel-title = Chào mừng đến với #{ $name }
chat-start-channel = Đây là nơi bắt đầu của kênh.
chat-start-channel-alone = Kênh này bắt đầu từ đây, gửi lời chào đi nào! 👋
chat-start-limited = Lịch sử trò chuyện bắt đầu từ đây.
chat-start-notes = Ghi chú của bạn bắt đầu từ đây.
chat-start-dm = Cuộc trò chuyện của hai bạn bắt đầu từ đây.
unread-jump-lots = Còn rất nhiều tin chưa đọc: tải tiếp?
unread-jump-count = { NUMBER($count) }+ tin nhắn mới

## A message request

request-title = Tin nhắn chờ
request-load-pictures = Chấp nhận để tải ảnh, video và hồ sơ
request-load = Chấp nhận để tải ảnh, video
request-block = Chặn
request-accept = Chấp nhận
emoji-why-cancelled = Đã hủy
emoji-why-not-found = Không tìm thấy
emoji-why-invalid = Ảnh không hợp lệ
emoji-why-too-large = Ảnh quá lớn
emoji-why-no-cache = Không có thư mục bộ nhớ đệm
emoji-why-bad-url = URL emoji không hợp lệ
emoji-why-integrity = Ảnh bị hỏng hoặc đã bị thay đổi
wallpaper-blur = Làm mờ
wallpaper-brightness = Độ sáng

## Who reacted

react-by-1 = { $a } đã thả biểu cảm
react-by-2 = { $a } và { $b } đã thả biểu cảm
react-by-3 = { $a }, { $b } và { $c } đã thả biểu cảm
react-by-more = { $a }, { $b }, { $c } và { $count } người khác đã thả biểu cảm
react-details = Nhấp chuột phải để xem chi tiết

## The button back to the newest message

jump-present = Về tin nhắn mới nhất
jump-new = { $count ->
   *[other] { $count } tin nhắn mới
}
jump-new-many = 99+ tin nhắn mới
share-choose-chat = Chọn đoạn chat để chuyển tiếp
