### pt-BR: machine-drafted, awaiting review by native speakers.

### O player de áudio nas mensagens e os álbuns de músicas.

audio-not-found = Arquivo de áudio não encontrado
audio-video-not-found = Arquivo de vídeo não encontrado
audio-model-downloading = Baixando modelo...
audio-play = Reproduzir
audio-pause = Pausar
audio-previous = Anterior
audio-next = Próxima
# The progress bar, for screen readers.
audio-seek = Avançar ou voltar
audio-lyrics = Letra
audio-lyrics-hide = Ocultar letra
audio-cover-art = Ver capa

## An album

# $count is how many songs and $minutes how long they last, in whole minutes.
audio-album-stats = { $count ->
    [one] { $count } música · { $minutes } min
    [many] { $count } de músicas · { $minutes } min
   *[other] { $count } músicas · { $minutes } min
}
# $count is how many songs.
audio-album-songs = { $count ->
    [one] { $count } música
    [many] { $count } de músicas
   *[other] { $count } músicas
}
audio-shuffle = Aleatório
audio-repeat = Repetir
audio-repeat-one = Repetir uma
audio-repeat-all = Repetir todas
# $count is how many songs the album has.
audio-show-all = Mostrar todas as { $count } músicas
audio-show-fewer = Mostrar menos

## A video's controls

video-speed = Velocidade de reprodução
video-mute = Silenciar
video-unmute = Reativar o som
video-volume = Volume
video-full-screen = Tela cheia
video-exit-full-screen = Sair da tela cheia
# Opens a picture or video in a separate window of its own.
media-pop-out = Abrir em janela
# Shown over a video while it plays in a separate window.
video-popped-out = Reproduzindo em janela própria

## Turning a voice message into text

# $percent is from 0 to 100.
transcript-downloading = Baixando... { $percent }%
transcript-ready = Pronto!
transcript-download-failed = Falha no download
# $error is why.
transcript-error = Erro: { $error }
transcript-language = Idioma detectado:
transcript-none = Nenhuma transcrição disponível
video-sound-stopped = O som parou de carregar
viewer-scroll-zoom = Role para dar zoom
viewer-pinch-zoom = Faça o gesto de pinça para dar zoom
captions-toggle = Legendas
captions-settings = Configurações de legenda
captions-translate = Traduzir
captions-translate-off = Desativado
captions-spoken = Idioma falado
captions-auto = Detectar automaticamente
captions-auto-heard = Detectar automaticamente ({ $language })
captions-size = Tamanho
captions-size-small = Pequeno
captions-size-medium = Médio
captions-size-large = Grande
captions-size-huge = Enorme
captions-background = Fundo
captions-bg-clear = Nenhum
captions-bg-shaded = Sombreado
captions-bg-solid = Sólido
captions-back = Voltar
captions-model = Baixando o modelo de fala... { $percent }%
captions-fetching = Preparando a tradução...
captions-unavailable = Este vídeo não tem legendas disponíveis
captions-slow = As legendas não dão conta neste dispositivo
captions-retry = Tentar as legendas de novo
captions-sounds = Efeitos sonoros
