### vi: machine-drafted, awaiting review by native speakers.
### Local Encryption (PIN or password), and showing your private keys.

security-pin = Mã PIN
security-password = Mật khẩu
security-pin-desc = Mã 6 chữ số. Nhanh và tiện.
security-password-desc = Mật khẩu bằng chữ. An toàn hơn nhưng nhập lâu hơn.
security-continue = Tiếp tục

security-checking-pin = Đang kiểm tra mã PIN…
security-checking-password = Đang kiểm tra mật khẩu…
security-incorrect-pin = Mã PIN sai, hãy thử lại.
security-incorrect-password = Mật khẩu sai, hãy thử lại.
security-locked-minutes = Sai quá nhiều lần. Thử lại sau { $count } phút.
security-locked-seconds = Sai quá nhiều lần. Thử lại sau { $count } giây.
security-verify-failed = Không xác minh được

security-pin-rules = Nhập mã PIN gồm 6 chữ số.
security-password-rules = Nhập mật khẩu (từ 4 ký tự trở lên).
security-password-short = Ngắn quá. Hãy dùng ít nhất 4 ký tự.
security-create-pin = Tạo mã PIN
security-create-password = Tạo mật khẩu
security-confirm-pin = Xác nhận mã PIN
security-confirm-password = Xác nhận mật khẩu
security-reenter-pin = Nhập lại mã PIN.
security-reenter-password = Nhập lại mật khẩu.
security-mismatch-pin = Mã PIN không khớp. Hãy thử lại.
security-mismatch-password = Mật khẩu không khớp. Hãy thử lại.

security-enable-title = Thiết lập mã hóa
security-enable-text = Chọn cách bảo vệ dữ liệu trên thiết bị này. Nếu quên, bạn sẽ không có cách nào khôi phục!
security-enabling = Đang bật mã hóa
security-enabled = Đã bật mã hóa
security-enable-failed = Không mã hóa được
security-enable-failed-text = Không bật được mã hóa: { $error }

security-disable-title = Tắt mã hóa?
security-disable-text = Toàn bộ dữ liệu trên thiết bị này sẽ được giải mã và không còn được mã PIN bảo vệ.<br><br><b>Tin nhắn và khóa của bạn sẽ được lưu ở dạng ai cũng đọc được.</b><br><br>Cách này giúp ứng dụng mở nhanh hơn trên thiết bị cá nhân, nhưng kém an toàn nếu bạn mất máy hoặc bị trộm.
security-disable-enter-pin = Nhập mã PIN
security-disable-enter-password = Nhập mật khẩu
security-disable-lead-pin = Nhập mã PIN để tắt Mã hóa cục bộ.
security-disable-lead-password = Nhập mật khẩu để tắt Mã hóa cục bộ.
security-disabling = Đang tắt mã hóa
security-disabled = Đã tắt mã hóa
security-disable-failed = Không giải mã được
security-disable-failed-text = Không tắt được mã hóa: { $error }

security-current-pin = Nhập mã PIN hiện tại
security-current-password = Nhập mật khẩu hiện tại
security-current-lead-pin = Nhập mã PIN hiện tại để tiếp tục.
security-current-lead-password = Nhập mật khẩu hiện tại để tiếp tục.
security-change-pin = Đổi mã PIN
security-change-password = Đổi mật khẩu
security-change-text = Chọn kiểu bảo vệ mới, rồi đặt mã PIN hoặc mật khẩu mới.
security-changing = Đang đổi cách mở khóa
security-changed = Đã đổi cách mở khóa
security-change-failed = Không đổi được khóa mã hóa
security-change-failed-text = Không đổi được mã PIN hoặc mật khẩu: { $error }

security-preparing = Đang chuẩn bị...
security-phase-decrypting = Đang giải mã tin nhắn... { $done } / { $total }
security-phase-encrypting = Đang mã hóa tin nhắn... { $done } / { $total }
security-phase-rekeying = Đang mã hóa lại tin nhắn... { $done } / { $total }
security-phase-finalizing = Đang hoàn tất...
security-dont-close = Đừng đóng ứng dụng trong lúc này

security-keys-ask = Hiện khóa riêng?
security-keys-title = Khóa của bạn
security-keys-enter = Hiện khóa riêng
security-keys-lead-pin = Nhập mã PIN để hiện khóa của bạn.
security-keys-lead-password = Nhập mật khẩu để hiện khóa của bạn.
security-keys-transfer = Đăng nhập trên thiết bị khác
security-keys-transfer-hint = Muốn dùng Vector trên thiết bị khác, hãy chọn <b>{ $button }</b>. Cách này nhanh hơn, và khóa của bạn không bao giờ rời thiết bị này ở dạng người khác đọc được.
security-keys-warning = Chỉ hiện khóa khi bạn muốn sao lưu ngoại tuyến hoặc dùng trong ứng dụng Nostr khác. Ai nhìn thấy khóa đều có thể đọc tin nhắn và mạo danh bạn.
security-keys-proceed = Vẫn hiện khóa
security-keys-lead = Khóa của bạn chính là tài khoản của bạn. Ai có khóa đều có thể đọc tin nhắn và nhắn tin dưới tên bạn. <b>Hãy ghi ra giấy và đừng bao giờ chia sẻ cho ai.</b>
security-keys-seed = Cụm từ khôi phục
security-keys-nsec = Khóa riêng
security-keys-copy = Sao chép
security-keys-reveal = Chạm để hiện
security-keys-done = Xong
security-keys-moving = Đang chuyển sang thiết bị khác? Hãy đăng nhập ở đó bằng mã
security-export-failed = Không xuất được

security-migration-running = Dữ liệu đang được chuyển đổi rồi
security-wait-for-change = Hãy chờ thay đổi mã hóa xong
security-not-enabled = Chưa bật Mã hóa cục bộ
security-already-enabled = Mã hóa đã được bật sẵn
security-account-changed = Tài khoản đã thay đổi nên không có gì bị sửa
security-export-external = Tài khoản này dùng ứng dụng ký bên ngoài. Khóa của bạn chỉ nằm trong ứng dụng đó, không bao giờ có trên thiết bị này, nên không có gì để xuất.
security-export-account-changed = Tài khoản đã thay đổi nên không có gì được xuất

security-rekey-starting = Đang bắt đầu...
security-rekey-keep-open = Đừng đóng ứng dụng trong lúc này

security-biometric-offer-title = Bảo vệ bằng sinh trắc học?
security-biometric-offer-text = Mở khóa Vector bằng vân tay, khuôn mặt hoặc mã PIN của thiết bị. Không phải nhớ thêm mã PIN riêng cho Vector.<br><br>Nếu muốn đặt mã PIN hoặc mật khẩu, hãy chọn Hủy.
security-use-biometrics = Dùng sinh trắc học
security-biometric-warning-title = Trước khi tiếp tục
security-biometric-warning-text = Vector sẽ được bảo vệ bằng khóa màn hình của thiết bị: vân tay, khuôn mặt hoặc mã PIN.<br><br><b>Đừng bỏ khóa màn hình của điện thoại khi chưa tắt Mã hóa cục bộ trong Vector</b>, nếu không thiết bị này sẽ không mở được dữ liệu đã mã hóa và bạn phải đăng nhập lại bằng khóa.<br><br>Bạn cứ thoải mái đổi mã PIN của máy hoặc thêm vân tay.
security-biometric-rejected = Phần cứng sinh trắc học không chấp nhận khóa, hãy thử lại
security-biometric-failed = Không bật được sinh trắc học
security-switch-credential-title = Chuyển sang mã PIN hoặc mật khẩu
security-switch-credential-text = Chọn mã PIN hoặc mật khẩu để mở khóa Vector từ giờ trở đi. Nếu quên, bạn sẽ không có cách nào khôi phục!
security-switch-biometric-lead-pin = Nhập mã PIN hiện tại để chuyển sang mở khóa bằng sinh trắc học.
security-switch-biometric-lead-password = Nhập mật khẩu hiện tại để chuyển sang mở khóa bằng sinh trắc học.
security-now-biometric = Đã chuyển sang mở khóa bằng sinh trắc học
security-switch-failed = Không chuyển được
