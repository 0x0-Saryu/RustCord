#!/bin/sh
# Installs RustCord from the .dmg as someone would and starts it twice: signed
# out (Discord's login page in the window) and in demo mode. A screenshot and
# the log of each go to dist/smoke. Fails if RustCord quits or panics.
# Run on a Mac from the repository root, after package.sh.
set -eu

dmg=$(ls dist/RustCord-*-macos-universal.dmg | head -n 1)
out=dist/smoke
mount=$(mktemp -d)
mkdir -p "$out"

plutil -lint packaging/macos/Info.plist
hdiutil attach "$dmg" -nobrowse -readonly -mountpoint "$mount" >/dev/null
rm -rf /Applications/RustCord.app
cp -R "$mount/RustCord.app" /Applications/
hdiutil detach "$mount" >/dev/null
codesign --verify --strict --verbose=1 /Applications/RustCord.app
echo "architectures: $(lipo -archs /Applications/RustCord.app/Contents/MacOS/rustcord)"

# start <name> [flag]: run RustCord for 30 seconds, then screenshot and stop it.
start() {
    /Applications/RustCord.app/Contents/MacOS/rustcord ${2:-} >"$out/$1.log" 2>&1 &
    pid=$!
    sleep 30
    screencapture -x "$out/$1.png" || echo "no screenshot for $1"
    if ! kill -0 "$pid" 2>/dev/null || grep -q "panicked" "$out/$1.log"; then
        echo "RustCord ($1) quit or panicked:"
        tail -n 60 "$out/$1.log"
        return 1
    fi
    ps -o rss=,%cpu= -p "$pid" | awk -v name="$1" '{ printf "%s: %d MB resident, %s%% CPU\n", name, $1 / 1024, $2 }'
    kill "$pid"
    wait "$pid" || true
}

start login
start demo --demo
