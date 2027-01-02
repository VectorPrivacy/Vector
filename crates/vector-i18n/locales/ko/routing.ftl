### ko: machine-drafted, awaiting review by native speakers.

## Settings > Privacy > Routing

routing-standard = 일반
routing-in-use = 사용 중
routing-choose = Vector의 연결 방식을 선택하세요.
routing-missing = 이 빌드에는 { $network } 기능이 들어 있지 않아요.
routing-direct-note = 릴레이와 서버에 바로 연결해요.
routing-connected = 연결됐어요.
routing-bootstrapping-at = 시작하는 중 { $percent }%…
routing-bootstrapping = 시작하는 중…
routing-failed = 시작하지 못했어요.
routing-starting = 시작하는 중…
routing-connected-inside = I2P 안에서만 연결됐어요.
routing-finding-router = 라우터를 찾는 중…
routing-building-tunnels = 터널을 만드는 중…
routing-not-in-use = 지금은 사용하지 않아요.
routing-held-call = 네트워크를 바꾸려면 먼저 통화를 끝내세요.
routing-held-tor = Tor가 연결될 때까지 기다려 주세요.
routing-retrying-in = { $seconds }초 후 다시 시도해요.
routing-retry-now = 지금 다시 시도
routing-retry = 다시 시도
routing-choose-title = 네트워크 선택
routing-tor-title = Tor를 거쳐 연결
routing-direct-title = 직접 연결
routing-route-through = { $network } 네트워크를 거쳐 연결
routing-spoken-connected = { $network } 연결됨.
routing-spoken-failed = { $network } 시작하지 못함.
routing-spoken-connecting = { $network } 연결 중.
routing-visit-tor = torproject.org 열기
routing-use = { $network } 사용

## Tor

routing-tor-external = 실행 중인 Tor 사용
routing-save = 저장
routing-find = 찾기
routing-port = 포트
routing-found-tor-browser = 포트 { $port }에서 Tor 브라우저를 찾았어요.
routing-found-tor = 포트 { $port }에서 Tor를 찾았어요.
routing-no-tor = Tor를 찾지 못했어요. Tor 브라우저를 열거나 tor를 실행하세요.
routing-bridges = 브리지 사용
routing-multi-circuit = 다중 회로
routing-bridges-none = 등록한 브리지가 없어요.
routing-bridges-count = 브리지 { $count }개 등록됨
routing-obfs4-missing = obfs4 브리지를 쓰려면 obfs4proxy가 있어야 해요. 설치하기 전에는 저장할 수 없어요.
routing-bridges-hint = 브리지를 한 줄에 하나씩 입력하세요. DPI를 우회하는 obfs4를 추천해요. 비공개 브리지는 기본 형식(IP:포트 지문)도 쓸 수 있어요.
routing-bridges-get = 브리지는 bridges.torproject.org에서 받을 수 있어요.
routing-apply-reconnect = 적용하고 다시 연결
routing-circuit-new-tip = 새 회로 만들기
routing-circuit-new = 새로 만들기
routing-circuits = 회로
routing-circuit-active = 사용 중인 회로
routing-circuits-external = 회로는 실행 중인 Tor가 만들어요. 새로 만들기를 누르면 서버마다 새 회로를 써요.
routing-circuits-active = 사용 중인 회로
routing-circuits-across = 릴레이와 서버 { $hosts }곳에 쓰이고 있어요. 각각의 회로는 해당 정보 화면에서 볼 수 있어요.
routing-circuit-building = 회로를 만드는 중…
routing-circuit-failed = 실패했어요: { $error }
routing-circuit-none = 사용 중인 회로가 없어요.
routing-hop-guard = 가드
routing-hop-middle = 중간
routing-hop-exit = 출구
routing-hop-onion = 어니언
routing-hop-rendezvous = 랑데부
routing-hop-bridge = { $position } · 브리지

## I2P

routing-connection = 연결
routing-test = 테스트
routing-router = 라우터
routing-signs-in-as = { $user } 계정으로 로그인해요.
routing-remove = 삭제
routing-sam-password = SAM 비밀번호
routing-username = 사용자 이름
routing-password = 비밀번호
routing-add-sam-password = SAM 비밀번호 추가
routing-address = 주소
routing-address-account = 내 릴레이
routing-address-shared = 다른 서버
routing-new-address = 새 주소
routing-renew = 갱신
routing-i2p-only = I2P 전용
routing-stranded = 내 릴레이 중 I2P에서 쓸 수 있는 릴레이가 없어요.
routing-open-network = 네트워크 설정 열기
routing-only-note = I2P 서버와 직접 추가한 I2P 주소에만 연결해요.
routing-outproxies = 아웃프록시
routing-reset = 초기화
routing-move-up = 위로 이동
routing-move-down = 아래로 이동
routing-stale = 마지막으로 확인한 값이에요. 지금은 I2P에 연결되어 있지 않아요.
routing-on = 켜짐
routing-off = 꺼짐
routing-name = 이름
routing-add-outproxy = 아웃프록시 추가
routing-outproxies-max = 아웃프록시는 최대 { $count }개까지 추가할 수 있어요.
routing-foot = SAM을 켠 i2pd나 Java I2P와 함께 쓸 수 있어요.
routing-health-untried = 아직 써 보지 않음
routing-health-resting = { $minutes }분간 쉬는 중
routing-health-failing = 연결 안 됨
routing-health-ok = 정상
routing-health-ok-except = 정상 (포트 { $ports } 제외)
routing-health-refuses = 포트 { $ports } 거부함
routing-health-unreached = 아직 연결한 적 없음

## The line over the chat list while the network holds traffic back.

routing-notice-router-unreachable = I2P 라우터가 응답하지 않아요.
routing-notice-sam-refused = 이 포트에서 실행 중인 것은 I2P 라우터가 아니에요.
routing-notice-sam-too-old = I2P 라우터 버전이 너무 낮아서 Vector와 함께 쓸 수 없어요.
routing-notice-sam-auth-required = I2P 라우터에 비밀번호가 필요해요.
routing-notice-sam-auth-failed = I2P 라우터 비밀번호가 맞지 않아요.
routing-notice-session-failed = I2P 라우터가 세션을 열지 못했어요.
routing-notice-session-lost = I2P에 다시 연결하는 중이에요.
routing-notice-tor-failed = Tor에 연결하지 못했어요.
routing-notice-not-starting = { $network } 네트워크가 시작되지 않아요.
routing-notice-unnamed-not-starting = 네트워크가 시작되지 않아요.
routing-notice-stranded = I2P 전용이 켜져 있는데, I2P에서 쓸 수 있는 릴레이가 없어요.
routing-notice-no-outproxy = 지금 연결할 수 있는 아웃프록시가 없어요.

## Routing's popups, toasts and notes

routing-new-address-toast = 새 I2P 주소를 사용 중이에요.
routing-port-auto = 자동
routing-i2p-only-ask = I2P 전용을 켤까요?
routing-i2p-only-ask-text = 내 릴레이 중 I2P에서 쓸 수 있는 릴레이가 없어요. 그래도 I2P 전용을 켤까요?
routing-i2p-only-ask-confirm = 켜기
routing-outproxy-remove-ask = { $name } 아웃프록시를 삭제할까요?
routing-outproxy-remove-text = Vector가 이 아웃프록시를 더 이상 쓰지 않아요.
routing-outproxies-reset-ask = 기본 제공 아웃프록시를 사용할까요?
routing-outproxies-reset-own = 직접 추가한 아웃프록시가 삭제돼요.
routing-outproxies-reset-order = 순서도 처음 상태로 돌아가요.
routing-address-copied = 주소를 복사했어요
routing-no-router = 포트 { $port }에서 I2P 라우터가 응답하지 않아요.
routing-switch-i2p-ask = I2P로 전환할까요?
routing-switch-i2p-text = { $reason } 그래도 전환할까요?
routing-switch = 전환
routing-keep-realtime-ask = 미니 앱을 계속 연결해 둘까요?
routing-keep-realtime-text = 미니 앱은 { $network } 네트워크 밖에서 직접 연결돼요.
routing-keep-realtime-end = 모든 연결이 { $network } 네트워크만 거치게 하려면 종료하세요.
routing-keep = 유지하기
routing-end = 종료
routing-bridges-add-apply = 브리지 주소를 추가한 다음 적용을 누르세요.
routing-bridges-add-save = 브리지 주소를 추가한 다음 저장을 누르세요.
routing-bridges-enabling = 브리지를 켜고 다시 연결하는 중…
routing-bridges-disabling = 브리지를 끄고 다시 연결하는 중…
routing-bridges-applying = 적용하고 다시 연결하는 중…
routing-bridges-saving = 저장하는 중…
routing-bridges-enabled = 브리지를 켰어요. Tor에 다시 연결됐어요.
routing-bridges-disabled = 브리지를 껐어요. Tor에 바로 연결했어요.
routing-bridges-on = 브리지를 켰어요. Tor가 브리지를 거쳐 연결해요.
routing-bridges-off = 브리지를 껐어요. Tor가 바로 연결해요.
routing-bridges-saved = 브리지를 저장했어요. 이제 Tor가 이 브리지를 써요.
routing-bridges-applied = 브리지를 적용했어요. Tor에 다시 연결됐어요.
routing-port-range = 1부터 65535 사이의 포트 번호를 입력하세요.

## Why a network change was refused

routing-pref-not-loaded = 네트워크 설정을 아직 불러오지 못했어요.
routing-change-before-login = 여기서는 로그인하기 전에만 네트워크를 바꿀 수 있어요.
routing-finish-signer = 먼저 서명 앱 연결을 마치거나 취소하세요.
routing-end-call = 네트워크를 바꾸려면 먼저 통화를 끝내세요.
routing-save-failed = 선택한 네트워크를 저장하지 못했어요. Vector를 다시 시작하기 전까지만 적용돼요.
routing-alias-needs-network = 이 주소를 확인하려면 Tor나 I2P를 켜세요.
routing-alias-own-relays = Vector는 내 릴레이의 주소만 찾아봐요.
routing-tor-before-login = 여기서는 로그인하기 전에만 Tor로 바꿀 수 있어요.
routing-circuit-timeout = 회로를 준비하는 데 20초 넘게 걸려서 중단했어요
