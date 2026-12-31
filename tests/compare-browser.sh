#!/usr/bin/env bash
# Compile separate CLI and Web AWT artifacts from the same classes.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir "$work/classes"
javac --release 8 -d "$work/classes" tests/fixtures/Browser{SyncLayout,CardLayout,MenuBar,Layouts,Counter,CounterApplet,Session,Applet,Main,Controls,Menus,Frames,WindowState,WindowFocus,WeakFrames,WindowInput,WindowStack,Buffers,Pointer,Cards,GridBag,Direction,ComponentEvents,Focus,Provider,Keys,Transfer,Input,Styles,Actions,Text,MenuAccess,PaintWheel}.java
jar cf "$work/sample.jar" -C "$work/classes" .
# Plain JARs select the headless CLI. The Web entry is fixed by the build.
compile_cli() {
    jar cfe "$work/$1.jar" "demo.$2" -C "$work/classes" .
    "$cli" wasm "$work/$1.jar" -o "$work/$1-cli.wasm"
}
compile_cli main BrowserMain
"$cli" wasm --web "$work/main.jar" -o "$work/main.wasm"
"$cli" wasm --web --applet-class=demo.BrowserApplet "$work/sample.jar" -o "$work/applet.wasm"
for args in '--web' '--desktop' '--desktop --web --applet-class=demo.BrowserApplet' '--main-class=demo.BrowserMain' '--applet-class=demo.BrowserApplet' '--web --applet-class=' '--web --applet-class=demo.BrowserMain' '--web --main-class=demo.BrowserApplet' '--web --main-class=Missing' '--web --main-class=demo.BrowserMain --applet-class=demo.BrowserApplet'; do
    if "$cli" wasm $args "$work/sample.jar" -o "$work/invalid.wasm" 2>"$work/error"; then
        echo "unexpected success: $args" >&2
        exit 1
    fi
done
"$cli" wasm --desktop "$work/main.jar" -o "$work/desktop.wasm"
"$cli" wasm --desktop --applet-class=demo.BrowserApplet "$work/sample.jar" -o "$work/desktop-applet.wasm"
for name in desktop desktop-applet; do
    if "$cli" run "$work/$name.wasm" >"$work/error" 2>&1; then
        exit 1
    fi
    grep -q 'desktop GUI rendering' "$work/error"
done
if [[ ${1:-} == --launch ]]; then
    "$cli" run -Djava.awt.headless=false "$work/main-cli.wasm" -- argument > "$work/actual"
    printf 'headless argument\nno screen\n' > "$work/expected"
    diff -u "$work/expected" "$work/actual"
    echo '{"wasm": {"args": ["--web","--main-class=demo.BrowserMain"]}}' > "$work/config.json"
    "$cli" wasm -- --config "$work/config.json" "$work/sample.jar" -o "$work/explicit.wasm"
    "$cli" wasm -- --config "$work/config.json" --applet-class=demo.BrowserApplet "$work/sample.jar" -o "$work/applet.wasm"
    python3 tests/fixtures/serve_browser.py "$cli" "$work" main applet
    exit 0
fi
# --widgets limits the comparison to the interactive widget examples.
if [[ ${1:-} != --widgets ]]; then
    "$cli" wasm --web --main-class=demo.BrowserFrames "$work/sample.jar" -o "$work/frames.wasm"
    "$cli" wasm --web --main-class=demo.BrowserInput "$work/sample.jar" -o "$work/input.wasm"
    "$cli" wasm --web --main-class=demo.BrowserMenuAccess "$work/sample.jar" -o "$work/menuaccess.wasm"
    "$cli" wasm --web --main-class=demo.BrowserActions "$work/sample.jar" -o "$work/actions.wasm"
    "$cli" wasm --web --main-class=demo.BrowserText "$work/sample.jar" -o "$work/text.wasm"
    "$cli" wasm --web --main-class=demo.BrowserStyles "$work/sample.jar" -o "$work/styles.wasm"
    "$cli" wasm --web --main-class=demo.BrowserTransfer "$work/sample.jar" -o "$work/transfer.wasm"
    "$cli" wasm --web --main-class=demo.BrowserKeys "$work/sample.jar" -o "$work/keys.wasm"
    "$cli" wasm --web --main-class=demo.BrowserProvider "$work/sample.jar" -o "$work/provider.wasm"
    "$cli" wasm --web --main-class=demo.BrowserFocus "$work/sample.jar" -o "$work/focus.wasm"
    "$cli" wasm --web --main-class=demo.BrowserPointer "$work/sample.jar" -o "$work/pointer.wasm"
    "$cli" wasm --web --main-class=demo.BrowserBuffers "$work/sample.jar" -o "$work/buffers.wasm"
    "$cli" wasm --web --main-class=demo.BrowserWindowState "$work/sample.jar" -o "$work/windowstate.wasm"
    "$cli" wasm --web --main-class=demo.BrowserWindowFocus "$work/sample.jar" -o "$work/windowfocus.wasm"
    "$cli" wasm --web --main-class=demo.BrowserWeakFrames "$work/sample.jar" -o "$work/weakframes.wasm"
    "$cli" wasm --web --main-class=demo.BrowserWindowInput "$work/sample.jar" -o "$work/windowinput.wasm"
    "$cli" wasm --web --main-class=demo.BrowserWindowStack "$work/sample.jar" -o "$work/windowstack.wasm"
    "$cli" wasm --web --main-class=demo.BrowserComponentEvents "$work/sample.jar" -o "$work/events.wasm"
    "$cli" wasm --web --main-class=demo.BrowserPaintWheel "$work/sample.jar" -o "$work/paintwheel.wasm"
    "$cli" wasm --web --main-class=demo.BrowserSyncLayout "$work/sample.jar" -o "$work/synclayout.wasm"
    "$cli" wasm --web --main-class=demo.BrowserControls "$work/sample.jar" -o "$work/controls.wasm"
    "$cli" wasm --web --main-class=demo.BrowserCards "$work/sample.jar" -o "$work/cards.wasm"
    "$cli" wasm --web --main-class=demo.BrowserDirection "$work/sample.jar" -o "$work/direction.wasm"
    echo '{"wasm": {"args": ["--web","--main-class=demo.BrowserSession"]}}' > "$work/config.json"
    "$cli" wasm -- --config "$work/config.json" "$work/sample.jar" -o "$work/session.wasm"
    "$cli" wasm --web --main-class=demo.BrowserCounter "$work/sample.jar" -o "$work/counter.wasm"
    "$cli" wasm --web --applet-class=demo.BrowserCounterApplet "$work/sample.jar" -o "$work/counterApplet.wasm"
    "$cli" wasm --web --main-class=demo.BrowserMenus "$work/sample.jar" -o "$work/menus.wasm"
    "$cli" wasm --web --main-class=demo.BrowserMenuBar "$work/sample.jar" -o "$work/menubar.wasm"
    "$cli" wasm --web --main-class=demo.BrowserCardLayout "$work/sample.jar" -o "$work/cardlayout.wasm"
    "$cli" wasm --web --main-class=demo.BrowserGridBag "$work/sample.jar" -o "$work/gridbag.wasm"
    "$cli" wasm --web --main-class=demo.BrowserLayouts "$work/sample.jar" -o "$work/layouts.wasm"
    compile_cli paintwheel BrowserPaintWheel
    compile_cli layouts BrowserLayouts
    compile_cli session BrowserSession
    "$cli" run "$work/paintwheel-cli.wasm" > "$work/actual"
    printf 'headless swatch\n' > "$work/expected"
    diff -u "$work/expected" "$work/actual"
    "$cli" run "$work/layouts-cli.wasm" > "$work/actual"
    printf '8,6\n' > "$work/expected"
    diff -u "$work/expected" "$work/actual"
    mv "$work/sample.jar" "$work/unused.jar"
    "$cli" run "$work/main-cli.wasm" -- argument > "$work/actual"
    printf 'headless argument\nno screen\n' > "$work/expected"
    diff -u "$work/expected" "$work/actual"
    for property in '' '-Djava.awt.headless=false'; do
        "$cli" run $property "$work/session-cli.wasm" -- argument > "$work/actual"
        printf 'headless argument\n' > "$work/expected"
        diff -u "$work/expected" "$work/actual"
    done
    python3 tests/fixtures/serve_browser.py "$cli" "$work" frames input text actions menuaccess styles transfer keys provider applet focus pointer buffers windowstate windowfocus weakframes windowinput windowstack events session paintwheel synclayout controls cards direction menus cardlayout gridbag menubar layouts counter counterApplet main
    if [[ -n ${UNJW_CHROMIUM:-} ]]; then
        node tests/fixtures/browser_dom.cjs "$cli" "$work" session
    fi
    exit 0
fi
echo '{"wasm": {"args": ["--web","--main-class=demo.BrowserMain"]}}' > "$work/config.json"
"$cli" wasm -- --config "$work/config.json" --applet-class=demo.BrowserApplet "$work/sample.jar" -o "$work/override.wasm"
"$cli" wasm --web --main-class=demo.BrowserControls "$work/sample.jar" -o "$work/controls.wasm"
"$cli" wasm --web --main-class=demo.BrowserMenus "$work/sample.jar" -o "$work/menus.wasm"
"$cli" wasm --web --main-class=demo.BrowserFrames "$work/sample.jar" -o "$work/frames.wasm"
"$cli" wasm --web --main-class=demo.BrowserWindowState "$work/sample.jar" -o "$work/windowstate.wasm"
"$cli" wasm --web --main-class=demo.BrowserWindowFocus "$work/sample.jar" -o "$work/windowfocus.wasm"
"$cli" wasm --web --main-class=demo.BrowserWeakFrames "$work/sample.jar" -o "$work/weakframes.wasm"
"$cli" wasm --web --main-class=demo.BrowserWindowInput "$work/sample.jar" -o "$work/windowinput.wasm"
"$cli" wasm --web --main-class=demo.BrowserWindowStack "$work/sample.jar" -o "$work/windowstack.wasm"
"$cli" wasm --web --main-class=demo.BrowserCards "$work/sample.jar" -o "$work/cards.wasm"
"$cli" wasm --web --main-class=demo.BrowserGridBag "$work/sample.jar" -o "$work/gridbag.wasm"
"$cli" wasm --web --main-class=demo.BrowserDirection "$work/sample.jar" -o "$work/direction.wasm"
"$cli" wasm --web --main-class=demo.BrowserComponentEvents "$work/sample.jar" -o "$work/events.wasm"
"$cli" wasm --web --main-class=demo.BrowserFocus "$work/sample.jar" -o "$work/focus.wasm"
"$cli" wasm --web --main-class=demo.BrowserProvider "$work/sample.jar" -o "$work/provider.wasm"
"$cli" wasm --web --main-class=demo.BrowserKeys "$work/sample.jar" -o "$work/keys.wasm"
"$cli" wasm --web --main-class=demo.BrowserTransfer "$work/sample.jar" -o "$work/transfer.wasm"
"$cli" wasm --web --main-class=demo.BrowserInput "$work/sample.jar" -o "$work/input.wasm"
"$cli" wasm --web --main-class=demo.BrowserStyles "$work/sample.jar" -o "$work/styles.wasm"
"$cli" wasm --web --main-class=demo.BrowserActions "$work/sample.jar" -o "$work/actions.wasm"
"$cli" wasm --web --main-class=demo.BrowserText "$work/sample.jar" -o "$work/text.wasm"
"$cli" wasm --web --main-class=demo.BrowserMenuAccess "$work/sample.jar" -o "$work/menuaccess.wasm"
"$cli" wasm --web --main-class=demo.BrowserPaintWheel "$work/sample.jar" -o "$work/paintwheel.wasm"
mv "$work/sample.jar" "$work/unused.jar"
"$cli" run "$work/main-cli.wasm" -- argument > "$work/actual"
printf 'headless argument\nno screen\n' > "$work/expected"
diff -u "$work/expected" "$work/actual"
# Display selection belongs to the launcher, even with an explicit property.
"$cli" run -Djava.awt.headless=false "$work/main-cli.wasm" -- argument > "$work/actual"
diff -u "$work/expected" "$work/actual"
if "$cli" run "$work/applet.wasm" -- invalid > "$work/out" 2>&1; then
    echo 'Web deployment unexpectedly accepted arguments' >&2
    exit 1
fi
grep -Fq 'Web deployments do not accept' "$work/out"
python3 tests/fixtures/serve_browser.py "$cli" "$work"
if [[ -n ${UNJW_CHROMIUM:-} ]]; then
    node tests/fixtures/browser_dom.cjs "$cli" "$work"
fi
