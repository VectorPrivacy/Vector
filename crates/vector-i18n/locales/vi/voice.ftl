### vi: machine-drafted, awaiting review by native speakers.
### Cửa sổ chuột phải của người tham gia kênh thoại.

voice-mute-for-me = Tắt tiếng với tôi
voice-unmute-for-me = Bật tiếng với tôi
voice-volume = Âm lượng

## Các mục của người kiểm duyệt

voice-server-mute = Tắt tiếng toàn máy chủ
voice-server-unmute = Bật tiếng toàn máy chủ
voice-server-deafen = Tắt nghe toàn máy chủ
voice-server-undeafen = Bật nghe toàn máy chủ
voice-move-to = Chuyển đến { $channel }
voice-disconnect = Ngắt kết nối

## Trạng thái người tham gia, hiện trong chú giải của biểu tượng nhỏ

voice-sharing-their-screen = Đang chia sẻ màn hình
voice-camera-on = Camera đang bật
voice-muted = Đã tắt tiếng
voice-muted-by-mod = Bị người kiểm duyệt tắt tiếng
voice-deafened = Đã tắt nghe
voice-deafened-by-mod = Bị người kiểm duyệt tắt nghe
voice-live = Trực tiếp
voice-you = Bạn
voice-stage-compact = Chỉ hiện khuôn mặt
voice-stage-minimise = Thu thành một hàng
voice-stage-expand = Hiện cả cuộc gọi
voice-note-elsewhere = ứng dụng khác
voice-note-connecting = đang kết nối
voice-elsewhere-tip = Đang trong cuộc gọi này trên ứng dụng khác: hai bên không nghe được nhau
voice-path-direct = { $ms } ms, mất { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }% gói, trực tiếp
voice-path-relay = { $ms } ms, mất { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }% gói, qua relay
voice-path-usual-direct = { $ms } ms (thường { $usual } ms), mất { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }% gói, trực tiếp
voice-path-usual-relay = { $ms } ms (thường { $usual } ms), mất { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }% gói, qua relay
voice-link-loss = mất { $percent }%
voice-hide-their-screen = Ẩn màn hình của họ
voice-show-their-screen = Hiện màn hình của họ

## Điều khiển của bạn. $key là phím tắt, như "Ctrl+Shift+M".

voice-mute-key = Tắt tiếng ({ $key })
voice-unmute-key = Bật tiếng ({ $key })
voice-deafen-key = Tắt nghe ({ $key })
voice-undeafen-key = Bật nghe ({ $key })
voice-camera-turn-off = Tắt camera
voice-camera-turn-on = Bật camera
voice-screen-stop = Dừng chia sẻ màn hình
voice-screen-share = Chia sẻ màn hình
voice-leave = Rời cuộc gọi
voice-join = Tham gia thoại
voice-joining = Đang tham gia…

## Màn hình được chia sẻ

voice-your-screen = Màn hình của bạn
voice-their-screen = Màn hình của { $name }
voice-smaller = Nhỏ hơn
voice-bigger = Lớn hơn
voice-hide = Ẩn

## Dòng trạng thái của kênh và nhãn khi bạn ở nơi khác

voice-nobody = Chưa có ai ở đây
voice-in-call = { $count ->
   *[other] { $count } người trong cuộc gọi
}
voice-sharing = Đang chia sẻ màn hình của bạn
voice-sharing-watched = { $count ->
   *[other] Đang chia sẻ màn hình · { $count } người xem
}
voice-no-mic = Không có quyền dùng micro: người khác không nghe được bạn
voice-unstable = Kết nối của bạn không ổn định
voice-unstable-tip = Hầu hết kết nối của bạn chậm hoặc mất gói
voice-no-audio = Không có âm thanh
voice-waiting = Đang chờ người khác · { $time }
voice-in-call-time = { $count ->
   *[other] { $count } người trong cuộc gọi · { $time }
}
voice-fallback-name = Thoại
voice-here-you = Bạn đang trong cuộc gọi thoại ở đây
voice-here-someone = Có người đang trong cuộc gọi thoại
voice-restore = Về kênh (Esc)
