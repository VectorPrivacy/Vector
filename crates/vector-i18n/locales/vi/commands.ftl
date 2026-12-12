### vi: machine-drafted, awaiting review by native speakers.
### The / command picker, and the commands built into Vector.

command-text-arg = Tin nhắn cần đổi màu
command-message-arg = Nội dung nói trước đó
command-rainbow = Gửi tin nhắn của bạn bằng màu cầu vồng
command-gradient = Chuyển dần tin nhắn của bạn từ màu này sang màu khác
command-gradient-from = Màu bắt đầu: tên hoặc #hex
command-gradient-to = Màu kết thúc: tên hoặc #hex
command-colour = Gửi tin nhắn của bạn bằng một màu
command-colour-arg = Màu của nó: tên hoặc #hex
command-time = Một mốc giờ mà ai cũng thấy theo múi giờ của mình
command-time-arg = Ví dụ “friday 8pm” hoặc “in 2 hours”
command-face = Thêm { $face } vào tin nhắn của bạn
command-coinflip = Tung đồng xu: sấp hoặc ngửa
command-coinflip-heads = 🪙 Tung đồng xu: **Ngửa**
command-coinflip-tails = 🪙 Tung đồng xu: **Sấp**

## When a command's arguments don't fit

command-arg-too-long = "{ $name }" quá dài (tối đa 1024 ký tự)
command-arg-whole-number = "{ $name }" phải là số nguyên
command-arg-number = "{ $name }" phải là một số
command-arg-bool = "{ $name }" phải là true hoặc false
command-arg-user = "{ $name }" phải là một người dùng (npub)
command-arg-choice = "{ $name }" phải là một trong: { $choices }
command-arg-colour = "{ $name }" phải là tên màu hoặc #hex
command-arg-missing = Thiếu đối số bắt buộc "{ $name }"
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
