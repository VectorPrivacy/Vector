### ko: machine-drafted, awaiting review by native speakers.

voice-mute-for-me = 나만 음소거
voice-unmute-for-me = 나만 음소거 해제
voice-volume = 볼륨

## A moderator's rows

voice-server-mute = 서버 음소거
voice-server-unmute = 서버 음소거 해제
voice-server-deafen = 서버 소리 끄기
voice-server-undeafen = 서버 소리 켜기
voice-move-to = { $channel }(으)로 이동
voice-disconnect = 연결 끊기

## A participant's state, as a small icon's tooltip

voice-sharing-their-screen = 화면 공유 중
voice-camera-on = 카메라 켜짐
voice-muted = 음소거됨
voice-muted-by-mod = 운영자가 음소거함
voice-deafened = 소리 꺼짐
voice-deafened-by-mod = 운영자가 소리를 끔
voice-live = LIVE
voice-you = 나
voice-stage-compact = 얼굴만 보기
voice-stage-minimise = 한 줄로 접기
voice-stage-expand = 통화 전체 보기
voice-note-elsewhere = 다른 앱
voice-note-connecting = 연결 중
voice-elsewhere-tip = 다른 앱에서 이 통화에 참여 중이에요. 서로 들을 수 없어요
voice-path-direct = { $ms }ms, 손실 { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }%, 직접 연결
voice-path-relay = { $ms }ms, 손실 { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }%, 릴레이 경유
voice-path-usual-direct = { $ms }ms (평소 { $usual }ms), 손실 { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }%, 직접 연결
voice-path-usual-relay = { $ms }ms (평소 { $usual }ms), 손실 { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }%, 릴레이 경유
voice-link-loss = 손실 { $percent }%
voice-hide-their-screen = 화면 숨기기
voice-show-their-screen = 화면 보기

## Your controls

voice-mute-key = 음소거 ({ $key })
voice-unmute-key = 음소거 해제 ({ $key })
voice-deafen-key = 소리 끄기 ({ $key })
voice-undeafen-key = 소리 켜기 ({ $key })
voice-camera-turn-off = 카메라 끄기
voice-camera-turn-on = 카메라 켜기
voice-screen-stop = 화면 공유 중지
voice-screen-share = 화면 공유
voice-leave = 통화 나가기
voice-join = 음성 참여
voice-joining = 참여하는 중…

## A shared screen

voice-your-screen = 내 화면
voice-their-screen = { $name } 님의 화면
voice-smaller = 작게
voice-bigger = 크게
voice-hide = 숨기기

## The channel's status line, and the pill while you're elsewhere

voice-nobody = 아직 아무도 없어요
voice-in-call = { $count ->
   *[other] { $count }명 통화 중
}
voice-sharing = 내 화면 공유 중
voice-sharing-watched = { $count ->
   *[other] 내 화면 공유 중 · { $count }명 시청 중
}
voice-no-mic = 마이크 접근 권한 없음: 다른 사람이 내 소리를 들을 수 없어요
voice-unstable = 연결이 불안정해요
voice-unstable-tip = 대부분의 연결이 느리거나 패킷이 손실되고 있어요
voice-no-audio = 오디오 없음
voice-waiting = 다른 사람을 기다리는 중 · { $time }
voice-in-call-time = { $count ->
   *[other] { $count }명 통화 중 · { $time }
}
voice-fallback-name = 음성
voice-here-you = 이 채널의 음성 통화에 참여 중이에요
voice-here-someone = 누군가 음성 통화 중이에요
voice-restore = 채널로 돌아가기 (Esc)
