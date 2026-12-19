### vi: machine-drafted, awaiting review by native speakers.
### Local Encryption (PIN or password), and showing your private keys.

security-pin = PIN
security-password = Mật khẩu
security-pin-desc = Mã 6 chữ số. Nhanh và tiện.
security-password-desc = Mật khẩu dạng văn bản. An toàn hơn nhưng nhập lâu hơn.
security-continue = Tiếp tục

security-checking-pin = Đang kiểm tra PIN…
security-checking-password = Đang kiểm tra mật khẩu…
security-incorrect-pin = PIN không đúng, hãy thử lại.
security-incorrect-password = Mật khẩu không đúng, hãy thử lại.
security-locked-minutes = Sai quá nhiều lần. Thử lại sau { $count } phút.
security-locked-seconds = Sai quá nhiều lần. Thử lại sau { $count } giây.
security-verify-failed = Không thể xác minh

security-pin-rules = Nhập PIN 6 chữ số.
security-password-rules = Nhập mật khẩu (từ 4 ký tự).
security-password-short = Quá ngắn. Dùng ít nhất 4 ký tự.
security-create-pin = Tạo PIN
security-create-password = Tạo mật khẩu
security-confirm-pin = Xác nhận PIN
security-confirm-password = Xác nhận mật khẩu
security-reenter-pin = Nhập lại PIN.
security-reenter-password = Nhập lại mật khẩu.
security-mismatch-pin = PIN không khớp. Hãy thử lại.
security-mismatch-password = Mật khẩu không khớp. Hãy thử lại.

security-enable-title = Thiết lập mã hóa
security-enable-text = Chọn cách bảo vệ dữ liệu cục bộ. Quên là không thể khôi phục!
security-enabling = Đang bật mã hóa
security-enabled = Đã bật mã hóa
security-enable-failed = Mã hóa thất bại
security-enable-failed-text = Không thể bật mã hóa: { $error }

security-disable-title = Tắt mã hóa?
security-disable-text = Thao tác này sẽ giải mã toàn bộ dữ liệu cục bộ và gỡ bảo vệ bằng PIN.<br><br><b>Tin nhắn và khóa của bạn sẽ được lưu dưới dạng văn bản thuần.</b><br><br>Cách này giúp ứng dụng khởi động nhanh hơn trên thiết bị cá nhân, nhưng kém an toàn hơn nếu thiết bị bị mất hoặc bị đánh cắp.
security-disable-enter-pin = Nhập PIN
security-disable-enter-password = Nhập mật khẩu
security-disable-lead-pin = Nhập PIN để tắt Mã hóa cục bộ.
security-disable-lead-password = Nhập mật khẩu để tắt Mã hóa cục bộ.
security-disabling = Đang tắt mã hóa
security-disabled = Đã tắt mã hóa
security-disable-failed = Giải mã thất bại
security-disable-failed-text = Không thể tắt mã hóa: { $error }

security-current-pin = Nhập PIN hiện tại
security-current-password = Nhập mật khẩu hiện tại
security-current-lead-pin = Vui lòng nhập PIN hiện tại để tiếp tục.
security-current-lead-password = Vui lòng nhập mật khẩu hiện tại để tiếp tục.
security-change-pin = Đổi PIN
security-change-password = Đổi mật khẩu
security-change-text = Chọn kiểu bảo mật và thông tin xác thực mới.
security-changing = Đang đổi thông tin xác thực
security-changed = Đã cập nhật cách mở khóa
security-change-failed = Đổi khóa thất bại
security-change-failed-text = Không thể đổi thông tin xác thực: { $error }

security-preparing = Đang chuẩn bị...
security-phase-decrypting = Đang giải mã tin nhắn... { $done } / { $total }
security-phase-encrypting = Đang mã hóa tin nhắn... { $done } / { $total }
security-phase-rekeying = Đang mã hóa lại tin nhắn... { $done } / { $total }
security-phase-finalizing = Đang hoàn tất...
security-dont-close = Đừng đóng ứng dụng trong lúc này

security-keys-ask = Hiện khóa riêng tư?
security-keys-title = Khóa của bạn
security-keys-enter = Hiện khóa riêng tư
security-keys-lead-pin = Nhập PIN để hiện khóa của bạn.
security-keys-lead-password = Nhập mật khẩu để hiện khóa của bạn.
security-keys-transfer = Đăng nhập trên thiết bị khác
security-keys-transfer-hint = Để dùng Vector trên thiết bị khác, hãy dùng <b>{ $button }</b>. Cách này nhanh hơn, và khóa của bạn không rời thiết bị này ở dạng người khác đọc được.
security-keys-warning = Chỉ hiện khóa để sao lưu ngoại tuyến hoặc dùng trong ứng dụng Nostr khác. Ai thấy khóa đều có thể đọc tin nhắn và hành động thay bạn.
security-keys-proceed = Vẫn hiện khóa
security-keys-lead = Khóa của bạn chính là tài khoản của bạn. Ai có khóa đều có thể đọc tin nhắn và nhắn thay bạn. <b>Hãy ghi lại ngoại tuyến và không chia sẻ cho ai.</b>
security-keys-seed = Cụm từ khôi phục
security-keys-nsec = Khóa riêng tư
security-keys-copy = Sao chép
security-keys-reveal = Chạm để hiện
security-keys-done = Xong
security-keys-moving = Chuyển sang thiết bị khác? Hãy đăng nhập ở đó bằng mã thay vì khóa
security-export-failed = Xuất thất bại

security-migration-running = Một quá trình chuyển đổi đang diễn ra
security-wait-for-change = Hãy đợi thay đổi mã hóa hoàn tất
security-not-enabled = Mã hóa cục bộ chưa được bật
security-already-enabled = Mã hóa đã được bật
security-account-changed = Tài khoản đã thay đổi, không có gì bị sửa đổi
security-export-external = Đây là tài khoản dùng trình ký bên ngoài. Khóa danh tính của bạn nằm trong ứng dụng trình ký, không bao giờ ở trên thiết bị này, nên không có gì để xuất.
security-export-account-changed = Tài khoản đã thay đổi nên không có gì được xuất

security-rekey-starting = Đang bắt đầu...
security-rekey-keep-open = Đừng đóng ứng dụng trong lúc này

security-biometric-offer-title = Bảo vệ bằng sinh trắc học?
security-biometric-offer-text = Mở khóa Vector bằng vân tay, khuôn mặt hoặc PIN thiết bị. Không cần nhớ PIN Vector.<br><br>Chọn Hủy để đặt PIN hoặc mật khẩu thay thế.
security-use-biometrics = Dùng sinh trắc học
security-biometric-warning-title = Trước khi tiếp tục
security-biometric-warning-text = Vector sẽ được bảo vệ bằng khóa màn hình của thiết bị: vân tay, khuôn mặt hoặc PIN thiết bị.<br><br><b>Đừng gỡ khóa màn hình điện thoại khi chưa tắt Mã hóa cục bộ trong Vector</b>, nếu không thiết bị sẽ mất quyền truy cập dữ liệu đã mã hóa và bạn phải đăng nhập lại bằng khóa.<br><br>Đổi PIN hoặc thêm vân tay luôn an toàn.
security-biometric-rejected = Phần cứng sinh trắc học từ chối khóa, hãy thử lại
security-biometric-failed = Không thể bật sinh trắc học
security-switch-credential-title = Chuyển sang PIN hoặc mật khẩu
security-switch-credential-text = Chọn thông tin xác thực sẽ dùng để mở khóa Vector từ giờ. Quên là không thể khôi phục!
security-switch-biometric-lead-pin = Nhập PIN hiện tại để chuyển sang mở khóa sinh trắc học.
security-switch-biometric-lead-password = Nhập mật khẩu hiện tại để chuyển sang mở khóa sinh trắc học.
security-now-biometric = Đã chuyển sang mở khóa bằng sinh trắc học
security-switch-failed = Không thể chuyển
