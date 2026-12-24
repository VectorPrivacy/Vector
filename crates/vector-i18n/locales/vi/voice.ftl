### vi: machine-drafted, awaiting review by native speakers.
### Cửa sổ chuột phải của người tham gia kênh thoại.

voice-mute-for-me = Tắt tiếng (chỉ mình tôi)
voice-unmute-for-me = Bật tiếng (chỉ mình tôi)
voice-volume = Âm lượng

## Các mục của người kiểm duyệt

voice-server-mute = Tắt mic với mọi người
voice-server-unmute = Bật mic với mọi người
voice-server-deafen = Tắt âm thanh của người này
voice-server-undeafen = Bật âm thanh của người này
voice-move-to = Chuyển đến { $channel }
voice-disconnect = Ngắt kết nối

## Trạng thái người tham gia, hiện trong chú giải của biểu tượng nhỏ

voice-sharing-their-screen = Đang chia sẻ màn hình
voice-camera-on = Camera đang bật
voice-muted = Đã tắt mic
voice-muted-by-mod = Bị người kiểm duyệt tắt mic
voice-deafened = Đã tắt âm thanh
voice-deafened-by-mod = Bị người kiểm duyệt tắt âm thanh
voice-live = Trực tiếp
voice-you = Bạn
voice-stage-compact = Chỉ hiện ảnh đại diện
voice-stage-minimise = Thu gọn thành một hàng
voice-stage-expand = Hiện toàn bộ cuộc gọi
voice-note-elsewhere = ứng dụng khác
voice-note-connecting = đang kết nối
voice-elsewhere-tip = Đang ở trong cuộc gọi này bằng ứng dụng khác: hai bên không nghe được nhau
voice-path-direct = { $ms } ms, mất { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }% gói, trực tiếp
voice-path-relay = { $ms } ms, mất { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }% gói, qua relay
voice-path-usual-direct = { $ms } ms (thường { $usual } ms), mất { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }% gói, trực tiếp
voice-path-usual-relay = { $ms } ms (thường { $usual } ms), mất { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }% gói, qua relay
voice-link-loss = Mất { $percent }% gói
voice-hide-their-screen = Ẩn màn hình chia sẻ
voice-show-their-screen = Hiện màn hình chia sẻ

## Điều khiển của bạn. $key là phím tắt, như "Ctrl+Shift+M".

voice-mute-key = Tắt mic ({ $key })
voice-unmute-key = Bật mic ({ $key })
voice-deafen-key = Tắt âm thanh ({ $key })
voice-undeafen-key = Bật âm thanh ({ $key })
voice-camera-turn-off = Tắt camera
voice-camera-turn-on = Bật camera
voice-screen-stop = Dừng chia sẻ màn hình
voice-screen-share = Chia sẻ màn hình
voice-leave = Rời cuộc gọi
voice-join = Vào kênh thoại
voice-joining = Đang tham gia…

## Màn hình được chia sẻ

voice-your-screen = Màn hình của bạn
voice-their-screen = Màn hình của { $name }
voice-smaller = Thu nhỏ
voice-bigger = Phóng to
voice-hide = Ẩn

## Dòng trạng thái của kênh và nhãn khi bạn ở nơi khác

voice-nobody = Chưa có ai ở đây
voice-in-call = { $count } người trong cuộc gọi
voice-sharing = Bạn đang chia sẻ màn hình
voice-sharing-watched = Bạn đang chia sẻ màn hình · { $count } người xem
voice-no-mic = Chưa có quyền dùng micro: người khác không nghe được bạn
voice-unstable = Kết nối của bạn không ổn định
voice-unstable-tip = Hầu hết kết nối của bạn đang chậm hoặc bị mất gói
voice-no-audio = Không có âm thanh
voice-waiting = Đang chờ mọi người · { $time }
voice-in-call-time = { $count ->
   *[other] { $count } người trong cuộc gọi · { $time }
}
voice-fallback-name = Thoại
voice-here-you = Bạn đang trong cuộc gọi thoại ở đây
voice-here-someone = Có người đang trong cuộc gọi thoại
voice-restore = Quay lại kênh (Esc)
