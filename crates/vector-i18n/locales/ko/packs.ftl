### ko: machine-drafted, awaiting review by native speakers.

## A pack's menu in the emoji picker

packs-share = 팩 공유
packs-edit = 팩 편집
packs-remove = 팩 제거

## An emoji's menu while making a pack

packs-emoji-rename = 이모지 이름 변경
packs-emoji-delete = 이모지 삭제

## Adding and removing packs

packs-remove-failed = 팩을 제거하지 못했어요
packs-add-failed = 팩을 추가하지 못했어요
packs-equipped = 팩을 장착했어요
packs-full-title = 팩 슬롯이 가득 찼어요!
packs-full-text = Vector에서는 팩을 최대 { $max }개까지 장착할 수 있어요. 하나를 제거한 뒤 추가하세요.
packs-full-hint = 먼저 팩을 제거하세요.

## Making or editing a pack

packs-name-placeholder = 팩 이름
packs-save = 팩 저장
packs-upload = 이모지 업로드
packs-upload-full = 최대 { $max }개에 도달했어요
packs-icon-gone = 이 팩 아이콘을 더 이상 쓸 수 없어요(삭제되었을 수 있어요).
packs-emoji-gone = 이 이모지를 더 이상 쓸 수 없어요(삭제되었을 수 있어요).
packs-got-it = 확인
packs-try-again = 다시 시도
packs-error-title = 다시 시도해 주세요.
packs-skip = 건너뛰기
packs-discard = 버리기
packs-delete = 삭제

## Naming an emoji

packs-name-title = 이모지 이름 짓기
packs-shortcode-rules = 영문자, 숫자, 밑줄만 쓸 수 있어요.
packs-name-progress = { $done }/{ $total }
packs-shortcode-used = :{ $shortcode }: 은(는) 이 팩에서 이미 사용 중이에요.
packs-shortcode-taken = 앗! 이미 사용 중인 이름이에요!
packs-shortcode-taken-text = :{ $shortcode }: 은(는) 이 팩의 다른 이모지가 이미 쓰고 있어요. 다른 이름을 골라 주세요.
packs-shortcode-taken-title = 중복된 단축 코드.

## Adding images

packs-crop-failed = 앗! 자르지 못했어요!
packs-too-big = 앗! 파일 크기가 너무 커요!
packs-too-big-text = 이 사진을 256KB 이하로 줄일 수 없었어요. 더 작거나 단순한 사진을 써 보세요.
packs-crop-too-big = 앗! 자른 뒤에도 너무 커요!
packs-crop-too-big-text = 정사각형으로 자르면서 다시 인코딩하니 256KB 제한을 넘었어요. 이미 정사각형인 이미지를 쓰거나 조금 줄인 뒤에 추가해 보세요.
packs-crop-too-big-title = 자르면서 크기가 커졌어요.
packs-bad-format = 앗! 지원하지 않는 형식이에요!
packs-bad-format-text = PNG, JPG, GIF, WebP를 사용하세요.
packs-unreadable = 앗! 읽을 수 없어요!
packs-unreadable-text = { $count ->
   *[other] 이미지 { $count }개를 가져오지 못했어요. PNG, JPG, GIF, WebP를 사용해 보세요.
}
packs-unreadable-title = 지원하지 않는 이미지.

## An emoji that can't be used any more

packs-emoji-large = 앗! 이모지가 너무 커요!
packs-emoji-large-text = 이 이모지는 1MB 크기 제한을 넘어서 사용할 수 없어요. 1MB 이하로 압축한 다음 이 이모지를 삭제하고 작은 버전을 업로드하세요.
packs-emoji-large-title = 압축 후 다시 업로드하세요.
packs-emoji-unavailable = 앗! 이모지를 사용할 수 없어요!
packs-emoji-unavailable-text = 호스트가 이 이모지를 삭제했어요. 다시 업로드하면 해결돼요. 이 이모지를 삭제한 뒤 다시 업로드하세요.
packs-emoji-unavailable-title = 삭제 후 다시 업로드하세요.

## Saving

packs-need-emoji = 앗! 먼저 이모지를 추가하세요!
packs-need-emoji-text = 팩에는 이모지가 하나 이상 있어야 해요. 하나를 추가해서 저장하거나, 삭제해서 초안을 버리세요.
packs-need-name = 앗! 먼저 팩 이름을 정하세요!
packs-need-name-text = 이름을 지어서 저장하거나, 삭제해서 초안을 버리세요.
packs-need-shortcodes = 앗! 이모지에 이름이 필요해요!
packs-need-shortcodes-text = 각 이모지에 이름을 지은 다음 저장하세요.
packs-save-failed = 팩을 저장하지 못했어요
packs-save-failed-text = 이모지는 안전해요. 잃어버린 것은 없어요. 업로드가 끝나지 않았어요(대개 일시적인 네트워크 문제예요). 완료를 눌러 다시 시도하세요.
packs-save-failed-title = 작업 내용은 안전해요.

## Discarding or deleting a pack

packs-discard-title = 이 팩을 버릴까요?
packs-discard-text = 이 팩은 저장된 적이 없어요. 추가한 이모지가 사라져요.
packs-delete-title = 이 팩을 삭제할까요?
packs-delete-text = 미디어 서버의 이모지 파일과 Nostr의 팩이 영구적으로 삭제돼요. 되돌릴 수 없어요.
packs-deleting = 팩 삭제 중
packs-deleting-files = { $count ->
   *[other] 미디어 서버에서 파일 { $count }개를 삭제하는 중…
}
packs-deleting-nostr = Nostr에서 삭제하는 중…
packs-deleting-emoji = 미디어 서버에서 이모지 삭제 중 ({ $done }/{ $total })…
packs-deleting-icon = 팩 아이콘 삭제 중 ({ $done }/{ $total })…
packs-deleting-orphans = { $count ->
   *[other] 남은 파일 { $count }개를 정리하는 중…
}
packs-deleting-pack = Nostr에서 팩을 삭제하는 중…

## A pack's card and details

packs-loading = 팩을 불러오는 중…
packs-unavailable = 팩을 사용할 수 없어요
packs-fetch-failed = 가져오지 못했어요
packs-untitled = 제목 없음
packs-empty = 빈 팩
packs-removing = 제거하는 중…
packs-adding = 추가하는 중…
packs-card-remove = 제거
packs-add-pack = 팩 추가
packs-copy-share-link = 공유 링크 복사
packs-details-count = { $count ->
   *[other] 이모지 <b>{ $count }</b>개
}
packs-emoji-count = { $count ->
   *[other] 이모지 { $count }개
}

## Why an emoji or pack couldn't be uploaded

packs-image-unreadable = 이미지를 읽을 수 없어요(지원하지 않거나 손상된 파일)
packs-file-too-large = 파일이 { $size }KB예요. 최대 { $max }KB까지 가능해요.
packs-file-empty = 빈 파일이에요.
packs-no-media-servers = 설정된 Blossom 서버가 없어요.
packs-needs-emoji = 팩에는 이모지가 하나 이상 있어야 해요.
