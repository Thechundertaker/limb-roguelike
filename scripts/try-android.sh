#!/usr/bin/env bash
# Install the app on a connected phone (or a virtual one), start it, tap around
# and leave it and come back. Fails if it isn't running at the end.
#
#   try-android.sh <apk> [screenshots-dir]
#
# Needs: adb, with one phone connected. It removes the app first, and with it
#        any run saved there.
set -euo pipefail

if [ $# -lt 1 ]; then
    echo "usage: $0 <apk> [screenshots-dir]" >&2
    exit 2
fi
apk=$1
shots=${2:-shots}
app=io.github.thechundertaker.proteusamphitheatrum
mkdir -p "$shots"

shot() {
    sleep 2
    adb exec-out screencap -p >"$shots/$1.png"
}
focus() { adb shell dumpsys window displays | grep "mCurrentFocus" || true; }
start() {
    adb shell am start -W -n "$app/.MainActivity"
    # Keys and taps go to whatever is in front.
    local front stuck
    for _ in {1..30}; do
        front=$(focus)
        if grep -qF "$app" <<<"$front"; then return; fi
        # A note that some other app isn't responding, put up before they were
        # turned off (below), stays in front of the game until that app ends.
        stuck=$(sed -nE 's/.*Application Not Responding: ([A-Za-z0-9_.]+).*/\1/p' <<<"$front")
        if [ -n "$stuck" ]; then adb shell am force-stop "$stuck"; fi
        sleep 1
    done
    shot not-in-front
    fail "The game never came to the front. In front: $front"
}
# Tap at a share of the screen's width and height, in thousandths.
tap() {
    local size w h
    size=$(adb shell dumpsys window displays | grep -oE 'cur=[0-9]+x[0-9]+' | head -n 1)
    size=${size#cur=}
    w=${size%x*} h=${size#*x}
    adb shell input tap $((w * $1 / 1000)) $((h * $2 / 1000))
    sleep 1
}
fail() {
    echo "$1" >&2
    # Why Android says it ended, then what the log has on it.
    adb shell dumpsys activity exit-info "$app" >&2
    local pids
    pids=$(adb logcat -b all -d | grep -oE "Start proc [0-9]+:$app" | grep -oE '[0-9]+' | sort -u | paste -sd '|')
    adb logcat -b all -d | grep -E "$app|SAPP|AndroidRuntime|DEBUG  |^[^ ]+ [^ ]+ +(${pids:-none}) " >&2
    exit 1
}
running() { adb shell pidof "$app"; }

# No notes that some other app isn't responding, common on a virtual phone that
# has just started: they would take the first taps.
adb shell settings put global hide_error_dialogs 1
adb uninstall "$app" >/dev/null 2>&1 || true
adb install "$apk"
# Android's own "Viewing full screen" note would take the first taps.
adb shell settings put secure immersive_mode_confirmations confirmed
adb logcat -G 8M
adb logcat -b all -c
start
sleep 5
first=$(running) || fail "The game didn't start."
shot first-launch
# "Start" begins the first run in the tutorial. Back opens the menu over it:
# "Skip tutorial" is the second button there, and "Yes" the second answer.
adb shell input keyevent KEYCODE_ENTER
sleep 1
shot tutorial
adb shell input keyevent KEYCODE_BACK
for _ in 1 2; do
    sleep 1
    adb shell input keyevent KEYCODE_DPAD_DOWN
    adb shell input keyevent KEYCODE_ENTER
done
sleep 1
shot menu
# "Start" is chosen already.
adb shell input keyevent KEYCODE_ENTER
sleep 1
for _ in 1 2 3; do tap 100 930; done
shot map
# A new look for the phone makes Android swap the app's screen for a new one,
# and the game has to play on there.
look=com.android.internal.systemui.navbar.threebutton
if adb shell cmd overlay list | grep -qF "[x] $look"; then
    look=com.android.internal.systemui.navbar.gestural
fi
adb shell cmd overlay enable-exclusive --category "$look"
sleep 5
adb logcat -b events -d | grep -E "wm_relaunch.*$app" || fail "Android didn't swap the screen, so this tests nothing."
[ "$(running)" = "$first" ] || fail "The game ended with its first screen."
shot new-look
# A black screen makes a tiny picture.
[ "$(stat -c %s "$shots/new-look.png")" -gt $(($(stat -c %s "$shots/map.png") / 2)) ] || fail "The new screen is empty."
adb shell input keyevent KEYCODE_BACK
shot paused
adb shell input keyevent KEYCODE_BACK
adb shell input keyevent KEYCODE_HOME
sleep 3
# Asleep behind the home screen: hardly any work in two seconds.
used() { adb shell cat "/proc/$first/stat" | awk '{ print $14 + $15 }'; }
before=$(used)
sleep 2
after=$(used)
echo "Work behind another app: $((after - before)) hundredths of a second in 2 s"
[ $((after - before)) -lt 40 ] || fail "The game keeps working behind another app."
start
shot back-again
[ "$(running)" = "$first" ] || fail "The game stopped on the way."

# Ended while away, as Android does when memory is short: the run is kept.
adb shell input keyevent KEYCODE_HOME
# "am kill" passes over an app that Android still counts as in use, and a slow
# virtual phone takes a while to leave it, so ask until it is gone.
for _ in {1..15}; do
    sleep 2
    adb shell am kill "$app"
    running >/dev/null || break
done
if running; then fail "The game wasn't ended."; fi
# Only a virtual phone lets anyone look into an app's folder.
if adb root >/dev/null 2>&1 && adb wait-for-device && [ "$(adb shell id -u)" = 0 ]; then
    adb shell ls -l "/data/data/$app/files/.config/game/save.dat" || fail "The run wasn't saved."
fi
start
sleep 3
shot started-again
running >/dev/null || fail "The game didn't start again."
# "Continue" is chosen when there is a saved run.
adb shell input keyevent KEYCODE_ENTER
shot continued
if adb logcat -d | grep -E "FATAL EXCEPTION|panicked at"; then fail "It crashed."; fi
echo "It runs."
