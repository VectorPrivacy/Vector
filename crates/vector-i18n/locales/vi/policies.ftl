### vi: machine-drafted, awaiting review by native speakers.

policies-relaxed = Nhẹ
    .desc = Cần hai lần khớp trong một tin nhắn mới báo, với độ tin cậy thấp hơn.
policies-balanced = Cân bằng
    .desc = Một lần khớp là đủ, với độ tin cậy riêng của mẫu này.
policies-strict = Nghiêm ngặt
    .desc = Một lần khớp là đủ, với độ tin cậy cao hơn.
policies-sensitivity = Độ nhạy
policies-sensitivity-intro = Độ nhạy quyết định cần bao nhiêu để kích hoạt một quy tắc và kết quả đáng tin đến đâu.
policies-sensitivity-relaxed = Nhẹ: hai lần khớp trong một tin nhắn, độ tin cậy thấp hơn.
policies-sensitivity-balanced = Cân bằng: một lần khớp, theo độ tin cậy riêng của mẫu.
policies-sensitivity-strict = Nghiêm ngặt: một lần khớp, độ tin cậy cao hơn.

policies-not-ready = Chính sách này chưa sẵn sàng.
policies-no-rules = Thêm ít nhất một quy tắc trước khi xem trước.
policies-no-domains = Một trong các quy tắc của bạn chưa có tên miền nào.
policies-no-words = Một trong các quy tắc của bạn chưa có từ nào.
policies-invalid = Chính sách này không hợp lệ.
policies-save-failed = Không thể lưu chính sách

policies-builtin = Mặc định của Vector
policies-builtin-running = Theo dõi các đợt raid · đang chạy
policies-builtin-replaced = Đã được thay bằng phiên bản của bạn bên dưới.
policies-inspect = Xem các quy tắc
policies-active = { $count } quy tắc · đang bật
policies-paused = { $count } quy tắc · tạm dừng
policies-not-running = Không chạy: { $reason }
policies-not-running-invalid = Không chạy: không hợp lệ

policies-templates = Bắt đầu từ mẫu
policies-catches = Bắt: { $example }
policies-after-another = chỉ sau khi quy tắc khác kích hoạt
policies-no-channels = Cộng đồng này không có kênh nào.
policies-loading-channels = Đang tải kênh…
policies-words-placeholder = mỗi dòng một từ
policies-spoiler-placeholder = Bộ lọc spoiler

policies-preview-failed = Chưa sẵn sàng: { $reason }
policies-preview-head = Trong 7 ngày qua, quy tắc này sẽ gắn cờ <b>{ $count }</b> thành viên và trích dẫn <b>{ $cited }</b> tin nhắn.
policies-preview-nothing = { $count ->
   *[other] Đã kiểm tra với { $count } tin nhắn và không có gì kích hoạt quy tắc này. Thường là tin tốt, nhưng cũng có nghĩa là bản xem trước không cho biết quy tắc có hoạt động hay không. Hãy thử một từ mà bạn biết có người đã dùng.
}
policies-shielded-name = { $name } ({ $count } tin)
policies-shielded = { $count ->
   *[other] { $count } thành viên tin cậy cũng khớp quy tắc này và chỉ được bỏ qua nhờ vị thế của họ: { $names }. Nếu quy tắc này dành cho kẻ raid, nó đang bắt cả những cuộc trò chuyện bình thường.
}
policies-unchecked = Không kiểm tra ở đây: { $rules }
policies-suspected = { $score } · nghi ngờ
policies-provable = { $score } · có bằng chứng
policies-checking = Đang kiểm tra lịch sử thật…
policies-preview = Xem trước trên lịch sử thật
policies-enable = Bật chính sách này
policies-preview-first = Xem trước trước khi bật
