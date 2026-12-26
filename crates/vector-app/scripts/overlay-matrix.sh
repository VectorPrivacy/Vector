#!/usr/bin/env bash
# Checks that a game's overlay sits exactly on it, on a private X server with several monitors.
# Needs a devctl build and: xvfb openbox xdotool x11-utils x11-xserver-utils wmctrl xsettingsd
# supertux2 dbus python3. Usage: cargo build --features devctl --bins && scripts/overlay-matrix.sh [case...]
set -u
BIN=${BIN:-$(cd "$(dirname "$0")/.." && pwd)/target/debug/vector-app}
GAME=${GAME:-/usr/games/supertux2}
export DISPLAY=${MATRIX_DISPLAY:-:98}

# The `live-dpi` case also changes the desktop's scale under a running game.
# name | screen | monitors (name:WxH+X+Y, comma separated) | GDK_SCALE | extra env
CASES=(
    "single|1920x1200|a:1920x1200+0+0|1|"
    "single-2x|1920x1200|a:1920x1200+0+0|2|"
    "side-by-side|3840x1080|a:1920x1080+0+0,b:1920x1080+1920+0|1|"
    "stacked|1920x2160|a:1920x1080+0+0,b:1920x1080+0+1080|1|"
    "offset|3200x1500|a:1280x1024+0+0,b:1920x1080+1280+420|1|"
    "portrait-ultrawide|5040x2560|a:1600x2560+0+0,b:3440x1440+1600+0|1|"
    "portrait-ultrawide-2x|5040x2560|a:1600x2560+0+0,b:3440x1440+1600+0|2|"
    "live-dpi|1920x1200|a:1920x1200+0+0||"
    "hyprland-layout|5040x2560|a:1600x2560+0+0,b:3440x1440+1600+0|1|HYPRLAND_INSTANCE_SIGNATURE=matrix"
)

# Inside the case's own session bus.
if [ "${1:-}" = --inside ]; then
    cd "$WORK" || exit 1
    openbox >wm.log 2>&1 & echo $! >wm.pid
    sleep 1
    n=0
    for m in ${MONITORS//,/ }; do
        IFS=':x+' read -r name w h x y <<<"$m"
        out=none; [ $n = 0 ] && out=screen
        xrandr --setmonitor "$name" "$w/$((w / 4))x$h/$((h / 4))+$x+$y" "$out"
        n=$((n + 1))
    done
    settings() { # window scale, Xft DPI
        printf 'Gdk/WindowScalingFactor %s\nGdk/UnscaledDPI %s\nXft/DPI %s\n' "$1" $(($2 * 1024 / $1)) $(($2 * 1024)) >xs.conf
    }
    if [ -z "$SCALE" ]; then
        settings 1 96
        xsettingsd -c xs.conf >xs.log 2>&1 & echo $! >xs.pid
        sleep 1
        unset SCALE_ENV
    else
        SCALE_ENV="GDK_SCALE=$SCALE"
    fi
    env ${SCALE_ENV:-} $EXTRA "$BIN" --fixtures --data-dir "$WORK/data" >app.log 2>&1 & echo $! >app.pid
    sleep 20
    dev() { timeout 20 "$BIN" --data-dir "$WORK/data" "$@" >/dev/null 2>&1; sleep 1; }
    dev "dev:program:add:$GAME"
    SDL_AUDIODRIVER=dummy SDL_VIDEODRIVER=x11 "$GAME" --window >game.log 2>&1 & echo $! >game.pid
    sleep 20
    G=$(xdotool search --name '^SuperTux' | tail -1)

    geometry() { xwininfo -id "$1" | awk -F: '/Absolute|Width|Height/{printf "%d ", $2}'; }
    overlay() {
        for w in $(xdotool search --class miniapp 2>/dev/null); do
            info=$(xwininfo -id "$w")
            # The overlay is the helper's one viewable window of any size.
            if grep -q IsViewable <<<"$info" && ! grep -q 'Width: 1$' <<<"$info"; then echo "$w"; return; fi
        done
    }
    check() { # label
        sleep 4
        local o want got
        o=$(overlay)
        want=$(geometry "$G")
        got=$([ -n "$o" ] && geometry "$o")
        # A scaled window can only start and end on multiples of the scale.
        if [ -n "$got" ] && awk -v s="$SCALE" -v a="$want" -v b="$got" 'BEGIN {
            split(a, p, " "); split(b, q, " ")
            if (s == "") s = 1; for (i = 1; i <= 4; i++) { d = p[i] - q[i]; if (d < 0) d = -d; if (d >= s) exit 1 }
        }'; then echo "PASS $1"; else echo "FAIL $1: game [$want] overlay [${got:-none}]"; fi
    }
    under() { # label, want: does a click on the game reach the overlay?
        local o here
        o=$(overlay)
        read -r x y w h <<<"$(geometry "$G")"
        xdotool mousemove $((x + w / 2)) $((y + h / 2))
        sleep 1
        # The server's own answer, which honours input shapes: the root's child under the pointer.
        here=$(python3 -I -c 'import ctypes as c
x = c.CDLL("libX11.so.6")
x.XOpenDisplay.restype = c.c_void_p
x.XDefaultRootWindow.restype = c.c_ulong
x.XDefaultRootWindow.argtypes = [c.c_void_p]
x.XQueryPointer.argtypes = [c.c_void_p, c.c_ulong] + [c.c_void_p] * 7
d = x.XOpenDisplay(None)
root, child, i = c.c_ulong(), c.c_ulong(), c.c_int()
x.XQueryPointer(d, x.XDefaultRootWindow(d), c.byref(root), c.byref(child), c.byref(i), c.byref(i), c.byref(i), c.byref(i), c.byref(i))
print(hex(child.value))')
        got=game
        [ -n "$o" ] && xwininfo -tree -id "$o" | grep -qiw "$here" && got=overlay
        if [ $got = "$2" ]; then echo "PASS $1"; else echo "FAIL $1: click reaches the $got"; fi
    }
    move() { xdotool windowsize "$G" "$3" "$4"; xdotool windowmove "$G" "$1" "$2"; xdotool windowactivate "$G" 2>/dev/null; }

    for m in ${MONITORS//,/ }; do
        IFS=':x+' read -r name w h x y <<<"$m"
        move $((x + 40)) $((y + 40)) 800 500; check "$name top left"
        move $((x + w - 840)) $((y + h - 560)) 800 500; check "$name bottom right"
        move $((x + 101)) $((y + 67)) 643 481; check "$name odd size"
        wmctrl -i -r "$G" -b add,fullscreen; xdotool windowactivate "$G"; check "$name fullscreen"
        wmctrl -i -r "$G" -b remove,fullscreen; sleep 1
        move $((x + 40)) $((y + 40)) 800 500; sleep 3; under "$name clicks pass through" game
        dev dev:ovopen; under "$name open overlay takes clicks" overlay
        import -window root "$WORK/open-$name.png" 2>/dev/null
        xdotool key Escape; sleep 2; under "$name shut again" game
    done
    if [ $n -gt 1 ]; then
        IFS=':x+' read -r _ w _ x y <<<"${MONITORS%%,*}"
        move $((x + w - 400)) $((y + 100)) 800 500; check "across two monitors"
        IFS=':x+' read -r name w h x y <<<"${MONITORS##*,}"
        xrandr --delmonitor "$name"
        move 60 60 800 500; check "monitor unplugged"
        xrandr --setmonitor "$name" "$w/$((w / 4))x$h/$((h / 4))+$x+$y" none
        move $((x + 60)) $((y + 60)) 800 500; check "monitor back"
    fi
    move 100 100 800 500; check "back again"
    xdotool windowminimize "$G"; sleep 4
    if [ -z "$(overlay)" ]; then echo "PASS minimised hides"; else echo "FAIL minimised: overlay still up"; fi
    xdotool windowactivate "$G"; check "restored"
    dev dev:ovopen; sleep 2
    check "open"
    import -window root "$WORK/open.png" 2>/dev/null
    if [ -z "$SCALE" ]; then
        for to in "2 192" "1 144" "1 120" "1 96"; do
            settings $to
            kill -HUP "$(cat xs.pid)"
            SCALE=${to% *}
            check "open, desktop changes to scale ${to% *} at ${to#* } DPI"
            import -window root "$WORK/dpi-${to#* }.png" 2>/dev/null
        done
        kill "$(cat xs.pid)"
    fi
    kill "$(cat game.pid)" "$(cat app.pid)" "$(cat wm.pid)"
    exit 0
fi

ROOT=${MATRIX_DIR:-/tmp/overlay-matrix}
self=$(realpath "$0")
for case in "${CASES[@]}"; do
    IFS='|' read -r name screen monitors scale extra <<<"$case"
    [ $# -gt 0 ] && [[ " $* " != *" $name "* ]] && continue
    export WORK="$ROOT/$name" MONITORS="$monitors" SCALE="$scale" EXTRA="$extra" BIN GAME
    rm -rf "$WORK"; mkdir -p -m 700 "$WORK/run" "$WORK/home"
    Xvfb "$DISPLAY" -screen 0 "${screen}x24" >"$WORK/xvfb.log" 2>&1 &
    server=$!
    sleep 2
    echo "== $name"
    env -u WAYLAND_DISPLAY XDG_RUNTIME_DIR="$WORK/run" HOME="$WORK/home" XDG_SESSION_TYPE=x11 \
        LIBGL_ALWAYS_SOFTWARE=1 timeout 600 dbus-run-session -- bash "$self" --inside 2>"$WORK/bus.log" | grep -E '^(PASS|FAIL)'
    kill $server; wait $server 2>/dev/null
done
