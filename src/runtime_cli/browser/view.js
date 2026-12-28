"use strict";
const root = document.querySelector("main");
const statusLine = document.querySelector("#status");
function viewport() {
  const size = n => Math.max(1, Math.min(4096, n));
  return size(root.clientWidth || innerWidth) + "x" + size(root.clientHeight || innerHeight);
}
let appletId, lastViewport = viewport();
const socket = new WebSocket(new URL("/ws?viewport=" + lastViewport, location.href).href.replace(/^http/, "ws"));

// At most one resize in flight while Java paints. Send the latest size on acknowledgement.
let resizePending = false;
function fitApplet() {
  if (resizePending || !ready) return;
  const size = viewport();
  if (size === lastViewport) return;
  lastViewport = size;
  // Standalone AWT windows keep their own bounds. The zero id only
  // updates the virtual screen size returned by Toolkit.
  resizePending = !!appletId;
  send(appletId || 0, 10, size);
}
new ResizeObserver(fitApplet).observe(root);
const nodes = new Map();
const seen = new Set();
const previous = new Map();
const gridBags = new Map();
let current, requestedFocus, boundsSequence = null, status = "", ready = false;
let screenBounds = false;

// The guest sends an initial snapshot, then one snapshot per input in order.
// During a snapshot, received identifies the event that produced it. Preserve
// edits made since then, including radio selections affecting adjacent nodes.
let sent = 0, received = 0, lastToggle = 0;

function send(id, op, value = "") {
  if (socket.readyState !== WebSocket.OPEN) return;
  socket.send(JSON.stringify([+id, op, value]));
  sent++;
  if (op <= 5) {
    const node = nodes.get(id);
    if (node) node.lastEdit = sent;
    if (op === 3) lastToggle = sent;
  }
}

// MouseInfo queries the last position on this virtual desktop, including
// controls without mouse listeners. Use the browser hit test for clipping,
// stacking and scroll offsets. These samples have no snapshot acknowledgement.
let pointer, pointerFrame, lastPointerReport;
function reportPointer() {
  if (!ready || socket.readyState !== WebSocket.OPEN) return;
  const coords = [];
  if (pointer) {
    const {x, y} = pointer;
    const coord = n => Math.max(0, Math.min(65535, Math.floor(n)));
    coords.push(coord(x), coord(y));
    let target = document.elementFromPoint(x, y);
    while (target && coords.length < 2 + 3 * 4096) {
      const id = target.id.slice(4);
      if (nodes.get(id) === target) {
        const rect = target.getBoundingClientRect();
        coords.push(+id, coord(x - rect.left), coord(y - rect.top));
      }
      target = target.parentElement;
    }
  }
  const report = JSON.stringify([0, 30, coords]);
  if (report !== lastPointerReport) socket.send(report);
  lastPointerReport = report;
}
function samplePointer(e) {
  pointer = {x: e.clientX, y: e.clientY};
  if (e.type !== "pointermove") reportPointer();
  else if (!pointerFrame) pointerFrame = requestAnimationFrame(() => {
    pointerFrame = null;
    reportPointer();
  });
}
for (const type of ["pointermove", "pointerdown", "pointerup", "pointerover", "wheel"])
  document.addEventListener(type, samplePointer, {capture: true, passive: true});
function clearPointer() {
  pointer = null;
  reportPointer();
}
document.documentElement.addEventListener("pointerleave", clearPointer);
window.addEventListener("blur", clearPointer);

// Native disclosure buttons keep menus usable with Tab, Enter and Space.
function closeMenus(target) {
  const nav = target.closest("nav");
  if (!nav) return;
  const top = nav.querySelector(":scope > details[open] > summary");
  for (const menu of nav.querySelectorAll("details[open]")) menu.open = false;
  top?.focus();
}

document.addEventListener("keydown", e => {
  if (!(e.ctrlKey || e.metaKey) || e.altKey || e.isComposing || root.inert ||
      root.querySelector("dialog:modal")) return;
  const code = awtCode(e) * (e.shiftKey ? -1 : 1);
  const scope = e.target.closest("section") || root.querySelector("section.active") || root;
  for (const control of root.querySelectorAll("nav [aria-keyshortcuts]")) {
    const owner = control.closest(".palette")?.ownerMenu || control;
    if (!scope.contains(owner) && !scope.contains(control)) continue;
    if (control.shortcut === code && !control.disabled && !control.closest("[inert]")) {
      e.preventDefault();
      control.click();
      break;
    }
  }
});

document.addEventListener("pointerdown", e => {
  for (const menu of root.querySelectorAll("details[open]")) {
    if (!menu.contains(e.target)) menu.open = false;
  }
});

// Chromium does not reveal programmatic selections in an unfocused
// textarea. Measure the caret after layout without moving keyboard focus.
function revealTextPosition(node, caret) {
  if (!node.clientHeight || node.scrollHeight <= node.clientHeight) return;
  const style = getComputedStyle(node);
  const mirror = document.createElement("div");
  Object.assign(mirror.style, {
    position: "fixed", visibility: "hidden", top: "0", left: "0",
    font: style.font, lineHeight: style.lineHeight, letterSpacing: style.letterSpacing,
    whiteSpace: style.whiteSpace, overflowWrap: style.overflowWrap, tabSize: style.tabSize,
    boxSizing: "border-box", width: node.clientWidth + "px", padding: style.padding
  });
  const marker = document.createElement("span");
  marker.textContent = "\u200b";
  mirror.append(node.value.slice(0, caret), marker, node.value.slice(caret));
  document.body.append(mirror);
  const top = marker.offsetTop, bottom = top + marker.offsetHeight;
  mirror.remove();
  if (top < node.scrollTop) node.scrollTop = top;
  else if (bottom > node.scrollTop + node.clientHeight) node.scrollTop = bottom - node.clientHeight;
}

function textState(node) {
  return {text: node.value, start: node.selectionStart, end: node.selectionEnd,
    backward: node.selectionDirection === "backward"};
}

// When key events are subscribed, Java dispatches Enter after key listeners.
const ENTER_ACTION = 8192;

function reportText(node, id, op) {
  if (node.composing || !node.isConnected) return;
  const previous = node.editState;
  const state = textState(node);
  if (op === 2 && previous && state.text === previous.text && state.start === previous.start &&
      state.end === previous.end && state.backward === previous.backward) return;
  node.editState = state;
  send(id, op, state);
}

// During capture the pointer owns the preview, even when a snapshot
// acknowledges an earlier size.
function updateGrips(node) {
  const movable = !node.undecorated && !node.frameState;
  node.classList.toggle("movable", movable);
  node.classList.toggle("resizable", movable && node.resizable);
}

function installDesktop(node, id) {
  const header = node.querySelector(":scope > header");
  const dialog = node instanceof HTMLDialogElement;
  function begin(e) {
    const edge = e.currentTarget.dataset.edge || "";
    if (!e.isPrimary || e.button !== 0 || e.target.closest("button") ||
        !node.classList.contains(edge ? "resizable" : "movable")) return;
    e.preventDefault();
    const handle = e.currentTarget;
    handle.setPointerCapture(e.pointerId);
    const left = node.offsetLeft, top = node.offsetTop;
    const width = node.offsetWidth, height = node.offsetHeight;
    const minW = Math.min(width, Math.max(140, node.minW));
    const minH = Math.min(height, Math.max(header.offsetHeight + 2, node.minH));
    const initial = node.style.cssText;
    const events = new AbortController();
    let bounds, lastResize, animation;
    node.dragging = true;
    function submit(rect) {
      send(id, 10, rect);
      node.boundsSent = sent;
    }
    function scheduleResize() {
      if (!edge || !node.dynamicLayout || !bounds || animation ||
          node.boundsSent >= received || lastResize === bounds) return;
      animation = requestAnimationFrame(() => {
        animation = null;
        if (!node.isConnected || !node.dynamicLayout || !node.classList.contains("resizable")) return;
        submit(bounds);
        lastResize = bounds;
      });
    }
    // One intermediate update in flight per window. Acknowledgement of a
    // previous drag or a slow Java callback releases the latest pending size.
    node.scheduleResize = scheduleResize;
    function move(event) {
      if (event.pointerId !== e.pointerId) return;
      const dx = Math.round(event.clientX - e.clientX);
      const dy = Math.round(event.clientY - e.clientY);
      if (!dx && !dy && !bounds) return;
      let x = left, y = top, w = width, h = height;
      if (!edge) {
        x = Math.max(0, Math.min(left + dx, root.scrollLeft + root.clientWidth - 64));
        y = Math.max(0, Math.min(top + dy, root.scrollTop + root.clientHeight - 32));
      }
      if (edge.includes("e")) w = Math.max(minW, width + dx);
      if (edge.includes("s")) h = Math.max(minH, height + dy);
      if (edge.includes("w")) {
        x = Math.max(0, Math.min(left + dx, left + width - minW));
        w = left + width - x;
      }
      if (edge.includes("n")) {
        y = Math.max(0, Math.min(top + dy, top + height - minH));
        h = top + height - y;
      }
      if (dialog) node.style.margin = "0";
      node.style.left = x + "px";
      node.style.top = y + "px";
      node.style.width = w + "px";
      node.style.height = h + "px";
      bounds = [x, y, w, h].join(",");
      scheduleResize();
    }
    function finish(event) {
      if (event.pointerId !== e.pointerId) return;
      events.abort();
      cancelAnimationFrame(animation);
      node.scheduleResize = null;
      node.dragging = false;
      if (event.type === "pointerup" && bounds) {
        // Always commit the final rectangle, including a last move before
        // the next animation frame or while a preview is in flight.
        submit(bounds);
      } else if (bounds) {
        node.style.cssText = initial;
        if (lastResize && node.isConnected) submit([left, top, width, height].join(","));
      }
    }
    handle.addEventListener("pointermove", move, {signal: events.signal});
    for (const type of ["pointerup", "pointercancel", "lostpointercapture"])
      handle.addEventListener(type, finish, {signal: events.signal});
  }
  header.addEventListener("pointerdown", begin);
  for (const edge of ["n", "e", "s", "w", "ne", "nw", "se", "sw"]) {
    const grip = document.createElement("span");
    grip.className = edge.length === 2 ? "grip corner" : "grip";
    grip.dataset.edge = edge;
    grip.style.cursor = edge + "-resize";
    grip.setAttribute("aria-hidden", "true");
    grip.addEventListener("pointerdown", begin);
    node.append(grip);
  }
}

function placeWindow(node) {
  const anchor = nodes.get(node.relativeTo);
  const rect = anchor?.getClientRects().length ? anchor.getBoundingClientRect() :
    {left: 0, top: 0, width: root.clientWidth, height: root.clientHeight};
  const dialog = node instanceof HTMLDialogElement;
  const x = Math.round(rect.left + (rect.width - node.offsetWidth) / 2);
  const y = Math.round(rect.top + (rect.height - node.offsetHeight) / 2);
  if (dialog) node.style.margin = "0";
  node.style.left = ((dialog ? 0 : root.scrollLeft) + Math.max(0, Math.min(x, root.clientWidth - node.offsetWidth))) + "px";
  node.style.top = ((dialog ? 0 : root.scrollTop) + Math.max(0, Math.min(y, root.clientHeight - node.offsetHeight))) + "px";
}

// Local drags carry only a marker. Java retains the Transferable and decides
// whether the operation succeeded, including whether a move may remove data.
let localDrag = null;
function bindDrag(node, id) {
  const source = node.nextSource, target = node.nextTarget;
  if ((node.dragSource || 0) === source && (node.dropTarget || 0) === target) return;
  node.dragSource = source;
  node.dropTarget = target;
  node.dragEvents?.abort();
  node.draggable = source !== 0;
  if (!source && !target) return;
  node.dragEvents = new AbortController();
  const listen = (type, fn) => node.addEventListener(type, fn, {signal: node.dragEvents.signal});
  function notify(e, phase, action, text = "") {
    const rect = node.getBoundingClientRect();
    const position = n => Math.max(0, Math.min(32767, Math.round(n)));
    send(id, 16, String.fromCharCode(phase, position(e.clientX - rect.left),
      position(e.clientY - rect.top), action, localDrag ? 1 : 0) + text);
  }
  function choose(e, allowed) {
    if (allowed === 3) return e.ctrlKey || e.altKey ? 1 : 2;
    return allowed;
  }
  if (source) {
    listen("dragstart", e => {
      if (e.target !== node || node.inert) return;
      e.stopPropagation();
      localDrag = {source, id};
      e.dataTransfer.setData("application/x-unjw-local", "1");
      e.dataTransfer.effectAllowed = ["none", "copy", "move", "copyMove"][source];
      notify(e, 1, choose(e, source));
    });
    listen("dragend", e => {
      if (localDrag?.id !== id) return;
      notify(e, 6, 0);
      localDrag = null;
    });
  }
  if (!target) return;
  let lastAction = 0;
  function handle(e) {
    if (node.inert) return;
    if (e.type === "dragleave" && e.relatedTarget && node.contains(e.relatedTarget)) return;
    const types = e.dataTransfer.types;
    const local = localDrag && types.includes("application/x-unjw-local");
    if (!local && (!types.includes("text/plain") || types.includes("Files"))) return;
    const action = choose(e, target & (local ? localDrag.source : 1));
    if (!action) return;
    e.stopPropagation();
    e.preventDefault();
    e.dataTransfer.dropEffect = action === 1 ? "copy" : "move";
    if (e.type === "drop") {
      const text = local ? "" : e.dataTransfer.getData("text/plain");
      if (text.length <= 8192) notify(e, 5, action, text);
      lastAction = 0;
    } else if (e.type === "dragleave") {
      notify(e, 4, action);
      lastAction = 0;
    } else {
      notify(e, !lastAction ? 2 : lastAction !== action ? 7 : 3, action);
      lastAction = action;
    }
  }
  for (const type of ["dragenter", "dragover", "dragleave", "drop"]) listen(type, handle);
}

// Move the original controls so a detached menu keeps its IDs, listeners
// and keyboard shortcuts across server snapshots.
function detachable(menu, label) {
  if (menu.detachButton) {
    menu.detachButton.setAttribute("aria-label", "Detach " + label);
    if (menu.palette) {
      menu.palette.setAttribute("aria-label", label);
      menu.palette.firstChild.textContent = label;
      menu.palette.inert = menu.inert;
    }
    return;
  }
  const button = document.createElement("button");
  button.textContent = "Detach";
  button.setAttribute("aria-label", "Detach " + label);
  menu.detachButton = button;
  menu.contentBox.prepend(button);
  button.onclick = () => {
    const rect = button.getBoundingClientRect();
    const palette = document.createElement("nav");
    palette.className = "palette";
    palette.ownerMenu = menu;
    palette.setAttribute("aria-label", label);
    const handle = document.createElement("strong");
    handle.textContent = label;
    const dock = document.createElement("button");
    dock.textContent = "Reattach";
    function position(x, y) {
      palette.style.left = Math.max(0, Math.min(x, innerWidth - palette.offsetWidth)) + "px";
      palette.style.top = Math.max(0, Math.min(y, innerHeight - palette.offsetHeight)) + "px";
    }
    handle.onpointerdown = e => {
      if (e.button !== 0) return;
      const dx = e.clientX - palette.offsetLeft, dy = e.clientY - palette.offsetTop;
      handle.setPointerCapture(e.pointerId);
      handle.onpointermove = event => position(event.clientX - dx, event.clientY - dy);
      handle.onlostpointercapture = () => { handle.onpointermove = null; };
    };
    dock.onclick = () => {
      menu.append(menu.contentBox);
      palette.remove();
      menu.palette = null;
      button.hidden = false;
      menu.open = true;
      menu.firstChild.focus();
    };
    palette.onkeydown = e => {
      if (e.key === "Escape") {
        e.preventDefault();
        e.stopPropagation();
        dock.click();
      }
    };
    closeMenus(menu);
    palette.append(handle, dock, menu.contentBox);
    button.hidden = true;
    root.append(palette);
    menu.palette = palette;
    position(rect.left, rect.top);
    dock.focus();
  };
  menu.firstChild.onclick = e => {
    if (menu.palette) {
      e.preventDefault();
      menu.palette.querySelector("button").focus();
    }
  };
}

function create(kind, id) {
  const tags = {button: "button", text: "input", checkbox: "label", label: "span",
    frame: "section", popup: "nav", menubar: "nav", menu: "details", menuitem: "button", menucheck: "label",
    dialog: "dialog", area: "textarea", choice: "select", list: "select", scrollbar: "input"};
  const node = document.createElement(tags[kind] || "div");
  node.id = "awt-" + id;
  function action(e) {
    // ActionEvent uses the original SHIFT, CTRL, META and ALT masks.
    const mods = (e.shiftKey ? 1 : 0) | (e.ctrlKey ? 2 : 0)
      | (e.metaKey ? 4 : 0) | (e.altKey ? 8 : 0);
    send(id, 1, mods ? String.fromCharCode(mods) : "");
  }
  if (kind === "button") node.onclick = action;
  if (kind === "menuitem") node.onclick = () => {
    closeMenus(node);
    send(id, 1);
  };
  if (kind === "menu") {
    node.contentBox = document.createElement("div");
    node.append(document.createElement("summary"), node.contentBox);
    node.onkeydown = e => {
      if (e.key === "Escape" && node.open) {
        e.stopPropagation();
        node.open = false;
        node.firstChild.focus();
      }
    };
  }
  if (kind === "popup") {
    node.popover = "auto";
    node.className = "popup";
    node.onbeforetoggle = e => {
      if (e.newState === "closed" && node.isConnected) send(id, 9);
    };
  }
  if (kind === "dialog" || kind === "frame") {
    const heading = document.createElement("h2");
    heading.id = node.id + "-title";
    const close = document.createElement("button");
    close.textContent = "×";
    close.setAttribute("aria-label", "Close");
    close.onclick = () => send(id, 7);
    node.oncancel = e => {
      e.preventDefault();
      send(id, 7);
    };
    const header = document.createElement("header");
    header.append(heading, close);
    // Window decorations still respond to clicks on a non-focusable window.
    header.addEventListener("mousedown", e => {
      if (node.focusBlocked) e.preventDefault();
    });
    node.setAttribute("aria-labelledby", heading.id);
    node.contentBox = document.createElement("div");
    if (kind === "frame") {
      node.minimize = document.createElement("button");
      node.maximize = document.createElement("button");
      node.minimize.hidden = node.maximize.hidden = true;
      header.insertBefore(node.minimize, close);
      header.insertBefore(node.maximize, close);
      node.minimize.onclick = () => send(id, 8, node.frameState & 1 ? "restore" : "minimize");
      node.maximize.onclick = () => send(id, 8, node.frameState & 6 ? "restore" : "maximize");
      node.menuBox = document.createElement("div");
      node.append(header, node.menuBox, node.contentBox);
      node.onpointerdown = e => {
        if (!node.focusBlocked && !(node.frameState & 1) && !node.classList.contains("active")) {
          node.classList.add("active");
          const title = header.contains(e.target) && !e.target.closest("button");
          send(id, 8, title ? "title" : "");
        }
      };
      node.addEventListener("focusin", node.onpointerdown);
    } else node.append(header, node.contentBox);
  }
  if (kind === "text" || kind === "area") {
    node.maxLength = 8192;
    node.onchange = () => reportText(node, id, 2);
    node.addEventListener("compositionstart", () => { node.composing = true; });
    node.addEventListener("compositionupdate", e => {
      if (node.ime && e.data != null && e.data.length <= 8192) send(id, 17, e.data);
    });
    node.addEventListener("compositionend", e => {
      node.composing = false;
      if (node.editState) reportText(node, id, 2);
      if (node.ime && e.data != null && e.data.length <= 8192) send(id, 18, e.data);
    });
    const edit = e => {
      if (node.editState && !e.isComposing) reportText(node, id, 2);
    };
    for (const type of ["input", "select", "selectionchange", "keyup", "pointerup"])
      node.addEventListener(type, edit);
    node.onkeydown = e => {
      if (kind === "text" && !e.isComposing && e.key === "Enter")
        reportText(node, id, node.inputMask & ENTER_ACTION ? 2 : 1);
    };
  }
  if (kind === "checkbox" || kind === "menucheck") {
    const input = document.createElement("input");
    input.type = "checkbox";
    input.onchange = () => {
      if (kind === "menucheck") closeMenus(node);
      send(id, 3, String(input.checked));
    };
    node.append(input, document.createTextNode(""));
  }
  if (kind === "choice" || kind === "list") {
    node.onchange = () => {
      for (const opt of node.options) {
        if (opt.selected !== opt.defaultSelected && (node.multiple || opt.selected)) {
          send(id, 4, String((opt.index + 1) * (opt.selected ? 1 : -1)));
        }
        opt.defaultSelected = opt.selected;
      }
    };
    if (kind === "list") {
      node.ondblclick = action;
      node.onkeydown = e => {
        if (e.key === "Enter" && !e.isComposing && !(node.inputMask & ENTER_ACTION)) action(e);
      };
    }
  }
  if (kind === "canvas") node.setAttribute("role", "img");
  if (kind === "scrollpane") {
    node.tabIndex = 0;
    node.setAttribute("role", "region");
    node.onkeydown = e => {
      if (e.target !== node || e.altKey || e.ctrlKey || e.metaKey) return;
      const [x, pageX, y, pageY] = node.increments;
      const delta = {ArrowLeft: [-x, 0], ArrowRight: [x, 0],
        ArrowUp: [0, -y], ArrowDown: [0, y],
        PageUp: e.shiftKey ? [-pageX, 0] : [0, -pageY],
        PageDown: e.shiftKey ? [pageX, 0] : [0, pageY]}[e.key];
      if (!delta) return;
      e.preventDefault();
      node.scrollBy(...delta);
    };
    node.addEventListener("wheel", e => {
      if (!node.allowWheel && !e.ctrlKey) e.preventDefault();
    }, {passive: false});
    node.onscroll = () => {
      const pos = Math.round(node.scrollLeft) + "," + Math.round(node.scrollTop);
      if (pos !== node.lastPosition) {
        node.lastPosition = pos;
        send(id, 10, pos);
      }
    };
  }
  if (kind === "scrollbar") {
    node.type = "range";
    node.onchange = () => send(id, 5, node.value);
    node.onkeydown = e => {
      if (e.altKey || e.ctrlKey || e.metaKey) return;
      const vertical = node.style.writingMode === "vertical-rl";
      const unit = node.unit, block = node.block;
      const delta = {ArrowLeft: -unit, ArrowRight: unit,
        ArrowUp: vertical ? -unit : unit, ArrowDown: vertical ? unit : -unit,
        PageUp: vertical ? -block : block, PageDown: vertical ? block : -block}[e.key];
      if (!delta) return;
      e.preventDefault();
      const previous = node.value;
      node.valueAsNumber += delta;
      if (node.value !== previous) node.onchange();
    };
  }
  nodes.set(id, node);
  return node;
}

// Listener bits are shared with Component.inputMask. Keep native keyboard
// activation and text editing, and make interactive drawing surfaces tabbable.
const specialKeys = {Enter: 10, Backspace: 8, Tab: 9, Delete: 127, Escape: 27};
const shortcutNames = {
  8: "Backspace", 9: "Tab", 10: "Enter", 27: "Escape", 32: "Space",
  33: "PageUp", 34: "PageDown", 35: "End", 36: "Home", 37: "ArrowLeft",
  38: "ArrowUp", 39: "ArrowRight", 40: "ArrowDown", 44: ",", 45: "-",
  46: ".", 47: "/", 59: ";", 61: "=", 91: "[", 92: "\\", 93: "]",
  127: "Delete", 155: "Insert", 192: "`", 222: "'"
};
function shortcutName(code) {
  if ((code >= 48 && code <= 57) || (code >= 65 && code <= 90)) return String.fromCharCode(code);
  if (code >= 112 && code <= 123) return "F" + (code - 111);
  if (code >= 61440 && code <= 61451) return "F" + (code - 61427);
  return shortcutNames[code];
}

function awtCode(e) {
  if (/^F(1[3-9]|2[0-4])$/.test(e.key)) return 61427 + Number(e.key.slice(1));
  const punctuation = {Insert: 155, Comma: 44, Minus: 45, Period: 46, Slash: 47,
    Semicolon: 59, Equal: 61, BracketLeft: 91, Backslash: 92, BracketRight: 93};
  return specialKeys[e.key] ?? punctuation[e.code] ?? e.keyCode;
}

function bindInput(node, id, mask) {
  if (node.closest("section,dialog")?.focusBlocked) mask = (mask | 32) & ~(64 | 128);
  node.traversal = node.nextTraversal;
  if ((node.inputMask || 0) === mask) return;
  node.inputMask = mask;
  const control = node.tagName === "LABEL" ? node.firstChild : node;
  // Let the old blur listener notify the server before removing it.
  if ((mask & 32) && document.activeElement === control) control.blur();
  node.events?.abort();
  control.awtFocusId = +id;
  control.awtMouseTarget = !!(mask & 1);
  if (mask & 32) {
    control.tabIndex = -1;
  } else if ((control.tagName === "DIV" || control.tagName === "SPAN") && (mask & 76)) control.tabIndex = 0;
  else control.removeAttribute("tabindex");
  if (!mask) return;
  node.events = new AbortController();
  function on(type, callback) {
    control.addEventListener(type, e => {
      if (e.target === control) callback(e);
    }, {signal: node.events.signal});
  }
  function modifiers(e) {
    return (e.shiftKey ? 64 : 0) | (e.ctrlKey ? 128 : 0) | (e.metaKey ? 256 : 0)
      | (e.altKey ? 512 : 0) | (e.getModifierState?.("AltGraph") ? 8192 : 0)
      | (e.buttons & 1 ? 1024 : 0)
      | (e.buttons & 4 ? 2048 : 0) | (e.buttons & 2 ? 4096 : 0);
  }
  const emit = (...fields) => send(id, 6, String.fromCharCode(...fields));
  const position = v => Math.max(0, Math.min(32767, Math.round(v) + 16384));
  function mouse(e, code) {
    const button = [500,501,502].includes(code) ? e.button + 1 : 0;
    if (button > 3) return;
    // The target is always the control. Its local coordinates retain the
    // correct pixel when the browser rounds clientX/Y on fractional layouts.
    emit(code, modifiers(e), position(e.offsetX), position(e.offsetY),
      e.detail, button, ...(mask & 2048 ? [position(e.clientX), position(e.clientY)] : []));
  }
  if (mask & 16) {
    on("contextmenu", e => {
      e.preventDefault();
      // Right clicks already generate a mouseReleased event. Keyboard
      // invocation has no matching release, so dispatch one at the origin.
      if (e.button !== 2) emit(502, modifiers(e), position(0), position(0), 1, 3);
    });
  }
  // Browsers can send a click after a drag ending on the same control.
  // Track each button separately and flush pending motion before release.
  let dragged = 0, pendingMove;
  function flushMove() {
    const e = pendingMove;
    pendingMove = null;
    if (e && !node.events.signal.aborted && node.isConnected) mouse(e, e.buttons ? 506 : 503);
  }
  if (mask & 1) {
    const buttonBit = e => [1, 4, 2][e.button] || 0;
    const click = e => {
      if (!e.detail || !(dragged & buttonBit(e))) mouse(e, 500);
      dragged &= ~buttonBit(e);
    };
    on("click", click);
    on("auxclick", click);
    on("mousedown", e => {
      flushMove();
      dragged &= ~buttonBit(e);
      mouse(e, 501);
    });
    on("mouseup", e => {
      flushMove();
      mouse(e, 502);
    });
    on("mousemove", e => { dragged |= e.buttons; });
    // AWT counts a crossing between a listening container and its
    // listening child as a departure and a new arrival. Ignore transitions
    // between layout elements within the same Java component.
    function target(element) {
      while (element && !element.awtMouseTarget) element = element.parentElement;
      return element;
    }
    function crossing(e) {
      if (target(e.target) !== control || target(e.relatedTarget) === control) return;
      const bounds = control.getBoundingClientRect();
      emit(e.type === "mouseover" ? 504 : 505, modifiers(e),
        position(e.clientX - bounds.left), position(e.clientY - bounds.top), 0, 0,
        ...(mask & 2048 ? [position(e.clientX), position(e.clientY)] : []));
    }
    for (const type of ["mouseover", "mouseout"])
      control.addEventListener(type, crossing, {signal: node.events.signal});
  }
  if (mask & 2) {
    // A non-focusable control is blurred on press, but it still owns
    // mouse drags until release, including moves outside its bounds.
    if (mask & 32) on("pointerdown", e => {
      if (e.pointerType === "mouse" && e.isTrusted) control.setPointerCapture(e.pointerId);
    });
    const signal = node.events.signal;
    on("mousemove", e => {
      if (!pendingMove) requestAnimationFrame(() => {
        if (!signal.aborted) flushMove();
      });
      pendingMove = e;
    });
  }
  if (mask & 32) {
    // Blurring in the middle of a mouse press cancels native text
    // selection. Allow the selection gesture to finish, without sending
    // a focus event to Java or allowing edits to a non-focusable field.
    let selecting = false;
    if (control.matches("textarea, input[type=text], input[type=password], input:not([type])")) {
      on("pointerdown", e => {
        if (!e.isPrimary || e.button !== 0) return;
        selecting = true;
        const previous = document.activeElement;
        const finish = () => {
          selecting = false;
          document.removeEventListener("pointerup", finish, true);
          document.removeEventListener("pointercancel", finish, true);
          if (document.activeElement === control) {
            reportText(node, id, 2);
            control.blur();
            previous?.focus({preventScroll: true});
          }
        };
        const options = {capture: true, signal: node.events.signal};
        document.addEventListener("pointerup", finish, options);
        document.addEventListener("pointercancel", finish, options);
      });
      on("beforeinput", e => e.preventDefault());
    }
    on("focus", () => { if (!selecting) control.blur(); });
  } else if (mask & 76) {
    // Encode the opposite component as two bytes to avoid unpaired UTF-16 surrogates.
    function focus(e, code) {
      const other = e.relatedTarget?.awtFocusId || 0;
      emit(code, other & 255, other >> 8);
    }
    on("focus", e => focus(e, 1004));
    on("blur", e => focus(e, 1005));
  }
  // Capture traversal before text submission, button activation and KeyListener callbacks.
  if (mask & (128 | 256)) {
    function traverse(e) {
      if (e.target !== control || e.isComposing) return;
      const released = e.type === "keyup";
      const tab = e.key === "Tab" && !e.ctrlKey && !e.altKey && !e.metaKey;
      if (!node.traversal) {
        if (!tab) return;
        e.preventDefault();
        if (mask & 128) {
          e.stopImmediatePropagation();
          if (!released) emit(9, e.shiftKey ? 1 : 0);
        }
        return;
      }
      const code = awtCode(e);
      const mods = modifiers(e) | (e.getModifierState("AltGraph") ? 8192 : 0);
      let matched = false;
      for (const [binding, flags, up, direction] of node.traversal) {
        if (binding !== code || flags !== mods) continue;
        matched = true;
        // Global dispatchers must see the original event before traversal.
        if (mask & 4096) {
          key(e, released ? 402 : 401);
          break;
        }
        if (Boolean(up) === released) {
          emit(9, direction);
          break;
        }
      }
      // Removing Tab from the set must also suppress native Tab navigation.
      if (tab || matched) e.preventDefault();
      if (matched) e.stopImmediatePropagation();
    }
    for (const type of ["keydown", "keyup"])
      control.addEventListener(type, traverse, {capture: true, signal: node.events.signal});
  }
  if (mask & 512) {
    const signal = node.events.signal;
    // Accumulate native deltas before converting pixels to wheel turns.
    // Keep the remainder across animation frames, separately for each mode.
    const remainder = [0, 0, 0];
    let pending = null;
    function flush() {
      const batch = pending;
      pending = null;
      if (!batch || signal.aborted || !node.isConnected || !batch.delta) return;
      const {mode, mods, x, y} = batch;
      const scale = mode === 0 ? 100 : 1;
      const total = remainder[mode] + batch.delta;
      const whole = Math.trunc(total / scale);
      remainder[mode] = total - whole * scale;
      const steps = Math.max(-16383, Math.min(16383, whole));
      const block = mode === 2 ? 1 : 0;
      const fields = [507, mods, x, y, block, block ? 1 : 3, 16384 + steps];
      if (mask & 1024) {
        const correction = Math.round((batch.delta / scale - whole) * 10000);
        fields.push(16384 + correction);
      } else if (!steps) return;
      if (mask & 2048) fields.push(batch.screenX, batch.screenY);
      emit(...fields);
    }
    on("wheel", e => {
      const mode = e.deltaMode;
      const delta = Math.abs(e.deltaY) >= Math.abs(e.deltaX) ? e.deltaY : e.deltaX;
      if (!delta || mode > 2) return;
      const mods = modifiers(e);
      if (pending && (pending.mode !== mode || pending.mods !== mods)) flush();
      if (!pending) {
        pending = {mode, mods, delta: 0};
        requestAnimationFrame(flush);
      }
      pending.x = position(e.offsetX);
      pending.y = position(e.offsetY);
      pending.screenX = position(e.clientX);
      pending.screenY = position(e.clientY);
      pending.delta += delta;
    });
  }
  function key(e, code) {
    if (e.isComposing) return;
    const char = e.key.length === 1 ? e.key.charCodeAt(0) : (specialKeys[e.key] ?? 65535);
    const fields = [code, modifiers(e), awtCode(e), char];
    if (mask & 2048) fields.push(e.location + 1);
    if (mask & ENTER_ACTION && code === 401 && e.key === "Enter") fields.push(1);
    emit(...fields);
    if ((mask & 4) && code === 401 && char !== 65535) emit(400, modifiers(e), 0, char);
  }
  if (mask & 4) {
    on("keydown", e => key(e, 401));
    on("keyup", e => key(e, 402));
  } else if (mask & ENTER_ACTION) {
    on("keydown", e => {
      if (e.key === "Enter") key(e, 401);
    });
  }
}

const cursorNames = ["default", "crosshair", "text", "wait", "sw-resize", "se-resize",
  "nw-resize", "ne-resize", "n-resize", "s-resize", "w-resize", "e-resize", "pointer", "move"];

const MAX_CANVAS = 4096;
const VALID_LAYOUTS = new Set(["flow", "border", "grid", "card", "gridbag", "fixed", ""]);

function boundedInt(v, min, max) {
  const n = Number(v);
  if (!Number.isInteger(n) || n < min || n > max) return null;
  return n;
}

function cssColor(value) {
  if (!value) return "";
  const n = Number(value);
  if (!Number.isFinite(n)) return "";
  return "rgba(" + [(n >> 16) & 255, (n >> 8) & 255, n & 255, (n >>> 24) / 255].join(",") + ")";
}

function fontSpec(encoded, size, name) {
  if (!Number.isFinite(size) || !(size > 0)) return null;
  const [style, tracking, features] = String(encoded).split(",").map(Number);
  const clamped = Math.min(MAX_CANVAS, size);
  const logical = new Map([
    ["dialog", "system-ui"], ["dialoginput", "monospace"], ["serif", "serif"],
    ["sansserif", "sans-serif"], ["monospaced", "monospace"]
  ]);
  const clean = typeof name === "string" ? name : "";
  const family = logical.get(clean.toLowerCase()) || CSS.escape(clean) || "system-ui";
  return {
    italic: (style & 2) ? "italic" : "normal",
    bold: (style & 1) ? "bold" : "normal",
    // Match archive_runtime::font_features.
    features,
    kerning: features & 64 ? "normal" : "none",
    ligatures: features & 128 ? "common-ligatures" : "no-common-ligatures",
    spacing: tracking >= -1 && tracking <= 10 ? tracking * clamped : 0,
    size: clamped + "px",
    family
  };
}

function cssFont(spec) {
  if (!spec) return "";
  return (spec.italic === "italic" ? "italic " : "") + (spec.bold === "bold" ? "bold " : "") + spec.size + " " + spec.family;
}

// Keep the native control and its text node. Only the inline glyph box
// receives the font matrix, so borders, focus rings and input stay put.
function transformCaption(node, matrix, font) {
  if (node.captionBox) {
    node.captionBox.replaceWith(node.captionBox.firstChild.firstChild);
    node.captionBox = null;
  }
  if (matrix.length !== 6 || !node.matches("span,button,label")) return;
  const text = node.lastChild;
  if (text?.nodeType !== Node.TEXT_NODE || !text.data) return;
  const values = matrix.map(Number);
  if (!values.every(n => Number.isFinite(n) && Math.abs(n) <= MAX_CANVAS)) return;
  const [a,b,c,d,tx,ty] = values;
  const ctx = measurementContext(font);
  const width = textWidth(ctx, font, text.data);
  const line = ctx.measureText("Mg");
  const height = (line.fontBoundingBoxAscent ?? line.actualBoundingBoxAscent) +
    (line.fontBoundingBoxDescent ?? line.actualBoundingBoxDescent);
  const box = document.createElement("span");
  const ink = document.createElement("span");
  // Transforms do not affect intrinsic HTML sizes. Reserve the projected
  // rectangle, keeping translation independent of the text advance.
  const w = Math.abs(a) * width + Math.abs(c) * height;
  const h = Math.abs(b) * width + Math.abs(d) * height;
  if (w > 1e7 || h > 1e7) return;
  Object.assign(box.style, {
    display: "inline-block", verticalAlign: "middle", pointerEvents: "none",
    width: w + "px", height: h + "px"
  });
  Object.assign(ink.style, {
    position: "absolute", whiteSpace: "pre", lineHeight: height + "px",
    left: -Math.min(0, a * width) - Math.min(0, c * height) + "px",
    top: -Math.min(0, b * width) - Math.min(0, d * height) + "px",
    transformOrigin: "0 0", transform: `matrix(${a},${b},${c},${d},${tx},${ty})`
  });
  text.replaceWith(box);
  box.append(ink);
  ink.append(text);
  node.captionBox = box;
}

function appearance(node, foreground, background, cursor, style, size, name, matrix = [], paints = []) {
  node.style.color = cssColor(foreground);
  node.style.backgroundColor = cssColor(background);
  node.style.cursor = cursorNames[cursor] || "";
  const spec = fontSpec(style, size, name);
  if (spec) {
    node.style.fontStyle = spec.italic;
    node.style.fontWeight = spec.bold;
    node.style.fontSize = spec.size;
    node.style.fontFamily = spec.family;
  } else {
    node.style.fontStyle = node.style.fontWeight = node.style.fontSize = node.style.fontFamily = "";
  }
  if (node.tagName === "LABEL") node.firstChild.style.cursor = node.style.cursor;
  applyShaping(node, spec);
  // Restore the original text node before unwrapping the transformed box.
  if (node.decoration) {
    node.decoration.outer.replaceWith(node.decoration.text);
    node.decoration = null;
  }
  transformCaption(node, matrix, spec);
  decorateCaption(node, spec, node.captionPaints?.[0] || captionPaint(paints[0]),
    node.captionPaints?.[1] || captionPaint(paints[1]));
  node.captionPaints = null;
}

function captionPaint(value) {
  if (!value) return null;
  if (!value.startsWith("g,")) return {color: cssColor(value)};
  const fields = value.split(",");
  if (fields.length !== 8) return null;
  const color = cssColor(fields[5]);
  const end = cssColor(fields[6]);
  const [x, y, x2, y2] = fields.slice(1, 5).map(Number);
  const length = Math.hypot(x2 - x, y2 - y);
  if (!(length > 0) || !Number.isFinite(length) || !color || !end) return {color};
  const dx = (x2 - x) / length, dy = (y2 - y) / length;
  const cyclic = fields[7] === "1";
  return {color, gradient(spec, text) {
    // CSS starts at the projection of the backmost corner of the box.
    // Java uses the projection of the first endpoint, even outside the box.
    let start = x * dx + y * dy;
    if (dx < 0 || dy < 0) {
      const ctx = measurementContext(spec);
      if (dx < 0) start -= dx * textWidth(ctx, spec, text);
      if (dy < 0) {
        const metrics = ctx.measureText("Mg");
        start -= dy * ((metrics.fontBoundingBoxAscent ?? metrics.actualBoundingBoxAscent) +
                       (metrics.fontBoundingBoxDescent ?? metrics.actualBoundingBoxDescent));
      }
    }
    const angle = Math.atan2(dx, -dy);
    const stops = color + " " + start + "px, " + end + " " + (start + length) + "px";
    // GradientPaint reflects at both endpoints, doubling the repeat period.
    const reflected = cyclic ? ", " + color + " " + (start + 2 * length) + "px" : "";
    return (cyclic ? "repeating-" : "") + "linear-gradient(" + angle + "rad, " + stops + reflected + ")";
  }};
}

function paintSpan(span, paint, spec, text, className) {
  span.className = className;
  if (paint.tile) {
    const {x, y, width, height, png} = paint.tile;
    span.style.setProperty("--caption-paint", 'url("data:image/png;base64,' + png + '")');
    span.style.backgroundPosition = x + "px " + y + "px";
    span.style.backgroundSize = width + "px " + height + "px";
    span.style.imageRendering = "pixelated";
  } else {
    span.style.setProperty("--caption-paint", paint.gradient(spec, text));
  }
}

function decorateCaption(node, spec, ink, fill) {
  const flags = spec?.features;
  if (!ink && !fill && !(flags & 0x7f00)) {
    if (node.matches("input,textarea,select") && node.style.textDecorationLine) {
      node.style.textDecoration = node.style.textUnderlineOffset = node.style.textDecorationSkipInk = "";
    }
    return;
  }
  const strike = flags & 256;
  const underline = (flags >> 9) & 7;
  const inputLine = (flags >> 12) & 7;
  if (node.matches("input,textarea,select")) {
    // Native editors cannot contain inline decoration spans.
    if (ink?.color) node.style.color = ink.color;
    if (fill?.color) node.style.backgroundColor = fill.color;
    setDecoration(node, strike, inputLine || underline);
    return;
  }
  if (!node.matches("span,button,label")) return;
  const text = (node.captionBox?.firstChild || node).lastChild;
  if (text?.nodeType !== Node.TEXT_NODE || !text.data) return;
  // Restrict font paints to the text run. Keep the control's own background,
  // focus outline and checkbox indicator independent of the caption.
  function wrap() {
    const span = document.createElement("span");
    span.style.pointerEvents = "none";
    text.replaceWith(span);
    span.append(text);
    node.decoration ??= {outer: span, text};
    return span;
  }
  if (ink || fill) {
    const span = wrap();
    if (ink?.color) span.style.color = ink.color;
    if (fill?.gradient || fill?.tile) {
      paintSpan(span, fill, spec, text.data, "caption-fill");
    } else if (fill) span.style.backgroundColor = fill.color;
  }
  // CSS assigns a single style to all lines on an element. Nest inline
  // spans so a dashed underline does not also dash the strikeout.
  for (const line of [strike ? -1 : 0, underline, inputLine]) {
    if (!line) continue;
    const span = wrap();
    setDecoration(span, line === -1, line > 0 ? line : 0);
    if (line >= 4 && line <= 6) {
      const metrics = measurementContext(spec).measureText("Mg");
      if (Number.isFinite(metrics.fontBoundingBoxAscent)) {
        span.dataset.underline = ["dotted", "gray", "dashed"][line - 4];
        span.style.setProperty("--baseline", Math.round(metrics.fontBoundingBoxAscent) + "px");
      }
    }
  }
  if (ink?.gradient || ink?.tile) paintSpan(wrap(), ink, spec, text.data, "caption-ink");
}

function setDecoration(el, strike, line) {
  const style = el.style;
  style.textDecorationLine = [strike && "line-through", line && "underline"].filter(Boolean).join(" ");
  style.textDecorationStyle = line === 6 ? "dashed" : line === 4 || line === 5 ? "dotted" : "solid";
  style.textDecorationThickness = line > 1 ? (line === 3 ? "2px" : "1px") : "from-font";
  style.textUnderlineOffset = line > 1 ? "2px" : "auto";
  style.textDecorationSkipInk = "none";
}

function applyShaping(node, spec) {
  node.style.letterSpacing = spec?.spacing ? spec.spacing + "px" : spec ? "normal" : "";
  node.style.fontKerning = spec?.kerning || "";
  node.style.fontVariantLigatures = spec?.ligatures || "";
  // Letter spacing disables optional ligatures by default. A Java font
  // with LIGATURES_ON applies tracking once per shaped glyph.
  node.style.fontFeatureSettings = spec?.spacing && (spec.features & 128) ? '"liga" 1' : "";
}

// Canvas has no independent switch for common ligatures. Measure runs with
// the same CSS as the visible controls. Keep single-character width tables
// on the canvas so they do not force 256 synchronous layouts.
let widthProbe;
function textWidth(ctx, spec, text) {
  if (!spec || text.length < 2) return ctx.measureText(text).width;
  if (!widthProbe) {
    widthProbe = document.createElement("span");
    widthProbe.setAttribute("aria-hidden", "true");
    Object.assign(widthProbe.style, {
      position: "fixed", visibility: "hidden", whiteSpace: "pre",
      width: "max-content", left: "0", top: "0", pointerEvents: "none"
    });
    document.body.append(widthProbe);
  }
  widthProbe.style.font = cssFont(spec);
  applyShaping(widthProbe, spec);
  widthProbe.textContent = text.replace(/[\t\n\r\f]/g, " ");
  const width = widthProbe.getBoundingClientRect().width;
  widthProbe.textContent = "";
  return width;
}

let measuring;
function measurementContext(font) {
  if (!measuring) measuring = document.createElement("canvas").getContext("2d");
  measuring.font = cssFont(font) || "1px system-ui";
  measuring.fontKerning = font?.kerning || "auto";
  measuring.letterSpacing = (font?.spacing || 0) + "px";
  return measuring;
}

function measureFont(data) {
  const [, mode, style, size, name, ...text] = data.split("\t");
  const spec = fontSpec(style, +size, name);
  const ctx = measurementContext(spec);
  const unit = mode.endsWith("64") ? 64 : 1;
  const pixels = n => +size > 0 ? Math.min(2147483647, Math.max(0, Math.round(n * unit))) : 0;
  let result;
  if (mode === "widths" || mode === "widths64") {
    result = Array.from({length: 256}, (_, i) => pixels(ctx.measureText(String.fromCharCode(i)).width));
  } else {
    const width = textWidth(ctx, spec, text.join("\t"));
    const sample = ctx.measureText("Mg");
    result = [pixels(width), pixels(sample.fontBoundingBoxAscent ?? sample.actualBoundingBoxAscent),
      pixels(sample.fontBoundingBoxDescent ?? sample.actualBoundingBoxDescent)];
  }
  // This is a reply to a blocked guest call, not a new user action.
  socket.send(JSON.stringify([0, 13, result]));
}

function update(message) {
  const [kind,id,parent,x,y,w,h,positioned,visible,enabled,checked,layout,region,columns,name,description,...rest] = message.split("\t");
  if (!kind || !id || description === undefined) return;
  const value = rest.join("\t");
  const node = nodes.get(id) || create(kind, id);
  const owner = nodes.get(parent) || root;
  let container = owner.contentBox || owner;
  if (kind === "menubar") container = owner.menuBox || container;
  if (kind === "popup") {
    container = owner.closest("dialog") || root;
    node.invoker = owner;
    node.anchorX = Number.isFinite(+x) ? +x : 0;
    node.anchorY = Number.isFinite(+y) ? +y : 0;
  }
  node.awtParent = parent !== "0" && !kind.startsWith("menu") && kind !== "popup" ? +parent : 0;
  // Component and appearance arrive in separate WebSocket messages. Keep
  // the previous font until its replacement or the end of this render pass.
  node.clearAppearance = node.hasAppearance;
  node.removeAttribute("dir");
  node.oncontextmenu = null;
  node.nextMask = 0;
  node.nextSource = node.nextTarget = 0;
  node.nextIme = false;
  node.nextTraversal = null;
  node.painted = false;
  seen.add(id);
  const last = previous.get(container);
  // A control's paint layer follows it in the same stacking context.
  // Skip it when reconciling children so focused editors stay in place.
  let next = last ? last.nextElementSibling : container.querySelector(":scope > [id]");
  if (next && next === last?.overlay) next = next.nextElementSibling;
  if (next !== node) container.insertBefore(node, next);
  previous.set(container, node);
  // AWT lists the frontmost child first. Keep that DOM order for keyboard
  // navigation while reversing the paint order of overlapping siblings.
  if (node.awtParent) {
    node.style.zIndex = container.className === "fixed"
      ? String(last ? Number(last.style.zIndex) - 1 : 2147483647) : "";
  }
  const control = kind === "checkbox" || kind === "menucheck" ? node.firstChild : node;
  node.hidden = visible !== "true";
  control.disabled = enabled !== "true" || owner.inert;
  node.inert = control.disabled;
  // Give the applet a named landmark without changing native keyboard behavior.
  if (kind === "applet") {
    appletId = id;
    node.dataset.applet = "";
    node.setAttribute("role", name ? "region" : "group");
    // init() can set an explicit size after the handshake. Fit the first
    // rendered applet to the viewport even when the browser never resized.
    const renderedSize = +w + "x" + +h;
    if (!ready) lastViewport = renderedSize;
    if (renderedSize === lastViewport) resizePending = false;
  }
  const accessible = kind === "menu" ? node.firstChild : control;
  if (name || (kind === "popup" && value)) accessible.setAttribute("aria-label", name || value);
  else accessible.removeAttribute("aria-label");
  if (description) accessible.setAttribute("aria-description", description);
  else accessible.removeAttribute("aria-description");
  if (!node.dragging && !(node.boundsSent > received)) {
    node.style.width = kind !== "applet" && +w > 0 ? w + "px" : "";
    node.style.height = kind !== "applet" && +h > 0 ? h + "px" : "";
    node.style.position = "";
    if (kind === "frame" || kind === "dialog") {
      const placed = kind === "frame" || positioned === "true";
      node.style.margin = placed ? "0" : "";
      node.style.left = placed ? x + "px" : "";
      node.style.top = placed ? y + "px" : "";
    }
  }
  node.style.gridArea = "";
  if (node.gridBagChild) {
    node.style.margin = node.style.justifySelf = node.style.alignSelf = "";
    node.gridBagChild = false;
  }
  if (container.onscroll) {
    // The Java child location already contains the negative scroll offset.
    // Native scrolling applies that displacement to the content exactly once.
    node.style.position = node.style.left = node.style.top = "";
    node.style.minWidth = node.style.minHeight = "100%";
    node.scrollChild = true;
  } else if (node.scrollChild) {
    node.style.minWidth = node.style.minHeight = "";
    node.scrollChild = false;
  }
  if (!container.onscroll && ((positioned === "true" && container !== root) || container.className === "fixed")) {
    node.style.position = "absolute";
    node.style.left = x + "px";
    node.style.top = y + "px";
  }
  if (container.className === "gridbag") {
    node.gridBagChild = true;
    node.style.position = "";
    if (!node.style.width) node.style.width = "max-content";
  }
  if (container.className === "border" && kind !== "popup") {
    if (region === "Unused") node.hidden = true;
    node.style.position = "";
    node.style.gridArea = ["North","West","South","East"].includes(region) ? region.toLowerCase() : "center";
  }
  if (kind === "menuitem" || kind === "menucheck") {
    control.shortcut = +columns;
    const key = shortcutName(Math.abs(control.shortcut));
    if (key) {
      const suffix = (control.shortcut < 0 ? "Shift+" : "") + key;
      control.setAttribute("aria-keyshortcuts", "Control+" + suffix + " Meta+" + suffix);
    } else control.removeAttribute("aria-keyshortcuts");
  }
  if (kind === "frame") {
    node.classList.toggle("active", checked === "true");
    node.querySelector("h2").textContent = name || value || "unjw";
    if (checked === "true") document.title = value || "unjw";
  }
  if (kind === "menu") {
    if (node.firstChild.textContent !== value) node.firstChild.textContent = value;
    node.firstChild.setAttribute("aria-disabled", String(node.inert));
    if (checked === "true") detachable(node, name || value);
  } else if (kind === "menuitem" && value === "-") {
    node.disabled = true;
    node.setAttribute("role", "separator");
    node.textContent = "";
  } else if (kind === "menuitem" || kind === "button" || kind === "label") {
    node.removeAttribute("role");
    if (kind === "label") node.style.textAlign = ["left", "center", "right"][+columns] || "left";
    if (node.textContent !== value) {
      const caption = node.decoration?.text || node.captionBox?.firstChild.firstChild;
      if (caption) caption.data = value;
      else node.textContent = value;
    }
  } else if (kind === "text" || kind === "area") {
    if (!node.composing && !(node.lastEdit > received)) {
      if (node.value !== value) node.value = value;
      node.defaultValue = value;
    }
    if (kind === "text") node.size = +columns || 20;
    else node.cols = +columns || 20;
  } else if (kind === "checkbox" || kind === "menucheck") {
    const grouped = kind === "checkbox" && +columns;
    const type = grouped ? "radio" : "checkbox";
    const group = grouped ? "group-" + columns : "";
    if (control.type !== type) control.type = type;
    if (control.name !== group) control.name = group;
    if (lastToggle <= received) control.checked = checked === "true";
    const caption = node.decoration?.text || node.captionBox?.firstChild.firstChild || node.lastChild;
    caption.data = value;
  } else if (["frame", "applet", "panel", "dialog"].includes(kind)) {
    if (kind === "dialog") {
      node.querySelector("h2").textContent = name || value;
      node.modal = checked === "true";
    }
    const box = node.contentBox || node;
    const safeLayout = VALID_LAYOUTS.has(layout) ? layout : "";
    if (box.className !== safeLayout) {
      box.style.gridTemplateRows = box.style.gridTemplateColumns = box.style.gap = box.style.justifyContent = box.style.padding = "";
      box.className = safeLayout;
    }
  }
  current = node;
}

// Supplemental messages follow their component in the same render pass.
function configure(data) {
  const [type, id, a, b, c, ...rest] = data.split("\t");
  const target = nodes.get(id);
  const node = type === "input" ? target : (target?.contentBox || target);
  switch (type) {
    case "context":
      if (target) target.oncontextmenu = e => {
        if (target.inert || e.defaultPrevented) return;
        e.preventDefault();
        e.stopPropagation();
        const rect = target.getBoundingClientRect();
        const coord = v => Math.max(0, Math.min(65535, Math.round(v)));
        send(id, 19, e.button === 2 ? [coord(e.clientX - rect.left), coord(e.clientY - rect.top)] : [0, 0]);
      };
      break;
    case "drag":
      if (target) {
        target.nextSource = +a & 3;
        target.nextTarget = +b & 3;
      }
      break;
    case "ime":
      if (target) target.nextIme = true;
      break;
    case "icon":
      if (target?.matches("section,dialog")) target.nextIcon = a;
      break;
    case "desktop":
      if (!target || !target.matches("section,dialog")) break;
      if (!target.desktop) installDesktop(target, id);
      target.desktop = true;
      target.style.zIndex = a;
      target.minW = +c;
      target.minH = +rest[0];
      // pack() delegates the preferred size to HTML. Respect explicit minima
      // even when neither width nor height has been assigned by Java.
      target.style.minWidth = target.minW > 0 ? target.minW + "px" : "";
      target.style.minHeight = target.minH > 0 ? target.minH + "px" : "";
      target.relativeTo = rest[1];
      target.undecorated = rest[2] === "1";
      target.classList.toggle("undecorated", target.undecorated);
      target.querySelector(":scope > header").hidden = target.undecorated;
      target.style.opacity = rest[3] === undefined ? "" : String(Number(rest[3]) / 1000000);
      target.focusBlocked = rest[4] === "0";
      target.autoRequestFocus = rest[5] !== "0";
      target.dynamicLayout = rest[6] === "1";
      target.resizable = b === "true";
      updateGrips(target);
      break;
    case "frameState": {
      if (!target?.minimize) break;
      const prior = target.frameState;
      const state = target.frameState = +a;
      updateGrips(target);
      const minimized = Boolean(state & 1);
      const maximized = Boolean(state & 6);
      target.classList.toggle("minimized", minimized);
      target.classList.toggle("maximized", maximized && !minimized);
      target.contentBox.hidden = target.menuBox.hidden = minimized;
      if (minimized) {
        target.style.minWidth = target.style.minHeight = "";
        target.style.width = "min(18rem, 100%)";
        target.style.height = "auto";
      } else {
        // Frame.setMaximizedBounds lets each axis keep individual system defaults.
        const bound = (value, fallback) =>
          value === undefined || +value === 2147483647 ? fallback : +value + "px";
        if (state & 2) {
          target.style.left = bound(c, "0");
          target.style.width = bound(rest[1], "100%");
        }
        if (state & 4) {
          target.style.top = bound(rest[0], "0");
          target.style.height = bound(rest[2], "100%");
        }
      }
      target.minimize.hidden = false;
      target.minimize.setAttribute("aria-label", minimized ? "Restore" : "Minimize");
      target.minimize.textContent = minimized ? "❐" : "−";
      target.maximize.hidden = minimized || (!maximized && b !== "true");
      target.maximize.setAttribute("aria-label", maximized ? "Restore" : "Maximize");
      target.maximize.textContent = maximized ? "❐" : "□";
      if (prior !== state && maximized && !minimized) target.scrollIntoView({block: "nearest"});
      break;
    }
    case "gradient": {
      if (!target || (a !== "0" && a !== "1") || !c || !/^[A-Za-z0-9+/]+=*$/.test(c)) break;
      target.captionPaints ??= [];
      target.captionPaints[+a] = {
        color: cssColor(b),
        gradient: () => 'url("data:image/svg+xml;base64,' + c + '")'
      };
      break;
    }
    case "tile": {
      if (!target || (a !== "0" && a !== "1") || rest.length !== 3) break;
      const [x, y, width, height] = [b, c, rest[0], rest[1]].map(Number);
      const png = rest[2];
      if (![x, y, width, height].every(Number.isFinite) || width <= 0 || height <= 0 ||
          !/^[A-Za-z0-9+/]+=*$/.test(png)) break;
      target.captionPaints ??= [];
      target.captionPaints[+a] = {tile: {x, y, width, height, png}};
      break;
    }
    case "appearance": {
      if (!target) break;
      const paint = rest.indexOf("paint", 3);
      const matrix = rest.slice(3, paint < 0 ? undefined : paint);
      appearance(target, a, b, +c, rest[0], +rest[1], rest[2], matrix,
        paint < 0 ? [] : rest.slice(paint + 1));
      target.hasAppearance = true;
      target.clearAppearance = false;
      break;
    }
    case "refresh":
      // Layout callbacks can update the display before the next input.
      // The matching ready restores the current sequence number.
      received--;
      break;
    case "bounds":
      boundsSequence = +id;
      screenBounds = a === "screen";
      break;
    case "direction":
      if (target && (a === "ltr" || a === "rtl")) target.dir = a;
      break;
    case "focus":
      if (target) requestedFocus = {target, restore: a === "restore"};
      break;
    case "input":
      if (target) {
        target.nextMask = +a;
        if (b !== undefined)
          target.nextTraversal = b ? b.split(" ").map(binding => binding.split(",").map(Number)) : [];
      }
      break;
    case "surface":
      if (target) target.painted = true;
      break;
    case "patch": {
      if (!target) break;
      const pw = boundedInt(a, 1, MAX_CANVAS), ph = boundedInt(b, 1, MAX_CANVAS);
      const px = pw === null ? null : boundedInt(c, 0, pw - 1);
      const py = ph === null ? null : boundedInt(rest[0], 0, ph - 1);
      if (pw !== null && ph !== null && px !== null && py !== null) {
        target.pendingPatch = { w: pw, h: ph, x: px, y: py };
      }
      break;
    }
    case "edit":
      if (!node) break;
      node.readOnly = a !== "true";
      if (!node.composing && !(node.lastEdit > received)) {
        const [start, end, caret] = rest.map(Number);
        const reverse = start !== end && caret === start;
        if (node.selectionStart !== start || node.selectionEnd !== end ||
            (start !== end && (node.selectionDirection === "backward") !== reverse)) {
          node.setSelectionRange(start, end, reverse ? "backward" : "forward");
          if (node.tagName === "TEXTAREA") node.pendingCaret = caret;
        }
        node.editState = textState(node);
      }
      if (node.tagName === "TEXTAREA") {
        node.rows = +b || 2;
        node.wrap = +c === 0 || +c === 2 ? "off" : "soft";
        node.style.overflowY = +c >= 2 ? "hidden" : "auto";
        node.style.overflowX = +c === 1 || +c === 3 ? "hidden" : "auto";
      }
      break;
    case "options":
      if (!node || node.lastEdit > received) break;
      node.multiple = b === "true";
      node.size = +a || 1;
      while (node.options.length > +c) node.remove(node.options.length - 1);
      break;
    case "option": {
      if (!node || node.lastEdit > received) break;
      const option = node.options[+a] || node.appendChild(document.createElement("option"));
      const label = [c, ...rest].join("\t");
      if (option.textContent !== label) option.textContent = label;
      option.defaultSelected = b === "true";
      option.selected = option.defaultSelected;
      break;
    }
    case "range":
      if (!node) break;
      node.unit = +rest[1] || 1;
      node.block = +rest[2] || 10;
      node.min = b;
      node.max = c;
      if (!(node.lastEdit > received)) node.value = rest[0];
      node.style.writingMode = +a === 1 ? "vertical-lr" : "horizontal-tb";
      break;
    case "viewport":
      if (target) target.viewportId = +id;
      break;
    case "scroll":
      if (!node) break;
      node.style.overflow = ["auto", "scroll", "hidden"][+a] || "auto";
      node.allowWheel = b === "true";
      node.increments = [+rest[2] || 1, +rest[3] || 10, +rest[4] || 1, +rest[5] || 10];
      if (c === "true") {
        // Wait for the child content and its final layout before scrolling.
        node.pendingScroll = [+rest[0], +rest[1]];
      }
      break;
    case "bag":
      if (!node) break;
      if (a === "false") node.lastGeometry = null;
      gridBags.set(node, {id, report: a !== undefined, cells: [], tracks: [[], []], weights: []});
      node.style.gridTemplateRows = node.style.gridTemplateColumns = "";
      break;
    case "bagtrack": {
      if (!node || !gridBags.has(node)) break;
      const axis = boundedInt(a, 0, 1), track = boundedInt(b, 0, 4095);
      const size = Number(c), weight = Number(rest[0]);
      if (axis === null || track === null || !Number.isFinite(size) || !Number.isFinite(weight)) break;
      gridBags.get(node).tracks[axis][track] = {size: Math.max(0, size), weight: Math.max(0, weight)};
      break;
    }
    case "bagcell": {
      if (!node || !gridBags.has(node)) break;
      const [w, h, wx, wy, anchor, fill, t, l, bottom, r, px, py, minW = -1, minH = -1, baseline = -1] = rest.map(Number);
      gridBags.get(node).cells.push({
        id: a, grid: [+b, +c], span: [w, h], weight: [wx, wy], anchor, fill,
        // AWT Insets use top, left, bottom, right. CSS uses clockwise order.
        margin: [t, r, bottom, l], pad: [px, py], min: [minW, minH], baseline
      });
      break;
    }
    case "cardgap":
      if (!node) break;
      node.style.padding = Math.max(0, +b || 0) + "px " + Math.max(0, +a || 0) + "px";
      break;
    case "flow":
      if (!node) break;
      node.style.justifyContent = ["flex-start", "center", "flex-end", "start", "end"][+a] || "center";
      node.style.padding = Math.max(0, +c || 0) + "px " + Math.max(0, +b || 0) + "px";
      node.style.gap = Math.max(0, +c || 0) + "px " + Math.max(0, +b || 0) + "px";
      break;
    case "border":
      if (!node) break;
      node.style.gap = Math.max(0, +c || 0) + "px " + Math.max(0, +b || 0) + "px";
      break;
    case "grid":
      if (!node) break;
      node.style.gridTemplateRows = +rest[0] > 0
        ? "repeat(" + Math.min(4096, Math.trunc(+rest[0])) + ", minmax(0,1fr))" : "";
      node.style.gridTemplateColumns = "repeat(" + Math.max(1, Math.min(4096, Math.trunc(+a) || 1)) + ", minmax(0,1fr))";
      node.style.gap = Math.max(0, +c || 0) + "px " + Math.max(0, +b || 0) + "px";
      break;
    default:
      update(data);
  }
}

let lastBoundsSequence;
window.addEventListener("resize", () => {
  positionOverlays();
  if (lastBoundsSequence && root.querySelector("section.maximized")) reportBounds(lastBoundsSequence);
});

// Measure the browser's scrollbar thickness independently of whether the
// document currently overflows. Overlay scrollbars reserve zero pixels.
let barSize;
function reportViewport(node, sync) {
  if (!node.getClientRects().length || socket.readyState !== WebSocket.OPEN) return;
  if (!barSize) {
    const probe = document.createElement("div");
    probe.style.cssText = "position:absolute;visibility:hidden;overflow:scroll;width:100px;height:100px";
    document.body.append(probe);
    barSize = [probe.offsetWidth - probe.clientWidth, probe.offsetHeight - probe.clientHeight];
    probe.remove();
  }
  const left = node.clientLeft;
  const right = node.offsetWidth - node.clientWidth - left;
  const bottom = node.offsetHeight - node.clientHeight;
  const bars = node.style.overflow === "hidden" ? [0, 0] : barSize;
  const report = JSON.stringify([node.viewportId, sync ? 34 : 33,
    [left, bottom, right, ...bars, node.clientWidth, node.clientHeight, node.scrollWidth, node.scrollHeight]]);
  if (sync || node.lastViewportReport !== report) {
    socket.send(report);
    node.lastViewportReport = report;
  }
}

function paintSurface(node) {
  return node.overlay || node.querySelector(":scope > canvas:not(.control-ink)");
}

// Inputs cannot contain a canvas. Use an absolutely positioned sibling so
// labels, text selection, keyboard focus and native accessibility stay intact.
function positionOverlays() {
  for (const node of nodes.values()) {
    const canvas = node.overlay;
    if (!canvas) continue;
    if (node.nextElementSibling !== canvas) node.after(canvas);
    canvas.hidden = !node.getClientRects().length;
    if (canvas.hidden) continue;
    const rect = node.getBoundingClientRect();
    const parent = node.offsetParent;
    if (!parent) continue;
    const origin = parent.getBoundingClientRect();
    const style = canvas.style;
    style.left = (rect.left - origin.left - parent.clientLeft + parent.scrollLeft) + "px";
    style.top = (rect.top - origin.top - parent.clientTop + parent.scrollTop) + "px";
    style.zIndex = node.style.zIndex;
    // A layout report can precede the resized image by one frame.
    if (node.onscroll) {
      // Keep direct drawing fixed over the visible viewport and off the scrollbars.
      style.clipPath = "inset(0 " + (node.offsetWidth - node.clientWidth - node.clientLeft) +
        "px " + (node.offsetHeight - node.clientHeight) + "px " + node.clientLeft + "px)";
    }
    style.width = Math.min(canvas.width, rect.width) + "px";
    style.height = Math.min(canvas.height, rect.height) + "px";
  }
}

function reportBounds(sequence, op = 12) {
  if (socket.readyState !== WebSocket.OPEN) return;
  // Each content box is positioned, so offsets are local to the Java
  // parent and stay stable when the document or a ScrollPane scrolls.
  if (screenBounds) op = op === 23 ? 32 : 31;
  const rows = [];
  let refresh = false;
  for (const [id, node] of nodes) {
    const maximized = (node.frameState & 6) && !(node.frameState & 1);
    if ((!node.awtParent && !maximized && !node.desktop) || !node.getClientRects().length ||
        node.dragging || node.boundsSent > received || (node.frameState & 1)) continue;
    if (rows.length === 4096) {
      socket.send(JSON.stringify([sequence | 1, op, rows]));
      rows.length = 0;
    }
    const parent = nodes.get(String(node.awtParent));
    const x = node.offsetLeft - (parent?.onscroll ? parent.scrollLeft : 0);
    const y = node.offsetTop - (parent?.onscroll ? parent.scrollTop : 0);
    if (node.painted && node.awtParent && node.offsetWidth && node.offsetHeight) {
      const size = [node.offsetWidth, node.offsetHeight].map(n => Math.min(MAX_CANVAS, n)).join("x");
      const surface = paintSurface(node);
      if (size !== node.reportedSize && size !== surface?.width + "x" + surface?.height)
        refresh = true;
      node.reportedSize = size;
    }
    const row = [+id, node.awtParent, Math.round(x), Math.round(y), node.offsetWidth, node.offsetHeight];
    if (screenBounds) {
      // Keep AWT's local coordinates. Account separately for chrome, scrolling
      // and fractional offsets between the parent and its content box.
      const rect = node.getBoundingClientRect();
      const origin = parent?.getBoundingClientRect();
      row.push(Math.round(rect.left) - Math.round(origin?.left || 0) - row[2],
               Math.round(rect.top) - Math.round(origin?.top || 0) - row[3]);
    }
    rows.push(row);
  }
  if (rows.length) socket.send(JSON.stringify([sequence, op, rows]));
  // One snapshot after all measurements, including synchronous layout replies.
  if (refresh) send(0, 24);
}

async function render(data) {
  if (data instanceof Blob) {
    const bitmap = await createImageBitmap(data);
    try {
      if (!current || bitmap.width > MAX_CANVAS || bitmap.height > MAX_CANVAS) return;
      let canvas = paintSurface(current);
      if (!canvas) {
        canvas = document.createElement("canvas");
        if (current.onscroll || current.matches("input, textarea, select, button, label, span")) {
          canvas.className = "control-ink";
          canvas.setAttribute("aria-hidden", "true");
          current.overlay = canvas;
        } else {
          if (current.getAttribute("role") !== "img") {
            canvas.className = "backdrop";
            canvas.setAttribute("aria-hidden", "true");
          }
          current.prepend(canvas);
        }
      }
      const patch = current.pendingPatch;
      current.pendingPatch = null;
      if (patch) {
        if (patch.x + bitmap.width > patch.w || patch.y + bitmap.height > patch.h) return;
        if (canvas.width !== patch.w || canvas.height !== patch.h) {
          canvas.width = patch.w;
          canvas.height = patch.h;
        }
        const ctx = canvas.getContext("2d");
        ctx.clearRect(patch.x, patch.y, bitmap.width, bitmap.height);
        ctx.drawImage(bitmap, patch.x, patch.y);
      } else {
        canvas.width = bitmap.width;
        canvas.height = bitmap.height;
        canvas.getContext("2d").drawImage(bitmap, 0, 0);
      }
    } finally {
      bitmap.close();
    }
  } else if (data === "ready" || data === "layout") {
    const sync = data === "layout";
    if (!sync) received++;
    for (const [id, node] of nodes) {
      if (node.overlay && (!seen.has(id) || !node.painted)) {
        node.overlay.remove();
        node.overlay = null;
      }
      if (!seen.has(id)) {
        if (node instanceof HTMLDialogElement) node.close();
        if (node.matches(".popup:popover-open")) {
          node.onbeforetoggle = null;
          node.hidePopover();
          node.invoker.focus();
        }
        node.palette?.remove();
        node.parentNode?.removeChild(node);
        nodes.delete(id);
        node.events?.abort();
        node.dragEvents?.abort();
        if (localDrag?.id === id) localDrag = null;
      } else {
        if (node.clearAppearance) {
          appearance(node, "", "", -1, 0, 0, "");
          node.hasAppearance = node.clearAppearance = false;
        }
        if (node.nextIcon !== node.icon) {
          const header = node.querySelector(":scope > header");
          let image = header.querySelector("img");
          if (node.nextIcon) {
            if (!image) {
              image = document.createElement("img");
              image.alt = "";
              image.width = image.height = 16;
              image.draggable = false;
              header.prepend(image);
            }
            image.src = "data:image/png;base64," + node.nextIcon;
          } else image?.remove();
          node.icon = node.nextIcon;
        }
        node.nextIcon = undefined;
        if (!node.painted && node.matches("section, dialog")) {
          node.querySelector(":scope > canvas.backdrop")?.remove();
        }
        node.ime = node.nextIme;
        bindDrag(node, id);
        bindInput(node, id, node.nextMask);
        if (node.classList.contains("popup") && !node.matches(":popover-open")) {
          const rect = node.invoker.getBoundingClientRect();
          node.showPopover();
          node.style.left = Math.max(0, Math.min(innerWidth - node.offsetWidth, rect.left + node.anchorX)) + "px";
          node.style.top = Math.max(0, Math.min(innerHeight - node.offsetHeight, rect.top + node.anchorY)) + "px";
          node.querySelector("button:enabled, input:enabled, summary")?.focus();
        }
        if (node instanceof HTMLDialogElement && !node.open) {
          const prior = document.activeElement;
          if (node.modal) node.showModal();
          else node.show();
          if (node.focusBlocked || !node.autoRequestFocus) {
            if (node.contains(document.activeElement)) document.activeElement.blur();
            if (!node.modal) prior?.focus();
          }
        }
      }
    }
    // Resolve inner panels first so their preferred sizes reach the parent.
    for (const [box, bag] of Array.from(gridBags).reverse()) {
      for (const cell of bag.cells) cell.node = nodes.get(cell.id);
      layoutGridBag(box, bag);
    }
    for (const node of nodes.values()) {
      if (!sync) node.scheduleResize?.();
      if (node.pendingCaret != null) {
        revealTextPosition(node, node.pendingCaret);
        node.pendingCaret = null;
      }
      if (node.viewportId) reportViewport(node, sync);
      if (node.pendingScroll) {
        node.lastPosition = node.pendingScroll.join(",");
        node.scrollTo(...node.pendingScroll);
        node.pendingScroll = null;
        // A clipped request may leave the viewport unchanged and produce
        // no native scroll event. Report the actual offset in that case.
        node.onscroll();
      }
      if (node.relativeTo >= 0 && !node.frameState && !node.dragging && !(node.boundsSent > received))
        placeWindow(node);
    }
    positionOverlays();
    // Reports have no reply and must not advance the input sequence.
    for (const [box, bag] of gridBags) {
      if (!bag.report || !box.getClientRects().length) continue;
      const report = JSON.stringify([+bag.id, 11, gridGeometry(box, bag)]);
      if ((sync || box.lastGeometry !== report) && socket.readyState === WebSocket.OPEN) {
        socket.send(sync ? JSON.stringify([+bag.id, 22, gridGeometry(box, bag)]) : report);
        box.lastGeometry = report;
      }
    }
    gridBags.clear();
    if (boundsSequence !== null) {
      lastBoundsSequence = boundsSequence;
      reportBounds(boundsSequence, sync ? 23 : 12);
      boundsSequence = null;
    }
    if (sync && socket.readyState === WebSocket.OPEN) socket.send(JSON.stringify([0, 21, ""]));
    // A modal dialog can return focus to a native menu heading. Menu
    // components are outside the server's Component focus history.
    if (requestedFocus?.restore && document.activeElement?.closest("nav")) requestedFocus = null;
    if (requestedFocus?.target.closest("section,dialog")?.focusBlocked) requestedFocus = null;
    if (requestedFocus) {
      const {target} = requestedFocus;
      const control = target.tagName === "LABEL" ? target.firstChild : target;
      if (control.tabIndex < 0) control.tabIndex = -1;
      control.focus();
      requestedFocus = null;
    }
    seen.clear();
    previous.clear();
    ready = true;
    if (pointer) reportPointer();
    document.body.classList.add("connected");
    fitApplet();
    statusLine.textContent = status;
  } else if (data.startsWith("metrics\t")) {
    measureFont(data);
  } else if (data.startsWith("status\t")) {
    status = data.slice(7);
  } else {
    configure(data);
  }
}

let pending = Promise.resolve();
let completion;
socket.onopen = () => { statusLine.textContent = "Starting Java…"; };
socket.onmessage = e => {
  if (e.data === "finished" || e.data === "failed") {
    completion = e.data === "finished" ? "Application finished." : "Application failed. Check the server log.";
    return;
  }
  pending = pending.then(() => render(e.data)).catch(() => {
    statusLine.textContent = "Display update failed";
    socket.close();
  });
};
socket.onclose = () => {
  pending.then(() => {
    for (const dialog of root.querySelectorAll("dialog[open]")) dialog.close();
    root.inert = true;
    document.body.classList.remove("connected");
    statusLine.textContent = completion || (ready ? "Disconnected" : "Unable to open display. Check the server log and close other sessions.");
  });
};
