### vi: machine-drafted, awaiting review by native speakers.
core-upload-stalled-accepted-nothing-bytes = Tải lên bị đứng: { $server } không nhận gì trong { $seconds } giây (đã gửi { $sent }/{ $total } byte)
core-upload-stalled-received-all-bytes = Tải lên bị đứng: { $server } đã nhận đủ { $total } byte nhưng không phản hồi trong { $seconds } giây
core-upload-request-failed = Yêu cầu tải lên thất bại: { $error }
core-upload-no-upload-attempts-were = Chưa có lần tải lên nào được thực hiện
core-upload-accepted-upload-but-blob = { $server } đã nhận bản tải lên nhưng không thể truy xuất lại blob
core-upload-no-media-server-configured = Chưa cấu hình máy chủ media nào.
core-upload-accept-files = { $host } không nhận tệp { $kind }.
core-upload-refused-files-before = { $host } từng từ chối tệp có dung lượng { $size }.
core-upload-today-upload-allowance-used = Hạn mức tải lên { $limit } hôm nay trên { $host } đã dùng hết (đã tải { $used }). Hạn mức đặt lại lúc nửa đêm UTC.
core-upload-today-s-upload-allowance-on-is = Hạn mức tải lên hôm nay trên { $host } đã dùng hết. Hạn mức đặt lại lúc nửa đêm UTC.
core-upload-storage-full-delete-some = Dung lượng của bạn trên { $host } đã đầy ({ $used }/{ $limit }). Hãy xóa bớt tệp ở đó hoặc dùng máy chủ khác.
core-upload-storage-full = Dung lượng của bạn trên { $host } đã đầy.
core-upload-allows-files-up-account = { $host } cho phép tệp tối đa { $limit } với tài khoản của bạn.
core-upload-accept-file-large = { $host } không nhận tệp lớn như vậy.
core-upload-accept-kind-file = { $host } không nhận loại tệp này.
core-upload-only-takes-uploads-from = { $host } chỉ nhận bản tải lên từ các tài khoản Vector mà nó nhận ra. { $detail }
core-upload-rate-limiting-try-again = { $host } đang giới hạn tốc độ của bạn; hãy thử lại sau { $seconds } giây.
core-upload-is-rate-limiting-you-try-again = { $host } đang giới hạn tốc độ của bạn; hãy thử lại sau ít phút.
core-upload-out-space = { $host } đã hết dung lượng.
core-upload-blocked-file = { $host } đã chặn tệp này.
core-upload-vector-checking-time-relays = Vector đang kiểm tra thời gian với các relay của bạn; hãy thử lại sau giây lát.
core-upload-turn-decentralised-clock-settings = Hãy bật Đồng hồ phi tập trung trong Cài đặt, hoặc đặt đồng hồ thiết bị tự động cập nhật.
core-upload-rejected-upload-signature-timestamp = { $host } đã từ chối mốc thời gian của chữ ký tải lên — đồng hồ thiết bị có thể bị sai.
core-upload-rejected-upload-authorization = { $host } đã từ chối ủy quyền tải lên ({ $detail }).
core-upload-hit-internal-error = { $host } gặp lỗi nội bộ.
core-upload-refused-vector-upload-signature = { $host } đã từ chối chữ ký tải lên của Vector ({ $detail }).
core-upload-having-trouble-http = { $host } đang gặp sự cố (HTTP { $status }).
core-upload-request-failed-short = Yêu cầu tải lên thất bại
core-upload-cancelled = Đã hủy tải lên
core-upload-stalled = Tải lên bị đứng
core-upload-stopped-accepting-file-mid = { $host } đã ngừng nhận tệp giữa chừng.
core-upload-could-not-reached = Không thể kết nối tới { $host }.
core-upload-altered-file-instead-storing = { $host } đã thay đổi tệp thay vì lưu nguyên bản.
core-upload-no-media-server-is-configured-add = Chưa cấu hình máy chủ media nào. Hãy thêm một máy chủ trong Cài đặt → Mạng.
core-upload-no-media-server-accepted = Không có máy chủ media nào nhận tệp:
core-upload-i2p-only-media-servers = Chế độ chỉ I2P đang bật nên các máy chủ media bị tắt.
core-upload-take-uploads-from-account = { $host } không nhận bản tải lên từ tài khoản này.
core-upload-allows-files-up = { $host } cho phép tệp tối đa { $bytes }.
core-upload-invalid-server-url = URL máy chủ không hợp lệ: { $error }
core-upload-clock-slow = { $host } cho biết đồng hồ thiết bị chậm khoảng { $span }. { $hint }
core-upload-clock-fast = { $host } cho biết đồng hồ thiết bị nhanh khoảng { $span }. { $hint }
core-span-seconds = { $count ->
   *[other] { $count } giây
}
core-span-minutes = { $count ->
   *[other] { $count } phút
}
core-span-hours = { $count ->
   *[other] { $count } giờ
}
core-span-days = { $count ->
   *[other] { $count } ngày
}

core-media-server-url-cannot-empty = URL không được để trống
core-media-server-url-must-use-https = URL phải dùng https:// hoặc http://
core-media-server-url-must-include-host = URL phải có máy chủ
core-media-server-invalid-url = URL không hợp lệ: { $error }

core-reaction-message-reached-reaction-limit = Tin nhắn này đã đạt giới hạn biểu cảm
core-reaction-used-all-new-reactions = Bạn đã dùng hết lượt biểu cảm mới cho tin nhắn này

core-call-calls-not-available = Không thể gọi
core-call-voice-available-platform-yet = Nền tảng này chưa hỗ trợ thoại
core-call-not-available-platform = Không khả dụng trên nền tảng này
core-call-not-valid-npub = Không phải npub hợp lệ
core-call-leave-voice-channel-first = Hãy rời kênh thoại trước
core-call-already-call = Đang trong một cuộc gọi
core-call-no-incoming-call-accept = Không có cuộc gọi đến để nhận
core-call-no-call = Không có cuộc gọi
core-call-they-cannot-receive-video = Họ không thể nhận video
core-call-screen-recording-off-vector = Quyền ghi màn hình đang tắt cho Vector trong Cài đặt hệ thống

core-voice-not-call = Không ở trong cuộc gọi này
core-voice-unavailable = Thoại không khả dụng: { $error }
core-voice-end-call-first = Hãy kết thúc cuộc gọi của bạn trước
core-voice-channel = Đây không phải kênh thoại
core-voice-channel-key-hasn-arrived = Khóa của kênh này chưa đến
core-voice-connect-channel = Bạn không thể kết nối vào kênh này
core-voice-share-video-channel = Bạn không thể chia sẻ video trong kênh này
core-voice-not-in-that-call = Không ở trong cuộc gọi đó
core-voice-moderator-muted-call = Người kiểm duyệt đã tắt tiếng bạn trong cuộc gọi này
core-voice-moderator-deafened-call = Người kiểm duyệt đã tắt nghe của bạn trong cuộc gọi này
core-voice-video-ready-call-yet = Video chưa sẵn sàng trong cuộc gọi này
core-voice-they-share-video-here = Họ không thể chia sẻ video ở đây
core-voice-no-such-channel = Không có kênh như vậy

core-preset-one-message = { $count ->
   *[other] { $count } lần khớp
} trong một tin nhắn
core-preset-window = { $count ->
   *[other] { $count } lần khớp
} trong khung thời gian
core-preset-trips = Kích hoạt khi { $thresholds }.
core-preset-list-matched-whole-words = { $count ->
   *[other] { $count } từ
} trong danh sách, khớp theo từ nguyên vẹn trừ khi bạn bao quanh bằng *.
core-preset-link-domains = Tên miền liên kết
core-preset-blocked-subdomains-included = { $count ->
   *[other] { $count } tên miền
} bị chặn, gồm cả tên miền phụ.
core-preset-same-message-repeated = Lặp lại cùng một tin nhắn
core-preset-one-account-posting-same = Một tài khoản đăng đi đăng lại cùng một nội dung trong vòng { $minutes ->
   *[other] { $minutes } phút
}. Chữ hoa/thường, dấu câu và chữ số đều bị bỏ qua nên đổi chúng cũng vô ích.
core-preset-one-account-posting-the-same-thing = Một tài khoản đăng đi đăng lại cùng một nội dung. Chữ hoa/thường, dấu câu và chữ số đều bị bỏ qua nên đổi chúng cũng vô ích.
core-preset-posting-too-fast = Đăng quá nhanh
core-preset-one-account-messages-counted = Tin nhắn của một tài khoản được đếm trong bất kỳ khoảng { $seconds ->
   *[other] { $seconds } giây
} nào, bất kể nội dung.
core-preset-mass-tagging = Gắn thẻ hàng loạt
core-preset-how-many-distinct-people = Số người KHÁC NHAU được nhắc tên trong một tin nhắn. Gắn thẻ cùng một người nhiều lần chỉ tính một.
core-preset-many-accounts-one-line = Nhiều tài khoản, một nội dung
core-preset-more-separate-accounts-posting = { $count } tài khoản riêng biệt trở lên đăng cùng một nội dung cùng lúc. Dấu hiệu của một đợt raid.
core-preset-join-flood = Ồ ạt tham gia
core-preset-more-joins-within-minutes = { $count } lượt tham gia trở lên trong vòng { $minutes ->
   *[other] { $minutes } phút
}.
core-preset-new-account = Tài khoản mới
core-preset-joined-less-than-hours = Đã tham gia cách đây chưa đến { $hours ->
   *[other] { $hours } giờ
}.
core-preset-barely-posted = Hầu như chưa đăng bài
core-preset-posted-most = Đã đăng tối đa { $count ->
   *[other] { $count } tin nhắn
}.
core-preset-someone-posts-word-from = Ai đó đăng một từ nằm trong danh sách của bạn.
core-preset-words-catch = Từ cần bắt
core-preset-one-per-line-use = Mỗi dòng một từ. Dùng *từ* để khớp cả bên trong từ dài hơn.
core-preset-someone-posts-link-domain = Ai đó đăng liên kết tới một tên miền trong danh sách của bạn.
core-preset-domains-block = Tên miền cần chặn
core-preset-one-per-line-matches = Mỗi dòng một tên miền. Khớp với tên miền và các tên miền phụ của nó.
core-preset-one-account-posting-same-thing-over-over = Một tài khoản đăng đi đăng lại cùng một nội dung trong vòng nửa giờ. Chữ hoa/thường, dấu câu và chữ số đều bị bỏ qua nên đổi chúng cũng vô ích.
core-preset-one-message-naming-crowd = Một tin nhắn nhắc tên cả đám đông. Chỉ đếm số người khác nhau, nên nhắc một người hai mươi lần vẫn là một người — phiền, nhưng không phải raid.
core-preset-one-account-posting-faster = Một tài khoản đăng nhanh hơn tốc độ gõ của người thật, bất kể nội dung. Bắt được kẻ spam biến đổi chữ vừa đủ để mỗi lần trông khác nhau.
core-preset-over-how-many-seconds = Trong bao nhiêu giây
core-preset-span-counts-within-10 = Khoảng thời gian dùng để đếm. 10 bắt được đợt bùng phát; 60 bắt được đợt ồ ạt kéo dài.
core-preset-separate-accounts-posting-same = Các tài khoản riêng biệt đăng cùng một nội dung cùng lúc. Dấu hiệu của một đợt raid.
core-preset-vector-defaults = Mặc định của Vector
core-preset-raid-detection-running-here = Phát hiện raid, đã chạy sẵn ở đây. Mở ra để xem mọi quy tắc, hoặc lưu phiên bản của riêng bạn.
core-preset-swarm-fresh-accounts-posting = Một đàn tài khoản mới cùng đăng một nội dung
core-preset-built-anti-raid-policy = Chính sách chống raid tích hợp sẵn: chủ động phát hiện raid và cảnh báo bạn kèm danh sách nghi vấn để xử lý nhanh.
core-preset-what-these-rules-do = Các quy tắc này làm gì
core-preset-every-rule-runs-here = Mọi quy tắc chạy ở đây, theo thứ tự.
core-preset-how-much-takes-trip = Cần bao nhiêu để kích hoạt một quy tắc, và độ tin cậy của kết quả.
core-preset-scam-links = Liên kết lừa đảo
core-preset-blocks-link-shorteners-redirectors = Chặn các trình rút gọn liên kết và chuyển hướng mà kẻ lừa đảo hay dùng để ẩn mình.
core-preset-claim-airdrop-bit-ly = Nhận airdrop của bạn tại bit.ly/…
core-preset-only-catches-shorteners-bundled = Chỉ bắt các trình rút gọn trong danh sách đi kèm, cùng mọi tên miền bạn thêm.
core-preset-also-block-these-domains = Chặn thêm các tên miền này
core-preset-one-per-line-bundled = Mỗi dòng một tên miền. Danh sách trình rút gọn đi kèm luôn được áp dụng.
core-preset-never-flag-these-domains = Không bao giờ gắn cờ các tên miền này
core-preset-own-links-docs-anything = Liên kết của bạn, tài liệu, bất cứ thứ gì bạn tin tưởng.
core-preset-no-spam = Chống spam
core-preset-same-message-over-over = Cùng một tin nhắn lặp đi lặp lại, từ một hay nhiều tài khoản.
core-preset-same-pitch-twelve-times = Cùng một lời chào hàng, mười hai lần
core-preset-counts-shapes-not-words = Đếm theo hình dạng, không theo từ: đổi chữ hoa/thường, dấu câu hay chữ số cũng không giúp được kẻ spam.
core-preset-word-filter = Bộ lọc từ
core-preset-any-list-words-choose = Bất kỳ danh sách từ nào bạn chọn, có ngoại lệ theo từng kênh.
core-preset-spoilers-slurs-scam-phrase = Tiết lộ nội dung, lời lăng mạ hoặc cụm từ lừa đảo
core-preset-whole-words-default-filtering = Mặc định khớp từ nguyên vẹn, nên lọc "art" sẽ không đụng tới "start".
core-preset-allowed-these-channels = Được phép trong các kênh này
core-preset-filter-ignores-these-channels = Bộ lọc bỏ qua hoàn toàn các kênh này.
core-preset-mass-tagging-name = Gắn thẻ hàng loạt
core-preset-one-message-names-crowd = Một tin nhắn nhắc tên cả đám đông thay vì một người.
core-preset-post-tagging-twelve-people = Một bài gắn thẻ mười hai người cùng lúc
core-preset-counts-distinct-people-per = Đếm số người khác nhau trong mỗi tin nhắn: nhắc một người hai mươi lần chỉ tính là một, vì đúng là một.
core-preset-announcement-channels-where-tagging = Các kênh thông báo, nơi gắn thẻ mọi người là mục đích chính.
core-preset-rate-limit = Giới hạn tốc độ
core-preset-too-many-messages-too = Một tài khoản gửi quá nhiều tin nhắn quá nhanh, bất kể nội dung.
core-preset-twelve-messages-ten-seconds = Mười hai tin nhắn trong mười giây
core-preset-counts-messages-not-content = Đếm số tin nhắn, không xét nội dung: người gõ nhanh trong kênh sôi nổi có thể bị kích hoạt, nên hãy xem thử trước khi bật.
core-preset-start-from-scratch = Bắt đầu từ đầu
core-preset-empty-policy-name-add = Một chính sách trống. Đặt tên, thêm các quy tắc bạn muốn, xem thử trước khi chạy.
core-preset-whatever-community-actually-needs = Bất cứ điều gì cộng đồng này thực sự cần
core-preset-policy-no-rules-catches = Chính sách không có quy tắc nào sẽ không bắt được gì, và bản xem thử sẽ cho bạn biết.
core-preset-policy-name = Tên chính sách
core-preset-what-will-see-list = Những gì bạn sẽ thấy trong danh sách.
core-preset-add-many-like-any = Thêm bao nhiêu tùy ý. Chỉ cần một quy tắc là đủ để kết luận vi phạm.
core-preset-these-channels-ignored-entirely = Các kênh này bị bỏ qua hoàn toàn.
core-preset-new-policy = Chính sách mới
core-preset-words = Từ
core-preset-patterns = Mẫu
core-preset-rules = Quy tắc
core-preset-expressions = { $count ->
   *[other] { $count } biểu thức
} được đối chiếu với từng tin nhắn.
core-preset-hits = { $count ->
   *[other] { $count } lần khớp
}
core-preset-then = { $first }, rồi { $next }

core-policy-posted-same-message-other = Đã đăng cùng tin nhắn với { $count ->
   *[other] { $count } thành viên khác
} — “{ $quoted }”
core-policy-joined-burst = Tham gia trong một đợt { $count } người cùng lúc
core-policy-barely-posted = Hầu như chưa đăng bài
core-policy-repeated-one-message-times = Lặp lại một tin nhắn { $count ->
   *[other] { $count } lần
}
core-policy-posted-flagged-link = Đã đăng { $count ->
   *[other] { $count } liên kết bị gắn cờ
}
core-policy-posted-flagged-link-s = Đã đăng { $count ->
   *[other] { $count } liên kết bị gắn cờ
}: { $domains }
core-policy-used-time = Đã dùng { $name } { $count ->
   *[other] ({ $count } lần)
}
core-policy-matched-rule = Khớp quy tắc { $rule }
core-policy-long-standing-member = Thành viên lâu năm
core-policy-sent-messages = Đã gửi { $count ->
   *[other] { $count } tin nhắn
} trong { $seconds } giây

core-raid-community-owner = Chủ cộng đồng
core-raid-holds-role = Có vai trò
core-raid-posted-same-message-other = Đã đăng cùng tin nhắn với { $count ->
   *[other] { $count } thành viên khác
}
core-raid-joined-last-24h = Tham gia trong 24 giờ qua
core-raid-never-posted = Chưa từng đăng bài
core-raid-only-message = Chỉ có { $count ->
   *[other] { $count } tin nhắn
}
core-raid-repeats-one-message = Lặp lại một tin nhắn
core-raid-long-standing-active-member = Thành viên lâu năm, hoạt động tích cực
core-raid-varied-conversation-history = Lịch sử trò chuyện đa dạng

core-community-svg-supported-community-icons = Biểu tượng hoặc ảnh bìa cộng đồng không hỗ trợ SVG
core-community-relay-stopped-answering = Relay đã ngừng phản hồi
core-community-still-connecting-wait-moment = { $network } vẫn đang kết nối. Hãy đợi giây lát rồi thử lại.
core-community-none-community-relays-reachable = Không relay nào của cộng đồng này kết nối được qua { $network }.
core-community-no-relay-accepted-event = Không relay nào nhận sự kiện
core-community-no-relay-accepted-the-event-within = Không relay nào nhận sự kiện trong vòng { $seconds } giây
core-community-only-community-staff-hold = Chỉ đội ngũ quản lý cộng đồng mới có khóa ghi của cộng đồng này; hãy nhờ quản trị viên gửi lại lệnh thăng cấp của bạn
core-community-already-invite-link-labeled = Bạn đã có một liên kết mời tên “{ $label }”. Hãy chọn tên khác.
core-community-needs-permission = { $action } cần quyền { $permission }
core-community-category-needs-name = Danh mục cần có tên
core-community-holds-most-categories = Một cộng đồng có tối đa { $max } danh mục
core-community-no-room-another-category = Không còn chỗ cho danh mục khác
core-community-no-room-between-those = Không còn chỗ giữa các danh mục đó
core-community-no-room-between-those-channels = Không còn chỗ giữa các kênh đó
core-community-category-sets-own-permissions = Danh mục này có quyền riêng, nên kênh trong đó cần quyền Quản lý vai trò để chỉnh các quyền đó
core-community-duplicate-private-channel-read = Bạn không thể nhân bản kênh riêng tư mà bạn không đọc được
core-community-channel-permissions-set-above = Kênh này có quyền được đặt cao hơn các vai trò của bạn, nên chỉ người ở cấp cao hơn mới nhân bản được
core-community-channel-made-but-not = Kênh đã được tạo, nhưng chưa sao chép được hết mọi thứ sang: { $error }
core-community-no-room-order-these = Không còn chỗ để sắp xếp các mục này
core-community-making-channel-private-needs = Để đặt kênh thành riêng tư, cộng đồng phải dùng hệ thống vai trò mới
core-community-only-edit-private-channel = Bạn chỉ chỉnh sửa được kênh riêng tư mà bạn đọc được
core-community-channel-public-every-member = Kênh công khai: mọi thành viên đều đã đọc được
core-community-channel-is-public-every-member-already = Kênh công khai — mọi thành viên đều đã đọc được
core-community-not-authorized-manage-channel = Bạn không có quyền quản lý truy cập của kênh này
core-community-channel-no-permission-less = Kênh không có vai trò truy cập nào không cần quyền để cấp
core-community-channel-public-there-no = Kênh công khai — không có quyền truy cập nào để thu hồi
core-community-owner-supreme-cannot-removed = Chủ sở hữu có quyền tối cao và không thể bị gỡ
core-community-channel-access-role-not = Vai trò truy cập của kênh này chưa được áp dụng — hãy thử lại khi mặt phẳng điều khiển đã sẵn sàng
core-community-we-hold-no-key = Chúng tôi không có khóa của kênh này nên không thể xoay khóa
core-community-roster-read-whole-no = Không đọc đầy đủ được danh sách thành viên nên chưa có kênh nào được xoay khóa
core-community-the-roster-couldn-t-be-read = Không đọc đầy đủ được danh sách thành viên nên chưa có kênh nào được xoay khóa; sẽ thử lại ở lần theo dõi tới
core-community-too-many-invite-links = Có quá nhiều liên kết mời để đồng bộ: hãy thu hồi bớt, hoặc để chúng hết hạn, trước
core-community-private-channel-key-not = Khóa của kênh riêng tư này chưa đến
core-community-copy-invite-list-read = Không đọc được bản sao danh sách lời mời của bạn nên không ghi đè lên: { $error }
core-community-channel-pins-sealed-under = Các ghim của kênh này được niêm phong bằng một khóa mà bạn không có; ghim thêm sẽ xóa chúng
core-community-channel-already-holds-pins = Kênh này đã có { $max } ghim; hãy bỏ một ghim trước
core-community-message-not-found-device = Không tìm thấy tin nhắn trong lịch sử của thiết bị này
core-community-message-wrap-no-longer = Các relay của cộng đồng này không còn phục vụ gói bọc của tin nhắn
core-community-message-from-key-epoch = Tin nhắn đó thuộc một kỷ nguyên khóa mà thiết bị này không còn giữ
core-community-message-seal-form-cannot = Dạng niêm phong của tin nhắn này không thể ghim
core-community-message-proof-did-not = Bằng chứng của tin nhắn này không xác minh được
core-community-message-from-root-epoch = Tin nhắn đó thuộc một kỷ nguyên gốc mà thiết bị này không còn giữ
core-community-no-invite-list-found = Không tìm thấy danh sách lời mời để thu hồi
core-community-control-plane-read-whole = Không đọc đầy đủ được Mặt phẳng điều khiển
core-community-invite-expired = Lời mời này đã hết hạn
core-community-invite-link-been-revoked = Liên kết mời này đã bị thu hồi
core-community-invite-bundle-not-found = Không tìm thấy gói lời mời trên các relay
core-community-timed-out-here-until = Bạn bị tạm khóa chat ở đây đến { $time }
core-community-not-authorized-kick-member = Bạn không có quyền đuổi thành viên này
core-community-only-time-out-members = Bạn chỉ có thể tạm khóa chat các thành viên thấp cấp hơn bạn, với quyền Tạm khóa chat thành viên
core-community-nickname-hold-line-breaks = Biệt danh không được chứa ngắt dòng hoặc ký tự điều khiển
core-community-nickname-most-characters = Biệt danh tối đa { $max } ký tự
core-community-change-nickname-here = Bạn không thể đổi biệt danh ở đây
core-community-only-change-nicknames-members = Bạn chỉ có thể đổi biệt danh của các thành viên thấp cấp hơn bạn, với quyền Quản lý biệt danh
core-community-do-not-outrank-member = Bạn không có cấp cao hơn thành viên này
core-community-rescuing-stranded-members-requires = Giải cứu thành viên bị kẹt cần quyền xoay khóa (chủ sở hữu hoặc BAN)
core-community-rescue-requires-split-community = Giải cứu yêu cầu cộng đồng đã tách khóa (không giữ khóa công khai điều khiển)
core-community-dissolved-accepts-no-new = Cộng đồng này đã giải tán — không nhận thêm thao tác kiểm duyệt nào
core-community-hide-message-channel = Bạn không thể ẩn tin nhắn đó trong kênh này
core-community-only-owner-dissolve-community = Chỉ chủ sở hữu mới có thể giải tán cộng đồng
core-community-been-dissolved-cannot-founded = Cộng đồng này đã giải tán; không thể thành lập lại
core-community-founding-requires-ban-permission = Thành lập lại cần quyền BAN và phải có cấp cao hơn mọi thành viên bị loại
core-community-control-plane-too-deep = Mặt phẳng điều khiển của cộng đồng quá sâu để đọc đầy đủ lúc này; đã dừng thành lập lại để không bỏ sót thành viên nào.
core-community-do-member = Bạn không thể làm vậy với thành viên này
core-community-move-them-voice-channel = Hãy chuyển họ sang một kênh thoại
core-community-banned-from-community = Bạn bị cấm khỏi cộng đồng này
core-community-fragment-would-not-open = Không mở được một mảnh dữ liệu, và có thể đó là bản mới nhất — từ chối ghi
core-community-no-relay-we-write = Không relay nào mà chúng tôi ghi tới trả lời yêu cầu đọc
core-community-hold-fragments-refusing-rewrite = Chỉ có { $count }/{ $total } mảnh — từ chối ghi lại một tập chưa đọc đầy đủ
core-community-tombstone-published-but-relays = Bia mộ đã được đăng nhưng không có trên các relay
core-community-admin-rights-synced-device = Quyền quản trị của bạn chưa đồng bộ trên thiết bị này — hãy mở lại cộng đồng và thử lại
core-community-founded-mid-action-epoch = Cộng đồng đã được thành lập lại giữa chừng thao tác (kỷ nguyên { $old } -> { $new }); hãy thử lại
core-community-hold-community-staff-write = Bạn không có khóa ghi của đội ngũ quản lý cộng đồng này, nên chưa thể thăng cấp lên quản lý
core-community-held-staff-write-key = Khóa ghi của đội ngũ quản lý cộng đồng này đang lưu bị hỏng; hãy đồng bộ lại trước khi thăng cấp
core-community-only-community-owner-grant = Chỉ chủ cộng đồng mới có thể cấp @admin
core-community-only-community-owner-revoke = Chỉ chủ cộng đồng mới có thể thu hồi @admin
core-community-managing-roles-needs-manage = Quản lý vai trò cần quyền Quản lý vai trò
core-community-role-current-state-could = Không lấy được trạng thái hiện tại của vai trò này; hãy thử lại khi các relay đã phục vụ mặt phẳng điều khiển
core-community-holds-most-roles = Một cộng đồng có tối đa { $max } vai trò
core-community-there-no-room-beneath = Không còn chỗ bên dưới vai trò của bạn cho vai trò mới; hãy sắp xếp lại các vai trò trước
core-community-give-role-permissions-hold = Bạn không thể cấp cho vai trò những quyền mà bạn không có
core-community-only-edit-roles-beneath = Bạn chỉ có thể chỉnh sửa các vai trò thấp hơn vai trò của bạn
core-community-role-channel-changed-once = Không thể đổi kênh của vai trò sau khi đã tạo
core-community-move-permissions-hold = Bạn không thể di chuyển "{ $role }": vai trò này có những quyền bạn không có
core-community-still-uses-legacy-roster = Cộng đồng này vẫn dùng danh sách thành viên cũ
core-community-roles-read-try-again = Không đọc được các vai trò của cộng đồng; hãy thử lại
core-community-no-room-left-bottom = Không còn chỗ ở cuối; hãy sắp xếp lại các vai trò trước
core-community-only-move-roles-beneath = Bạn chỉ có thể di chuyển các vai trò thấp hơn vai trò của bạn, tới vị trí thấp hơn vai trò của bạn
core-community-no-room-between-those-roles-move = Không còn chỗ giữa các vai trò đó; hãy di chuyển vai trò bên cạnh trước
core-community-moving-there-would-take = Di chuyển "{ $role }" tới đó sẽ lấy mất vai trò này của các thành viên mà bạn không thể cấp lại
core-community-only-delete-roles-beneath = Bạn chỉ có thể xóa các vai trò thấp hơn vai trò của bạn
core-community-give-everyone-permissions-hold = Bạn không thể cấp cho mọi người những quyền mà bạn không có
core-community-only-channel-permissions-set = Chỉ các quyền của kênh mới đặt riêng cho từng kênh được
core-community-no-such-channel-category = Không có kênh hoặc danh mục như vậy
core-community-owner-holds-every-permission = Chủ sở hữu có mọi quyền ở mọi nơi
core-community-only-set-permissions-hold = Bạn chỉ có thể đặt những quyền bạn có, cho các vai trò và thành viên thấp cấp hơn bạn
core-community-syncing-swaps-permissions-set = Việc đồng bộ sẽ đổi những quyền mà bạn không đặt được; hãy nhờ người có thể
core-community-change-who-see-private = Bạn không thể đổi người xem được kênh riêng tư này: chính bạn cũng không có quyền truy cập.
core-community-device-hold-channel-key = Thiết bị này không có khóa của kênh đó
core-community-active-signer-account = Trình ký đang dùng không phải của tài khoản này
core-community-roster-read-whole-no-key-delivered = Không đọc đầy đủ được danh sách thành viên; chưa có khóa nào được gửi
core-community-only-owner-moves-community = Chỉ chủ sở hữu mới chuyển cộng đồng sang hệ thống vai trò mới
core-community-already-uses-new-roles = Cộng đồng này đã dùng hệ thống vai trò mới
core-community-moves-new-roles-most = Cộng đồng chỉ chuyển sang hệ thống vai trò mới được khi có tối đa { $max } kênh
core-community-too-many-roles-carry = Có quá nhiều vai trò để chuyển sang
core-community-the-control-plane-couldn-t-be = Không đọc đầy đủ được mặt phẳng điều khiển; chưa có gì thay đổi
core-community-member-holds-permissions-their = Thành viên này có những quyền mà bạn không có, nên các quyết định của họ không thể giữ lại; hãy nhờ người có những quyền đó
core-community-member-decided-more-than = Thành viên này đã quyết định nhiều hơn mức một bản ghi giữ được; chưa có gì thay đổi
core-community-member-earlier-record-being = Bản ghi trước đó của thành viên này chưa được phục vụ; chưa có gì thay đổi, hãy thử lại sau ít phút
core-community-only-owner-sets-owner = Chỉ chủ sở hữu mới đặt được vai trò của chủ sở hữu
core-community-owner-holds-roles-only = Chủ sở hữu chỉ có vai trò trong hệ thống vai trò mới
core-community-only-change-roles-members = Bạn chỉ có thể đổi vai trò của các thành viên thấp cấp hơn bạn
core-community-grant-beneath-own-role = Bạn không thể cấp "{ $role }": vai trò này không thấp hơn vai trò của bạn
core-community-remove-beneath-own-role = Bạn không thể gỡ "{ $role }": vai trò này không thấp hơn vai trò của bạn
core-community-member-holds-most-roles = Một thành viên có tối đa { $max } vai trò
core-community-give-opens-access-someone = Bạn không thể cấp { $what }: nó mở quyền vào { $channels } mà bạn không có. Cần người có quyền thực hiện, hoặc bạn phải có quyền truy cập trước.
core-community-member-current-grant-could = Không lấy được quyền hiện tại của thành viên này; hãy thử lại khi các relay đã phục vụ mặt phẳng điều khiển
core-community-editing-banlist-needs-ban = Chỉnh sửa danh sách cấm cần quyền BAN
core-community-you-do-not-outrank-a-member = Bạn không có cấp cao hơn một thành viên bị cấm trong lệnh này
core-community-private-channel-details-sealed = Thông tin kênh riêng tư này được niêm phong bằng một khóa mà thiết bị này không có
core-community-history-read-full-try = Không đọc đầy đủ được lịch sử của cộng đồng này; hãy thử lại sau giây lát

core-move-relay-address = { $address } không phải địa chỉ relay
core-move-community-needs-least-one = Cộng đồng cần ít nhất một relay
core-move-community-lists-most-relays = Một cộng đồng liệt kê tối đa { $max } relay
core-move-answer = { $relay } không phản hồi
core-move-account-changed-during-move = Tài khoản đã thay đổi trong lúc chuyển
core-move-accept-which-concord-community = { $relay } không nhận { $what }, thứ mà cộng đồng Concord cần, nên chưa có gì thay đổi. Phản hồi: { $error }
core-move-rate-limiting-check-relay = Nó đang giới hạn tốc độ lượt kiểm tra, và một relay bỏ bớt dữ liệu khi quá tải sẽ làm mất bài đăng của cộng đồng này lúc đông người.
core-move-said-saved-test-but = { $relay } báo đã lưu { $what } thử nhưng không trả lại khi được hỏi, nên chưa có gì thay đổi.{ $load }
core-move-only-reached-over-device = { $relay } chỉ kết nối được qua { $kind }, mà thiết bị này hiện không dùng { $kind }, nên không kiểm tra được và chưa có gì thay đổi.
core-move-checking = Đang kiểm tra { $relay }
core-move-checking-relays = Đang kiểm tra { $count ->
   *[other] { $count } relay
}
core-move-copying-message-history-far = Đang sao chép lịch sử tin nhắn (đã được { $count })
core-move-refused-some-message-history = { $relay } đã từ chối một phần lịch sử tin nhắn ({ $error })
core-move-catching-up-anything-posted = Đang cập nhật những gì được đăng trong lúc này
core-move-channel-histories-read-whole = { $count ->
   *[other] { $count } lịch sử kênh
} không đọc đầy đủ được từ các relay cũ, nên một số bài cũ có thể thiếu trên relay mới
core-move-reading-community-from-relays = Đang đọc cộng đồng từ các relay của nó
core-move-none-relays-could-read = Không đọc được relay nào của cộng đồng
core-move-read-end = Không đọc hết được { $relay }
core-move-read-whole = Không đọc đầy đủ được
core-move-community-rules-read-full = Không đọc đầy đủ được các quy tắc của cộng đồng này ({ $error }), nên chưa có gì thay đổi.
core-move-parts-community-history-read = { $count ->
   *[other] { $count } phần
} lịch sử cộng đồng không đọc đầy đủ được từ các relay cũ
core-move-copying-community-structure = Đang sao chép cấu trúc cộng đồng
core-move-accept-all-community-events = { $relay } không nhận hết các sự kiện của cộng đồng, nên chưa có gì thay đổi. Phản hồi: { $error }
core-move-confirming-holds = Đang xác nhận { $relay } đã lưu
core-move-accepted-community-events-but = { $relay } đã nhận các sự kiện của cộng đồng nhưng không trả lại đầy đủ, nên chưa có gì thay đổi.
core-move-announcing-move = Đang thông báo việc chuyển
core-move-community-no-longer-held = Cộng đồng này không còn được lưu
core-move-community-relays-changed-while = Các relay của cộng đồng đã đổi trong lúc chuyển nên chưa thông báo gì; hãy thử lại
core-move-none-current-relays-took = Không relay hiện tại nào nhận thông báo, nên thành viên không biết được việc chuyển và chưa có gì thay đổi ({ $error })
core-move-take-announcement = { $relay } không nhận thông báo ({ $error })
core-move-updating-community-list = Đang cập nhật danh sách cộng đồng của bạn

core-channel-join-calls-channel = Bạn không thể tham gia cuộc gọi trong kênh này
core-channel-only-channel-writers-post = Chỉ người được phép ghi của kênh này mới đăng được ở đây

core-crypto-account-changed-before-write = Tài khoản đã thay đổi trước khi ghi; khóa của nó không còn được mở
core-crypto-decryption-failed-wrong-key = Giải mã thất bại (sai khóa hoặc dữ liệu hỏng)
core-crypto-account-key-derivation-from = Cách dẫn xuất khóa của tài khoản này đến từ một bản Vector mới hơn; hãy cập nhật để mở khóa
core-crypto-account-key-derivation-record = Bản ghi dẫn xuất khóa của tài khoản này bị hỏng
core-crypto-account-encryption-changed-while = Mã hóa của tài khoản này đã thay đổi trong lúc mở khóa; hãy nhập lại PIN
core-crypto-incorrect-password = Mật khẩu không đúng
core-crypto-encryption-failed = Mã hóa thất bại: { $error }
core-crypto-file-too-large-encrypt = Tệp quá lớn để mã hóa thành một tệp đính kèm (trên 64 GiB)
core-crypto-refusing-download-name-outside = Từ chối tên tệp tải xuống nằm ngoài thư mục tải xuống
core-crypto-file-changed-while-being = Tệp đã thay đổi trong lúc đang gửi. Hãy đính kèm lại để gửi.

core-delete-account-changed-before-deletion = Tài khoản đã thay đổi trước khi lệnh xóa được ký

core-emoji-pack-not-found-any = Không tìm thấy gói trên relay nào
core-emoji-equip-most-packs-remove = Bạn có thể trang bị tối đa { $max } gói. Hãy gỡ một gói để thêm gói khác.
core-emoji-pack-hold-most-emojis = Một gói chứa tối đa { $max } emoji.
core-emoji-cannot-delete-pack-own = Không thể xóa gói không phải của bạn
core-emoji-account-swapped-during-reorder = Tài khoản đã đổi trong lúc sắp xếp — đã hủy

core-send-too-large-send-once = Quá lớn để gửi: { $size } sau khi mã hóa, relay chỉ nhận tối đa 64 KB
core-send-read-file = Không đọc được tệp: { $error }
core-send-upload-failed = Tải lên thất bại:
core-send-upload-failed-error = Tải lên thất bại: { $error }
core-send-no-relay-accepted-message = Không relay nào nhận tin nhắn.
core-send-failed-send-dm-after = Gửi tin nhắn riêng thất bại sau { $max } lần thử (không relay nào nhận gift-wrap)
core-send-invalid-npub = npub không hợp lệ: { $error }

core-i2p-service-port-i2p-sam = Dịch vụ ở cổng { $port } không phải cầu nối I2P SAM.
core-i2p-sam-port = SAM { $version } ở cổng { $port }
core-i2p-not-answering = Không phản hồi
core-i2p-building = Đang dựng… { $seconds } giây
core-i2p-off-i2p-only = Tắt (chỉ I2P)
core-i2p-no-outproxy-answering = Không outproxy nào phản hồi
core-i2p-through = Qua { $name }
core-i2p-not-used-yet = Chưa dùng
core-i2p-reach-i2p-router-127 = Không kết nối được router I2P của bạn tại 127.0.0.1:{ $port }.
core-i2p-router-open-session = Router của bạn không mở được phiên: { $error }
core-i2p-lost-i2p-session-reconnecting = Mất phiên I2P. Đang kết nối lại.
core-i2p-refused-port = Từ chối cổng { $port } ({ $code })
core-i2p-busy = Bận ({ $code })
core-i2p-router-closed-session = Router đã đóng phiên
core-i2p-router-closed-connection = Router đã đóng kết nối
core-i2p-no-router-answered-port = Không router nào phản hồi ở cổng { $port }
core-i2p-found-router-sam = Đã tìm thấy router. SAM { $version }.
core-i2p-no-router-answered-on-this-port = Không router nào phản hồi ở cổng này.
core-i2p-port-sam-bridge = Cổng này không phải cầu nối SAM.
core-i2p-router-asks-sam-username = Router của bạn yêu cầu tên người dùng và mật khẩu SAM.
core-i2p-router-turned-down-sam = Router của bạn đã từ chối tên người dùng hoặc mật khẩu SAM.
core-i2p-router-sam-too-old = SAM của router quá cũ. Vector cần 3.2 trở lên.
core-i2p-router-speaks-sam-vector = Router của bạn dùng SAM { $version }. Vector cần 3.2 trở lên.
core-i2p-looking = Đang tìm…
core-i2p-tunnels = Đường hầm
core-i2p-ready = Sẵn sàng
core-i2p-waiting = Đang chờ…

core-image-svg-images-supported-use = Không hỗ trợ ảnh SVG; hãy dùng PNG, JPEG, GIF hoặc WebP
core-image-not-image-vector-read = Không phải ảnh mà Vector đọc được (PNG, JPEG, GIF hoặc WebP)
core-image-read-strip-metadata = Không đọc được ảnh { $format } này để xóa siêu dữ liệu
core-image-x-too-many-pixels = Ảnh này là { $width }x{ $height }: quá nhiều điểm ảnh để mã hóa lại
core-image-brought-under-kb = Không thể giảm ảnh này xuống dưới { $size } KB
core-image-gif-declares-x-canvas = GIF này khai báo khung { $width }x{ $height }; tối đa 4096x4096

core-inbox-i2p-only-their-inbox = Chế độ chỉ I2P đang bật nên các relay hộp thư của họ bị tắt.
core-inbox-their-inbox-relays-only = Các relay hộp thư của họ chỉ kết nối được qua { $network }.
core-inbox-none-their-inbox-relays = Không relay hộp thư nào của họ kết nối được trên mạng này.
core-inbox-i2p-only-vector-find = Chế độ chỉ I2P đang bật nên Vector không tìm được các relay hộp thư của họ.
core-inbox-vector-find-their-inbox = Vector không tìm được các relay hộp thư của họ trên mạng này.

core-app-dms-no-per-message = Tin nhắn riêng không có hạn hết hạn theo từng tin
core-app-only-own-author-withdraw = Chỉ chính tác giả mới thu hồi được biểu cảm của mình
core-app-empty-image-file = Tệp ảnh trống
core-app-no-blossom-servers-configured = Chưa cấu hình máy chủ Blossom nào
core-app-not-vector-invite-link = Không phải liên kết mời của Vector
core-app-community-been-dissolved-invite = Cộng đồng này đã giải tán — lời mời đã bị gỡ
core-app-npub-hex-pubkey = { $bot } không phải npub hay khóa công khai hex
core-app-empty-file = Tệp trống
core-app-community-been-dissolved = Cộng đồng này đã giải tán
core-app-reacted-message-not-found = Không tìm thấy tin nhắn được biểu cảm
core-app-message-not-found-already = Không tìm thấy tin nhắn (có thể đã bị xóa?)
core-app-no-such-channel-community = Cộng đồng này không có kênh như vậy
core-app-private-channel-no-key = Kênh riêng tư này chưa có khóa (đang chờ nhận khóa mới)
core-app-moderation-tools-require-concord = Công cụ kiểm duyệt cần cộng đồng Concord v2
core-app-policies-require-concord-v2 = Chính sách cần cộng đồng Concord v2
core-app-policy-exceeds-maximum-document = Chính sách vượt quá kích thước tài liệu tối đa
core-app-none-relays-answered = Không relay nào của bạn phản hồi
core-app-founding-requires-concord-v2 = Thành lập lại cần cộng đồng Concord v2
core-app-kicking-requires-concord-v2 = Đuổi thành viên cần cộng đồng Concord v2
core-app-pins-only-available-concord = Ghim chỉ có trong cộng đồng Concord v2
core-app-message-not-pinned = Tin nhắn đó chưa được ghim
core-app-pin-carries-no-attachment = Ghim này không có tệp đính kèm
core-app-roles-need-concord-v2 = Vai trò cần cộng đồng Concord v2
core-app-new-roles-channel-access = Với hệ thống vai trò mới, quyền truy cập kênh được đặt ngay trên kênh
core-app-needs-concord-v2-community = Việc này cần cộng đồng Concord v2
core-app-rescuing-requires-concord-v2 = Giải cứu cần cộng đồng Concord v2
core-app-community-image-url-refused = URL ảnh cộng đồng bị từ chối: { $error }
core-app-community-image-too-large = Ảnh cộng đồng quá lớn
core-app-community-image-failed-integrity = Ảnh cộng đồng không qua được kiểm tra toàn vẹn
core-app-relay-address = { $relay } không phải địa chỉ relay
core-app-voice-relay-https-address = { $relay }: relay thoại là địa chỉ https://
core-app-most-voice-relays = Tối đa { $max } relay thoại
core-app-join-leave-messages-go = Tin nhắn tham gia và rời đi được gửi vào một kênh chat
core-app-new-members-start-public = Thành viên mới bắt đầu trong một kênh văn bản hoặc diễn đàn công khai
core-app-send-uncompressed-share = { $error }; hãy gửi bản chưa nén để chia sẻ nguyên trạng
core-app-invalid-nsec = nsec không hợp lệ: { $error }

core-media-file-changed-while-being = Tệp đã thay đổi trong lúc đang chuyển vào
core-media-keep-file = Không lưu giữ được tệp: { $error }

core-net-only-http-urls-allowed = Chỉ cho phép URL HTTP(S)
core-net-private-internal-ip-addresses = Không cho phép địa chỉ IP riêng/nội bộ
core-net-local-hostnames-not-allowed = Không cho phép tên máy chủ cục bộ
core-net-vector-open-local-proxy = Vector không mở được proxy cục bộ.
core-net-network-changed = Mạng đã thay đổi.

core-embed-not-post-article-video = Không phải tham chiếu tới bài đăng, bài viết hoặc video
core-embed-not-found-any-relay = Không tìm thấy trên relay nào
core-embed-repost-say-what-reposted = Bài đăng lại này không nói rõ đã đăng lại gì
core-embed-reposted-post-wasn-found = Không tìm thấy bài được đăng lại
core-embed-unsupported-nostr-event-kind = Sự kiện Nostr không được hỗ trợ (loại { $kind })

core-notify-sent-message = Đã gửi một tin nhắn
core-notify-sent-you-a-message = Đã gửi cho bạn một tin nhắn
core-notify-new-message = Tin nhắn mới
core-notify-received-message = Bạn nhận được một tin nhắn

core-pins-pin-up-chats-unpin = Bạn có thể ghim tối đa { $max } cuộc trò chuyện — hãy bỏ ghim một cuộc trước
core-pins-chat-not-pinned = Cuộc trò chuyện đó chưa được ghim

core-profile-relays-one-vector-read = Hồ sơ của bạn trên các relay không ở dạng Vector đọc được, nên đã được giữ nguyên
core-profile-find-profile-relays = Không tìm thấy hồ sơ của bạn trên các relay của bạn
core-profile-read-profile-from-relays = Không đọc được hồ sơ của bạn từ các relay của bạn

core-rail-arranged-newer-version-vector = Thanh này được sắp xếp bởi một phiên bản Vector mới hơn
core-rail-holds-most-folders = Một thanh chứa tối đa { $max } thư mục
core-rail-no-such-folder = Không có thư mục như vậy
core-rail-no-such-row = Không có hàng như vậy
core-rail-no-such-community = Không có cộng đồng như vậy

core-download-file-exceeds-maximum-download = Tệp vượt quá kích thước tải xuống tối đa
core-download-cancelled = Đã hủy tải xuống
core-download-failed-prepare-download = Không chuẩn bị được bản tải xuống
core-download-failed-save-download = Không lưu được bản tải xuống

core-expiry-message-already-expired = Tin nhắn đó đã hết hạn

core-signer-network-changed-try-again = Mạng đã thay đổi. Hãy thử lại.
core-signer-connected-yet = Trình ký của bạn chưa kết nối.
core-signer-invalid-bunker-url = URL bunker không hợp lệ: { $error }

core-start-pinned = Không thể ghim mục đó
core-start-pins-were-arranged-newer = Các ghim của bạn được sắp xếp bởi một bản Vector mới hơn; hãy cập nhật để thay đổi
core-start-holds-up-pins = Start chứa tối đa { $max } ghim

core-sync-archive-full-chats = Kho lưu trữ đã đầy ({ $max } cuộc trò chuyện)
core-sync-still-syncing-settings-try = Vẫn đang đồng bộ cài đặt của bạn, hãy thử lại sau giây lát
core-sync-list-full-would-no = Danh sách này đã đầy: sẽ không còn vừa trong một sự kiện

core-tor-exit-timed-out-reaching = Nút thoát Tor hết thời gian khi kết nối tới máy chủ này.
core-tor-timed-out-building-path = Tor hết thời gian khi dựng đường đi. Hãy thử lại.
core-tor-server-refused-connection-from = Máy chủ này từ chối kết nối từ Tor.
core-tor-no-tor-exit-allows = Không nút thoát Tor nào cho phép cổng này.
core-tor-exit-find-server = Nút thoát Tor không tìm thấy máy chủ này.
core-tor-exit-reach-server = Nút thoát Tor không kết nối được tới máy chủ này.
core-tor-server-closed-connection = Máy chủ này đã đóng kết nối.
core-tor-relays-busy-try-again = Các relay Tor đang bận. Hãy thử lại.
core-tor-onion-service-found = Không tìm thấy dịch vụ onion này.
core-tor-onion-service-online-right = Dịch vụ onion này hiện không trực tuyến.
core-tor-reach-onion-service = Không kết nối được dịch vụ onion này.
core-tor-onion-service-answered-incorrectly = Dịch vụ onion này phản hồi sai.
core-tor-onion-service-needs-key = Dịch vụ onion này cần một khóa mà Vector không có.
core-tor-onion-address-valid = Địa chỉ onion đó không hợp lệ.
core-tor-reach-server = Tor không kết nối được tới máy chủ này.
core-tor-needs-data-directories = Tor cần các thư mục dữ liệu của nó.
core-tor-timed-out-after = Tor hết thời gian sau { $seconds } giây.
core-tor-closed-connection = Tor đã đóng kết nối.
core-tor-program-port-tor = Chương trình ở cổng này không phải Tor.
core-tor-refused-vector-connection = Tor đã từ chối kết nối của Vector.
core-tor-answered-incorrectly = Tor phản hồi sai.
core-tor-exit-policy-refused-connection = Chính sách nút thoát của Tor đã từ chối kết nối này.
core-tor-exit-reach-server-network = Nút thoát Tor không kết nối được tới mạng của máy chủ này.
core-tor-onion-service-descriptor-invalid = Bộ mô tả của dịch vụ onion này không hợp lệ.
core-tor-waiting-tor-port-open = Đang chờ Tor ở cổng { $port }. Hãy mở Tor Browser hoặc khởi động tor.
core-tor-waiting-tor-open-tor = Đang chờ Tor. Hãy mở Tor Browser hoặc khởi động tor.
core-tor-vector-built-without-tor = Vector được dựng không có tính năng `tor`.
core-tor-install-via-brew-install = Cài bằng `brew install obfs4proxy`.
core-tor-install-via-apt-install = Cài bằng `apt install obfs4proxy` (hoặc trình quản lý gói của bản phân phối bạn dùng).
core-tor-download-obfs4proxy-exe-from = Tải `obfs4proxy.exe` từ torproject.org và thêm vào PATH.
core-tor-obfs4-supported-android-yet = Android chưa hỗ trợ Obfs4.
core-tor-install-obfs4proxy-platform-add = Cài `obfs4proxy` cho nền tảng của bạn và thêm vào PATH.
core-tor-obfs4-bridges-configured-but = Đã cấu hình cầu nối Obfs4 nhưng không tìm thấy `obfs4proxy` (hoặc `lyrebird`). { $hint }
core-tor-not-running = Tor chưa chạy

core-transfer-code-look-right-number = Mã này có vẻ chưa đúng. Mã gồm một số và ba từ, như 7-orbit-lemon-stage.
core-transfer-one-code-words-check = "{ $word }" không phải một trong các từ của mã. Hãy kiểm tra chính tả.
core-transfer-account-no-key-device = Tài khoản này không có khóa trên thiết bị này để chuyển
core-transfer-newer-transfer-replaced-one = Một lần chuyển mới hơn đã thay thế lần này
core-transfer-no-transfer-running = Không có lần chuyển nào đang chạy
core-transfer-codes-match-check-code = Hai mã không khớp. Hãy kiểm tra mã và thử lại.
core-transfer-another-device-tried-use = Một thiết bị khác đã thử dùng mã này nên việc chuyển đã dừng. Hãy bắt đầu lại với mã mới.
core-transfer-both-devices-signed-new = Cả hai thiết bị đều đã đăng nhập. Trên thiết bị mới, hãy chọn Đăng nhập bằng thiết bị khác ở màn hình đăng nhập.
core-transfer-neither-device-signed-signed = Cả hai thiết bị đều chưa đăng nhập. Trên thiết bị đã đăng nhập, hãy mở Cài đặt và chọn Đăng nhập trên thiết bị khác.
core-transfer-other-device-running-different = Thiết bị kia đang chạy một phiên bản Vector khác. Hãy cập nhật cả hai rồi thử lại.
core-transfer-declined-other-device = Việc chuyển đã bị từ chối trên thiết bị kia của bạn.
core-transfer-account-arrive-intact-nothing = Tài khoản không đến nguyên vẹn nên chưa lưu gì. Hãy thử lại.
core-transfer-number-entered-wrong-too = Số đã bị nhập sai quá nhiều lần. Hãy bắt đầu lại.
core-transfer-something-went-wrong-between = Đã xảy ra lỗi giữa hai thiết bị. Hãy thử lại.
core-transfer-both-devices-same-side = Cả hai thiết bị cùng ở một phía của việc chuyển. Một thiết bị phải đã đăng nhập và thiết bị kia phải là thiết bị mới.
core-transfer-the-number-was-entered-wrong-too = Số đã bị nhập sai quá nhiều lần trên thiết bị kia của bạn. Hãy bắt đầu lại.
core-transfer-other-device-stopped-waiting = Thiết bị kia của bạn đã ngừng chờ. Hãy bắt đầu lại.
core-transfer-cancelled-other-device = Việc chuyển đã bị hủy trên thiết bị kia của bạn.
core-transfer-lost-connection-relays-check = Mất kết nối tới các relay. Hãy kiểm tra kết nối và đồng hồ của thiết bị có đúng không.
core-transfer-nothing-happened-while-transfer = Một lúc không có gì xảy ra nên việc chuyển đã dừng. Hãy bắt đầu lại khi bạn sẵn sàng.
core-transfer-code-expired-start-again = Mã đã hết hạn. Hãy bắt đầu lại để lấy mã mới.
core-transfer-reach-relays-check-connection = Không kết nối được các relay. Hãy kiểm tra kết nối và thử lại.

core-network-valid-server-address = Đó không phải địa chỉ máy chủ hợp lệ.
core-network-enter-b32-i2p-address = Hãy nhập địa chỉ .b32.i2p.
core-network-enter-onion-address = Hãy nhập địa chỉ .onion.
core-network-addresses-supported-yet = Chưa hỗ trợ địa chỉ { $kind }.
core-network-already-running = Một mạng đang chạy rồi.
core-network-add-up-8-outproxies = Bạn có thể thêm tối đa 8 outproxy.
core-network-enter-name-up-32 = Hãy nhập tên tối đa 32 ký tự.
core-network-enter-b32-i2p-i2p = Hãy nhập địa chỉ .b32.i2p hoặc .i2p.
core-network-outproxy-already-list = Outproxy này đã có trong danh sách.
core-network-keep-one-outproxy-turn = Hãy giữ một outproxy bật, hoặc bật chế độ chỉ I2P.
core-network-save-applies-until-vector = Không lưu được. Thay đổi chỉ có hiệu lực đến khi Vector khởi động lại.
core-network-i2p-address = Địa chỉ I2P
core-network-vector-still-connecting = Vector vẫn đang kết nối.
core-network-still-connecting = { $network } vẫn đang kết nối.
core-network-cant-reach-tor = Không kết nối được Tor tại 127.0.0.1:{ $port }.
core-network-i2p-name-router-address = Tên I2P này không có trong sổ địa chỉ của router bạn. Hãy dùng địa chỉ .b32.i2p của nó.
core-network-i2p-address-online-right = Địa chỉ I2P này hiện không trực tuyến.
core-network-outproxy-reach-server = Outproxy { $name } không kết nối được tới máy chủ này.
core-network-no-outproxy-here-allows = Không outproxy nào ở đây cho phép cổng { $port }.
core-network-timed-out = Hết thời gian.
core-network-use-wss-ws-i2p = Hãy dùng wss://, hoặc ws:// cho địa chỉ .i2p hay .onion.
core-network-relay-url-must-include = URL relay phải có máy chủ
core-network-server-only-reachable-over = Máy chủ này chỉ kết nối được qua { $network }.
core-network-vector-reach-addresses-yet = Vector chưa kết nối được địa chỉ { $network }.
core-network-i2p-only-server-off = Chế độ chỉ I2P đang bật nên máy chủ này bị tắt.
core-network-i2p-reach-bare-ip = I2P không kết nối được địa chỉ IP trần.
core-network-local-addresses-reachable-over = Địa chỉ cục bộ không kết nối được qua I2P.
core-network-blocked = Bị chặn: { $detail }
core-network-inside = Bên trong { $network }
core-network-through = Qua { $address } của nó
core-network-through-tor = Qua Tor
core-network-through-outproxy = Qua outproxy { $name }
core-network-through-an-outproxy = Qua một outproxy
core-network-build-include = Bản dựng này không có { $network }.
core-network-look-up-i2p-only = Không tra cứu được ở chế độ chỉ I2P.
core-network-relay-list = Relay này không liệt kê { $noun }.
core-network-relay-lists = Relay này có liệt kê { $noun }.
core-network-checked-serves = Đã kiểm tra. Nó phục vụ { $host }.
core-network-address-serve-vector-use = Địa chỉ này không phục vụ { $host }. Vector sẽ không dùng nó.
core-network-connect-check-address = Hãy kết nối { $network } để kiểm tra địa chỉ này.
core-network-server-no-yet = Máy chủ này chưa có { $address }.
core-network-cancelled = Đã hủy.

core-wallpaper-image-too-large-mb = Ảnh quá lớn ({ $size } MB). Hình nền tối đa { $max } MB.
core-wallpaper-wallpapers-must-image-files = Hình nền phải là tệp ảnh.
core-wallpaper-svg-too-complex-use = SVG đó quá phức tạp để làm hình nền.
core-wallpaper-no-wallpaper-preview-publish = Không có bản xem trước hình nền để đăng. Hãy chọn ảnh trước.
core-wallpaper-upload-failed = Tải hình nền lên thất bại: { $error }
core-wallpaper-send-wallpaper-check-relays = Không gửi được hình nền. Hãy kiểm tra các relay chung giữa bạn và người liên hệ có kết nối được không, rồi thử lại. ({ $error })
core-wallpaper-download-failed = Tải hình nền xuống thất bại: { $error }
core-wallpaper-remove-wallpaper-check-relays = Không xóa được hình nền. Hãy kiểm tra các relay chung giữa bạn và người liên hệ có kết nối được không, rồi thử lại. ({ $error })

core-permission-read-clipboard = Đọc bộ nhớ tạm
core-permission-write-clipboard = Ghi bộ nhớ tạm
core-permission-autoplay-media = Tự động phát media
core-permission-screen-capture = Chụp màn hình
core-permission-midi-devices = Thiết bị MIDI
core-permission-keep-screen = Giữ màn hình luôn bật
core-permission-speaker-selection = Chọn loa
core-permission-light-sensor = Cảm biến ánh sáng
core-permission-access-microphone-voice-chat = Truy cập micro của bạn để trò chuyện thoại hoặc ghi âm
core-permission-access-camera-video-calls = Truy cập camera của bạn để gọi video hoặc chụp ảnh
core-permission-access-device-location = Truy cập vị trí thiết bị của bạn
core-permission-read-text-from-clipboard = Đọc văn bản từ bộ nhớ tạm của bạn
core-permission-copy-text-clipboard = Sao chép văn bản vào bộ nhớ tạm của bạn
core-permission-enter-fullscreen-mode = Vào chế độ toàn màn hình
core-permission-automatically-play-audio-video = Tự động phát âm thanh và video
core-permission-capture-screen-window = Chụp màn hình hoặc cửa sổ của bạn
core-permission-connect-midi-instruments-controllers = Kết nối với nhạc cụ và bộ điều khiển MIDI
core-permission-play-video-floating-window = Phát video trong cửa sổ nổi
core-permission-prevent-screen-from-sleeping = Ngăn màn hình của bạn tắt
core-permission-choose-which-speaker-use = Chọn loa dùng để phát âm thanh
core-permission-detect-device-acceleration-movement = Phát hiện gia tốc và chuyển động của thiết bị
core-permission-detect-device-rotation-orientation = Phát hiện xoay và hướng của thiết bị
core-permission-access-compass-magnetic-field = Truy cập la bàn và từ trường

core-permission-detect-ambient-light-levels = Phát hiện độ sáng môi trường
core-permission-connect-bluetooth-devices = Kết nối với thiết bị Bluetooth
core-permission-camera = Camera
core-permission-location = Vị trí
core-permission-fullscreen = Toàn màn hình
core-permission-accelerometer = Gia tốc kế
core-permission-gyroscope = Con quay hồi chuyển
core-permission-magnetometer = Từ kế
core-permission-bluetooth = Bluetooth

## Mini Apps.

core-miniapp-listing-keeps-app-id = Mục đăng giữ nguyên App ID
core-miniapp-only-publisher-edit-listing = Chỉ nhà phát hành mới có thể sửa mục đăng này
core-miniapp-realtime-unavailable = Không dùng được thời gian thực: { $error }
core-miniapp-not-community-channel = Không phải kênh cộng đồng
core-miniapp-invalid-mini-app = Mini App không hợp lệ: { $error }
core-miniapp-invalid-manifest-too-large = Manifest không hợp lệ: quá lớn
core-miniapp-invalid-manifest = Manifest không hợp lệ: { $error }
core-search-prepare-failed = Không thể chuẩn bị truy vấn tìm kiếm: { $error }
core-search-query-failed = Không thể chạy truy vấn tìm kiếm: { $error }
