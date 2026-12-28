### pt-BR: machine-drafted, awaiting review by native speakers.
### A 1:1 call: its window and pill, the controls, and the connection panel.

## What the call is doing, under the other person's name

call-calling = Chamando…
call-incoming = Chamada recebida
call-incoming-video = Chamada de vídeo recebida
call-connecting = Conectando…
call-peer-away = Esperando a pessoa voltar…
call-reconnecting = Reconectando…
# While the other person is muted.
call-status-muted = { $status } · no mudo

## Why a call ended

call-ended = Chamada encerrada
call-ended-declined = Recusada
call-ended-busy = Ocupado
call-ended-no-answer = Sem resposta
call-ended-missed = Chamada perdida
call-ended-connect-failed = Não foi possível conectar
call-ended-disconnected = Conexão perdida
call-ended-audio-failed = Microfone indisponível
call-ended-send-failed = Não foi possível acessar os relays
call-ended-elsewhere = Atendida em outro dispositivo

## Controls

call-mic-off = O acesso ao microfone está desativado
call-mic-denied-muted = Você está no mudo: o Vector não tem acesso ao seu microfone.
call-no-video = Essa pessoa não consegue receber vídeo deste dispositivo
call-camera-failed = Não foi possível abrir a câmera
call-screen-failed = Não foi possível compartilhar a tela
call-not-in-call = Fora de uma chamada

## Asking for the microphone, where the system refused it.

call-mic-access-title = Acesso ao microfone
call-mic-access-text-macos = O Vector não tem acesso ao seu microfone. Permita em Ajustes do sistema → Privacidade e Segurança → Microfone e tente de novo.
call-mic-access-text-windows = O Vector não tem acesso ao seu microfone. Permita em Configurações → Privacidade → Microfone e tente de novo.
call-mic-access-text-other = O Vector não tem acesso ao seu microfone. Permita nas configurações de apps do seu dispositivo e tente de novo.
call-mic-open-settings = Abrir configurações
call-mute = Silenciar microfone
call-unmute = Ativar microfone
call-hang-up = Desligar
# Where a phone plays the call; each tap moves it to the next.
call-sound-earpiece = Som: Fone do telefone
call-sound-headset = Som: Fones de ouvido
call-sound-speaker = Som: Alto-falante
call-sound-bluetooth = Som: Bluetooth
call-route-unavailable = Isso não está disponível agora
call-accept = Atender
call-decline = Recusar
call-open-channel = Abrir o canal
call-their-volume = Volume da pessoa

## How good the connection is

call-quality-excellent = Excelente
call-quality-good = Boa
call-quality-fair = Razoável
call-quality-poor = Ruim
call-weak-connection = A conexão está lenta ou perdendo pacotes

## The connection panel. Section headings are shown in capitals.

call-your-voice = Sua voz
call-processing = Processamento de voz
call-auto-gain = Ganho automático
call-echo-cancel = Cancelamento de eco
call-noise-suppress = Supressão de ruído
call-connection = Conexão
call-quality = Qualidade
call-measuring = Medindo…
call-delay = Atraso
# A round trip. $ms is whole milliseconds.
call-delay-ms = { $ms } ms
call-via-relay = via relay
call-direct = direta
call-lost = Áudio perdido
    .tip = Momentos que precisaram ser preenchidos porque o áudio chegou atrasado ou não chegou
call-lost-none = nenhum
call-lost-under-one = menos de 1%
call-bitrate = Taxa de bits
    .tip = Quantos dados sua voz usa. Aumenta numa conexão estável e diminui quando pacotes estão sendo perdidos
# $kbps is whole kilobits a second.
call-bitrate-kbps = { $kbps } kbit/s
call-bitrate-lowered = reduzida, a rede está perdendo pacotes
call-bitrate-full = qualidade total

## The connection graph and the moment under the pointer

# Before the graph has its first points.
call-graph-measuring = Medindo a conexão…
# The delay line's key. $ms is the graph's top, in whole milliseconds.
call-graph-delay = atraso, até { $ms } ms
call-graph-lost = áudio perdido
call-graph-now = agora
# How long ago a moment on the graph was. $seconds is a whole number.
call-graph-ago = há { $seconds } s
call-graph-lost-none = nada perdido
call-graph-lost-under-one = menos de 1% perdido
# $percent is the share of audio lost at that moment.
call-graph-lost-percent = { $percent }% perdido

## Cameras and screens

call-camera-off = Desligar a câmera
call-camera-on = Ligar a câmera
call-screen-stop = Parar de compartilhar a tela
call-screen-share = Compartilhar a tela
call-waiting-camera = Esperando a câmera da pessoa…
call-waiting-screen = Esperando a tela da pessoa…
call-fill-window = Preencher a janela
call-fill-with-camera = Preencher a janela com a câmera da pessoa
# $name is the other person's name.
call-sharing-screen = { $name } está compartilhando a tela
call-their-camera-off = A câmera da pessoa está desligada
call-restore = Voltar à janela da chamada (Esc)
# Swaps which of their pictures fills the window.
call-swap = Trocar

## The panel's picture blocks. Headings are shown in capitals.

call-camera-quality = Qualidade da câmera
call-screen-quality = Qualidade do compartilhamento de tela
# What a picture of ours is sending.
call-video-stats = { $size } · { $fps } fps · { $kbps } kbit/s
# What one of their pictures arrives as.
call-video-size = { $size } · { $fps } fps
# The quality or frame rate the call picks for itself as the connection changes.
call-adaptive = Adaptável
call-rung-low = Baixa
call-rung-medium = Média
call-rung-high = Alta
call-rung-best = Máxima
call-rung-ultra = Ultra
# The shared window, and a button to pick another.
call-window = Janela
call-window-change = Alterar…
# Whether the shared window's sound goes with it.
call-sound = Som
call-sound-sharing = Compartilhando
call-share-window-audio = Compartilhar o áudio da janela
call-share-system-audio = Compartilhar o áudio do sistema
call-sound-not-shared = Não compartilhado
call-sound-permission = Permissão do sistema necessária
call-sound-unavailable = Não disponível nesta janela
call-their-camera = Câmera da pessoa
call-their-screen = Tela da pessoa

## Choosing what to share

call-share-unavailable = O compartilhamento de tela não está disponível neste sistema
call-share-needs-portal = Para compartilhar a tela neste ambiente, é preciso ter PipeWire e xdg-desktop-portal
call-share-desktop-asks = O sistema vai perguntar qual tela ou janela você quer compartilhar.
call-share-entire-screen = Tela inteira
# $number counts the screens from 1.
call-share-screen = Tela { $number }
# $title is the window's title; $app is the app it belongs to.
call-share-window = { $title } — { $app }
call-share-screen-gone = A tela não está mais disponível
call-share-window-closed = A janela foi fechada
call-share-pixel-format = O formato de pixel desta tela não é compatível
call-in-progress = Uma chamada está em andamento

## The camera

call-camera-blocked = O acesso à câmera está bloqueado nas configurações de privacidade do seu sistema
call-camera-silent = A câmera nunca respondeu
call-camera-open-failed = Não foi possível abrir a câmera
call-share-looking = Procurando telas e janelas…
call-share-screens = Telas
call-share-windows = Janelas
call-share-something-else = Compartilhar outra coisa
call-share-button = Compartilhar

call-stream-quality = Qualidade da transmissão
call-stream-screen = Tela
call-stream-camera = Câmera
call-stream-sharp = Texto nítido
call-stream-smooth = Movimento fluido
call-stream-full-size = Tamanho completo
call-stream-spec = { $size } · { $fps } fps · { $rate } Mbit/s
call-stream-chip = { $size } · { $fps } fps
call-stream-auto-note = Acompanha sua conexão
call-stream-watching = Assistindo: { $count } · cerca de { $rate } Mbit/s do seu upload
call-stream-copies = Cada pessoa que assiste recebe a própria cópia, então quanto mais gente, mais upload você usa.
call-stream-relay = Passa por um relay, então fica em { $rate } Mbit/s para as vozes continuarem nítidas.
