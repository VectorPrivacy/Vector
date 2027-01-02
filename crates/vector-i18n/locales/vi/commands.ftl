### vi: machine-drafted, awaiting review by native speakers.
### The / command picker, and the commands built into Vector.

command-text-arg = Tin nhắn cần tô màu
command-message-arg = Lời nhắn đặt phía trước
command-rainbow = Gửi tin nhắn với màu cầu vồng
command-gradient = Tô tin nhắn chuyển dần từ màu này sang màu khác
command-gradient-from = Màu bắt đầu: tên màu hoặc #hex
command-gradient-to = Màu kết thúc: tên màu hoặc #hex
command-colour = Gửi tin nhắn bằng một màu
command-colour-arg = Màu chữ: tên màu hoặc #hex
command-time = Mốc giờ mà ai cũng thấy theo múi giờ của mình
command-time-arg = Ví dụ “friday 8pm” hoặc “in 2 hours”
command-face = Thêm { $face } vào tin nhắn
command-coinflip = Tung đồng xu: sấp hoặc ngửa
command-coinflip-heads = 🪙 Tung đồng xu: **Ngửa**
command-coinflip-tails = 🪙 Tung đồng xu: **Sấp**
command-translate = Dịch tin nhắn của bạn rồi chỉnh sửa trước khi gửi
command-translate-language = Tên hoặc mã ngôn ngữ, ví dụ “ja” hoặc “German”
command-translate-text = Nội dung cần dịch
command-translate-unknown = /translate: Vector không dịch được sang “{ $language }”

## When a command's arguments don't fit

command-arg-too-long = “{ $name }” quá dài (tối đa 1024 ký tự)
command-arg-whole-number = “{ $name }” phải là số nguyên
command-arg-number = “{ $name }” phải là một số
command-arg-bool = “{ $name }” phải là true hoặc false
command-arg-user = “{ $name }” phải là một người dùng (npub)
command-arg-choice = “{ $name }” phải là một trong: { $choices }
command-arg-colour = “{ $name }” phải là tên màu hoặc #hex
command-arg-missing = Thiếu tham số bắt buộc “{ $name }”
command-unclosed-quote = Dấu ngoặc kép chưa đóng trong /{ $command }
command-error = /{ $command }: { $error }

## The picker

command-loading-bots = { $count ->
   *[other] Đang tải { $count } bot…
}
command-finding-bots = Đang tìm bot…
command-recent = Dùng gần đây
command-checking-updates = Đang kiểm tra bản cập nhật
command-using = Đang dùng <b>{ $command }</b> với <bot>{ $bot }</bot>
