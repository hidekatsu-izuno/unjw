"""Exercise browser events and lifecycle over a real WebSocket (websocket-client)."""
import base64
import json
import xml.etree.ElementTree as ET
from pathlib import Path
import re
import subprocess
import struct
import sys
import time
from urllib.request import urlopen
import websocket


def render(ws):
    frames = []
    while True:
        data = ws.recv()
        assert data, "browser display closed"
        if data == "ready":
            return frames
        frames.append(data)


def node(frames, kind):
    return next(row.split("\t") for row in frames if isinstance(row, str) and row.startswith(kind + "\t"))


def send(ws, kind, op, value="", *, frames):
    ws.send(json.dumps([int(node(frames, kind)[1]), op, value]))
    return render(ws)


def expect_rejection(addr, status, **options):
    try:
        connection = websocket.create_connection(addr, timeout=5, **options)
    except websocket.WebSocketBadStatusException as error:
        assert error.status_code == status, error
    else:
        connection.close()
        raise AssertionError(f"expected HTTP {status} during WebSocket upgrade")


def controls(ws, frames):
    assert node(frames, "grid")[2:] == ["2", "6", "4", "0"]
    assert node(frames, "area")[-1] == "memo!"
    assert node(frames, "edit")[2:] == ["true", "3", "0", "1", "4", "4"]
    selection = {"text": "memo!", "start": 0, "end": 3, "backward": True}
    frames = send(ws, "area", 2, selection, frames=frames)
    assert node(frames, "edit")[-3:] == ["0", "3", "0"]
    assert node(frames, "label")[-1] == "Waiting"
    assert node(frames, "range")[2:] == ["0", "0", "90", "30", "3", "17"]
    for kind, op, value, expected in [
        ("choice", 4, "2", "Blue 1"),
        ("list", 4, "2", "Selected 2 1"),
        ("list", 4, "-1", "Selected 1 2"),
        ("list", 6, "".join(map(chr, [401, 128, 10, 10, 1, 1])), "List blocked"),
        ("list", 6, "".join(map(chr, [401, 64, 10, 10, 1, 1])), "Activate Second 1 1"),
        ("area", 2, "abc\ndef", "Edit 7"),
        ("scrollbar", 5, "99", "Level 90"),
    ]:
        frames = send(ws, kind, op, value, frames=frames)
        assert node(frames, "label")[-1] == expected, frames
    boxes = [s.split("\t") for s in frames if s.startswith("checkbox\t")]
    assert boxes[0][13] == boxes[1][13] != "0"
    ws.send(json.dumps([int(boxes[1][1]), 3, "true"]))
    frames = render(ws)
    assert node(frames, "label")[-1] == "B false"
    frames = send(ws, "button", 1, frames=frames)
    assert node(frames, "label")[-1] == "Remaining 7"
    assert not any(s.startswith("area\t") for s in frames)
    assert send(ws, "frame", 7, frames=frames) == []
    assert ws.recv() == "finished"


def menubar(ws, frames):
    def select(label):
        row = next(row for row in frames if row.startswith("menuitem\t") and row.endswith("\t" + label))
        ws.send(json.dumps([int(row.split("\t")[1]), 1, ""]))
        return render(ws)

    assert node(frames, "menubar")[14] == "Main menu"
    assert node(frames, "menu")[-1] == "File"
    assert node(frames, "menu")[10] == "true"
    assert node(frames, "context")[1] == node(frames, "button")[1]
    frames = send(ws, "button", 19, [14, 18], frames=frames)
    assert node(frames, "popup")[3:5] == ["14", "18"]
    frames = send(ws, "popup", 9, frames=frames)
    assert not any(row.startswith("popup\t") for row in frames)
    for label in ["Unavailable", "-"]:
        frames = select(label)
        assert node(frames, "label")[-1] == "Waiting"
    for value in ["true", "false"]:
        frames = send(ws, "menucheck", 3, value, frames=frames)
        assert node(frames, "label")[-1] == "Preview " + value
        assert node(frames, "menucheck")[10] == value
    frames = select("Save")
    assert node(frames, "label")[-1] == "save false"
    frames = send(ws, "button", 1, frames=frames)
    assert node(frames, "popup")[2:5] == [node(frames, "button")[1], "8", "9"]
    frames = select("Choose")
    assert node(frames, "label")[-1] == "Choose"
    assert not any(row.startswith("popup\t") for row in frames)
    assert [row.split("\t")[-1] for row in frames if row.startswith("menuitem\t")] == ["-", "Save again"]


def menus(ws, frames):
    assert node(frames, "menubar")
    assert node(frames, "menu")[-1] == "File"
    frames = send(ws, "menucheck", 3, "true", frames=frames)
    assert node(frames, "label")[-1] == "Preview true"
    for confirm in (False, True):
        items = [s.split("\t") for s in frames if s.startswith("menuitem\t")]
        assert [row[-1] for row in items] == ["-", "Apply"]
        ws.send(json.dumps([int(items[1][1]), 1, ""]))
        frames = render(ws)
        dialog = node(frames, "dialog")
        assert dialog[-1] == "Confirm save" and dialog[10] == "true"
        # Modal input is checked by the guest as well as the browser.
        before = node(frames, "label")[-1]
        frames = send(ws, "button", 1, frames=frames)
        assert node(frames, "label")[-1] == before
        if confirm:
            buttons = [s.split("\t") for s in frames if s.startswith("button\t")]
            assert buttons[-1][-1] == "OK"
            ws.send(json.dumps([int(buttons[-1][1]), 1, ""]))
            frames = render(ws)
        else:
            frames = send(ws, "dialog", 7, frames=frames)
        assert not any(s.startswith("dialog\t") for s in frames)
        assert node(frames, "label")[-1] == ("Approved" if confirm else "Cancelled")


def window_state(ws, frames):
    assert node(frames, "frameState")[2:] == ["0", "true"]
    for operation, state, status in [
        ("maximize", "6", "0 to 6 counts 0/0"),
        ("minimize", "7", "6 to 7 counts 1/0"),
        ("restore", "6", "7 to 6 counts 1/1"),
        ("restore", "0", "6 to 0 counts 1/1"),
    ]:
        frames = send(ws, "frame", 8, operation, frames=frames)
        assert node(frames, "frameState")[2] == state
        assert node(frames, "label")[-1] == status
    frames = send(ws, "button", 1, frames=frames)
    assert node(frames, "frameState")[2] == "2"
    frames = send(ws, "frame", 8, "restore", frames=frames)
    frames = send(ws, "frame", 10, "16,24,300,140", frames=frames)
    assert node(frames, "frame")[3:7] == ["16", "24", "320", "150"]
    frames = send(ws, "frame", 10, "16,24,invalid,140", frames=frames)
    assert node(frames, "frame")[3:7] == ["16", "24", "320", "150"]

    limit = next(s.split("\t")[1] for s in frames if s.endswith("\tLimit"))
    for expected in [
        ["6", "true", "35", "25", "710", "440"],
        ["6", "true", "32", "2147483647", "650", "390"],
        ["4", "true", "2147483647", "40", "2147483647", "380"],
        ["0", "true"],
    ]:
        ws.send(json.dumps([int(limit), 1, ""]))
        frames = render(ws)
        assert node(frames, "frameState")[2:] == expected
        assert node(frames, "frame")[3:7] == ["16", "24", "320", "150"]

    palette = next(s.split("\t")[1] for s in frames if s.endswith("\tPalettes"))
    ws.send(json.dumps([int(palette), 1, ""]))
    frames = render(ws)
    inherited = [s.split("\t")[2] for s in frames if s.startswith("icon\t")]
    assert len(inherited) == 3 and len(set(inherited)) == 1
    metadata = [s.split("\t")[7:9] for s in frames if s.startswith("desktop\t")]
    assert metadata == [["0", "1000000"], ["1", "750000"], ["1", "500000"], ["1", "875000"]], metadata
    tool = next(s.split("\t") for s in frames if s.endswith("\tTool palette"))
    ws.send(json.dumps([int(tool[1]), 10, "16,24,300,140"]))
    frames = render(ws)
    assert next(s.split("\t")[3:7] for s in frames if s.endswith("\tTool palette")) == ["560","30","210","90"]


def windows(ws, frames):
    def labels(kind):
        return [s.split("\t") for s in frames if s.startswith(kind + "\t")]

    def event(row, op, value=""):
        ws.send(json.dumps([int(row[1]), op, value]))
        return render(ws)

    editor, tools = labels("frame")
    assert [editor[-1], tools[-1]] == ["Editor", "Tools"]
    assert [editor[10], tools[10]] == ["false", "true"]
    assert editor[3:5] == ["40", "35"] and tools[3:5] == ["280", "75"]
    assert [row[2] for row in labels("desktop")] == ["1", "2"]
    reopen, pin, target = labels("button")
    assert node(frames, "focus")[1] == target[1]
    frames = event(editor, 8)
    assert not labels("focus"), "DOM activation already selected its focus target"
    assert [row[10] for row in labels("frame")] == ["true", "false"]
    assert [row[2] for row in labels("desktop")] == ["2", "1"]
    frames = event(pin, 1)
    assert node(frames, "label")[-1] == "Pinned"
    assert [row[10] for row in labels("frame")] == ["true", "false"]
    assert [row[2] for row in labels("desktop")] == ["1", "2"]
    frames = event(pin, 1)
    assert node(frames, "label")[-1] == "Unpinned"
    assert [row[2] for row in labels("desktop")] == ["2", "1"]
    for item, code, other in [(target, 1004, reopen), (target, 1005, reopen), (reopen, 1004, target)]:
        other_id = int(other[1])
        frames = event(item, 6, "".join(map(chr, [code, other_id & 255, other_id >> 8])))
    assert node(frames, "label")[-1] == "Tools to Editor"
    frames = event(target, 6, "".join(map(chr, (502, 0, 16392, 16393, 1, 3))))
    popup = node(frames, "popup")
    assert popup[2:5] == [target[1], "8", "9"]
    frames = event(labels("menuitem")[-1], 1)
    assert node(frames, "label")[-1] == "Chosen" and not labels("popup")
    frames = event(tools, 7)
    assert len(labels("frame")) == 1 and node(frames, "label")[-1] == "Tools closed"
    frames = event(target, 6, "".join(map(chr, (502, 0, 16392, 16393, 1, 3))))
    assert not labels("popup")
    frames = event(reopen, 1)
    assert [row[1] for row in labels("frame")] == [editor[1], tools[1]]
    assert node(frames, "focus")[1] == target[1]
    event(pin, 6, chr(1004))
    event(pin, 6, chr(1005))
    event(target, 6, chr(1004))
    frames = event(target, 1)
    assert not labels("focus")
    frames = event(target, 1)
    assert node(frames, "focus")[1] == pin[1]


def cards(ws, frames):
    def state():
        return next(row.split("\t")[-1] for row in frames
                    if isinstance(row, str) and row.startswith("label\t") and not row.endswith("Page two"))

    buttons = {s.split("\t")[-1]: int(s.split("\t")[1])
               for s in frames if s.startswith("button\t")}
    # The Rust renderer omits hidden card subtrees entirely.
    assert not any(row.startswith("scrollpane\t") for row in frames)
    assert state() == "Waiting"
    cards_id = int(node(frames, "panel")[1])
    frame_id = int(node(frames, "frame")[1])
    ws.send(json.dumps([0, 12, [[cards_id, frame_id, 16, 8, 200, 80],
                               [buttons["Next"], cards_id, 4, 4, 192, 72]]]))
    for button, expected in [("Next", "Second"), ("Back", "First"), ("Jump", "Scroll 180")]:
        ws.send(json.dumps([buttons[button], 1, ""]))
        frames = render(ws)
        assert state() == expected, frames
        if button == "Back":
            assert not any(row.startswith("scrollpane\t") for row in frames)
            # An old DOM event from a hidden card must be ignored.
            ws.send(json.dumps([pane_id, 10, "0,50"]))
            frames = render(ws)
            assert state() == "First"
        else:
            pane_id = int(node(frames, "scrollpane")[1])
            assert node(frames, "scrollpane")[8] == "true"
            assert node(frames, "viewport")[1] == str(pane_id)
            assert any(isinstance(row, bytes) for row in frames)
    assert node(frames, "scroll")[5:] == ["12", "180", "1", "10", "7", "41"]
    frames = send(ws, "scrollpane", 10, "12,240", frames=frames)
    assert state() == "Scroll 240"
    ws.send(json.dumps([pane_id, 33, [0, 12, 15, 15, 12, 245, 98, 520, 600]]))
    child_id = next(int(row.split("	")[1]) for row in frames
                    if isinstance(row, str) and row.startswith("panel	")
                    and int(row.split("	")[2]) == pane_id)
    ws.send(json.dumps([0, 12, [[pane_id, cards_id, 4, 4, 260, 110],
                               [child_id, pane_id, -12, -240, 520, 600]]]))
    ws.send(json.dumps([buttons["Position"], 1, ""]))
    frames = render(ws)
    assert node(frames, "frame")[-1] == "Pages 245x98 520x600 15x12"
    assert f"patch\t{pane_id}\t260\t110\t21\t14" in frames


def gridbag(ws, frames):
    def cells():
        return [row.split("\t") for row in frames if row.startswith("bagcell\t")]

    tracks = [s.split("\t")[2:] for s in frames if s.startswith("bagtrack\t")]
    assert [(int(a), int(i), int(w), float(weight)) for a,i,w,weight in tracks] == [
        (0,0,60,0), (0,1,80,0), (1,0,0,0), (1,1,0,1), (1,2,0,0)]
    first, last, result, resize = cells()
    assert first[3:7] == ["-1", "-1", "1", "1"]
    assert (float(first[7]), float(last[7])) == (1, 2)
    assert first[12] == "8" and last[12] == "12"
    assert result[5] == "0" and result[10] == "1"
    assert resize[9] == "22" and resize[15] == "12"
    frames = send(ws, "button", 1, frames=frames)
    assert cells()[-1][9] == "21"
    assert node(frames, "label")[-1] == "First Last"


def accessible_text(ws, frames):
    assert "surface\t" + node(frames, "text")[1] in frames
    assert any(isinstance(row, bytes) and row.startswith(b"\x89PNG") for row in frames)
    assert node(frames, "edit")[-3:] == ["0", "3", "3"]
    state = {"text": "A😀字", "start": 4, "end": 4, "backward": False}
    frames = send(ws, "text", 2, state, frames=frames)
    assert node(frames, "label")[-1] == "Edit 1 at 4"
    state.update(start=1, end=3, backward=True)
    frames = send(ws, "text", 1, state, frames=frames)
    assert node(frames, "label")[-1] == "1-3 at 1 😀 edits 1"
    state.update(text="Line one\nLine two", start=9, end=13, backward=False)
    frames = send(ws, "area", 2, state, frames=frames)
    frames = send(ws, "button", 1, frames=frames)
    assert node(frames, "label")[-1] == "9-13 at 13 Line edits 1"
    assert "surface\t" + node(frames, "button")[1] in frames
    assert any(isinstance(row, bytes) and row.startswith(b"\x89PNG") for row in frames)
    assert node(frames, "edit")[-3:] == ["0", "4", "4"]


def actions(ws, frames):
    for selected, expected in [("true", "Checked"), ("false", "Unchecked")]:
        frames = send(ws, "checkbox", 3, selected, frames=frames)
        assert node(frames, "label")[-1] == expected
    for count in (1, 2):
        frames = send(ws, "button", 1, frames=frames)
        assert node(frames, "label")[-1] == f"Applied {count}"
        assert node(frames, "range")[2:] == ["0", "0", "90", "90", "1", "10"]
        options = [s.split("\t") for s in frames if s.startswith("option\t")]
        assert [row[-1] for row in options if row[3] == "true"] == ["Three"]


def styles(ws, frames):
    button = int(node(frames, "button")[1])
    click = json.dumps([button, 1, ""])
    ws.send(click)
    query = ws.recv().split("\t")
    assert query[:3] == ["metrics", "text", "1"] and float(query[3]) == 20
    assert query[4:] == ["Monospaced", "unjw"]
    # An action arriving while Java waits for metrics stays in the input queue.
    ws.send(click)
    ws.send(json.dumps([0, 13, [72, 18, 5]]))
    assert ws.recv().startswith("metrics\twidths\t")
    ws.send(json.dumps([0, 13, [12] * 256]))
    # Restored HTML metrics must query the current page again.
    assert ws.recv().split("\t") == query
    ws.send(json.dumps([0, 13, [72, 18, 5]]))
    assert node(render(ws), "label")[-1] == "Width 72 height 23"
    assert node(render(ws), "label")[-1] == "Cleared"
    transform = next(row.split("\t")[1] for row in frames
                     if isinstance(row, str) and row.startswith("button\t") and row.endswith("\tTransform"))
    ws.send(json.dumps([int(transform), 1, ""]))
    query = ws.recv().split("\t")
    assert query[0:3] == ["metrics", "text64", "1,0.125,3328"] and query[4:] == ["Monospaced", "unjw"]
    # 72.75 and 12.75 must be halved before rounding to a whole pixel.
    ws.send(json.dumps([0, 13, [4656, 18 * 64, 5 * 64]]))
    assert ws.recv().startswith("metrics\twidths64\t1,0.125,3328\t")
    ws.send(json.dumps([0, 13, [816] * 256]))
    scaled = render(ws)
    assert node(scaled, "label")[-1] == "Scaled 36 6 20 -4", scaled
    spec = next(row.split("\t") for row in scaled if isinstance(row, str) and row.startswith("appearance\t" + transform + "\t"))
    assert spec[5] == "1,0.125,3328" and spec[7] == "Monospaced"
    assert list(map(float, spec[8:14])) == [0.5, 0, 0, 2 / 3, 0, -7.5], spec
    assert spec[14:] == ["paint", "-16776961", "-256"], spec
    ws.send(json.dumps([int(transform), 1, ""]))
    assert node(render(ws), "label")[-1] == "Restored"
    shape = next(row.split("\t")[1] for row in frames
                 if isinstance(row, str) and row.startswith("button\t") and row.endswith("\tFeatures"))
    for mode in (1, 2, 3, 4, 5, 0):
        ws.send(json.dumps([int(shape), 1, ""]))
        query = ws.recv().split("\t")
        assert query[:2] == ["metrics", "text"] and query[4:] == ["DejaVu Serif", "AVAV ffi ffi"]
        gap = {4: .125, 5: -.0625}.get(mode, 0)
        assert list(map(float, query[2].split(","))) == ([0, gap, min(3, mode) * 64] if mode else [0]), query
        ws.send(json.dumps([0, 13, [175, 30, 8]]))
        assert node(render(ws), "label")[-1] == f"Features {mode} width 175"

    shades = next(row.split("\t")[1] for row in frames
                  if isinstance(row, str) and row.startswith("button\t") and row.endswith("\tShades"))
    for mode, spread in enumerate(["pad", "reflect", "repeat", "pad", "pad"], 1):
        ws.send(json.dumps([int(shades), 1, ""]))
        row = node(render(ws), "gradient")
        assert row[2] == ("0" if mode == 5 else "1")
        svg = ET.fromstring(base64.b64decode(row[4], validate=True))
        paint = svg[0][0]
        assert paint.tag.endswith("radialGradient" if mode == 4 else "linearGradient")
        assert paint.attrib["spreadMethod"] == spread
        assert paint.attrib["color-interpolation"] == ("linearRGB" if mode == 2 else "sRGB")
        assert [stop.attrib["stop-color"] for stop in paint] == ["#ff0000", "#00ff00", "#0000ff"]
        assert [float(stop.attrib["offset"]) for stop in paint] == [0, .5, 1]
        if mode == 4:
            assert abs(float(paint[1].attrib["stop-opacity"]) - 128 / 255) < .00001


def transfer(ws, frames):
    drag = [row.split("\t") for row in frames if row.startswith("drag\t")]
    source = next(int(row[1]) for row in drag if row[2] == "3")
    target = next(int(row[1]) for row in drag if row[3] == "3")

    def event(phase, external=None, action=1):
        payload = "".join(map(chr, [phase, 12, 10, 0 if phase == 6 else action, int(external is None)]))
        ws.send(json.dumps([source if phase in (1, 6) else target, 16, payload + (external or "")]))
        return node(render(ws), "label")[-1]

    event(1)
    event(2)
    assert event(5) == "Local Drag me"
    event(1, action=2)
    event(2, action=2)
    assert event(5, action=2) == "Local Drag me"
    event(1)
    assert event(6) == "Cancelled"
    assert event(5, "外部😀") == "External 外部😀"
    paste = next(row.split("\t")[1] for row in frames if row.startswith("button\t") and row.endswith("Paste local"))
    ws.send(json.dumps([int(paste), 1, ""]))
    assert node(render(ws), "label")[-1] == "Clipboard Second 1/1"


def input_methods(ws, frames):
    assert node(frames, "ime")[1] == node(frames, "text")[1]
    frames = send(ws, "text", 17, "に", frames=frames)
    assert node(frames, "label")[-1] == "に committed 0 edits 0"
    state = {"text": "A日😀", "start": 4, "end": 4, "backward": False}
    frames = send(ws, "text", 2, state, frames=frames)
    frames = send(ws, "text", 18, "日😀", frames=frames)
    assert node(frames, "label")[-1] == "日😀 committed 3 edits 1"
    frames = send(ws, "button", 1, frames=frames)
    assert node(frames, "label")[-1] == "Disabled"
    assert not any(row.startswith("ime\t") for row in frames)
    frames = send(ws, "text", 17, "ignored", frames=frames)
    assert node(frames, "label")[-1] == "Disabled"


def keys(ws, frames):
    first, second = [row.split("\t")[1] for row in frames if row.startswith("text\t")]

    def bindings(frames, target):
        row = next(r for r in frames if r.startswith(f"input\t{target}\t"))
        return set(row.split("\t")[3].split())

    assert bindings(frames, first) == {"10,0,0,0", "113,64,1,1", "114,0,0,2"}
    assert bindings(frames, second) == {"113,64,1,1", "114,0,0,2"}
    panel = node(frames, "panel")[1]
    assert "115,0,0,3" in bindings(frames, panel)
    send(ws, "text", 6, chr(1004), frames=frames)
    f3 = "".join(map(chr, [401, 0, 114, 65535, 1]))
    frames = send(ws, "text", 6, f3, frames=frames)
    assert node(frames, "label")[-1] == "Blocked F3"
    assert not any(r.startswith("focus\t") for r in frames)
    frames = send(ws, "text", 6, f3, frames=frames)
    assert node(frames, "focus")[1] == panel
    frames = send(ws, "panel", 6, chr(1004), frames=frames)
    assert node(frames, "label")[-1] == "Outer cycle"
    frames = send(ws, "panel", 6, chr(9) + chr(3), frames=frames)
    assert node(frames, "focus")[1] == first
    frames = send(ws, "text", 6, chr(1004), frames=frames)
    assert node(frames, "label")[-1] == "Inner cycle"
    toggle = next(int(row.split("\t")[1]) for row in frames if row.endswith("\tToggle"))
    ws.send(json.dumps([toggle, 1, ""]))
    frames = render(ws)
    mask = int(next(r for r in frames if r.startswith(f"input\t{first}\t")).split("\t")[2])
    assert mask & 256 and not mask & 128
    assert mask & 8192
    for modifiers, expected in [(128, "Stopped Enter"), (64, "Consumed Enter"), (512, "Post Enter")]:
        payload = "".join(map(chr, [401, modifiers, 10, 10, 1, 1]))
        frames = send(ws, "text", 6, payload, frames=frames)
        assert node(frames, "label")[-1] == expected
    ignored = send(ws, "text", 6, chr(9) + chr(0), frames=frames)
    assert not any(r.startswith("focus\t") for r in ignored)
    ws.send(json.dumps([toggle, 1, ""]))
    frames = render(ws)
    assert bindings(frames, first) == {"10,0,0,0", "113,64,1,1", "114,0,0,2"}
    send(ws, "text", 6, chr(1004), frames=frames)
    frames = send(ws, "text", 6, chr(9) + chr(0), frames=frames)
    assert node(frames, "focus")[1] == second
    ws.send(json.dumps([int(second), 6, chr(1004)]))
    render(ws)
    ws.send(json.dumps([int(second), 6, chr(9) + chr(1)]))
    frames = render(ws)
    assert node(frames, "focus")[1] == first
    frames = send(ws, "button", 1, frames=frames)
    assert node(frames, "label")[-1] == "Reset 0"
    assert bindings(frames, first) == bindings(frames, second) == {
        "9,0,0,0", "9,128,0,0", "9,64,0,1", "9,192,0,1", "114,0,0,2"
    }


def provider(ws, frames):
    buttons = {r.split("\t")[-1]: int(r.split("\t")[1]) for r in frames if r.startswith("button\t")}
    assert int(node(frames, "focus")[1]) == buttons["Start"]
    for current, backward, expected in [
        ("Start", 0, "B"), ("B", 0, "A"), ("A", 0, "End"),
        ("End", 1, "A"), ("A", 1, "B"), ("B", 1, "Start"),
    ]:
        ws.send(json.dumps([buttons[current], 6, chr(1004)]))
        render(ws)
        ws.send(json.dumps([buttons[current], 6, chr(9) + chr(backward)]))
        assert int(node(render(ws), "focus")[1]) == buttons[expected]
    ws.send(json.dumps([buttons["Toggle order"], 1, ""]))
    frames = render(ws)
    assert node(frames, "label")[-1] == "Natural"
    assert all(not (int(row.split("\t")[2]) & 128) for row in frames if row.startswith("input\t"))


def focus(ws, frames):
    assert node(frames, "desktop")[-2:] == ["1", "0"]
    first, skip, last = [int(s.split("\t")[1]) for s in frames if s.startswith("text\t")]
    button = int(node(frames, "button")[1])
    assert int(node(frames, "focus")[1]) == first

    def change(target, code, other):
        ws.send(json.dumps([target, 6, "".join(map(chr, [code, other & 255, other >> 8]))]))
        return render(ws)

    assert node(change(first, 1004, 0), "label")[-1] == "First +L"
    assert node(change(skip, 1004, first), "label")[-1] == "First +L"
    change(first, 1005, last)
    assert node(change(last, 1004, first), "label")[-1] == "First to Last"
    change(last, 1005, button)
    change(button, 1004, last)
    frames = send(ws, "button", 1, frames=frames)
    assert node(frames, "label")[-1] == "+L-L+R-R"
    assert int(node(frames, "focus")[1]) == first
    assert node(change(first, 1004, button), "label")[-1] == "First +L-L+R-R"

    def traverse(target, backward, expected):
        ws.send(json.dumps([target, 6, chr(9) + chr(backward)]))
        assert int(node(render(ws), "focus")[1]) == expected
        change(target, 1005, expected)
        change(expected, 1004, target)

    traverse(first, 0, last)
    traverse(last, 1, first)
    traverse(first, 1, button)
    traverse(button, 0, first)
    change(first, 1005, last)
    change(last, 1004, first)
    for command in ("hide", "dispose", "disable", "override"):
        state = dict(text=command, start=0, end=0, backward=False)
        ws.send(json.dumps([last, 1, state]))
        palette = render(ws)
        done = int(node(palette, "focus")[1])
        assert any(row.startswith(f"button\t{done}\t") and row.endswith("\tDone") for row in palette)
        change(last, 1005, done)
        change(done, 1004, last)
        ws.send(json.dumps([done, 1, ""]))
        target = first if command == "override" else last
        request = node(render(ws), "focus")
        assert int(request[1]) == target
        assert request[2:] == ([] if command == "override" else ["restore"])
        if command == "disable":
            change(done, 1005, target)
        change(target, 1004, done)


def component_events(ws, frames):
    assert len(node(frames, "desktop")) == 11
    field = node(frames, "text")
    row = [int(field[1]), int(field[2]), 8, 8, 120, 32]
    # Dispatch after the last batch. Reading the same geometry twice must
    # not post a second pair of events, or acknowledge a user action.
    sequence = int(node(frames, "bounds")[1])
    assert sequence > 0 and sequence % 2 == 0
    ws.send(json.dumps([sequence | 1, 12, [row]]))
    ws.send(json.dumps([sequence, 12, [row]]))
    frames = render(ws)
    assert frames[0] == "refresh\t0"
    expected = "size move"
    assert node(frames, "label")[-1] == expected
    for suffix in ("size move", "hide", "show", "stopped"):
        sequence = int(node(frames, "bounds")[1])
        ws.send(json.dumps([sequence, 12, [row]]))
        frames = send(ws, "button", 1, frames=frames)
        if suffix == "size move":
            # The previous layout can arrive after the button has moved the field.
            assert int(node(frames, "bounds")[1]) != sequence
            ws.send(json.dumps([sequence, 12, [row]]))
        expected += " " + suffix
        assert node(frames, "label")[-1] == expected, frames
        assert (node(frames, "text")[8] == "false") == (suffix == "hide")
        row[2:] = [24, 70, 180, 36]
    toggle = next(s.split("\t")[1] for s in frames if s.endswith("\tLive resize"))
    for active in (True, False):
        ws.send(json.dumps([int(toggle), 1, ""]))
        frames = render(ws)
        assert node(frames, "desktop")[11:] == (["1"] if active else [])


def direction(ws, frames):
    cells = [row.split("\t") for row in frames if row.startswith("bagcell\t")]
    assert cells[0][-3:] == ["70", "30", "-1"]
    assert [row[-1] for row in cells[2:4]] == ["12", "26"]
    # A full-size layout fits in one report. The next report replaces it
    # before the action and neither report should produce a display update.
    grid = int(node(frames, "bag")[1])
    axis = [[1, 0.25]] * 4096
    ws.send(json.dumps([grid, 11, {"origin": [0, 0], "rtl": False, "axes": [axis, axis]}]))
    for col, orientation in enumerate(("rtl", "ltr")):
        report = {"origin": [-7, 15], "rtl": bool(col),
                  "axes": [[[120, 0.75], [100, 0.75]], [[42, 0]] * 5]}
        ws.send(json.dumps([grid, 11, report]))
        child = int(cells[0][2])
        x = -2 + 100 * col
        # A report for a different parent must not overwrite current bounds.
        ws.send(json.dumps([0, 12, [[child, grid, x, 18, 110, 36], [child, child, 0, 0, 0, 0]]]))
        frames = send(ws, "button", 1, frames=frames)
        assert node(frames, "frame")[-1] == f"Grid 120x42 @ -7,15 [{col}] Alpha {x},18 110x36"
        field = node(frames, "text")
        assert field[5:7] == ["210", "36"], field
        directions = [row.split("\t")[-1] for row in frames if row.startswith("direction\t")]
        assert directions == [orientation] * (1 + len(cells))


def paint_wheel(ws, frames):
    def click(label, frames):
        row = next(
            r.split("\t")
            for r in frames
            if isinstance(r, str) and r.startswith("button\t") and r.split("\t")[-1] == label
        )
        ws.send(json.dumps([int(row[1]), 1, ""]))
        return render(ws)

    canvas = node(frames, "canvas")
    cid = canvas[1]
    inp = next(r.split("\t") for r in frames if isinstance(r, str) and r.startswith(f"input\t{cid}\t"))
    assert int(inp[2]) & 512 and int(inp[2]) & 1024
    initial = next(x for x in frames if isinstance(x, bytes))
    assert initial.startswith(b"\x89PNG")
    assert struct.unpack_from(">II", initial, 16) == (200, 120)
    assert not any(isinstance(x, str) and x.startswith("patch\t") for x in frames)
    # Full repaint with only the 30x30 badge changed emits a cropped patch PNG.
    frames = click("Toggle", frames)
    assert node(frames, "label")[-1] == "Badge 2"
    assert f"patch\t{cid}\t200\t120\t20\t20" in frames, frames
    patch_img = next(x for x in frames if isinstance(x, bytes))
    assert patch_img.startswith(b"\x89PNG") and len(patch_img) < len(initial)
    assert struct.unpack_from(">II", patch_img, 16) == (30, 30)
    # Unchanged repaint sends zero binary image frames.
    frames = click("Noop", frames)
    assert node(frames, "label")[-1] == "Noop"
    assert not any(isinstance(x, bytes) for x in frames)
    frames = click("Ink", frames)
    assert f"patch\t{cid}\t200\t120\t60\t20" in frames
    image, = [r for r in frames if isinstance(r, bytes)]
    assert struct.unpack_from(">II", image, 16) == (8, 5)
    # Partial repaint(20, 20, 30, 30) clears the badge via a cropped patch.
    frames = click("Clear", frames)
    assert node(frames, "label")[-1] == "Cleared"
    assert f"patch\t{cid}\t200\t120\t20\t20" in frames
    assert next(x for x in frames if isinstance(x, bytes)).startswith(b"\x89PNG")
    frames = click("Ink", frames)
    assert f"patch\t{cid}\t200\t120\t68\t20" in frames
    image, = [r for r in frames if isinstance(r, bytes)]
    assert struct.unpack_from(">II", image, 16) == (4, 5)
    # MouseWheelEvent triggers listener and partial repaint at (80, 20, 20, 20).
    wheel = "".join(map(chr, [507, 0, 16384 + 45, 16384 + 35, 0, 3, 16384 + 2]))
    frames = send(ws, "canvas", 6, wheel, frames=frames)
    assert node(frames, "label")[-1] == "Wheel 2 units 6 type 0 at 45,35 precise 2.0", frames
    assert f"patch\t{cid}\t200\t120\t80\t20" in frames
    assert next(x for x in frames if isinstance(x, bytes)).startswith(b"\x89PNG")

    page = "".join(map(chr, [507, 0, 16384, 16384, 1, 1, 16382]))
    frames = send(ws, "canvas", 6, page, frames=frames)
    assert node(frames, "label")[-1] == "Wheel -2 units -2 type 1 at 0,0 precise -2.0"
    frames = click("Detach", frames)
    assert not any(isinstance(x, str) and x.startswith("canvas\t") for x in frames)
    frames = click("Attach", frames)
    assert node(frames, "canvas")[1] == cid
    assert not any(isinstance(x, str) and x.startswith("patch\t") for x in frames)
    assert next(x for x in frames if isinstance(x, bytes)).startswith(b"\x89PNG")

    start = time.monotonic()
    frames = click("Timer", frames)
    assert node(frames, "label")[-1] == "Scheduled 420x240"
    assert not any(isinstance(x, bytes) for x in frames)
    ws.settimeout(10)
    # A repaint from paint itself schedules the next, independent clip.
    for x, earliest in [(110, 0.18), (135, 0.28)]:
        frames = render(ws)
        assert time.monotonic() - start >= earliest
        assert frames[0] == "refresh"
        assert f"patch\t{cid}\t200\t120\t{x}\t20" in frames
        image, = [r for r in frames if isinstance(r, bytes)]
        assert struct.unpack_from(">II", image, 16) == (10, 10)


def menu_access(ws, frames):
    assert node(frames, "menubar")[14] == "Main menu"
    assert node(frames, "menu")[14:16] == ["File operations", "Commands for files"]
    assert node(frames, "choice")[14] == "Theme"
    assert node(frames, "menuitem")[14] == "Save"
    frames = send(ws, "button", 1, frames=frames)
    assert node(frames, "label")[-1] == "Saved 1 Save"


def probe(cli, work, name):
    log = work / (name + ".log")
    with log.open("w") as output:
        options = ["--allow-dir", str(work / "data") + "::/data"] if name == "controlserial" else []
        process = subprocess.Popen([cli, "run", "--listen=127.0.0.1:0", *options, work / (name + ".wasm")],
                                   stdout=output, stderr=output)
        try:
            for _ in range(300):
                url = re.search(r"http://127\.0\.0\.1:\d+/", log.read_text())
                if url or process.poll() is not None:
                    break
                time.sleep(.1)
            assert url, log.read_text()
            base = url.group(0)
            assert b"/view.js" in urlopen(base, timeout=5).read()
            assert b"WebSocket" in urlopen(base + "view.js", timeout=5).read()
            addr = base.replace("http://", "ws://") + "ws"
            expect_rejection(addr, 403, origin="http://invalid.example")
            if name in ("counterApplet", "paintwheel", "windowstate"):
                addr += "?viewport=420x240"
            ws = websocket.create_connection(addr, timeout=180)
            try:
                if name == "controlserial":
                    assert ws.recv() == "finished"
                    return
                if name == "session":
                    assert ws.recv() == "finished"
                    assert "server 9 2" in log.read_text().splitlines()
                    print("PASS browser server-side main")
                    return
                frames = render(ws)
                expect_rejection(addr, 409)
                if name not in ("cards", "direction"):
                    assert node(frames, "label")[-1] == "Waiting"
                if name == "synclayout":
                    button = int(node(frames, "button")[1])
                    parent = int(node(frames, "frame")[1])
                    ws.send(json.dumps([button, 1, ""]))
                    # validate(), child.revalidate(), then explicit doLayout().
                    for width in (438, 438, 598):
                        while True:
                            row = ws.recv()
                            if row == "layout":
                                break
                            assert row and row != "ready", row
                        ws.send(json.dumps([parent, 22, {"origin": [0, 0], "rtl": False,
                            "axes": [[[width, 1]], [[25, 0], [25, 0]]]}]))
                        if width == 438:
                            ws.send(json.dumps([0, 23, [[button, parent, 0, 0, width, 25]]]))
                        else:
                            ws.send(json.dumps([0, 32, [
                                [parent, 0, -70, 20, 600, 200, 0, 0],
                                [button, parent, 0, 15, width, 25, 1, 32],
                            ]]))
                        ws.send(json.dumps([0, 21, ""]))
                    assert node(render(ws), "label")[-1] == "Measured 598 at -69,67"
                elif name == "menubar":
                    menubar(ws, frames)
                elif name == "cardlayout":
                    assert node(frames, "cardgap")[2:] == ["7", "4"]
                    assert node(frames, "button")[-1] == "Next"
                    for label, expected in [("Next", "Back"), ("Back", "Next"), ("Jump", "Back")]:
                        target = next(row.split("\t")[1] for row in frames
                                      if row.startswith("button\t") and row.endswith("\t" + label))
                        ws.send(json.dumps([int(target), 1, ""]))
                        frames = render(ws)
                        assert node(frames, "button")[-1] == expected
                elif name == "layouts":
                    assert node(frames, "frame")[11] == "border"
                    assert node(frames, "label")[12] == "North"
                    assert node(frames, "panel")[11:13] == ["grid", "Center"]
                    assert node(frames, "grid")[2:] == ["3", "8", "6", "2"]
                    assert node(frames, "flow")[2:] == ["2", "7", "4"]
                    assert node(frames, "border")[3:] == ["4", "3"]
                    frames = send(ws, "button", 1, frames=frames)
                    assert node(frames, "label")[-1] == "Changed"
                    assert node(frames, "grid")[2:] == ["2", "12", "6", "0"]
                    frames = send(ws, "button", 1, frames=frames)
                    assert node(frames, "panel")[11] == "fixed"
                    first = next(r.split("\t") for r in frames if isinstance(r, str) and r.endswith("\tFirst"))
                    assert first[3:7] == ["11", "8", "80", "21"], first
                elif name in ("counter", "counterApplet"):
                    if name == "counter":
                        assert node(frames, "frame")[3:7] == ["47", "31", "340", "160"]
                        assert node(frames, "frame")[-1] == "Counter 47,31"
                    else:
                        assert node(frames, "applet")[5:7] == ["420", "240"]
                        def applet_size(rows):
                            image, = [r for r in rows if isinstance(r, bytes)]
                            return struct.unpack_from(">II", image, 16)
                        assert applet_size(frames) == (420, 240)
                        frames = send(ws, "applet", 10, "512x280", frames=frames)
                        assert applet_size(frames) == (512, 280)
                        assert node(frames, "applet")[5:7] == ["512", "280"]
                    panel = node(frames, "panel")
                    assert node(frames, "button")[2] == panel[1]
                    ws.send(json.dumps([2, 12, [[int(panel[1]), int(panel[2]), 5, 5, 200, 60]]]))
                    ws.send(json.dumps([0, 24, ""]))
                    frames = render(ws)
                    image, = [r for r in frames if isinstance(r, bytes)]
                    assert struct.unpack_from(">II", image, 16) == (200, 60)
                    for i in (1, 2):
                        frames = send(ws, "button", 1, frames=frames)
                        assert node(frames, "label")[-1] == f"Count {i}"
                        images = [r for r in frames if isinstance(r, bytes)]
                        if i == 1:
                            assert f"patch\t{panel[1]}\t200\t60\t0\t0" in frames
                            assert len(images) == 1 and struct.unpack_from(">II", images[0], 16) == (4, 4)
                        else:
                            assert not images
                    if name == "counter":
                        frames = send(ws, "frame", 7, frames=frames)
                        assert node(frames, "frame")[-1] == "Close again"
                        assert send(ws, "frame", 7, frames=frames) == []
                        assert ws.recv() == "finished"
                elif name == "paintwheel":
                    paint_wheel(ws, frames)
                elif name == "menuaccess":
                    menu_access(ws, frames)
                elif name == "text":
                    accessible_text(ws, frames)
                elif name == "actions":
                    actions(ws, frames)
                elif name == "styles":
                    styles(ws, frames)
                elif name == "transfer":
                    transfer(ws, frames)
                elif name == "input":
                    input_methods(ws, frames)
                elif name == "keys":
                    keys(ws, frames)
                elif name == "provider":
                    provider(ws, frames)
                elif name == "focus":
                    focus(ws, frames)
                elif name == "events":
                    component_events(ws, frames)
                elif name == "direction":
                    direction(ws, frames)
                elif name == "gridbag":
                    gridbag(ws, frames)
                elif name == "cards":
                    cards(ws, frames)
                elif name == "pointer":
                    button = int(node(frames, "button")[1])
                    frame = int(node(frames, "frame")[1])
                    for report, expected in [
                        ([67, 83, button, 7, 13, frame, 27, 23], "3 67,83 7,13 27,23 27,23 - -"),
                        ([60, 135, frame, 20, 75], "3 60,135 - 20,75 20,75 20,75 -"),
                        ([1, 1], "3 1,1 - - - - -"),
                        ([], "Outside"),
                    ]:
                        ws.send(json.dumps([0, 30, report]))
                        frames = send(ws, "button", 1, frames=frames)
                        assert node(frames, "label")[-1] == expected, frames
                elif name == "buffers":
                    assert sum(isinstance(row, bytes) for row in frames) == 2
                    for state in ("Blue", "Queued", "Green", "Resized", "Single"):
                        frames = send(ws, "button", 1, frames=frames)
                        assert node(frames, "label")[-1] == state
                        assert any(isinstance(row, bytes) for row in frames)
                elif name == "windowstate":
                    window_state(ws, frames)
                elif name == "frames":
                    windows(ws, frames)
                elif name == "menus":
                    menus(ws, frames)
                elif name == "controls":
                    controls(ws, frames)
                elif name == "applet":
                    assert node(frames, "applet")[14:16] == ["Counter", "Count clicks and draw a square"]
                    assert "status\tStarted" in frames
                    assert node(frames, "applet")[5:7] == ["340", "170"]
                    frames = send(ws, "applet", 10, "480x208", frames=frames)
                    assert node(frames, "applet")[5:7] == ["480", "208"]
                    assert not any(isinstance(row, str) and row.startswith("patch\t") for row in frames)
                    image = next(x for x in frames if isinstance(x, bytes))
                    assert image.startswith(b"\x89PNG")
                    frames = send(ws, "button", 1, frames=frames)
                    assert node(frames, "label")[-1] == "Count 1"
                    assert next(x for x in frames if isinstance(x, bytes)) != image
                    for fields, expected in [
                        ([1004], "Focus true"),
                        ([500, 0, 16384 + 22, 16384 + 73, 1, 1], "Click 22,73 button 1"),
                        ([400, 0, 0, ord("k")], "Typed k"),
                    ]:
                        frames = send(ws, "applet", 6, "".join(map(chr, fields)), frames=frames)
                        assert node(frames, "label")[-1] == expected, frames
                else:
                    # No handler means that a close request has no effect.
                    frames = send(ws, "frame", 7, frames=frames)
                    assert node(frames, "text")[14] == "Greeting"
                    frames = send(ws, "text", 2, "Hello 世界", frames=frames)
                    frames = send(ws, "checkbox", 3, "true", frames=frames)
                    frames = send(ws, "button", 1, frames=frames)
                    assert node(frames, "label")[-1] == "HELLO 世界"
            finally:
                ws.close()
            if name == "menus":
                callbacks = [s for s in log.read_text().splitlines() if s in ("opened", "closing", "closed")]
                assert callbacks == ["opened", "closing", "closed", "opened", "closed"], callbacks
            if name == "counterApplet":
                for _ in range(100):
                    if "destroy" in log.read_text().splitlines():
                        break
                    time.sleep(.05)
                assert log.read_text().splitlines()[-4:] == ["init 420x240", "start", "stop", "destroy"]
            if name in ("applet", "controls"):
                lifecycle = (["init", "start", "stop", "destroy"] if name == "applet"
                             else ["opened", "closing", "closed"])
                for _ in range(100):
                    if lifecycle[-1] in log.read_text().splitlines():
                        break
                    time.sleep(.05)
                assert [s for s in log.read_text().splitlines() if s in lifecycle] == lifecycle
            print("PASS browser", name)
        except Exception:
            print(log.read_text(), file=sys.stderr)
            raise
        finally:
            process.terminate()
            process.wait(timeout=5)


for mode in sys.argv[3:] or ("main", "applet", "controls", "menus", "frames", "windowstate", "cards", "gridbag", "direction", "events", "focus", "provider", "keys", "transfer", "input", "styles", "actions", "text", "menuaccess", "paintwheel"):
    probe(sys.argv[1], Path(sys.argv[2]), mode)
