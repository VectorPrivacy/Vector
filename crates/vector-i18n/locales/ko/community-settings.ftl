### ko: machine-drafted, awaiting review by native speakers.

## Pages

community-settings-page-overview = 개요
community-settings-page-relays = 릴레이
community-settings-page-roles = 역할
community-settings-page-bans = 밴 목록
community-settings-page-audit = 감사 로그

## Sections

community-settings-section-identity = 아이콘 및 이름
    .keys = 아이콘 아바타 로고 사진 이미지 이름 제목 이름변경 icon avatar logo picture image name title rename
community-settings-section-banner = 배너
    .keys = 배너 커버 헤더 배경 사진 이미지 banner cover header art background picture image
community-settings-section-description = 설명
    .keys = 설명 소개 요약 description about bio summary
community-settings-section-system-messages = 시스템 메시지
    .keys = 시스템 메시지 입장 퇴장 참가 나감 환영 채널 system messages join leave joined left welcome channel
community-settings-section-landing-channel = 시작 채널
    .keys = 시작 채널 첫 신규 멤버 규칙 환영 인증 캡차 온보딩 landing channel first start new members rules welcome verify captcha onboarding
community-settings-section-relay-list = 호스팅 릴레이
    .keys = 릴레이 서버 호스팅 네트워크 노스터 relays servers hosting network nostr
community-settings-section-voice-relays = 음성 릴레이
    .keys = 음성 릴레이 통화 오디오 voice relays iroh calls audio
community-settings-section-ban-list = 밴된 멤버
    .keys = 밴 차단 밴 해제 제거 bans banned unban blocked removed
community-settings-section-audit-list = 감사 로그
    .keys = 감사 로그 기록 변경 이력 작업 누가 언제 audit log history changes actions who when record

## Checking a relay address as it's added

community-settings-relay-invalid = 릴레이 주소가 아니에요.
community-settings-relay-scheme = wss://를 사용하세요. .onion이나 .i2p 주소는 ws://도 쓸 수 있어요.
community-settings-relay-listed = 이미 목록에 있는 릴레이예요.
community-settings-voice-relay-scheme = 음성 릴레이는 https:// 주소예요.
# $count is the most voice relays a community can list.
community-settings-voice-relays-max = { $count ->
   *[other] 음성 릴레이는 최대 { $count }개예요.
}

## Overview

# A tag on an icon or banner picked but not saved yet
community-settings-new = 새 이미지
community-settings-add-banner = 배너 추가
community-settings-no-banner = 배너 없음
community-settings-change-icon = 아이콘 변경
community-settings-change-banner = 배너 변경
community-settings-remove = 삭제
community-settings-remove-banner = 배너 삭제
community-settings-name = 커뮤니티 이름
community-settings-icon-hint = 아이콘은 커뮤니티 바와 모든 초대에 표시돼요. 정사각형 이미지가 가장 깔끔하게 잘려요.
community-settings-description-hint = 어떤 커뮤니티인지 소개해 주세요
community-settings-system-messages = 입장 및 퇴장 메시지
community-settings-system-messages-hint = 비공개 채널로 정하면 그 채널을 읽을 수 있는 멤버에게만 보여요.
community-settings-landing = 신규 멤버의 시작 위치
community-settings-landing-hint = 가입하면 가장 먼저 열리는 채널이에요. 다른 채널을 고르기 전까지 유지돼요.
community-settings-landing-first = 읽을 수 있는 첫 채널
community-settings-system-messages-off = 꺼짐

## Relays

community-settings-auth-tip = AUTH란?
community-settings-add = 추가
community-settings-no-relays = 이 커뮤니티에 등록된 릴레이가 없어요.
community-settings-iroh-relays = n0에서 운영하는 iroh 공개 릴레이를 사용 중이에요.
community-settings-learn-more = 자세히 알아보기
community-settings-relays-lede = 이 커뮤니티의 모든 메시지, 채널, 멤버 목록은 종단간 암호화되어 이 릴레이에 저장돼요.
community-settings-relays-hint = 새 릴레이를 추가하면 먼저 점검한 뒤 커뮤니티 전체 기록을 복사하고, 그다음에 모두가 옮겨 가요. 이전 릴레이는 멤버들에게 새 위치를 알려 줘요.
# Tag on a relay that asks members to sign in before reading. Shown in capitals.
community-settings-relay-auth = AUTH
community-settings-voice-relays-lede = 음성 채널은 종단간 암호화된 상태로 이 릴레이를 거쳐 연결돼요. 각 릴레이는 참여자의 접속 위치를 볼 수 있어요.

## Bans

community-settings-no-matches = 검색 결과가 없어요.
community-settings-no-bans = 이 커뮤니티에는 밴된 사람이 없어요.
# $count is how many banned members the list shows.
community-settings-select-all = 모두 선택 ({ $count })
# $count is how many banned members the list shows.
community-settings-deselect-all = 모두 선택 해제 ({ $count })
# $count is how many banned members match the search.
community-settings-select-matches = 검색 결과 선택 ({ $count })
# $count is how many banned members match the search.
community-settings-deselect-matches = 검색 결과 선택 해제 ({ $count })
community-settings-bans-lede = 밴된 멤버는 이 커뮤니티 어디에서도 글을 쓰거나 말할 수 없고, 밴이 해제되기 전에는 다시 가입할 수 없어요.
# How full the ban list is. $count is how many are banned, $max the most it holds.
community-settings-bans-count = { $count } / { $max }
community-settings-unban-all = 모두 밴 해제
# $count is how many selected members the button unbans.
community-settings-unban = { $count }명 밴 해제
# $count is how many members are being unbanned.
community-settings-unbanning = { $count }명 밴 해제 중…
# $count is how many banned members are selected.
community-settings-selected = { $count ->
   *[other] 멤버 { $count }명 선택됨
}
community-settings-clear = 선택 해제

## Audit Log

community-settings-audit-reading = 이 커뮤니티의 기록을 읽는 중…
community-settings-audit-empty = 아직 기록된 활동이 없어요.
community-settings-show-more = 더 보기
community-settings-audit-compacted = 이 기기를 사용하기 전에 키가 교체돼서, 그 이전 기록 일부는 읽을 수 없어요.
community-settings-sync-report = 동기화 보고서
community-settings-refresh = 새로고침
community-settings-audit-lede = 이 커뮤니티의 모든 변경 내역이에요. 변경한 사람의 서명이 함께 남아요.

## The save bar

# $percent is how much of an upload has gone.
community-settings-saving-progress = 저장 중 { $percent }%
community-settings-saving = 저장 중…
community-settings-save-before-closing = 닫기 전에 변경 사항을 저장하거나 되돌려 주세요
community-settings-unsaved = 저장하지 않은 변경 사항이 있어요
community-settings-reset = 되돌리기
community-settings-save = 변경 사항 저장

# The title over the pages when the community has no name
community-settings-unnamed = 커뮤니티

## Sync Report

community-settings-report-reading = 커뮤니티 정보를 읽는 중…
community-settings-report-flagged = 확인해 보세요
community-settings-report-full = 전체 보고서
community-settings-report-lede = 이 기기에서 읽은 커뮤니티 상태예요. 버전과 짧은 ID만 들어 있어 공유해도 안전해요.
community-settings-report-close = 닫기
community-settings-report-copy = 보고서 복사

## Leaving or deleting a community

community-settings-not-deleted = 삭제하지 않았어요
community-settings-not-deleted-text = 이름이 일치하지 않아 아무것도 바꾸지 않았어요.
community-settings-delete-failed = 삭제하지 못했어요
community-settings-leave-failed = 나가지 못했어요

## Relays

community-settings-auth-title = 이 릴레이는 AUTH를 사용해요
community-settings-auth-text = AUTH 릴레이는 모든 앱에 Nostr 키로 로그인하도록 요구해요. Vector가 내 계정으로 로그인하기 때문에, 릴레이는 연결할 때마다 내 npub이 이 커뮤니티에 속해 있다는 걸 알 수 있어요. AUTH가 없으면 릴레이에는 Concord의 익명 키만 보여요.

    더 빠른 연결과 더 나은 개인정보 보호를 위해 AUTH가 없는 릴레이를 사용하세요.
# $max is the most relays a community can have.
community-settings-relays-max = 릴레이는 최대 { $max }개예요.
community-settings-relays-checking = 새 릴레이를 확인하는 중
community-settings-relay-refused = 이 릴레이는 커뮤니티를 호스팅할 수 없어요
# $relay is the relay's address.
community-settings-relay-cant-hold = { $relay } 릴레이에는 이 커뮤니티를 둘 수 없어요.
community-settings-move-title = 커뮤니티를 옮기기 전에
# <br> is a line break. $cautions is each caution, already set out as paragraphs.
community-settings-move-text = { $cautions }<br><br>그래도 옮길까요?
community-settings-move-anyway = 그래도 옮기기
community-settings-moving = 새 릴레이로 옮기는 중
community-settings-moved = 모든 멤버가 새 릴레이로 함께 이동해요
community-settings-moved-gaps = 옮겼지만 일부 빠진 내용이 있어요
community-settings-unban-failed = 밴을 해제하지 못했어요
community-settings-report-copied = 동기화 보고서를 복사했어요
community-settings-report-unread = 보고서를 읽지 못했어요.
community-settings-audit-unread = 감사 로그를 읽지 못했어요.

## What could go wrong moving to these relays

# $relays lists the relays, in bold.
community-settings-caution-throttled = 테스트 이벤트를 잠깐 몰아서 보냈더니 속도가 제한됐어요: { $relays }. 속도를 제한하는 릴레이에서는 커뮤니티가 붐빌 때 글이 누락되거나 동기화가 어긋날 수 있어요.
# $relays lists the relays and $count is how many.
community-settings-caution-tor = { $relays }에는 Tor로만 연결할 수 있어요. 일반 연결이나 I2P로 Vector를 쓰는 멤버는 연결할 수 없어요.
# $relays lists the relays and $count is how many. Every relay is Tor-only.
community-settings-caution-tor-last = { $relays }에는 Tor로만 연결할 수 있어요. 일반 연결이나 I2P로 Vector를 쓰는 멤버는 연결할 수 없고, 다른 릴레이도 남지 않아서 이 커뮤니티를 이용할 수 없게 돼요.
# $relays lists the relays and $count is how many.
community-settings-caution-i2p = { $relays }에는 I2P로만 연결할 수 있어요. 일반 연결이나 Tor로 Vector를 쓰는 멤버는 연결할 수 없어요.
# $relays lists the relays and $count is how many. Every relay is I2P-only.
community-settings-caution-i2p-last = { $relays }에는 I2P로만 연결할 수 있어요. 일반 연결이나 Tor로 Vector를 쓰는 멤버는 연결할 수 없고, 다른 릴레이도 남지 않아서 이 커뮤니티를 이용할 수 없게 돼요.

## Changing a community's icon or banner

community-art-upload-stopped = 업로드가 중단됐어요
community-art-icon-failed = 아이콘을 변경하지 못했어요
community-art-pick-icon = 커뮤니티 아이콘 선택
community-art-pick-image = 이미지 선택
community-art-unreadable = 이미지를 읽지 못했어요
