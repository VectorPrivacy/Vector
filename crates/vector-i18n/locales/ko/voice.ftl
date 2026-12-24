### ko: machine-drafted, awaiting review by native speakers.

voice-mute-for-me = 나에게만 음소거
voice-unmute-for-me = 나에게만 음소거 해제
voice-volume = 볼륨

## A moderator's rows

voice-server-mute = 서버 마이크 음소거
voice-server-unmute = 서버 마이크 음소거 해제
voice-server-deafen = 서버 헤드셋 음소거
voice-server-undeafen = 서버 헤드셋 음소거 해제
voice-move-to = { $channel } 채널로 이동
voice-disconnect = 연결 끊기

## A participant's state, as a small icon's tooltip

voice-sharing-their-screen = 화면 공유 중
voice-camera-on = 카메라 켜짐
voice-muted = 음소거됨
voice-muted-by-mod = 운영자가 음소거함
voice-deafened = 헤드셋 음소거됨
voice-deafened-by-mod = 운영자가 헤드셋을 음소거함
voice-live = LIVE
voice-you = 나
voice-stage-compact = 얼굴만 보기
voice-stage-minimise = 한 줄로 접기
voice-stage-expand = 통화 전체 보기
voice-note-elsewhere = 다른 앱
voice-note-connecting = 연결 중
voice-elsewhere-tip = 다른 앱으로 이 통화에 참여 중이라 서로 목소리가 들리지 않아요
voice-path-direct = { $ms }ms, 손실 { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }%, 직접 연결
voice-path-relay = { $ms }ms, 손실 { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }%, 릴레이 경유
voice-path-usual-direct = { $ms }ms (평소 { $usual }ms), 손실 { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }%, 직접 연결
voice-path-usual-relay = { $ms }ms (평소 { $usual }ms), 손실 { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }%, 릴레이 경유
voice-link-loss = 손실 { $percent }%
voice-hide-their-screen = 상대방 화면 숨기기
voice-show-their-screen = 상대방 화면 보기

## Your controls

voice-mute-key = 음소거 ({ $key })
voice-unmute-key = 음소거 해제 ({ $key })
voice-deafen-key = 헤드셋 음소거 ({ $key })
voice-undeafen-key = 헤드셋 음소거 해제 ({ $key })
voice-camera-turn-off = 카메라 끄기
voice-camera-turn-on = 카메라 켜기
voice-screen-stop = 화면 공유 중지
voice-screen-share = 화면 공유
voice-leave = 통화 나가기
voice-join = 음성 채널 참여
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
voice-sharing-watched = 내 화면 공유 중 · { $count }명 보는 중
voice-no-mic = 마이크를 쓸 수 없어서 다른 사람에게 내 목소리가 들리지 않아요
voice-unstable = 연결이 불안정해요
voice-unstable-tip = 연결 대부분이 느리거나 끊기고 있어요
voice-no-audio = 소리 없음
voice-waiting = 다른 사람을 기다리는 중 · { $time }
voice-in-call-time = { $count ->
   *[other] { $count }명 통화 중 · { $time }
}
voice-fallback-name = 음성
voice-here-you = 이 채널의 음성 통화에 참여 중이에요
voice-here-someone = 누군가 음성 통화 중이에요
voice-restore = 채널로 돌아가기 (Esc)
