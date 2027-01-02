### ko: machine-drafted, awaiting review by native speakers.

day-today = 오늘
day-yesterday = 어제

typing-dm = 입력 중…

typing-group = { $count ->
    [1] { $first } 님이 입력 중…
    [2] { $first } 님, { $second } 님이 입력 중…
    [3] { $first } 님, { $second } 님, { $third } 님이 입력 중…
   *[other] 여러 명이 입력 중…
}

typing-strip = { $count ->
    [1] <b>{ $first }</b> 님이 입력 중
    [2] <b>{ $first }</b> 님, <b>{ $second }</b> 님이 입력 중
    [3] <b>{ $first }</b> 님, <b>{ $second }</b> 님, <b>{ $third }</b> 님이 입력 중
   *[other] { $count }명이 입력 중
}
doing-recording = <b>{ $name }</b> 님이 음성 메시지 녹음 중
doing-recording-short = <b>{ $name }</b> 님이 녹음 중
doing-sending-file = <b>{ $name }</b> 님이 파일 보내는 중
doing-sending-image = <b>{ $name }</b> 님이 사진 보내는 중
doing-sending-video = <b>{ $name }</b> 님이 동영상 보내는 중
doing-sending-audio = <b>{ $name }</b> 님이 오디오 파일 보내는 중
doing-sending-voice = <b>{ $name }</b> 님이 음성 메시지 보내는 중
doing-and-others = { $said }, 외 { $count }명 입력 중
doing-as-yapping = <b>{ $name }</b> 님이 수다 중
doing-as-scribing = <b>{ $name }</b> 님이 일필휘지 중
doing-as-pondering = <b>{ $name }</b> 님이 사색 중
doing-as-waffling = <b>{ $name }</b> 님이 주절주절 중
doing-as-spilling-tea = <b>{ $name }</b> 님이 썰 푸는 중
doing-as-ranting = <b>{ $name }</b> 님이 열변 중
doing-as-cooking = <b>{ $name }</b> 님이 한 건 준비 중
doing-as-scheming = <b>{ $name }</b> 님이 꿍꿍이 중
doing-as-strongly-debating = <b>{ $name }</b> 님이 격론 중
doing-as-daydreaming = <b>{ $name }</b> 님이 공상 중
doing-as-overthinking = <b>{ $name }</b> 님이 생각 과부하 중
doing-as-typing-with-paws = <b>{ $name }</b> 님이 솜방망이로 입력 중
doing-words-typing = 입력 중
doing-words-yapping = 수다 중
doing-words-scribing = 일필휘지 중
doing-words-pondering = 사색 중
doing-words-waffling = 주절주절 중
doing-words-spilling-tea = 썰 푸는 중
doing-words-ranting = 열변 중
doing-words-cooking = 한 건 준비 중
doing-words-scheming = 꿍꿍이 중
doing-words-strongly-debating = 격론 중
doing-words-daydreaming = 공상 중
doing-words-overthinking = 생각 과부하 중
doing-words-typing-with-paws = 솜방망이로 입력 중
doing-own-hint = 복수 계획 중
doing-preview-recording = 음성 메시지 녹음 중…
doing-preview-file = 파일 보내는 중…
doing-preview-image = 사진 보내는 중…
doing-preview-video = 동영상 보내는 중…
doing-preview-audio = 오디오 파일 보내는 중…
doing-preview-voice = 음성 메시지 보내는 중…

hidden-blocked = 차단한 사용자의 메시지
hidden-unauthorized = 작성 권한이 없는 멤버의 메시지
hidden-no-send = 작성 권한이 없는 곳에 올린 메시지
hidden-timed-out = 타임아웃 중에 보낸 메시지
hidden-blocked-run = { $count ->
   *[other] 차단한 사용자의 메시지 { $count }개
}
hidden-hide = { $what } · 숨기기

system-left = <b>{ $name }</b> 님이 나갔어요
system-joined = <b>{ $name }</b> 님이 가입했어요
system-joined-via = <b>{ $name }</b> 님이 가입했어요 ({ $link })
system-removed = <b>{ $name }</b> 님을 내보냈어요
system-wallpaper-changed = { $count ->
    [1] <b>{ $name }</b> 님이 배경화면을 변경했어요
   *[other] <b>{ $name }</b> 님이 배경화면을 { $count }번 변경했어요
}
system-wallpaper-removed = { $count ->
    [1] <b>{ $name }</b> 님이 배경화면을 삭제했어요
   *[other] <b>{ $name }</b> 님이 배경화면을 { $count }번 삭제했어요
}
system-pins-modified = { $count ->
    [1] <b>{ $name }</b> 님이 고정 메시지를 변경했어요
   *[other] <b>{ $name }</b> 님이 고정 메시지를 { $count }번 변경했어요
}
system-hide-title = { $count ->
    [1] 이 시스템 메시지를 숨길까요?
   *[other] 시스템 메시지 { $count }개를 숨길까요?
}
system-hide-text = 커뮤니티의 모두에게서 시스템 메시지를 영구적으로 숨겨요. 되돌릴 수 없어요.
system-timer-set = <b>{ $name }</b> 님이 자동 삭제 타이머를 설정했어요: { $duration }
system-timer-off = <b>{ $name }</b> 님이 자동 삭제 타이머를 껐어요
system-via-tip = { $name } 님의 초대 링크

compose-lock-blocked = 메시지를 보내려면 차단을 해제하세요
compose-lock-dissolved = 삭제된 커뮤니티예요.
compose-lock-no-permission = 이 채널에서는 메시지를 보낼 수 없어요
compose-lock-key-pending = 여기에 글을 쓰는 데 필요한 키를 받는 중이에요
compose-lock-timed-out = { $until }까지 타임아웃 상태예요

chat-end-blocked = 차단한 사용자예요. 새 메시지를 받지 않아요
chat-end-dissolved = 소유자가 이 커뮤니티를 삭제했어요.
chat-end-dissolved-named = 소유자가 { $name } 커뮤니티를 삭제했어요.

wallpaper-remove-title = 배경화면을 삭제할까요?
wallpaper-remove-text = 배경화면을 삭제하고 기본 테마로 되돌려요. 상대방과 내 다른 기기에도 똑같이 적용돼요.
wallpaper-uploading = 업로드 중…
wallpaper-uploading-percent = 업로드 중… { $percent }%

block-user-title = 사용자 차단
block-user-text = 이 사용자를 차단할까요? 더 이상 이 사용자의 DM을 받지 않아요.

chat-notify-failed = 알림 설정
chat-mute-failed = 음소거

unread-jump-syncing = 동기화 중…
unread-jump-syncing-percent = 동기화 중… { $percent }%
unread-jump-unreachable = 읽지 않은 첫 메시지로 이동하지 못했어요.

emoji-unavailable-title = 이모지를 사용할 수 없어요
emoji-unavailable-text = 이 이모지를 불러오지 못했어요. 서버가 오프라인이거나 파일이 삭제됐을 수 있어요.
emoji-unavailable-why = 이 이모지를 불러오지 못했어요 ({ $why }).

block-user-done = 사용자를 차단했어요
unblock-user-done = 사용자 차단을 해제했어요
unblock-user-title = 차단 해제
unblock-user-text = { $name } 님의 차단을 해제할까요?
request-accept-failed = 수락하지 못했어요
wallpaper-remove-failed = 배경화면을 삭제하지 못했어요
self-destruct-share-failed = 자동 삭제 타이머를 바꾸지 못했어요
self-destruct-unshared = { $name } 님의 최근 메시지는 자동으로 삭제되지 않아요. 상대방의 앱이 아직 타이머를 지원하지 않는 것 같아요.
wallpaper-processing = 이미지 처리 중…
wallpaper-bad-image = 이 이미지는 사용할 수 없어요
wallpaper-edit-mode = 편집 모드가 켜져 있어요.
wallpaper-static-title = 움직이지 않는 이미지만 쓸 수 있어요
wallpaper-static-text = Vector 배경화면은 움직이지 않아요. 이미지의 첫 프레임을 대신 사용했어요.
wallpaper-hidden-title = 배경화면
wallpaper-hidden-text = 배경화면을 설정했어요. 화면에 표시하려면 <b>설정 → 디스플레이 → 배경화면</b>을 켜 주세요.
wallpaper-not-sent = 배경화면을 보내지 못했어요

chat-notes = 메모
chat-notes-subtitle = 나에게 보내는 암호화된 메모
chat-call = 통화
chat-options = 채팅 옵션
chat-menu-self-destruct = 자동 삭제 타이머
chat-menu-auto-translate = 자동 번역
chat-menu-edit-channel = 채널 편집
chat-menu-wallpaper-change = 배경화면 변경
chat-menu-wallpaper-remove = 배경화면 삭제

self-destruct-permanent = 영구 보관
self-destruct-channel = 채널 타이머 ({ $duration })
self-destruct-years = { $count ->
   *[other] { $count }년
}
self-destruct-weeks = { $count ->
   *[other] { $count }주
}
self-destruct-days = { $count ->
   *[other] { $count }일
}
self-destruct-hours = { $count ->
   *[other] { $count }시간
}
self-destruct-minutes = { $count ->
   *[other] { $count }분
}
self-destruct-seconds = { $count ->
   *[other] { $count }초
}

chat-timeline = 메시지
day-divider = <b>{ $day }</b>, { $time }
history-loading = 이전 메시지를 불러오는 중…
history-failed = 이전 메시지를 불러오지 못했어요
history-retry = 다시 시도
chat-unread-divider = 새 메시지
chat-start-channel-title = #{ $name } 채널에 오신 것을 환영해요
chat-start-channel = 여기서부터 채널이 시작돼요.
chat-start-channel-alone = 채널이 이제 막 시작됐어요. 인사를 건네 보세요! 👋
chat-start-limited = 여기서부터 대화 기록이 시작돼요.
chat-start-notes = 여기서부터 메모가 시작돼요.
chat-start-dm = 여기서부터 대화가 시작돼요.
unread-jump-lots = 읽지 않은 메시지가 많아요. 계속 불러올까요?
unread-jump-count = 새 메시지 { NUMBER($count) }개 이상

request-title = 메시지 요청
request-load-pictures = 수락하면 미디어와 프로필을 불러와요
request-load = 수락하면 미디어를 불러와요
request-block = 차단
request-accept = 수락
emoji-why-cancelled = 취소됨
emoji-why-not-found = 찾을 수 없음
emoji-why-invalid = 잘못된 이미지
emoji-why-too-large = 이미지가 너무 커요
emoji-why-no-cache = 캐시 폴더가 없어요
emoji-why-bad-url = 잘못된 이모지 URL
emoji-why-integrity = 이미지가 무결성 검사를 통과하지 못했어요
wallpaper-blur = 흐리게
wallpaper-brightness = 밝기

react-by-1 = { $a } 님의 반응
react-by-2 = { $a } 님, { $b } 님의 반응
react-by-3 = { $a } 님, { $b } 님, { $c } 님의 반응
react-by-more = { $count ->
   *[other] { $a } 님, { $b } 님, { $c } 님 외 { $count }명의 반응
}
react-details = 우클릭하면 자세히 볼 수 있어요

jump-present = 최신 메시지로 이동
jump-new = { $count ->
   *[other] 새 메시지 { $count }개
}
jump-new-many = 새 메시지 99개 이상
share-choose-chat = 전달할 채팅을 선택하세요
