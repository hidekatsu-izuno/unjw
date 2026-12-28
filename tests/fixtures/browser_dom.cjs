// Optional end-to-end checks for the HTML display, including keyboard input.
const assert = require("node:assert/strict");
const { spawn } = require("node:child_process");
const { once } = require("node:events");
const { join } = require("node:path");
const { createInterface } = require("node:readline");
const { chromium } = require("playwright-core");

const [, , cli, work] = process.argv;

async function controls(page) {
  const role = (role, name) => page.getByRole(role, { name, exact: true });
  const expect = text => page.getByText(text, { exact: true }).waitFor();
  const alignment = text => page.getByText(text, { exact: true }).evaluate(el => getComputedStyle(el).textAlign);
  assert.equal(await alignment("Waiting"), "right");
  assert.ok(await role("radio", "A").isChecked());
  await role("combobox", "Color").selectOption({ label: "Blue" });
  await expect("Blue 1");
  await role("listbox", "Items").selectOption([{ label: "First" }, { label: "Second" }]);
  await expect("Selected 2 1");
  await role("listbox", "Items").selectOption({ label: "Second" });
  await expect("Selected 1 2");
  await role("listbox", "Items").press("Control+Enter");
  await expect("List blocked");
  await role("listbox", "Items").press("Shift+Enter");
  await expect("Activate Second 1 1");
  await role("radio", "B").check();
  await expect("B false");
  assert.equal(await alignment("B false"), "center");
  assert.ok(!(await role("radio", "A").isChecked()));
  const area = role("textbox", "Notes");
  assert.equal(await area.evaluate(e => e.cols), 18);
  assert.deepEqual(await area.evaluate(e => [e.selectionStart, e.selectionEnd, e.readOnly]), [1, 4, false]);
  await area.fill("abc\ndef");
  await area.press("Tab");
  await expect("Edit 7");
  await role("slider", "Volume").press("ArrowRight");
  await expect("Level 33");
  await role("slider", "Volume").press("PageUp");
  await expect("Level 50");
  await role("slider", "Volume").press("End");
  await expect("Level 90");
  await role("button", "Remove").click({ modifiers: ["Shift"] });
  await expect("Shift click");
  await role("button", "Remove").click();
  await expect("Remaining 7");
  assert.equal(await area.count(), 0);
  assert.equal(await page.locator("canvas").count(), 0);
}

async function menubar(page) {
  const bar = page.getByRole("navigation", {name: "Main menu"});
  const heading = bar.getByText("File", {exact: true});
  await heading.press("Enter");
  assert(await bar.getByRole("button", {name: "Unavailable"}).isDisabled());
  await bar.getByText("Options", {exact: true}).press("Space");
  await bar.getByRole("checkbox", {name: "Preview"}).press("Space");
  await page.getByText("Preview true").waitFor();
  const preview = bar.locator('input[type=checkbox]');
  assert.equal(await preview.getAttribute("aria-keyshortcuts"), "Control+Shift+F2 Meta+Shift+F2");
  await page.keyboard.press("Control+Shift+F2");
  await page.getByText("Preview false").waitFor();
  await page.keyboard.press("Control+Shift+F2");
  await page.getByText("Preview true").waitFor();
  await page.keyboard.press("Control+s");
  await page.getByText("save true").waitFor();
  await heading.click();
  await bar.getByRole("button", {name: "Detach File"}).click();
  const palette = page.getByRole("navigation", {name: "File", exact: true});
  const before = await palette.boundingBox();
  await drag(page, palette.locator("strong"), 45, 30);
  const after = await palette.boundingBox();
  assert(Math.abs(after.x - before.x - 45) <= 1 && Math.abs(after.y - before.y - 30) <= 1);
  await palette.getByText("Options").click();
  await palette.getByRole("checkbox", {name: "Preview"}).click();
  await page.getByText("Preview false").waitFor();
  await palette.getByRole("button", {name: "Reattach"}).click();
  await palette.waitFor({state: "detached"});
  await heading.press("Escape");
  const more = page.getByRole("button", {name: "More"});
  await more.click({button: "middle"});
  await page.getByText("Alt+Button2 released 0", {exact: true}).waitFor();
  await more.click({button: "right"});
  await page.getByRole("button", {name: "Choose"}).waitFor();
  await page.keyboard.press("Escape");
  await page.getByRole("button", {name: "Choose"}).waitFor({state: "detached"});
  await more.click();
  await page.getByRole("button", {name: "Choose"}).click();
  await page.getByText("Choose", {exact: true}).waitFor();
  await heading.click();
  await bar.getByRole("button", {name: "Save again"}).waitFor();
  assert.equal(await bar.getByText("Unavailable").count(), 0);
  assert.equal(await preview.getAttribute("aria-keyshortcuts"), null);
  await page.keyboard.press("Control+Enter");
  await page.getByText("save false").waitFor();
}

async function menus(page) {
  const heading = page.getByText("File", { exact: true });
  await heading.press("Enter");
  await page.getByText("Options", { exact: true }).press("Space");
  await page.getByRole("checkbox", { name: "Preview" }).press("Space");
  await page.getByText("Preview true").waitFor();
  for (const confirm of [false, true]) {
    await heading.press("Enter");
    await page.getByRole("button", { name: "Apply" }).press("Enter");
    const dialog = page.getByRole("dialog", { name: "Confirm save" });
    await dialog.waitFor();
    assert(await dialog.evaluate(el => el.matches(":modal")));
    if (confirm) await dialog.getByRole("button", { name: "OK" }).click();
    else await page.keyboard.press("Escape");
    await page.getByText(confirm ? "Approved" : "Cancelled").waitFor();
    await dialog.waitFor({ state: "detached" });
    assert(await heading.evaluate(el => el === document.activeElement));
  }
  await page.keyboard.press("Control+s");
  const modal = page.getByRole("dialog", { name: "Confirm save" });
  await modal.getByRole("button", { name: "Close" }).click();
  await page.getByText("Cancelled").waitFor();
  await page.getByRole("button", { name: "Inspect" }).click();
  await page.getByText("Inspecting").waitFor();
  const details = page.getByRole("dialog", { name: "Details" });
  assert.equal(await details.evaluate(el => el.matches(":modal")), false);
  await page.getByRole("button", { name: "Reset" }).press("Space");
  await page.getByText("Reset clicked").waitFor();
  await details.getByRole("button", { name: "Done" }).click();
  await details.waitFor({ state: "detached" });
}

async function drag(page, handle, dx, dy) {
  const box = await handle.boundingBox();
  const x = box.x + box.width / 2, y = box.y + box.height / 2;
  await page.mouse.move(x, y);
  await page.mouse.down();
  await page.mouse.move(x + dx, y + dy, {steps: 5});
  await page.mouse.up();
}

async function pointer(page) {
  const button = page.getByRole("button", {name: "Sample"});
  const expect = text => page.getByText(text, {exact: true}).waitFor();
  await page.mouse.click(67, 83);
  await expect("3 67,83 7,13 27,23 27,23 - -");
  await page.mouse.move(60, 135);
  await button.press("Space");
  await expect("3 60,135 - 20,75 20,75 20,75 -");
  await page.mouse.move(1, 1);
  await button.press("Space");
  await expect("3 1,1 - - - - -");
}

async function buffers(page) {
  const front = '[role="img"] > canvas';
  const background = 'section > canvas.backdrop';
  const pixel = (selector, rgba, width) => page.waitForFunction(([selector, rgba, width]) => {
    const canvas = document.querySelector(selector);
    return canvas && canvas.width === width &&
      String(canvas.getContext("2d").getImageData(1, 1, 1, 1).data) === String(rgba);
  }, [selector, rgba, width]);
  const next = async state => {
    await page.getByRole("button", {name: "Next"}).click();
    await page.getByText(state, {exact: true}).waitFor();
  };
  await pixel(background, [0, 255, 255, 255], 240);
  await pixel(front, [255, 0, 0, 255], 64);
  await next("Blue");
  await pixel(front, [0, 0, 255, 255], 64);
  await next("Queued");
  await pixel(front, [0, 0, 0, 0], 64);
  await next("Green");
  await pixel(front, [0, 255, 0, 255], 64);
  await next("Resized");
  await pixel(front, [255, 255, 0, 255], 72);
  await next("Single");
  await pixel(front, [255, 0, 255, 255], 72);
  await page.locator(background).waitFor({state: "detached"});
}

async function weakWindows(page) {
  await page.getByText("Weak frames OK", {exact: true}).waitFor();
  await page.getByRole("region", {name: "Weak frames"}).getByRole("button", {name: "Close", exact: true}).click();
}

async function windowstack(page) {
  const button = name => page.getByRole("button", {name, exact: true});
  const heading = name => page.getByRole("heading", {name, exact: true});

  // JDK-8193551 and JDK-8221899. Check both overlapping portions.
  await button("Right control").click();
  await page.getByText("Clicked", {exact: true}).waitFor();
  await button("Front left").click();
  await page.waitForFunction(() =>
    document.elementFromPoint(202, 95)?.closest("section,dialog")?.querySelector("h2")?.textContent === "Middle");
  await button("Right control").click();
  await page.waitForFunction(() =>
    document.elementFromPoint(305, 95)?.closest("section,dialog")?.querySelector("h2")?.textContent === "Right");

  // JDK-8372640. Cross the frame, its button, then the frame again.
  const r = await button("Point").boundingBox();
  const x = r.x + r.width / 2, y = r.y + r.height / 2;
  await page.mouse.move(x - 180, y);
  await page.mouse.move(x + 180, y, {steps: 32});
  await page.getByText("Cross:F+F-B+B-F+F-", {exact: true}).waitFor();

  // JDK-6435408. Both modal siblings must be restored before resuming input.
  await button("Show first").click();
  await button("Show second").click();
  await button("Hide owner").click();
  for (const name of ["First", "Second", "Owner"]) await heading(name).waitFor({state: "hidden"});
  await button("Restore").click();
  for (const name of ["First", "Second", "Owner"]) await heading(name).waitFor();
  await button("Hide owner").click();
  await heading("Owner").waitFor({state: "hidden"});
}

async function windowinput(page) {
  const button = name => page.getByRole("button", {name, exact: true});
  const heading = name => page.getByRole("heading", {name, exact: true});
  const focused = name => page.waitForFunction(text => document.activeElement.textContent === text, name);
  // JDK-8348248 and JDK-6354784. Check both the visible selection and the Java model.
  await button("Select line").click();
  await page.waitForFunction(() => {
    const area = document.querySelector("textarea");
    return area.selectionStart === area.value.indexOf("23 line") && area.scrollTop > 0;
  });
  await focused("Select line");
  await page.locator("input:visible").first().click({clickCount: 3});
  await button("Read").click();
  await page.getByText("Range:One two three", {exact: true}).waitFor();

  // JDK-8301738 and JDK-8202885. A plain owned Window shares the owner's title bar.
  await button("Child control").click();
  await focused("Child control");
  await button("Read").click();
  await focused("Read");
  await heading("Owner").click();
  await focused("Child control");
  await button("Auto off").click();
  await button("Passive control").waitFor();
  await focused("Auto off");

  // JDK-4320689, JDK-8067780 and JDK-8376044. Opening a modal dialog
  // under the pointer should exit the button and re-enter the owner once.
  await button("Open modal").hover();
  await page.getByText(/^Events: .*S\+$/).waitFor();
  await button("Open modal").click();
  await button("Return").waitFor();
  await page.getByText(/^Events: .*S\+ S-$/).waitFor();
  await button("Return").click();
  await page.getByText(/^Events: .*S\+ S- O\+$/).waitFor();

  // Dispose while the title bar holds the pointer, then click through
  // a panel whose isVisible override hides it (JDK-8169470, JDK-6228085).
  const title = await heading("Drag me").boundingBox();
  await page.mouse.move(title.x + 10, title.y + 8);
  await page.mouse.down();
  await button("Dispose drag").evaluate(e => e.click());
  await heading("Drag me").waitFor({state: "hidden"});
  await page.mouse.up();
  const hit = page.getByRole("region", {name: "Hit", exact: true});
  await hit.click({position: {x: 50, y: 60}});
  await page.getByText(/^Hit:true .*B\*$/).waitFor();
  await hit.click({position: {x: 215, y: 68}});
  await page.getByText(/^Hit:true .*F\*$/).waitFor();
}

async function windowfocus(page) {
  const button = name => page.getByRole("button", {name, exact:true});
  const trace = () => page.getByText(/^Trial:/).innerText({timeout:2000});
  const active = () => page.evaluate(() => {
    const a = document.activeElement;
    return a.tagName === "BUTTON" ? a.textContent : a.tagName;
  });
  const pause = () => page.waitForTimeout(300);
  async function wait(token) {
    await page.getByText(/^Trial:/).filter({hasText:token}).waitFor();
  }
  const names = ["6849364","7124555","6754632","8398059 AppModal1","8058813 AppModal2","8398059 AppModal3"];
  for(let i=0;i<names.length;i++) {
    const id="JDK-"+names[i];
    const name=i===0?"Other frame":i===1?"First dialog":"Blocked frame";
    const root=page.getByRole(i===1?"dialog":"region", {name,exact:true});
    const report={};
    let ok=false;
    try {
      await button("Case "+i).click();
      if(i===0) {
        await button("Other button").click();
        await button("Iconify now").waitFor();
        await pause();
        report.initial=await active();
        await button("Iconify now").click();
        await button("Iconify now").waitFor({state:"hidden"});
        await wait("other+");
        report.focus=await active();
        await page.keyboard.press("Space");
        await wait("space");
        report.trace=await trace();
        ok=report.trace.includes("min") && report.trace.includes("other+") &&
           report.focus==="Other button" && report.trace.includes("space");
      } else if(i===1) {
        await button("Show second").click();
        await button("Dispose second").waitFor();
        await pause();
        report.initial=await active();
        await button("Dispose second").click();
        await button("Dispose second").waitFor({state:"detached"});
        await wait("firstF");
        report.focus=await active();
        report.trace=await trace();
        ok=report.focus==="Show second" &&
           ["firstA","firstF","secondD"].every(t=>report.trace.includes(t));
      } else {
        await button("Show modal").click();
        await button("Open frame").waitFor();
        await pause();
        report.initial=await active();
        await button("Open frame").click();
        // A blocked frame is inert, so use a DOM text locator, not an ARIA role.
        await page.getByText("Frame Close",{exact:true}).waitFor();
        await pause();
        report.whileOpen=await active();
        report.beforeClose=await trace();
        report.retained=report.whileOpen==="Open frame" &&
                        !/lost|early/.test(report.beforeClose);
        await button("Dismiss modal").click();
        await button("Dismiss modal").waitFor({state:"detached"});
        await wait("frame+");
        report.focus=await active();
        report.trace=await trace();
        report.restored=report.focus==="Frame Close" && report.trace.includes("frame+");
        ok=report.retained && report.restored;
      }
      const invalid=report.trace.includes("invalid") || (i===1 && report.initial!=="Dispose second");
      assert.ok(!invalid && ok, id + " " + JSON.stringify(report));
    } finally {
      // Only click a surviving window after the observations above.
      if(await button("Dismiss modal").isVisible()) await button("Dismiss modal").click();
      if(await button("Dispose second").isVisible()) await button("Dispose second").click();
      if(await root.isVisible()) await root.getByRole("button",{name:"Close",exact:true}).click();
      await button("Case 0").waitFor();
    }
  }
}

async function windowstate(page) {
  const frame = page.getByRole("region", {name: "Window state"});
  const button = name => frame.getByRole("button", {name, exact: true});
  const expect = text => frame.getByText(text, {exact: true}).waitFor();
  await page.setViewportSize({width: 900, height: 600});
  assert.deepEqual(await frame.boundingBox(), {x: 90, y: 70, width: 420, height: 180});
  await button("Maximize").click();
  await expect("0 to 6 counts 0/0");
  assert.deepEqual(await frame.boundingBox(), {x: 0, y: 0, width: 900, height: 600});
  await button("Size").click();
  await expect("900x600");
  await button("Minimize").click();
  await button("Size").waitFor({state: "hidden"});
  assert((await frame.boundingBox()).height < 100);
  await button("Restore").press("Enter");
  await expect("7 to 6 counts 1/1");
  assert(await button("Size").evaluate(node => node === document.activeElement), "restore frame focus");
  await button("Restore").click();
  await expect("6 to 0 counts 1/1");
  assert.deepEqual(await frame.boundingBox(), {x: 90, y: 70, width: 420, height: 180});
  await button("Size").click();
  await expect("420x180");
  await button("Full width").click();
  await expect("0 to 2 counts 1/1");
  assert.deepEqual(await frame.boundingBox(), {x: 0, y: 70, width: 900, height: 180});
  await button("Restore").click();
  await expect("2 to 0 counts 1/1");
  await button("Limit").click();
  await expect("0 to 6 counts 1/1");
  assert.deepEqual(await frame.boundingBox(), {x: 35, y: 25, width: 710, height: 440});
  await button("Bounds").click();
  await expect("35,25 710x440");
  await button("Limit").click();
  await expect("Updated limits");
  assert.deepEqual(await frame.boundingBox(), {x: 32, y: 0, width: 650, height: 390});
  await button("Bounds").click();
  await expect("32,0 650x390");
  await button("Full width").click();
  await expect("6 to 2 counts 1/1");
  assert.deepEqual(await frame.boundingBox(), {x: 32, y: 70, width: 650, height: 180});
  await button("Limit").click();
  await expect("2 to 4 counts 1/1");
  assert.deepEqual(await frame.boundingBox(), {x: 90, y: 40, width: 420, height: 380});
  await button("Full width").click();
  await expect("4 to 2 counts 1/1");
  assert.deepEqual(await frame.boundingBox(), {x: 0, y: 70, width: 900, height: 180});
  await button("Limit").click();
  await expect("2 to 0 counts 1/1");
  assert.deepEqual(await frame.boundingBox(), {x: 90, y: 70, width: 420, height: 180});
  await button("Toggle resize").click();
  await button("Maximize").waitFor({state: "hidden"});
  assert.equal(await frame.locator(".grip:visible").count(), 0);
  await drag(page, frame.locator("h2"), 45, 25);
  await button("Bounds").click();
  await expect("135,95 420x180");
  await button("Toggle resize").click();
  await button("Maximize").waitFor();
  await drag(page, frame.locator('[data-edge="se"]'), 70, 50);
  await button("Bounds").click();
  await expect("135,95 490x230");
  await drag(page, frame.locator('[data-edge="nw"]'), 200, 100);
  await button("Bounds").click();
  await expect("305,175 320x150");
  await button("Center").click();
  await page.waitForFunction(() => document.querySelector("section").offsetLeft === 290);
  await button("Bounds").click();
  await expect("290,225 320x150");
  await button("Palettes").click();
  for (const [role, name, opacity] of [["region", "Tool palette", "0.75"],
          ["region", "Overlay", "0.5"], ["dialog", "Notice", "0.875"]]) {
    const surface = page.getByRole(role, {name, exact: true});
    await surface.waitFor();
    assert.equal(await surface.locator("header:visible, .grip:visible").count(), 0);
    assert.deepEqual(await surface.evaluate(el => {
      const css = getComputedStyle(el);
      return [css.opacity, css.borderTopWidth];
    }), [opacity, "0px"]);
  }
  const notice = await page.getByRole("dialog", {name: "Notice"}).boundingBox();
  assert.deepEqual([notice.x, notice.y], [72, 72]);
  const dismiss = page.getByRole("button", {name: "Dismiss palette"});
  assert.equal(await dismiss.evaluate(button => {
    button.focus();
    return button.tabIndex === -1 && document.activeElement !== button;
  }), true);
  await dismiss.click();
  await page.getByRole("region", {name: "Tool palette"}).waitFor({state: "detached"});
  const auxiliary = page.getByRole("region", {name: "Unfocusable"});
  await auxiliary.waitFor();
  await button("Bounds").click();
  assert(await button("Bounds").evaluate(el => el === document.activeElement), "initial focus");
  await auxiliary.getByRole("button", {name: "Minimize"}).click();
  await auxiliary.getByRole("button", {name: "Restore"}).waitFor();
  assert(await button("Bounds").evaluate(el => el === document.activeElement), "unfocusable minimize");
}

async function frames(page) {
  const editor = page.getByRole("region", { name: "Editor" });
  const tools = page.getByRole("region", { name: "Tools" });
  const target = tools.getByRole("button", { name: "Options" });
  await page.waitForFunction(() => document.activeElement.textContent === "Options");
  const front = title => page.waitForFunction(expected =>
    document.elementFromPoint(305, 95)?.closest("section")?.querySelector("h2").textContent === expected, title);
  await front("Tools");
  await target.press("Control+k");
  await editor.getByText("Selected Tools").waitFor();
  await editor.getByRole("button", { name: "Show tools" }).press("Control+k");
  await editor.getByText("Selected Editor").waitFor();
  await front("Editor");
  const pin = editor.getByRole("button", { name: "Pin tools" });
  await pin.click();
  await editor.getByText("Pinned", { exact: true }).waitFor();
  await front("Tools");
  await pin.click();
  await editor.getByText("Unpinned", { exact: true }).waitFor();
  await front("Editor");
  const menu = page.getByRole("navigation", { name: "Tool options" });
  await target.click({ button: "right" });
  await menu.waitFor();
  await page.keyboard.press("Escape");
  await menu.waitFor({ state: "detached" });
  await target.click({ button: "right" });
  await menu.getByRole("button", { name: "Choose" }).click();
  await editor.getByText("Chosen").waitFor();
  await tools.getByRole("button", { name: "Close" }).click();
  await tools.waitFor({ state: "detached" });
  await editor.getByText("Tools closed").waitFor();
  await editor.getByRole("button", { name: "Show tools" }).click();
  await target.waitFor();
  await page.waitForFunction(() => document.activeElement.textContent === "Options");
  // Remember a non-default control, then move back to the tools frame.
  await pin.focus();
  await front("Editor");
  await target.focus();
  await front("Tools");
  await page.keyboard.press("Enter");
  await editor.getByText("Raised without focus").waitFor();
  await front("Editor");
  assert(await target.evaluate(el => el === document.activeElement));
  await page.keyboard.press("Enter");
  await page.waitForFunction(() => document.activeElement.textContent === "Pin tools");
}

async function cards(page) {
  const button = name => page.getByRole("button", { name });
  const pane = page.getByRole("region", { name: "Document" });
  const checkLayer = async (x, expected) => {
    await page.waitForFunction(() => document.querySelector('[role="region"] + canvas.control-ink'));
    const result = await pane.evaluate((el, x) => {
      const layer = el.nextElementSibling;
      const a = el.getBoundingClientRect(), b = layer.getBoundingClientRect();
      return [Math.round(a.x - b.x), Math.round(a.y - b.y),
        el.contains(document.elementFromPoint(a.x + x, a.y + 15)),
        ...layer.getContext("2d").getImageData(x, 15, 1, 1).data];
    }, x);
    assert.deepEqual(result, [0, 0, true, ...expected]);
  };
  await button("Next").click();
  await pane.waitFor();
  await button("Next").waitFor({ state: "hidden" });
  await checkLayer(13, [0, 0, 255, 255]);
  await button("Back").click();
  await button("Next").waitFor();
  await pane.waitFor({ state: "hidden" });
  await page.locator("canvas.control-ink").waitFor({ state: "detached" });
  await button("Jump").click();
  await page.getByText("Scroll 180").waitFor();
  assert.deepEqual(await pane.evaluate(el => [el.scrollLeft, el.scrollTop]), [12, 180]);
  await pane.press("ArrowDown");
  await page.getByText("Scroll 187").waitFor();
  await pane.press("PageDown");
  await page.getByText("Scroll 228").waitFor();
  await pane.evaluate(el => el.scrollTo(12, 240));
  await page.getByText("Scroll 240").waitFor();
  const content = await pane.locator(":scope > [id]").first().boundingBox();
  await checkLayer(13, [0, 0, 255, 255]);
  const title = await pane.evaluate(el =>
    `Pages ${el.clientWidth}x${el.clientHeight} ${el.scrollWidth}x${el.scrollHeight} ${el.offsetWidth-el.clientWidth}x${el.offsetHeight-el.clientHeight}`);
  await button("Position").click();
  await page.getByText(`At ${Math.round(content.x)},${Math.round(content.y)}`, {exact: true}).waitFor();
  await page.getByRole("heading", { name: title, exact: true }).waitFor();
  await checkLayer(22, [255, 0, 0, 255]);
  await pane.press("ArrowDown");
  await page.getByText("Scroll 247").waitFor();
  await checkLayer(22, [255, 0, 0, 255]);
}

async function gridbag(page) {
  const first = page.getByRole("textbox", { name: "First" });
  const last = page.getByRole("textbox", { name: "Last" });
  const resize = page.getByRole("button", { name: "Resize" });
  const near = (actual, expected) => assert(Math.abs(actual - expected) < 1, actual + " vs " + expected);
  // Child messages precede the end-of-update layout pass.
  const aligned = side => page.waitForFunction(value =>
    document.querySelector(".gridbag > button")?.style.justifySelf === value, side);
  await aligned("end");
  const a = await first.boundingBox(), b = await last.boundingBox();
  const result = await page.getByText("Waiting").boundingBox();
  const button = await resize.boundingBox();
  near(a.y, b.y);
  near(b.x - a.x - a.width, 20);
  near(result.x, a.x);
  near(result.x + result.width, b.x + b.width);
  near(button.x + button.width, b.x + b.width);
  assert(result.y > a.y && result.y + result.height < button.y);
  await first.fill("Grace");
  await last.fill("Hopper");
  await resize.click();
  await aligned("start");
  const changed = await page.getByText("Grace Hopper").boundingBox();
  near((await first.boundingBox()).width - a.width, 50);
  near((await last.boundingBox()).width - b.width, 100);
  near(changed.height - result.height, 40);
  // LINE_START moves the button to the first column.
  near((await resize.boundingBox()).x, (await first.boundingBox()).x);
}

async function text(page) {
  const title = page.getByRole("textbox", { name: "Title" });
  const notes = page.getByRole("textbox", { name: "Notes" });
  const inspect = page.getByRole("button", { name: "Inspect notes" });
  const checkInk = async (control, color) => {
    const ink = control.locator("xpath=following-sibling::*[1][self::canvas]");
    await ink.waitFor();
    assert.equal(await ink.getAttribute("aria-hidden"), "true");
    const box = await control.boundingBox(), overlay = await ink.boundingBox();
    assert.ok(Math.abs(box.x - overlay.x) < 1 && Math.abs(box.y - overlay.y) < 1);
    assert.deepEqual(await ink.evaluate(c =>
      Array.from(c.getContext("2d").getImageData(5, 5, 1, 1).data)), color);
    assert.deepEqual(await control.evaluate(el => {
      const r = el.getBoundingClientRect();
      const hit = x => document.elementFromPoint(r.left + x, r.top + 5);
      // The window reserves the leftmost six pixels for its resize grip.
      return [hit(5)?.dataset.edge, hit(8) === el];
    }), ["w", true]);
  };
  const range = () => title.evaluate(el => [el.selectionStart, el.selectionEnd]);
  const expect = value => page.getByText(value, { exact: true }).waitFor();
  assert.deepEqual(await range(), [0, 3]);
  await checkInk(title, [0, 0, 255, 255]);
  await title.fill("A😀字");
  await expect("Edit 1 at 4");
  await title.evaluate(el => el.setSelectionRange(1, 3, "backward"));
  await title.press("Enter");
  await expect("1-3 at 1 😀 edits 1");
  await notes.focus();
  await notes.evaluate(el => el.setSelectionRange(9, 13, "forward"));
  await inspect.click();
  await expect("9-13 at 13 Line edits 1");
  await page.waitForFunction(() => document.activeElement.getAttribute("aria-label") === "Title");
  assert.deepEqual(await range(), [0, 4]);
  await checkInk(inspect, [255, 0, 0, 255]);
  await checkInk(title, [0, 0, 255, 255]);
  const box = await inspect.boundingBox();
  await page.mouse.click(box.x + 8, box.y + 5);
  await page.waitForFunction(() => document.activeElement.getAttribute("aria-label") === "Title");
}

async function actions(page) {
  const box = page.getByRole("checkbox", { name: "Notify" });
  await box.check();
  await page.getByText("Checked", { exact: true }).waitFor();
  await box.uncheck();
  await page.getByText("Unchecked", { exact: true }).waitFor();
  const preset = page.getByRole("button", { name: "Preset" });
  await preset.click();
  await page.getByText("Applied 1").waitFor();
  const level = page.getByRole("slider", { name: "Level" });
  assert.equal(await level.inputValue(), "90");
  const list = page.getByRole("listbox", { name: "Options" });
  assert.deepEqual(await list.locator("option:checked").allTextContents(), ["Three"]);
  await level.press("Home");
  await page.getByText("Adjusted 0").waitFor();
  await page.getByRole("button", { name: "Apply" }).click();
  await page.getByText("Applied 2").waitFor();
}

async function styles(page) {
  // The status label can precede the controls it describes in a snapshot.
  // Wait for the client to reconcile the entire frame, including removals.
  const rendered = async status => {
    await status.waitFor();
    await page.waitForFunction(() => ready && seen.size === 0);
  };
  const icon = page.locator("section > header > img");
  const iconPixel = () => icon.evaluate(async img => {
    await img.decode();
    const ctx = document.createElement("canvas").getContext("2d");
    ctx.drawImage(img, 0, 0);
    return [img.alt, img.naturalWidth, img.naturalHeight, ...ctx.getImageData(8, 8, 1, 1).data];
  });
  assert.deepEqual(await iconPixel(), ["", 16, 16, 0, 255, 0, 255]);
  const layers = page.locator(":has(> canvas.backdrop):has(> * > canvas.backdrop)");
  await layers.waitFor();
  const ink = (selector, x) => layers.locator(selector).evaluate((el, x) =>
    Array.from(el.getContext("2d").getImageData(x, x, 1, 1).data), x);
  assert.deepEqual(await ink(":scope > canvas.backdrop", 3), [255, 0, 0, 255]);
  assert.deepEqual(await ink(":scope > * > canvas.backdrop", 1), [0, 0, 255, 255]);
  const sample = page.locator("main").getByText("unjw", { exact: true });
  const measure = page.getByRole("button", { name: "Measure" });
  const appearance = () => sample.evaluate(el => {
    const s = getComputedStyle(el);
    return [s.cursor, s.color, s.backgroundColor, s.fontFamily, s.fontSize, s.fontWeight];
  });
  assert.deepEqual(await appearance(), ["pointer", "rgb(12, 34, 56)", "rgb(210, 230, 250)", "monospace", "20px", "700"]);
  const width = Math.round((await sample.boundingBox()).width);
  await measure.click();
  await rendered(page.getByText(new RegExp("^Width " + width + " height [1-9][0-9]*$")));
  assert.deepEqual(await iconPixel(), ["", 16, 16, 255, 0, 0, 255]);
  await measure.click();
  await rendered(page.getByText("Cleared"));
  await icon.waitFor({state: "detached"});
  assert.equal((await appearance())[0], "crosshair");
  assert.notEqual((await appearance())[4], "20px");
  const transform = page.getByRole("button", {name: "Transform"});
  const checkbox = page.getByRole("checkbox", {name: "Enabled"});
  const label = page.locator("main span[id]").filter({hasText: "unjw"});
  await transform.click();
  await rendered(page.getByText(/^Scaled /));
  const metrics = (await page.getByText(/^Scaled /).textContent()).split(" ").slice(1).map(Number);
  assert.equal(metrics[0], Math.round((await label.boundingBox()).width));
  // Six characters at 20px gain 2.5px each before the horizontal scale.
  assert.ok(Math.abs(metrics[0] * 2 - width - 15) <= 1);
  assert.equal(await transform.evaluate(el => getComputedStyle(el).letterSpacing), "2.5px");
  assert.ok(metrics[1] > 0 && metrics[2] > 0);
  const matrix = await transform.evaluate(button => {
    const ink = button.querySelector("span > span");
    const m = new DOMMatrix(getComputedStyle(ink).transform);
    return [m.a, m.d, m.f, getComputedStyle(button).transform];
  });
  assert.equal(matrix[0], 0.5);
  assert.ok(Math.abs(matrix[1] - 2 / 3) < 0.00001);
  assert.deepEqual(matrix.slice(2), [-7.5, "none"]);
  const inkColors = el => {
    const css = getComputedStyle(el);
    return [css.color, css.backgroundColor];
  };
  const blue = "rgb(0, 0, 255)", yellow = "rgb(255, 255, 0)";
  assert.deepEqual(await transform.locator("span > span > span").first().evaluate(inkColors), [blue, yellow]);
  assert.notEqual((await transform.evaluate(inkColors))[1], yellow);
  const lines = () => transform.locator("span").evaluateAll(spans =>
    spans.map(el => getComputedStyle(el)).filter(css => css.textDecorationLine !== "none")
      .map(css => [css.textDecorationLine, css.textDecorationStyle]));
  assert.deepEqual(await lines(), [["line-through", "solid"], ["underline", "dashed"]]);
  await checkbox.check();
  assert.ok(await checkbox.isChecked());
  assert.deepEqual(await lines(), [["line-through", "solid"], ["underline", "dashed"]]);
  await transform.click();
  await rendered(page.getByText("Restored"));
  assert.equal(await transform.locator("span").count(), 0);
  assert.equal(await transform.evaluate(el => getComputedStyle(el).letterSpacing), "normal");
  assert.equal(Math.round((await label.boundingBox()).width), width);
  assert.ok(await checkbox.isChecked());

  const shape = page.getByRole("button", {name: "Features", exact: true});
  const example = page.locator("main span[id]").filter({hasText: "AVAV ffi ffi"});
  const widths = [];
  for (const mode of [1, 2, 3, 4, 5, 0]) {
    await shape.click();
    const status = page.getByText(new RegExp("^Features " + mode + " width "));
    await rendered(status);
    const [kerning, ligatures, advance] = await example.evaluate(el => {
      const css = getComputedStyle(el);
      return [css.fontKerning, css.fontVariantLigatures, el.getBoundingClientRect().width];
    });
    const flags = Math.min(mode, 3);
    assert.equal(kerning, flags & 1 ? "normal" : "none");
    assert.equal(ligatures, flags & 2 ? "common-ligatures" : "no-common-ligatures");
    assert.equal(await status.textContent(), "Features " + mode + " width " + Math.round(advance));
    widths[mode] = advance;
  }
  const hasSerif = await page.evaluate(() =>
    new FontFace("LocalSerif", 'local("DejaVu Serif")').load().then(() => true, () => false));
  if (hasSerif) {
    assert.ok(widths[1] < widths[0], widths.join(", "));
    assert.ok(widths[2] < widths[0], widths.join(", "));
    assert.ok(widths[3] < Math.min(widths[1], widths[2]), widths.join(", "));
    // DejaVu Serif shapes each ffi as two glyphs, leaving ten advances.
    assert.equal(widths[4] - widths[3], 40);
    assert.equal(widths[5] - widths[3], -20);
  }

  const linesButton = page.getByRole("button", {name: "Underline", exact: true});
  await example.evaluate(el => {
    el.fontResets = 0;
    el.fontObserver = new MutationObserver(records => {
      for (const record of records) {
        if (!record.oldValue?.includes("font-size: 32px")) el.fontResets++;
      }
    });
    el.fontObserver.observe(el, {attributeFilter: ["style"], attributeOldValue: true});
  });
  const patterns = [["10"], ["10", "01"], ["11110000"]];
  for (let index = 0; index < patterns.length; index++) {
    await linesButton.click();
    await rendered(page.getByText("Underline " + (index + 1), {exact: true}));
    const pattern = ["dotted", "gray", "dashed"][index];
    const run = example.locator(`[data-underline="${pattern}"]`);
    await run.waitFor();
    assert.equal((await example.boundingBox()).width, widths[0]);
    // Inspect the actual painted rows, including the phase of the two
    // staggered rows of UNDERLINE_LOW_GRAY. Ignore fractional edge pixels.
    const png = await run.screenshot({scale: "css"});
    const rows = await page.evaluate(async data => {
      const img = new Image();
      img.src = "data:image/png;base64," + data;
      await img.decode();
      const canvas = document.createElement("canvas");
      canvas.width = img.width;
      canvas.height = img.height;
      const ctx = canvas.getContext("2d");
      ctx.drawImage(img, 0, 0);
      const result = [];
      for (let y = 0; y < img.height; y++) {
        const pixels = ctx.getImageData(0, y, 64, 1).data;
        let row = "";
        for (let x = 0; x < 64; x++) row += pixels[x * 4] < 128 ? "1" : "0";
        if (row.includes("1")) result.push(row);
      }
      return result;
    }, png.toString("base64"));
    const strokes = patterns[index];
    const actual = rows.slice(-strokes.length);
    assert.ok([0, 1].some(offset => strokes.every((pattern, row) =>
      actual[row]?.slice(offset, offset + 56) === pattern.repeat(56 / pattern.length))), actual.join("/"));
    if (index === 1) {
      await page.emulateMedia({forcedColors: "active"});
      assert.equal(await run.evaluate(el => getComputedStyle(el).backgroundImage), "none");
      assert.equal(await run.evaluate(el => getComputedStyle(el).textDecorationLine), "underline");
      await page.emulateMedia({forcedColors: "none"});
    }
  }
  await linesButton.click();
  await rendered(page.getByText("Underline 0", {exact: true}));
  await example.locator("[data-underline]").waitFor({state: "detached"});
  assert.equal(await example.evaluate(el => {
    el.fontObserver.disconnect();
    return el.fontResets;
  }), 0);
  assert.equal(await example.locator("span").count(), 0);

  const colors = page.getByRole("button", {name: "Colors", exact: true});
  const original = await example.evaluate(inkColors);
  const palette = [[blue, yellow], [yellow, blue], ["rgb(0, 0, 0)", yellow],
    ["rgb(255, 255, 255)", "rgb(12, 34, 56)"], ["rgba(40, 60, 80, 0.5)", "rgba(0, 0, 0, 0)"]];
  for (const [index, expected] of palette.entries()) {
    await colors.click();
    await rendered(page.getByText("Colors " + (index + 1), {exact: true}));
    assert.deepEqual(await example.locator("span").evaluate(inkColors), expected);
    assert.deepEqual(await example.evaluate(inkColors), original);
    assert.equal((await example.boundingBox()).width, widths[0]);
  }
  async function captionPixels(mode) {
    await colors.click();
    await rendered(page.getByText("Colors " + mode, {exact: true}));
    assert.equal((await example.boundingBox()).width, widths[0]);
    const run = example.locator(mode === 6 || mode === 13 ? ".caption-ink" : ".caption-fill");
    if (mode >= 10) await run.evaluate(async el => {
      const image = new Image();
      image.src = getComputedStyle(el).backgroundImage.slice(5, -2);
      await image.decode();
      if (image.width !== 2 || image.height !== 2) throw new Error("tile subimage");
    });
    return samplePaint(run);
  }
  async function samplePaint(run) {
    const png = await run.screenshot({scale: "css"});
    return page.evaluate(async data => {
      const img = new Image();
      img.src = "data:image/png;base64," + data;
      await img.decode();
      const canvas = document.createElement("canvas");
      canvas.width = img.width;
      canvas.height = img.height;
      const ctx = canvas.getContext("2d");
      ctx.drawImage(img, 0, 0);
      const redMinusBlue = (x, y) => {
        const pixel = ctx.getImageData(x, y, 1, 1).data;
        return pixel[0] - pixel[2];
      };
      // Sample a background row and the strongest ink near each end.
      let left = 0, right = 0;
      for (let y = 0; y < img.height; y++) {
        for (let x = 0; x < 24; x++) left = Math.max(left, redMinusBlue(x, y));
        for (let x = 96; x < img.width; x++) right = Math.min(right, redMinusBlue(x, y));
      }
      const rgb = x => [...ctx.getImageData(x, 3, 1, 1).data].slice(0, 3);
      return {left, right, row: [1, 32, 64, 96].map(x => redMinusBlue(x, 3)),
        samples: [1, 16, 32, 66, 96].map(rgb)};
    }, png.toString("base64"));
  }
  const gradientInk = await captionPixels(6);
  assert.ok(gradientInk.left > 200 && gradientInk.right < -200, JSON.stringify(gradientInk));
  const glyphs = example.locator(".caption-ink");
  await page.emulateMedia({forcedColors: "active"});
  assert.equal(await glyphs.evaluate(el => getComputedStyle(el).backgroundImage), "none");
  assert.notEqual((await glyphs.evaluate(inkColors))[0], "rgba(0, 0, 0, 0)");
  await page.emulateMedia({forcedColors: "none"});
  const reflected = await captionPixels(7);
  assert.ok(reflected.row.every((v, i) => (i % 2 ? -v : v) > 200), JSON.stringify(reflected));
  const diagonal = await captionPixels(8);
  assert.ok(diagonal.row[0] < -200 && diagonal.row[3] > 200, JSON.stringify(diagonal));
  await colors.click();
  await rendered(page.getByText("Colors 9", {exact: true}));
  assert.equal((await example.locator("span").evaluate(inkColors))[1], yellow);
  const tile = await captionPixels(10);
  assert.ok(tile.row.every((v, i) => (i % 2 ? v : -v) > 200), JSON.stringify(tile));
  const updated = await captionPixels(11);
  assert.ok(updated.row[1] > 110 && updated.row[1] < 145, JSON.stringify(updated));
  const reversed = await captionPixels(12);
  assert.ok(reversed.row.every((v, i) => (i % 2 ? -v : v) > 200), JSON.stringify(reversed));
  const tiledInk = await captionPixels(13);
  assert.ok(tiledInk.left > 200 && tiledInk.right < -200, JSON.stringify(tiledInk));
  await colors.click();
  await rendered(page.getByText("Colors 0", {exact: true}));
  assert.equal(await example.locator("span").count(), 0);
  assert.deepEqual(await example.evaluate(inkColors), original);

  const shades = page.getByRole("button", {name: "Shades"});
  for (const mode of [1, 2, 3, 4, 5, 0]) {
    await shades.click();
    await rendered(page.getByText("Shades " + mode, {exact: true}));
    assert.equal((await example.boundingBox()).width, widths[0]);
    if (!mode) break;
    const run = example.locator(mode === 5 ? ".caption-ink" : ".caption-fill");
    await run.evaluate(async el => {
      const image = new Image();
      image.src = getComputedStyle(el).backgroundImage.slice(5, -2);
      await image.decode();
    });
    const {left, right, samples} = await samplePaint(run);
    if (mode === 5) {
      assert.ok(left > 175 && right < -200);
      continue;
    }
    const [start, middle, center, end, next] = samples;
    const details = JSON.stringify(samples);
    if (mode === 4) {
      assert.ok(start[2] > 210 && center[0] > 210 && end[2] > 230, details);
    } else {
      assert.ok(start[0] > 210 && center[1] > 210, details);
      assert.ok(mode === 3 ? end[0] > 210 : end[2] > 210, details);
      assert.ok(mode === 1 ? next[2] > 230 : next[1] > 210, details);
      if (mode === 2) assert.ok(middle[0] > 160 && middle[1] > 160, details);
    }
  }
  assert.equal(await example.locator("span").count(), 0);
}

async function transfer(page) {
  const source = page.getByRole("button", { name: "Drag text" });
  const target = page.getByText("Drop here", { exact: true });
  await source.dragTo(target);
  await page.getByText("Local Drag me").waitFor();
  await target.evaluate(el => {
    const dataTransfer = new DataTransfer();
    dataTransfer.setData("text/plain", "外部😀");
    el.dispatchEvent(new DragEvent("drop", { dataTransfer, bubbles: true, cancelable: true }));
  });
  await page.getByText("External 外部😀").waitFor();
  const paste = page.getByRole("button", { name: "Paste local" });
  await paste.click();
  await page.getByText("Clipboard Second 1/1").waitFor();
  const field = page.getByRole("textbox", { name: "Payload" });
  await field.fill("再利用");
  await source.click();
  await page.getByText("Copied").waitFor();
  await field.fill("");
  await paste.click();
  await page.getByText("Clipboard 再利用 1/1").waitFor();
}

async function input(page) {
  const field = page.getByRole("textbox", { name: "Input" });
  await field.evaluate(el => {
    el.dispatchEvent(new CompositionEvent("compositionstart"));
    el.dispatchEvent(new CompositionEvent("compositionupdate", { data: "に" }));
  });
  await page.getByText("に committed 0 edits 0").waitFor();
  await field.evaluate(el => {
    el.value = "A日😀";
    el.setSelectionRange(4, 4);
    el.dispatchEvent(new CompositionEvent("compositionend", { data: "日😀" }));
  });
  await page.getByText("日😀 committed 3 edits 1").waitFor();
  await field.press("Shift+Enter");
  await page.getByText("Enter 1 A日😀", {exact: true}).waitFor();
  await field.press("Enter");
  await page.getByText("Enter 0 A日😀", {exact: true}).waitFor();
  await page.getByRole("button", { name: "Disable" }).click();
  await page.getByText("Disabled").waitFor();
}

async function keys(page) {
  const active = name => page.waitForFunction(expected =>
    document.activeElement.getAttribute("aria-label") === expected, name);
  await active("First");
  await page.keyboard.press("F3");
  await page.getByText("Blocked F3", {exact: true}).waitFor();
  await active("First");
  await page.keyboard.press("F3");
  await page.getByText("Outer cycle", {exact: true}).waitFor();
  await page.keyboard.press("F4");
  await page.getByText("Inner cycle", {exact: true}).waitFor();
  await active("First");
  const toggle = page.getByRole("button", {name: "Toggle"});
  await toggle.click();
  await page.getByText("Traversal off", {exact: true}).waitFor();
  await active("First");
  await page.keyboard.press("Tab");
  await page.getByText("Tab delivered", {exact: true}).waitFor();
  for (const [modifier, label] of [["Control", "Stopped"], ["Shift", "Consumed"], ["Alt", "Post"]]) {
    await page.keyboard.press(modifier + "+Enter");
    await page.getByText(label + " Enter", {exact: true}).waitFor();
  }
  await active("First");
  await page.keyboard.press("Enter");
  await page.getByText("Submit 1", {exact: true}).waitFor();
  await toggle.click();
  await page.getByText("Traversal on", {exact: true}).waitFor();
  await active("First");
  await page.keyboard.press("Tab");
  await page.keyboard.type("abc");
  assert.equal(await page.getByRole("textbox", {name: "First"}).inputValue(), "abc");
  await page.keyboard.press("Enter");
  await active("Second");
  await page.keyboard.press("F7");
  await page.getByText("Post F7", {exact: true}).waitFor();
  await page.keyboard.press("Enter");
  await page.keyboard.down("Shift");
  await page.keyboard.down("F2");
  await active("Second");
  await page.keyboard.up("F2");
  await active("First");
  await page.keyboard.up("Shift");
  await page.getByRole("button", {name: "Reset"}).click();
  await page.getByText("Reset 1", {exact: true}).waitFor();
  await active("First");
  await page.keyboard.press("Enter");
  await page.getByText("Submit 2", {exact: true}).waitFor();
  await page.keyboard.press("Tab");
  await active("Second");
  await page.keyboard.press("Shift+Tab");
  await active("First");
}

async function provider(page) {
  const active = name => page.waitForFunction(expected =>
    document.activeElement.textContent === expected, name);
  await active("Start");
  for (const target of ["B", "A", "End"]) {
    await page.keyboard.press("Tab");
    await active(target);
  }
  for (const target of ["A", "B", "Start"]) {
    await page.keyboard.press("Shift+Tab");
    await active(target);
  }
  for (const [label, first] of [["Natural", "A"], ["Reverse", "B"]]) {
    await page.getByRole("button", {name: "Toggle order"}).click();
    await page.getByText(label, {exact: true}).waitFor();
    await active("Start");
    await page.keyboard.press("Tab");
    await active(first);
  }
}

async function focus(page) {
  const field = name => page.getByRole("textbox", { name });
  const active = name => field(name).evaluate(el => document.activeElement === el);
  await page.getByText("First +L", { exact: true }).waitFor();
  assert(await active("First"));
  assert.equal(await field("Skip").evaluate(el => el.tabIndex), -1);
  await page.keyboard.press("Tab");
  await page.getByText("First to Last", { exact: true }).waitFor();
  assert(await active("Last"));
  await page.getByRole("button", { name: "Move" }).click();
  await page.getByText("First +L-L+R-R", { exact: true }).waitFor();
  assert(await active("First"));
  const press = async (key, target) => {
    await page.keyboard.press(key);
    await page.waitForFunction(name => {
      const el = document.activeElement;
      return (el.getAttribute("aria-label") || el.textContent) === name;
    }, target);
  };
  await press("Tab", "Last");
  await press("Shift+Tab", "First");
  await press("Enter", "Move");
  await press("Tab", "First");
  await press("Shift+Tab", "Move");
  await press("Shift+Tab", "Last");
  // JDK-6201156. At the window root, use the policy's default control.
  await field("Last").fill("up");
  await press("Enter", "First");
  await press("Tab", "Last");
  await field("Last").fill("Last");
  await press("Enter", "Move");
  // Activating Move again clears the policy and restores DOM order.
  await press("Enter", "Last");
  await press("Tab", "First");
  for (const command of ["hide", "dispose", "override", "disable"]) {
    await field("Last").fill(command);
    await press("Enter", "Done");
    await press("Enter", command === "override" ? "First" : "Last");
  }
  await page.getByText("Last", {exact: true}).waitFor();
  const box = await field("Skip").boundingBox();
  await page.mouse.move(box.x + 10, box.y + box.height / 2);
  await page.mouse.down();
  await page.mouse.move(box.x - 10, box.y + box.height / 2);
  await page.getByText("Dragged outside", { exact: true }).waitFor();
  await page.mouse.up();
  assert(!(await active("Skip")));
  const x = box.x + 8, y = box.y + box.height / 2;
  await page.mouse.move(x, y);
  await page.mouse.down();
  await page.mouse.move(x + 22, y, {steps: 3});
  await page.mouse.up();
  await page.mouse.click(x, y);
  await page.getByText("Click 1", {exact: true}).waitFor({timeout: 5000});
  await page.mouse.click(x, y);
  await page.getByText("Click 2", {exact: true}).waitFor({timeout: 5000});
}

async function events(page) {
  const field = page.getByRole("textbox", { name: "Sample" });
  const change = page.getByRole("button", { name: "Change" });
  let expected = "size move";
  // The initial layout callback updates the label without any user input.
  await page.getByText(expected, { exact: true }).waitFor();
  // The button has no local mouse listener.
  await change.click({button: "middle"});
  await page.getByText("Observed middle 1", {exact: true}).waitFor();
  await field.fill("Kept");
  for (const suffix of ["size move", "hide", "show", "stopped"]) {
    await change.click();
    expected += " " + suffix;
    await page.getByText(expected, { exact: true }).waitFor();
    if (suffix === "hide") {
      await field.waitFor({ state: "hidden" });
    } else {
      assert.equal(await field.inputValue(), "Kept");
      const bounds = await field.evaluate(el => [el.offsetLeft, el.offsetTop, el.offsetWidth, el.offsetHeight]);
      assert.deepEqual(bounds, [24, 70, suffix === "stopped" ? 210 : 180, 36]);
    }
  }
  const toggle = page.getByRole("button", {name: "Live resize"});
  const grip = page.locator('section [data-edge="se"]');
  const expect = text => page.getByText(text, {exact: true}).waitFor();
  async function startResize() {
    const box = await grip.boundingBox();
    const x = box.x + box.width / 2, y = box.y + box.height / 2;
    await page.mouse.move(x, y);
    await page.mouse.down();
    return (dx, dy) => page.mouse.move(x + dx, y + dy, {steps: 4});
  }
  await toggle.click();
  await expect("Live");
  let move = await startResize();
  await move(40, 20);
  await expect("Size 700x240");
  await move(60, 30);
  await expect("Size 720x250");
  await move(80, 40);
  await page.mouse.up();
  await expect("Size 740x260");

  // Losing capture after a live update restores both Java and HTML bounds.
  move = await startResize();
  await move(-30, -10);
  await expect("Size 710x250");
  await grip.evaluate(el => el.releasePointerCapture(1));
  await page.mouse.up();
  await expect("Size 740x260");
  assert.equal((await page.locator("section").boundingBox()).width, 740);

  await toggle.click();
  await expect("On release");
  move = await startResize();
  await move(-80, -40);
  await page.evaluate(() => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve))));
  assert(await page.getByText("On release", {exact: true}).isVisible());
  await page.mouse.up();
  await expect("Size 660x220");
}

async function direction(page) {
  const field = name => page.getByRole("textbox", { name }).boundingBox();
  const label = text => page.getByText(text, { exact: true }).boundingBox();
  const near = (a, b) => assert(Math.abs(a - b) < 1, a + " vs " + b);
  const toggle = page.getByRole("button", { name: "Switch" });
  let expected;
  for (const dir of ["", "rtl", "ltr"]) {
    if (dir) await toggle.click();
    await page.waitForFunction(value => {
      const box = document.querySelector(".gridbag");
      return box?.parentElement.dir === value && box.style.gridTemplateColumns;
    }, dir);
    const a = await field("Alpha"), b = await field("Beta");
    if (expected) {
      const title = await page.locator("section h2").textContent();
      const match = /^Grid (\d+)x(\d+) @ (-?\d+),(-?\d+) \[(\d+)\] Alpha (-?\d+),(-?\d+) (\d+)x(\d+)$/.exec(title);
      assert(match, title);
      // CSS positions can be fractional. AWT returns whole pixels.
      expected.forEach((n, i) => near(Number(match[i + 1]), n));
    }
    const box = await page.locator(".gridbag").boundingBox();
    expected = [a.width + 10, a.height + 6, Math.min(a.x, b.x) - box.x - 5,
      a.y - box.y - 3, dir === "rtl" ? 1 : 0, a.x - box.x, a.y - box.y, a.width, a.height];
    const early = await label("Early"), late = await label("Late");
    const start = await label("Start"), west = await label("West");
    near(early.y + 12, late.y + 26);
    // The label and button inherit the same font but have different borders.
    const textTop = el => {
      const range = document.createRange();
      range.selectNodeContents(el);
      return range.getBoundingClientRect().top;
    };
    const nameTop = await page.getByText("Name", { exact: true }).evaluate(textTop);
    assert(Math.abs(nameTop - await toggle.evaluate(textTop)) <= 1);
    near(a.width, b.width);
    // The equivalent OpenJDK Panel has 278 or 538 usable pixels after
    // the frame border. Each field has five pixels of inset on each side.
    near(a.width, dir === "rtl" ? 259 : 129);
    if (dir === "rtl") {
      assert(a.x > b.x && a.width > 210);
      near(start.x + start.width, a.x + a.width);
      near(west.x, b.x);
      near(early.x + early.width, a.x + a.width);
      near(late.x, b.x);
    } else {
      assert(a.x < b.x && a.width >= 70 && a.width < 210);
      near(start.x, a.x);
      near(west.x, a.x);
      near(early.x, a.x);
      near(late.x + late.width, b.x + b.width);
    }
  }
}

async function embeddedApplet(page) {
  const view = page.frameLocator("iframe");
  await view.locator('canvas[width="360"][height="210"]').waitFor();
  const panel = view.getByRole("region", { name: "Counter" });
  assert.deepEqual(await panel.evaluate(el => [el.offsetWidth, el.offsetHeight]), [360, 210]);
  await page.locator("iframe").evaluate(el => el.width = "432");
  await view.locator('canvas[width="432"][height="210"]').waitFor();
  assert.equal(await panel.evaluate(el => el.offsetWidth), 432);
}

async function applet(page) {
  await page.locator('canvas[width="640"][height="360"]').waitFor();
  await page.setViewportSize({ width: 540, height: 300 });
  await page.locator('canvas[width="540"][height="300"]').waitFor();
  const panel = page.getByRole("region", { name: "Counter" });
  assert.deepEqual(await panel.boundingBox(), {x: 0, y: 0, width: 540, height: 300});
  assert.equal(await panel.getAttribute("aria-description"), "Count clicks and draw a square");
  const button = panel.getByRole("button", { name: "Count" });
  const pixel = () => page.locator("canvas").evaluate(canvas =>
    Array.from(canvas.getContext("2d").getImageData(22, 73, 1, 1).data));
  assert.deepEqual(await pixel(), [255, 0, 0, 255]);
  await button.press("Space");
  await page.getByText("Count 1").waitFor();
  assert.deepEqual(await pixel(), [0, 0, 255, 255]);
  assert(await button.evaluate(e => e === document.activeElement));
  await button.press("Shift+Tab");
  await page.getByText("Focus true").waitFor();
  await panel.click({ position: { x: 22, y: 73 } });
  await page.getByText("Click 22,73 button 1").waitFor();
  await panel.press("k");
  await page.getByText("Typed k").waitFor();
}

async function main(page) {
  const frame = page.locator("main > section");
  await page.setViewportSize({width: 900, height: 600});
  assert.deepEqual(await frame.boundingBox(), {x: 0, y: 0, width: 500, height: 140});
  assert.equal(await page.locator("main").evaluate(el => getComputedStyle(el).backgroundColor), "rgb(255, 255, 255)");
  await page.setViewportSize({width: 380, height: 110});
  assert.deepEqual(await frame.boundingBox(), {x: 0, y: 0, width: 500, height: 140});
  assert.deepEqual(await page.locator("main").evaluate(el => [el.scrollWidth, el.scrollHeight]), [500, 140]);
  await page.setViewportSize({width: 1000, height: 700});
  assert.deepEqual(await frame.boundingBox(), {x: 0, y: 0, width: 500, height: 140});
  await page.getByRole("textbox", { name: "Greeting" }).fill("hello 世界");
  await page.getByRole("checkbox", { name: "Uppercase" }).check();
  await page.getByRole("button", { name: "Apply" }).click();
  await page.getByText("HELLO 世界").waitFor();
  // Queue a text edit and a toggle in one turn. The text response must
  // never roll back the checkbox, even transiently.
  await page.getByRole("button", {name: "Apply"}).evaluate(apply => {
    const box = document.querySelector("input[type=checkbox]");
    const field = document.querySelector("input:not([type])");
    const checked = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "checked");
    window.reverted = false;
    Object.defineProperty(box, "checked", {
      get() { return checked.get.call(this); },
      set(value) {
        if (value) window.reverted = true;
        checked.set.call(this, value);
      }
    });
    field.value = "second";
    field.dispatchEvent(new Event("change"));
    box.click();
    apply.click();
  });
  await page.getByText("second", { exact: true }).waitFor();
  assert.equal(await page.evaluate(() => window.reverted), false);
  assert.equal(await page.locator("canvas").count(), 0);
}

async function paintwheel(page) {
  const pixel = (x, y) => page.locator("canvas").evaluate((canvas, [px, py]) =>
    Array.from(canvas.getContext("2d").getImageData(px, py, 1, 1).data), [x, y]);
  assert.deepEqual(await pixel(25, 25), [255, 0, 0, 255]);
  assert.deepEqual(await pixel(5, 5), [240, 240, 240, 255]);
  await page.getByRole("button", { name: "Toggle" }).click();
  await page.getByText("Badge 2", { exact: true }).waitFor();
  assert.deepEqual(await pixel(25, 25), [0, 0, 255, 255]);
  assert.deepEqual(await pixel(5, 5), [240, 240, 240, 255]);
  const ink = page.getByRole("button", {name: "Ink", exact: true});
  await ink.click();
  await page.getByText("Ink drawn", {exact: true}).waitFor();
  assert.deepEqual(await pixel(61, 21), [0, 255, 0, 255]);
  assert.deepEqual(await pixel(65, 21), [255, 0, 255, 255]);
  await page.getByRole("button", { name: "Clear" }).click();
  await page.getByText("Cleared", { exact: true }).waitFor();
  await ink.click();
  await page.getByText("Ink added", {exact: true}).waitFor();
  assert.deepEqual(await pixel(69, 21), [0, 255, 0, 255]);
  assert.deepEqual(await pixel(61, 21), [0, 255, 0, 255]);
  assert.deepEqual(await pixel(25, 25), [0, 0, 0, 0]);
  assert.deepEqual(await pixel(5, 5), [240, 240, 240, 255]);
  const board = page.getByRole("img", {name: "Board"});
  assert.equal(await board.getAttribute("aria-description"), "Patch canvas board");
  const box = await board.boundingBox();
  await page.mouse.move(box.x + 45, box.y + 35);
  await page.mouse.wheel(0, 200);
  await page.getByText(/^Wheel 2 units 6 type 0 at /).waitFor();
  assert.deepEqual(await pixel(85, 25), [0, 180, 0, 255]);
  assert.deepEqual(await pixel(5, 5), [240, 240, 240, 255]);
  // Ten one-pixel deltas share a frame. The remaining 90 pixels arrive later.
  await board.evaluate(el => {
    for (let i = 0; i < 10; i++) el.dispatchEvent(new WheelEvent("wheel", {deltaY: 1}));
  });
  await page.getByText(/^Wheel 0 units 0 type 0 at .* precise 0\.1$/).waitFor();
  await board.dispatchEvent("wheel", {deltaY: 90});
  await page.getByText(/^Wheel 1 units 3 type 0 at .* precise 0\.9$/).waitFor();
  await board.dispatchEvent("wheel", {deltaMode: 2, deltaY: -2});
  await page.getByText(/^Wheel -2 units -2 type 1 at /).waitFor();
  await page.getByRole("button", { name: "Detach" }).click();
  await board.waitFor({state: "detached"});
  await page.getByRole("button", { name: "Attach" }).click();
  await page.getByText("Attached", {exact: true}).waitFor();
  assert.deepEqual(await pixel(61, 21), [240, 240, 240, 255]);
  assert.deepEqual(await pixel(5, 5), [240, 240, 240, 255]);
  assert.deepEqual(await pixel(25, 25), [0, 0, 0, 0]);
  assert.deepEqual(await pixel(85, 25), [0, 180, 0, 255]);
  assert.deepEqual(await pixel(14, 100), [0, 255, 0, 255]);
  assert.deepEqual(await pixel(14, 101), [255, 0, 0, 255]);
  assert.deepEqual(await pixel(14, 102), [255, 0, 255, 255]);
  assert.deepEqual(await pixel(14, 103), [255, 0, 255, 255]);
  assert.deepEqual(await pixel(14, 104), [128, 0, 127, 255]);
  assert.deepEqual(await pixel(10, 104), [240, 240, 240, 255]);
  assert.deepEqual(await pixel(11, 104), [240, 240, 240, 255]);
  assert.deepEqual(await pixel(12, 107), [0, 255, 0, 255]);
  assert.deepEqual(await pixel(10, 105), [0, 0, 255, 255]);
  assert.deepEqual(await pixel(10, 107), [0, 0, 255, 255]);
  assert.deepEqual(await pixel(15, 106), [100, 100, 100, 255]);
  assert.deepEqual(await pixel(11, 109), [0, 0, 255, 255]);
  assert.deepEqual(await pixel(14, 110), [128, 0, 127, 255]);
  assert.deepEqual(await pixel(17, 110), [255, 0, 0, 255]);
  await page.setViewportSize({width: 900, height: 600});
  await page.waitForFunction(() => lastViewport === "900x600");
  await page.getByRole("button", { name: "Timer" }).click();
  await page.getByText("Scheduled 900x600", {exact: true}).waitFor();
  await page.waitForFunction(() => {
    const ctx = document.querySelector("canvas").getContext("2d");
    return ctx.getImageData(136, 21, 1, 1).data[2] === 255;
  });
  assert.deepEqual(await pixel(111, 21), [255, 0, 0, 255]);
  assert.deepEqual(await pixel(136, 21), [0, 0, 255, 255]);
}

async function menuaccess(page) {
  const summary = page.locator("summary");
  assert.equal(await summary.textContent(), "File");
  assert.equal(await summary.getAttribute("aria-label"), "File operations");
  assert.equal(await summary.getAttribute("aria-description"), "Commands for files");
  await summary.press("Enter");
  await page.getByRole("button", {name: "Save", exact: true}).waitFor();
  await summary.press("Enter");
  await page.getByRole("navigation", { name: "Main menu" }).waitFor();
  await page.getByRole("combobox", { name: "Theme" }).waitFor();
  await page.getByRole("button", { name: "Trigger" }).click();
  await page.getByText("Saved 1 Save", { exact: true }).waitFor();
}

async function check(browser, kind, test) {
  const server = spawn(cli, ["run", "--listen=127.0.0.1:0", join(work, kind + ".wasm")],
    { stdio: ["ignore", "inherit", "pipe"] });
  const exit = once(server, "exit");
  try {
    const lines = createInterface({ input: server.stderr });
    lines.on("line", line => console.error(line));
    const [line] = await Promise.race([once(lines, "line"), exit]);
    const url = String(line).match(/http:\/\/127\.0\.0\.1:\d+\//)?.[0];
    assert(url, "missing listener URL");
    const page = await browser.newPage();
    const errors = [];
    page.on("pageerror", error => errors.push(error.message));
    const embedded = test === embeddedApplet;
    if (embedded) {
      await page.route(url + "host", route => route.fulfill({
        contentType: "text/html", body: '<iframe src="/" width="360" height="210"></iframe>'
      }));
    }
    if (kind === "applet") await page.setViewportSize({width: 640, height: 360});
    await page.goto(embedded ? url + "host" : url);
    const display = embedded ? page.frameLocator("iframe") : page;
    if (kind !== "session") await display.locator("button:visible").first().waitFor({ timeout: 120000 });
    page.setDefaultTimeout(10000);
    await test(page);
    assert.deepEqual(errors, []);
    await page.close();
    console.log("PASS browser DOM", embedded ? "iframe" : kind);
  } finally {
    server.kill();
    await exit;
  }
}

(async () => {
  const browser = await chromium.launch({ executablePath: process.env.UNJW_CHROMIUM });
  try {
    if (process.argv[4] === "session") {
      await check(browser, "frames", frames);
      await check(browser, "input", input);
      await check(browser, "text", text);
      await check(browser, "actions", actions);
      await check(browser, "menuaccess", menuaccess);
      await check(browser, "styles", styles);
      await check(browser, "transfer", transfer);
      await check(browser, "keys", keys);
      await check(browser, "provider", provider);
      await check(browser, "applet", applet);
      await check(browser, "applet", embeddedApplet);
      await check(browser, "focus", focus);
      await check(browser, "pointer", pointer);
      await check(browser, "buffers", buffers);
      await check(browser, "windowstate", windowstate);
      await check(browser, "windowfocus", windowfocus);
      await check(browser, "weakframes", weakWindows);
      await check(browser, "windowinput", windowinput);
      await check(browser, "windowstack", windowstack);
      await check(browser, "events", events);
      await check(browser, "paintwheel", paintwheel);
      await check(browser, "synclayout", async page => {
        await page.getByRole("button", {name: "Measure"}).click();
        await page.getByText(/^Measured 598 at /).waitFor();
        const box = await page.getByRole("button", {name: "Measure"}).boundingBox();
        await page.getByText(`Measured 598 at ${Math.round(box.x)},${Math.round(box.y)}`, {exact: true}).waitFor();
      });
      await check(browser, "controls", controls);
      await check(browser, "cards", cards);
      await check(browser, "direction", direction);
      await check(browser, "menus", menus);
      await check(browser, "gridbag", gridbag);
      await check(browser, "cardlayout", async page => {
        const button = name => page.getByRole("button", {name});
        for (const [from, to] of [["Next", "Back"], ["Back", "Next"], ["Jump", "Back"]]) {
          await button(from).click();
          await button(to).waitFor();
          assert.equal(await page.locator(".card > button:visible").count(), 1);
        }
      });
      await check(browser, "menubar", menubar);
      await check(browser, "layouts", async page => {
        const box = text => page.getByText(text, {exact: true}).boundingBox();
        const change = page.getByRole("button", {name: "Two columns"});
        const first = await box("First");
        assert.ok((await box("Start edge")).x < first.x);
        assert.equal(await box("West edge"), null);
        assert.equal(first.y, (await box("Third")).y);
        assert.ok((await box("Fourth")).y > first.y);
        assert.ok((await box("Waiting")).y < first.y);
        assert.ok((await change.boundingBox()).y > (await box("Fifth")).y);
        assert.equal(await page.locator(".grid").evaluate(n => getComputedStyle(n).gap), "6px 8px");
        await change.click();
        await page.getByText("Changed").waitFor();
        await page.waitForFunction(() => getComputedStyle(document.querySelector(".grid")).columnGap === "12px");
        const gridBox = await page.locator(".grid").boundingBox();
        assert.ok((await box("Start edge")).x >= gridBox.x + gridBox.width);
        assert.ok((await box("West edge")).x < gridBox.x);
        assert.equal((await box("First")).y, (await box("Second")).y);
        assert.ok((await box("Third")).y > (await box("First")).y);
        assert.ok((await box("Fifth")).y > (await box("Third")).y);
        await page.getByRole("button", {name: "Custom"}).click();
        await page.getByText("Steps").waitFor();
        const placed = page.getByText("First", {exact: true});
        await page.waitForFunction(el => el.offsetWidth === 80 + Math.floor(el.parentElement.offsetWidth / 4),
          await placed.elementHandle());
        const start = await box("First");
        const end = await box("Fifth");
        assert.deepEqual([end.x - start.x, end.y - start.y, start.height], [36, 104, 21]);
        await page.getByRole("button", {name: "Widen"}).click();
        await page.waitForFunction(([el, width]) => el.offsetWidth === width + 30,
          [await placed.elementHandle(), start.width]);
        await page.getByRole("button", {name: "Widen"}).click();
        await page.getByText("Overlapping", {exact: true}).waitFor();
        const topLabel = () => placed.evaluate(el => {
          const r = el.getBoundingClientRect();
          return document.elementFromPoint(r.x + 5, r.y + 5).textContent;
        });
        assert.equal(await topLabel(), "First");
        await page.getByRole("button", {name: "Reorder"}).click();
        await page.getByText("Reordered", {exact: true}).waitFor();
        assert.equal(await topLabel(), "Second");
        assert.equal(await placed.evaluate(el => el.parentElement.lastElementChild === el), true);
      });
      await check(browser, "main", main);
      for (const kind of ["counter", "counterApplet"]) {
        await check(browser, kind, async page => {
          if (kind === "counter") {
            const {x, y, width, height} = await page.locator("section").boundingBox();
            assert.deepEqual([x, y, width, height], [47, 31, 340, 160]);
          }
          const panel = page.locator("div:has(> button) > canvas.backdrop");
          await panel.waitFor();
          assert.equal(await panel.getAttribute("aria-hidden"), "true");
          const badge = async () => {
            // The label can change the panel's preferred width. Wait for
            // the server to repaint with the resulting measured bounds.
            await page.waitForFunction(() => {
              const c = document.querySelector("div:has(> button) > canvas.backdrop");
              return c && c.width === c.parentNode.offsetWidth && c.height === c.parentNode.offsetHeight;
            });
            return panel.evaluate(c => Array.from(c.getContext("2d").getImageData(1, 1, 1, 1).data));
          };
          assert.deepEqual(await badge(), [255, 0, 0, 255]);
          if (kind === "counterApplet") {
            await page.setViewportSize({width: 580, height: 310});
            await page.waitForFunction(() => {
              const c = document.querySelector("[data-applet] > canvas.backdrop");
              return c?.width === 580 && c.height === 310 &&
                c.getContext("2d").getImageData(579, 309, 1, 1).data[1] === 255;
            });
          }
          const button = page.getByRole("button", {name: "Increment"});
          await button.click();
          await page.getByText("Count 1").waitFor();
          assert.deepEqual(await badge(), [0, 0, 255, 255]);
          await button.press("Enter");
          await page.getByText("Count 2").waitFor();
          if (kind === "counter") {
            const close = page.getByRole("button", {name: "Close", exact: true});
            await close.click();
            await page.getByText("Close again", {exact: true}).waitFor();
            await close.click();
            await page.getByText("Application finished.", {exact: true}).waitFor();
          }
        });
      }
      return await check(browser, "session", async page => {
        await page.getByText("Application finished.", { exact: true }).waitFor({ timeout: 120000 });
        assert.deepEqual(await page.evaluate(() => performance.getEntriesByType("resource")
          .filter(entry => entry.name.endsWith(".wasm"))), []);
      });
    }
    for (const [name, test] of Object.entries({ main, controls, applet, menus, frames, windowstate, windowfocus, weakframes: weakWindows, windowinput, windowstack, cards, gridbag, direction, events, focus, provider, keys, transfer, input, styles, actions, text, menuaccess, paintwheel })) {
      await check(browser, name, test);
      if (name === "applet") await check(browser, name, embeddedApplet);
    }
  } finally {
    await browser.close();
  }
})().catch(error => {
  console.error(error);
  process.exitCode = 1;
});
