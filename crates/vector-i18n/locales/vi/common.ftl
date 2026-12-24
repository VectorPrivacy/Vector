### vi: machine-drafted, awaiting review by native speakers.
### Words and rows shared by many screens.

## Popup buttons

dialog-okay = OK
dialog-confirm = Xác nhận
dialog-cancel = Hủy
dialog-close = Đóng
dialog-open = Mở
dialog-rename = Đổi tên
dialog-save = Lưu
dialog-shift-skip = Mẹo: giữ Shift khi nhấp để bỏ qua bước xác nhận này.

## The window's title bar

window-minimize = Thu nhỏ
window-restore = Khôi phục
window-maximize = Phóng to
window-close = Đóng
help = Trợ giúp

## Vector Web: a hidden button

a11y-web-enable = Bật hỗ trợ trình đọc màn hình

## Shown where an action's answer never came back

backend-stopped = Phần chạy nền của Vector đã dừng

## Toasts once something is on the clipboard

copied = Đã sao chép
copied-link = Đã sao chép liên kết
copied-clipboard = Đã sao chép vào bộ nhớ tạm
copied-app-link = Đã sao chép liên kết ứng dụng
copy-link = Sao chép liên kết
save-failed = Không lưu được

## A download's progress

progress-mb = { NUMBER($done, minimumFractionDigits: 1, maximumFractionDigits: 1) }/{ NUMBER($total, minimumFractionDigits: 1, maximumFractionDigits: 1) } MB

## Shown where an action was dropped before it finished

cancelled = Đã hủy

## The placeholder in a search field

search = Tìm kiếm

## Copying an id, in Advanced mode

copy-id-message = Sao chép ID tin nhắn
    .done = Đã sao chép ID tin nhắn
copy-id-user = Sao chép ID người dùng
    .done = Đã sao chép ID người dùng
copy-id-role = Sao chép ID vai trò
    .done = Đã sao chép ID vai trò
copy-id-community = Sao chép ID cộng đồng
    .done = Đã sao chép ID cộng đồng
copy-id-channel = Sao chép ID kênh
    .done = Đã sao chép ID kênh

## Lengths of time, for choices like a timeout's

time-seconds = { $count ->
   *[other] { $count } giây
}
time-minutes = { $count ->
   *[other] { $count } phút
}
time-hours = { $count ->
   *[other] { $count } giờ
}
time-days = { $count ->
   *[other] { $count } ngày
}
time-weeks = { $count ->
   *[other] { $count } tuần
}

## A countdown's short form

countdown-days = { $days } ngày { $hours } giờ
countdown-hours = { $hours } giờ { $minutes } phút

## The Main Menu toggle on anything that can be pinned there

main-menu-pin = Ghim vào Menu chính
main-menu-unpin = Bỏ ghim

## Numbers

percent = { $value }%

## Joining names

either = { $first } hoặc { $second }

## Stand-in names

community-unnamed = Cộng đồng

## File types in the system's file picker

picker-filter-images = Ảnh
picker-filter-image = Ảnh
picker-filter-audio = Tệp âm thanh
picker-filter-program = Chương trình
picker-filter-files = Tệp
select-search = Tìm kiếm
select-no-match = Không tìm thấy kết quả
