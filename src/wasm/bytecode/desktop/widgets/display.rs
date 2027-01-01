//! Emit a server-side render and dispatch loop around a browser entry.
//! A render pass and an input pass traverse the same visible component tree.
use super::*;
use crate::wasm::{archive_runtime::Import, bytecode::arrays::ARRAY_HEAP};

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) struct Display {
    pub focus: u32,
    pub request_focus: u32,
    pub focus_cause: u32,
    pub focus_target: u32,
    pub restoring_focus: u32,
    pub auto_focus_window: u32,
    pub browser_activation: u32,
    pub track_focus: u32,
    pub custom_order: u32,
    pub custom_keys: u32,
    pub gesture: u32,
    pub drag: u32,
    pub roots: u32,
    pub windows: u32,
    pub window_count: u32,
    pub active: u32,
    next_id: u32,
    frame: u32,
    pub measuring: u32,
    pub rendering: u32,
    pub dispatching: u32,
    pub(super) events: event_queue::Context,
    pub group_id: u32,
    head: u32,
    tail: u32,
    pub(super) applet_root: u32,
    pub applet: bool,
}

const NO_ARRAY: W<'static> = W::RefNull(ARRAY_HEAP);

impl Display {
    pub(in crate::wasm::bytecode) fn new<R: Read + Seek>(l: &mut Linker<R>, applet: bool) -> Self {
        let class = l.classes.load_builtin(COMPONENT);
        let gesture = l.classes.load_builtin(Builtin::Desktop(DragGestureEvent));
        let drag = l.classes.load_builtin(Builtin::Desktop(DragSourceContext));
        Self {
            focus: l.global(Value::Ref(class)),
            request_focus: l.global(Value::Ref(class)),
            focus_cause: l.global(Value::Ref(crate::wasm::bytecode::classes::OBJECT)),
            focus_target: l.global(Value::Ref(class)),
            restoring_focus: l.global(Value::Int),
            auto_focus_window: l.global(Value::Ref(class)),
            browser_activation: l.global(Value::Ref(class)),
            track_focus: l.global(Value::Int),
            custom_order: l.global(Value::Int),
            custom_keys: l.global(Value::Int),
            gesture: l.global(Value::Ref(gesture)),
            drag: l.global(Value::Ref(drag)),
            roots: l.global(Value::Ref(class)),
            windows: l.global(Value::Ref(crate::wasm::bytecode::classes::OBJECT)),
            window_count: l.global(Value::Int),
            active: l.global(Value::Ref(class)),
            next_id: l.global(Value::Int),
            frame: l.global(Value::Int),
            measuring: l.global(Value::Int),
            rendering: l.global(Value::Int),
            dispatching: l.global(Value::Int),
            events: event_queue::Context::new(l),
            group_id: l.global(Value::Int),
            head: l.global(Value::Ref(crate::wasm::bytecode::classes::OBJECT)),
            tail: l.global(Value::Ref(crate::wasm::bytecode::classes::OBJECT)),
            applet_root: l.global(Value::Ref(class)),
            applet,
        }
    }

    pub(in crate::wasm::bytecode) fn status<R: Read + Seek>(
        self, l: &mut Linker<R>, c: &mut Vec<W<'static>>,
    ) -> Result<()> {
        // The embedded applet has no Java host stub. Only its own messages
        // belong in this display's status line.
        c.extend([
            W::GlobalGet(self.applet_root), W::LocalGet(0), W::RefEq,
            W::If(BlockType::Empty),
            literal("status\t", l),
            W::LocalGet(1), W::RefIsNull, W::If(BlockType::Result(PAYLOAD)),
            literal("", l), W::Else, W::LocalGet(1), W::End,
            W::Call(l.concatenate_strings(2)),
        ]);
        send(
            virtual_call(Builtin::String, "toCharArray", "()[C", l)?,
            l.import(Import::BrowserExchange),
            c,
        );
        c.push(W::End);
        Ok(())
    }

    // The launcher's receiver is local 0, already constructed but not initialized.
    pub(in crate::wasm::bytecode) fn prepare_applet<R: Read + Seek>(
        self,
        l: &mut Linker<R>,
        c: &mut Vec<W<'static>>,
    ) -> Result<()> {
        let chars = l.classes.load("[C")?;
        let class = l.classes.load_builtin(COMPONENT);
        // A constructor may already have opened a window before applet init.
        put(class, 0, NEXT, W::GlobalGet(self.roots), c);
        c.extend([
            W::LocalGet(0),
            W::GlobalSet(self.roots),
            W::LocalGet(0),
            W::GlobalSet(self.applet_root),
        ]);
        put(l.classes.load_builtin(APPLET), 0, ACTIVE, W::I32Const(1), c);
        c.extend([W::LocalGet(0), W::Call(virtual_call(COMPONENT, "addNotify", "()V", l)?)]);
        let size = l.global(Value::Ref(chars));
        c.extend([
            W::I32Const(2),
            l.new_array(chars),
            W::GlobalSet(size),
            literal("viewport", l),
            W::Call(virtual_call(Builtin::String, "toCharArray", "()[C", l)?),
            W::RefCastNonNull(ARRAY_HEAP),
            NO_ARRAY,
            W::GlobalGet(size),
            W::RefCastNonNull(ARRAY_HEAP),
            W::Call(l.import(Import::BrowserExchange)),
            W::I32Const(2),
            W::I32Eq,
            W::If(BlockType::Empty),
        ]);
        for i in 0..2 {
            c.extend([
                W::LocalGet(0),
                cast(class),
                W::GlobalGet(size),
                cast(chars),
                W::I32Const(i),
                W::ArrayGetU(chars),
                store(class, WIDTH + i as u32),
            ]);
        }
        c.push(W::End);
        Ok(())
    }

    pub(in crate::wasm::bytecode) fn run<R: Read + Seek>(
        self,
        l: &mut Linker<R>,
        c: &mut Vec<W<'static>>,
    ) -> Result<()> {
        if self.applet {
            c.extend([
                W::LocalGet(0),
                W::Call(virtual_call(APPLET, "start", "()V", l)?),
            ]);
            validation::tree(0, l, c)?;
        }
        c.extend([NIL, W::I32Const(0), W::Call(l.browser_loop())]);
        if self.applet {
            put(l.classes.load_builtin(APPLET), 0, ACTIVE, W::I32Const(0), c);
            for method in ["stop", "destroy"] {
                c.extend([
                    W::LocalGet(0),
                    W::Call(virtual_call(APPLET, method, "()V", l)?),
                ]);
            }
            c.extend([
                W::LocalGet(0),
                W::Call(virtual_call(COMPONENT, "removeNotify", "()V", l)?),
            ]);
        }
        Ok(())
    }

    // Parameter 0 is null for the outer loop, or the dialog whose caller
    // must wait. All loops share the component ID counter and root list.
    pub(in crate::wasm::bytecode) fn event_loop<R: Read + Seek>(
        self,
        l: &mut Linker<R>,
    ) -> Result<crate::wasm::bytecode::Body> {
        let mut locals = Vec::new();
        let mut code = Vec::new();
        let c = &mut code;
        let class = l.classes.load_builtin(COMPONENT);
        let chars = l.classes.load("[C")?;
        let exchange = l.import(Import::BrowserExchange);
        let to_chars = virtual_call(Builtin::String, "toCharArray", "()[C", l)?;
        let number = static_call(
            class,
            Builtin::String,
            "valueOf",
            "(I)Ljava/lang/String;",
            l,
        )?;
        // Parameter 1 selects a synchronous validate/doLayout pass.
        let node = 2;
        let buffer = node + 1;
        let listener = node + 2;
        let event = node + 3;
        let next_id = self.next_id;
        let op = node + 4;
        let id = node + 5;
        let visible = node + 6;
        let length = node + 7;
        locals.extend([PAYLOAD; 4]);
        locals.extend([ValType::I32; 4]);
        let current = node + 8;
        let report_index = current + 1;
        locals.extend([PAYLOAD, ValType::I32]);
        let width = report_index + 1;
        let height = width + 1;
        let deadline = height + 1;
        locals.extend([ValType::I32, ValType::I32, ValType::I64]);
        let sequence = deadline + 1;
        let pending = sequence + 1;
        let flags = pending + 1;
        let tracking = flags + 4;
        locals.extend([
            ValType::I32,
            ValType::I32,
            ValType::I32,
            PAYLOAD,
            PAYLOAD,
            ValType::I32,
            ValType::I32,
        ]);
        let focus_tmp = tracking + 1;
        locals.extend([ValType::I32, PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32, ValType::I32]);
        let style_tmp = focus_tmp + 6;
        locals.extend([PAYLOAD; 6]);
        locals.extend([ValType::I32; 2]);
        let entering_modal = locals.len() as u32 + 2;
        locals.push(ValType::I32);

        c.extend([
            W::LocalGet(0),
            W::RefIsNull,
            W::I32Eqz,
            W::LocalSet(entering_modal),
            W::LocalGet(1),
            W::I32Eqz,
            W::If(BlockType::Empty),
            W::I32Const(1),
            W::GlobalSet(self.dispatching),
        ]);
        drain(self, current, l, c)?;
        c.push(W::End);
        c.extend([
            W::GlobalGet(self.roots),
            W::RefIsNull,
            W::I32Eqz,
            W::If(BlockType::Empty),
            W::I32Const(65536),
            l.new_array(chars),
            W::LocalSet(buffer),
            W::Block(BlockType::Empty),
            W::Loop(BlockType::Empty),
            W::I32Const(0),
            W::LocalSet(visible),
            W::LocalGet(op),
            W::I32Eqz,
            W::If(BlockType::Empty),
            W::I64Const(i64::MAX),
            W::LocalSet(deadline),
            W::GlobalGet(self.frame),
            W::I32Const(1),
            W::I32Add,
            W::GlobalSet(self.frame),
            W::LocalGet(1),
            W::I32Eqz,
            W::If(BlockType::Empty),
        ]);
        window::auto_focus(self, node, l, c)?;
        c.extend([
            W::End,
            W::I32Const(1),
            W::GlobalSet(self.rendering),
        ]);
        focus::scan(self, class, node, c);
        c.extend([
            W::End,
            // Render the complete desktop, but start an input pass at
            // the modal dialog so even forged events cannot reach its owner.
            W::GlobalGet(self.roots),
            W::LocalGet(0),
            W::LocalGet(0),
            W::RefIsNull,
            W::LocalGet(op),
            W::I32Eqz,
            W::I32Or,
            W::TypedSelect(PAYLOAD),
            W::LocalSet(node),
            W::Block(BlockType::Empty),
            W::Loop(BlockType::Empty),
            // A callback may have disposed the last peer since the previous pass.
            W::LocalGet(node),
            W::RefIsNull,
            W::BrIf(1),
        ]);
        c.extend([
            W::LocalGet(node), W::Call(virtual_call(COMPONENT, "isVisible", "()Z", l)?),
            W::If(BlockType::Empty),
            W::I32Const(1),
            W::LocalSet(visible),
            W::LocalGet(op),
            W::I32Eqz,
            W::If(BlockType::Empty),
        ]);
        routing::enabled(class, node, events::COMPONENTS, l, c);
        c.extend([
            W::LocalGet(tracking),
            W::I32Or,
            W::LocalSet(tracking),
        ]);
        c.extend([W::LocalGet(entering_modal), W::If(BlockType::Empty)]);
        input::modal_exit(node, event, l, c)?;
        c.push(W::End);
        custom::render(node, listener, tracking, l, c)?;
        assign_id(class, node, next_id, l, c);
        render(class, node, event, number, Some(true), l, c)?;
        send(to_chars, exchange, c);
        field(class, POPUP, node, c);
        c.extend([
            W::RefIsNull,
            W::I32Eqz,
            W::If(BlockType::Empty),
            literal("context\t", l),
        ]);
        field(class, ID, node, c);
        c.extend([W::Call(number), W::Call(l.concatenate_strings(2))]);
        send(to_chars, exchange, c);
        c.push(W::End);
        style::render(node, style_tmp, number, to_chars, exchange, l, c)?;
        drag::render(node, number, to_chars, exchange, l, c);
        canvas::Paint {
            node,
            width,
            height,
            pixels: current,
            graphics: listener,
            frame: self.frame,
            deadline,
            number,
            to_chars,
            exchange,
        }
        .emit(l, c)?;
        frame::render(node, event, number, to_chars, exchange, l, c);
        scroll::render(node, number, to_chars, exchange, l, c);
        controls::render(node, number, to_chars, exchange, l, c);
        options::render(node, length, number, to_chars, exchange, l, c)?;
        field(class, ORIENTATION, node, c);
        c.extend([
            W::LocalTee(event),
            W::RefIsNull,
            W::I32Eqz,
            W::If(BlockType::Empty),
            literal("direction\t", l),
        ]);
        field(class, ID, node, c);
        c.extend([W::Call(number), literal("\tltr", l), literal("\trtl", l)]);
        field(
            l.classes
                .load_builtin(Builtin::Desktop(ComponentOrientation)),
            0,
            event,
            c,
        );
        c.extend([W::I32Const(4), W::I32And, W::TypedSelect(PAYLOAD), W::Call(l.concatenate_strings(3))]);
        send(to_chars, exchange, c);
        c.push(W::End);
        bag::Render {
            node,
            manager: event,
            record: current,
            scratch: listener,
            index: length,
            number,
            to_chars,
            exchange,
        }
        .emit(l, c)?;
        layout::settings(class, node, event, number, l, c);
        c.extend([
            W::LocalTee(event),
            W::RefIsNull,
            W::I32Eqz,
            W::If(BlockType::Empty),
            W::LocalGet(event),
        ]);
        send(to_chars, exchange, c);
        c.push(W::End);
        c.push(W::Else);
        // A second traversal after the final bounds batch lets listeners
        // inspect the updated geometry of all siblings during a callback.
        c.extend([
            W::LocalGet(op),
            W::I32Const(25),
            W::I32Eq,
            W::If(BlockType::Empty),
        ]);
        field(class, events::PENDING, node, c);
        c.extend([W::LocalTee(flags), W::If(BlockType::Empty)]);
        put(class, node, events::PENDING, W::I32Const(0), c);
        events::dispatch(node, flags, l, c)?;
        c.extend([W::End, W::End]);
        measurement::Input {
            node,
            op,
            id,
            buffer,
            length,
            index: report_index,
            pending,
            tmp: event,
        }
        .emit(l, c)?;
        field(class, ID, node, c);
        c.extend([W::LocalGet(id), W::I32Eq, W::If(BlockType::Empty)]);
        c.extend([W::LocalGet(op), W::I32Const(33), W::I32Eq, W::If(BlockType::Empty)]);
        scroll::report(node, chars, buffer, l, c);
        c.push(W::End);
        field(class, DISABLED, node, c);
        c.extend([W::I32Eqz, W::If(BlockType::Empty)]);
        c.extend([
            W::LocalGet(op),
            W::I32Const(20),
            W::I32Eq,
            W::LocalGet(node),
            W::RefTestNonNull(HeapType::Concrete(
                l.classes.load_builtin(Builtin::Desktop(ScrollPane)),
            )),
            W::I32And,
        ]);
        // A browser can report a final scroll after its child was removed.
        field(class, FIRST, node, c);
        c.extend([
            W::RefIsNull,
            W::I32Eqz,
            W::I32And,
            W::If(BlockType::Empty),
            W::LocalGet(node),
        ]);
        for offset in [2, 4] {
            measurement::integer(chars, buffer, None, offset, c);
        }
        c.extend([
            W::Call(virtual_call(
                Builtin::Desktop(ScrollPane),
                "setScrollPosition",
                "(II)V",
                l,
            )?),
            W::End,
        ]);
        // Only an enabled, visible owner may open its attached popup.
        field(class, POPUP, node, c);
        c.extend([
            W::LocalTee(current),
            W::RefIsNull,
            W::I32Eqz,
            W::LocalGet(op),
            W::I32Const(19),
            W::I32Eq,
            W::I32And,
            W::If(BlockType::Empty),
        ]);
        let popup = l.classes.load_builtin(MENU);
        for axis in 0..2 {
            c.extend([
                W::LocalGet(current),
                cast(popup),
                W::LocalGet(buffer),
                cast(chars),
                W::I32Const(2 + axis),
                W::ArrayGetU(chars),
                store(popup, X + axis as u32),
            ]);
        }
        put(popup, current, HIDDEN, W::I32Const(0), c);
        c.push(W::End);
        drag::receive(self, node, op, buffer, length, focus_tmp, l, c)?;
        frame::input(node, op, buffer, event, l, c)?;
        focus::receive(self, node, op, buffer, length, focus_tmp, style_tmp, l, c)?;
        input::receive(node, op, buffer, length, focus_tmp, event, l, c)?;
        canvas::wheel(node, op, buffer, length, l, c)?;
        controls::input(node, op, buffer, l, c)?;
        options::input(node, op, buffer, report_index, l, c)?;
        let checkbox = l.classes.load_builtin(Builtin::Desktop(Checkbox));
        let value = static_call(
            class,
            Builtin::String,
            "valueOf",
            "([CII)Ljava/lang/String;",
            l,
        )?;
        editor::receive(node, op, buffer, length, listener, event, focus_tmp, value, l, c)?;
        c.extend([
            W::LocalGet(node),
            W::RefTestNonNull(HeapType::Concrete(checkbox)),
            W::LocalGet(op),
            W::I32Const(3),
            W::I32Eq,
            W::I32And,
            W::If(BlockType::Empty),
            W::LocalGet(node),
            W::LocalGet(buffer),
            W::I32Const(2),
            W::LocalGet(length),
            W::I32Const(2),
            W::I32Sub,
            W::Call(value),
            literal("true", l),
            W::Call(virtual_call(
                Builtin::String,
                "equals",
                "(Ljava/lang/Object;)Z",
                l,
            )?),
            W::Call(virtual_call(
                Builtin::Desktop(Checkbox),
                "setState",
                "(Z)V",
                l,
            )?),
        ]);
        notify(class, node, true, l, c)?;
        c.push(W::End);
        let list = Builtin::Desktop(AwtList);
        c.extend([
            W::LocalGet(op),
            W::I32Const(1),
            W::I32Eq,
            W::LocalGet(node),
            W::RefTestNonNull(HeapType::Concrete(l.classes.load_builtin(list))),
            W::I32And,
            W::If(BlockType::Empty),
            W::LocalGet(node),
            cast(class),
            W::LocalGet(node),
            W::Call(virtual_call(list, "getSelectedItem", STRING, l)?),
            store(class, TEXT),
        ]);
        let action_data = Some((buffer, length, chars));
        notify_input(class, node, false, action_data, l, c)?;
        c.push(W::End);
        let button = l.classes.load_builtin(Builtin::Desktop(Button));
        c.extend([
            W::LocalGet(op),
            W::I32Const(1),
            W::I32Eq,
            W::LocalGet(node),
            W::RefTestNonNull(HeapType::Concrete(button)),
            W::I32And,
            W::If(BlockType::Empty),
        ]);
        notify_input(class, node, false, action_data, l, c)?;
        c.push(W::End);
        let window = l.classes.load_builtin(Builtin::Desktop(Window));
        c.extend([
            W::LocalGet(op),
            W::I32Const(7),
            W::I32Eq,
            W::LocalGet(node),
            W::RefTestNonNull(HeapType::Concrete(window)),
            W::I32And,
            W::If(BlockType::Empty),
        ]);
        window::dispatch(node, 201, l, c)?;
        c.extend([W::Else,W::LocalGet(op),W::I32Const(8),W::I32Eq,
            W::LocalGet(op), W::I32Const(35), W::I32Eq, W::I32Or, W::LocalGet(node),
            W::RefTestNonNull(HeapType::Concrete(window)),W::I32And,W::If(BlockType::Empty),
            // The DOM already chose the pointer or keyboard target.
            W::LocalGet(node), W::GlobalSet(self.browser_activation),
            W::LocalGet(node), W::Call(virtual_call(Builtin::Desktop(Window),"toFront","()V",l)?),
            NIL, W::GlobalSet(self.browser_activation)]);
        // A title click has no native control to receive focus. Restore the
        // most recent owned Window if still visible, otherwise the frame.
        c.extend([W::LocalGet(op), W::I32Const(35), W::I32Eq, W::If(BlockType::Empty),
            W::LocalGet(node), cast(class), W::GlobalSet(self.auto_focus_window)]);
        field(window, window::LAST_CHILD, node, c);
        c.extend([W::LocalTee(focus_tmp), W::If(BlockType::Empty),
            W::GlobalGet(self.roots), W::LocalSet(event),
            W::Block(BlockType::Empty), W::Loop(BlockType::Empty),
            W::LocalGet(event), W::RefIsNull, W::BrIf(1)]);
        field(class, ID, event, c);
        c.extend([W::LocalGet(focus_tmp), W::I32Eq, W::If(BlockType::Empty),
            W::LocalGet(event), cast(class), W::GlobalSet(self.auto_focus_window), W::Br(2), W::End]);
        field(class, NEXT, event, c);
        c.extend([W::LocalSet(event), W::Br(0), W::End, W::End, W::End, W::End, W::End]);
        c.push(W::End);
        if self.applet {
            c.extend([
                W::LocalGet(op),
                W::I32Const(10),
                W::I32Eq,
                W::LocalGet(node),
                W::GlobalGet(self.applet_root),
                W::RefEq,
                W::I32And,
                W::If(BlockType::Empty),
            ]);
            for i in 0..2 {
                c.extend([
                    W::LocalGet(node),
                    cast(class),
                    W::LocalGet(buffer),
                    cast(chars),
                    W::I32Const(2 + i),
                    W::ArrayGetU(chars),
                    store(class, WIDTH + i as u32),
                ]);
            }
            c.push(W::End);
        }
        c.extend([W::End, W::End, W::End]);
        let menu = MenuPass {
            owner: node,
            current,
            next_id,
            event,
            number,
            to_chars,
            exchange,
            id,
            op,
        };
        menu.emit(l, c)?;
        // Descend to the first child. Hidden subtrees receive no events.
        field(class, FIRST, node, c);
        c.extend([W::RefIsNull, W::I32Eqz, W::If(BlockType::Empty)]);
        field(class, FIRST, node, c);
        c.extend([W::LocalSet(node), W::Br(2), W::End, W::Else]);
        // Preserve hidden HTML controls and their uncommitted text. CardLayout
        // manages the lifetime of its pages by omitting inactive subtrees.
        field(class, CARD_NAME, node, c);
        c.push(W::RefIsNull);
        field(class, PARENT, node, c);
        c.extend([
            W::RefIsNull,
            W::I32Eqz,
            W::I32And,
            W::LocalGet(op),
            W::I32Eqz,
            W::I32And,
            W::If(BlockType::Empty),
        ]);
        assign_id(class, node, next_id, l, c);
        render(class, node, event, number, Some(false), l, c)?;
        send(to_chars, exchange, c);
        c.extend([W::End, W::End]);
        // Otherwise visit a sibling, walking back up through exhausted parents.
        c.extend([
            W::Loop(BlockType::Empty),
            W::LocalGet(node),
            W::LocalGet(0),
            W::RefEq,
            W::LocalGet(op),
            W::I32Eqz,
            W::I32Eqz,
            W::I32And,
            W::BrIf(2),
        ]);
        field(class, NEXT, node, c);
        c.extend([W::RefIsNull, W::I32Eqz, W::If(BlockType::Empty)]);
        field(class, NEXT, node, c);
        c.extend([W::LocalSet(node), W::Br(2), W::End]);
        field(class, PARENT, node, c);
        c.extend([
            W::LocalTee(node),
            W::RefIsNull,
            W::BrIf(2),
            W::Br(0),
            W::End,
            W::End,
            W::End,
            W::I32Const(0),
            W::LocalSet(entering_modal),
            W::LocalGet(op),
            W::I32Const(12),
            W::I32Eq,
            W::LocalGet(id),
            W::I32Const(1),
            W::I32And,
            W::I32Eqz,
            W::I32And,
            W::LocalGet(pending),
            W::I32Eqz,
            W::I32Eqz,
            W::I32And,
            W::LocalGet(1),
            W::I32Eqz,
            W::I32And,
            W::If(BlockType::Empty),
            W::I32Const(0),
            W::LocalSet(pending),
            W::I32Const(25),
            W::LocalSet(op),
            W::I32Const(0),
            W::LocalSet(id),
            W::Br(1),
            W::End,
            W::LocalGet(op),
            W::I32Const(25),
            W::I32Eq,
            W::If(BlockType::Empty),
            literal("refresh\t0", l),
        ]);
        send(to_chars, exchange, c);
        c.extend([
            W::End,
            // Geometry reports do not cause another render or advance the
            // browser's input acknowledgement sequence.
            W::LocalGet(op),
            W::I32Const(11),
            W::I32Eq,
            W::LocalGet(op),
            W::I32Const(12),
            W::I32Eq,
            W::I32Or,
            W::LocalGet(op),
            W::I32Const(33),
            W::I32Eq,
            W::I32Or,
            W::I32Eqz,
            W::If(BlockType::Empty),
            W::LocalGet(op),
            W::If(BlockType::Empty),
        ]);
        drain(self, current, l, c)?;
        c.extend([
            W::LocalGet(0),
            W::RefIsNull,
            W::I32Eqz,
            W::If(BlockType::Empty),
        ]);
        // Resume the waiting Java method before producing another snapshot.
        field(class, HIDDEN, 0, c);
        c.extend([
            W::If(BlockType::Empty),
            W::Return,
            W::End,
            W::End,
            W::I32Const(0),
            W::LocalSet(op),
            W::Br(2),
            W::End,
            W::LocalGet(visible),
            W::If(BlockType::Empty),
            W::LocalGet(tracking),
            W::If(BlockType::Result(ValType::I32)),
            W::LocalGet(sequence),
            W::I32Const(65534),
            W::I32RemU,
            W::I32Const(2),
            W::I32Add,
            W::Else,
            W::I32Const(2),
            W::End,
            W::LocalSet(sequence),
            literal("bounds\t", l),
            W::LocalGet(sequence),
            W::Call(number),
            literal("\tscreen", l),
            W::Call(l.concatenate_strings(3)),
        ]);
        send(to_chars, exchange, c);
        c.extend([
            W::End,
            W::I32Const(0),
            W::GlobalSet(self.rendering),
            literal("layout", l),
            literal("ready", l),
            W::LocalGet(1),
            W::TypedSelect(PAYLOAD),
        ]);
        send(to_chars, exchange, c);
        c.extend([
            W::End,
            // Consume the layout acknowledgement even for an empty desktop.
            W::LocalGet(visible),
            W::LocalGet(1),
            W::I32Or,
            W::I32Eqz,
            W::BrIf(1),
            W::LocalGet(1),
            W::If(BlockType::Result(ValType::Ref(wasm_encoder::RefType {
                nullable: true,
                heap_type: ARRAY_HEAP,
            }))),
            literal("layout-read", l),
            W::Call(to_chars),
            W::RefCastNonNull(ARRAY_HEAP),
            W::Else,
            W::LocalGet(deadline),
            W::I64Const(i64::MAX),
            W::I64Eq,
            W::If(BlockType::Result(ValType::Ref(wasm_encoder::RefType {
                nullable: true,
                heap_type: ARRAY_HEAP,
            }))),
            NO_ARRAY,
            W::Else,
            literal("paint-wait\t", l),
            W::LocalGet(deadline),
        ]);
        canvas::now(l, c);
        c.extend([
            W::I64Sub,
            W::Call(static_call(
                class,
                Builtin::String,
                "valueOf",
                "(J)Ljava/lang/String;",
                l,
            )?),
            W::Call(l.concatenate_strings(2)),
            W::Call(to_chars),
            W::RefCastNonNull(ARRAY_HEAP),
            W::End,
            W::End,
            NO_ARRAY,
            W::LocalGet(buffer),
            W::RefCastNonNull(ARRAY_HEAP),
            W::Call(exchange),
            W::LocalTee(length),
            W::I32Const(2),
            W::I32LtS,
            W::BrIf(1),
        ]);
        for (i, local) in [(0, id), (1, op)] {
            c.extend([
                W::LocalGet(buffer),
                cast(chars),
                W::I32Const(i),
                W::ArrayGetU(chars),
                W::LocalSet(local),
            ]);
        }
        c.extend([
            W::LocalGet(op),
            W::I32Const(21),
            W::I32Eq,
            W::BrIf(1),
            // Keep the original opcode in the report for the row decoder.
            W::LocalGet(op),
            W::I32Const(31),
            W::I32Eq,
            W::If(BlockType::Empty),
            W::I32Const(12),
            W::LocalSet(op),
            W::End,
            // Ignore late reports sent before a subsequent application edit.
            W::LocalGet(op),
            W::I32Const(12),
            W::I32Eq,
            W::LocalGet(tracking),
            W::I32And,
            W::LocalGet(id),
            W::I32Const(-2),
            W::I32And,
            W::LocalGet(sequence),
            W::I32Ne,
            W::I32And,
            W::If(BlockType::Empty),
            W::I32Const(11),
            W::LocalSet(op),
            W::I32Const(0),
            W::LocalSet(id),
            W::End,
            W::Br(0),
            W::End,
            W::End,
            W::End,
        ]);
        c.push(W::End);
        // The display loop emits canvas surface accesses outside desktop::Method.
        super::super::priority::resolve(l, c);
        Ok(crate::wasm::bytecode::Body::new(locals, code))
    }
}

pub(super) fn send(to_chars: u32, exchange: u32, c: &mut Vec<W<'static>>) {
    c.extend([
        W::Call(to_chars),
        W::RefCastNonNull(ARRAY_HEAP),
        NO_ARRAY,
        NO_ARRAY,
        W::Call(exchange),
        W::Drop,
    ]);
}

pub(super) fn notify<R: Read + Seek>(
    class: u32,
    node: u32,
    item: bool,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    notify_input(class, node, item, None, l, c)
}

fn notify_input<R: Read + Seek>(
    class: u32,
    node: u32,
    item: bool,
    action_data: Option<(u32, u32, u32)>,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    c.extend([W::LocalGet(node), W::LocalGet(node)]);
    if item {
        c.push(W::I32Const(701));
        field(class, TEXT, node, c);
        c.extend([W::I32Const(1), W::I32Const(2)]);
        field(class, CHECKED, node, c);
        c.extend([
            W::Select,
            W::StructNew(l.builtin_instance(Builtin::Desktop(ItemEvent))),
        ]);
    } else {
        c.push(W::I32Const(1001));
        command(class, node, c);
        c.push(W::Call(static_call(class, Builtin::System, "currentTimeMillis", "()J", l)?));
        if let Some((buffer, length, chars)) = action_data {
            // Unmodified actions have no payload. Never reuse a previous mask.
            c.extend([
                W::LocalGet(length), W::I32Const(3), W::I32Eq,
                W::If(BlockType::Result(ValType::I32)),
                W::LocalGet(buffer), cast(chars), W::I32Const(2), W::ArrayGetU(chars),
                W::I32Const(15), W::I32And,
                W::Else, W::I32Const(0), W::End,
            ]);
        } else {
            c.push(W::I32Const(0));
        }
        c.push(W::StructNew(l.builtin_instance(Builtin::Desktop(ActionEvent))));
    }
    let menu = l.classes.load_builtin(MENU);
    let receiver = if l.classes.is_subclass(class, menu) { MENU } else { COMPONENT };
    c.push(W::Call(virtual_call(receiver, "dispatchEvent", routing::EVENT, l)?));
    Ok(())
}

// Match view.js update(). Only the last column contains application text,
// so tabs and newlines in titles and labels are preserved.
fn render<R: Read + Seek>(
    class: u32,
    node: u32,
    scratch: u32,
    number: u32,
    visible: Option<bool>,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    c.push(literal("panel\t", l));
    for (kind, prefix) in [
        (Builtin::Desktop(Canvas), "canvas\t"),
        (Builtin::Desktop(Scrollbar), "scrollbar\t"),
        (Builtin::Desktop(Choice), "choice\t"),
        (Builtin::Desktop(AwtList), "list\t"),
        (Builtin::Desktop(TextArea), "area\t"),
        (Builtin::Desktop(ScrollPane), "scrollpane\t"),
        (Builtin::Desktop(Window), "frame\t"),
        (Builtin::Desktop(Dialog), "dialog\t"),
        (Builtin::Desktop(TextField), "text\t"),
        (Builtin::Desktop(Checkbox), "checkbox\t"),
        (Builtin::Desktop(Label), "label\t"),
        (Builtin::Desktop(Button), "button\t"),
        (APPLET, "applet\t"),
        (Builtin::Desktop(MenuBar), "menubar\t"),
        (Builtin::Desktop(MenuItem), "menuitem\t"),
        (Builtin::Desktop(Menu), "menu\t"),
        (Builtin::Desktop(CheckboxMenuItem), "menucheck\t"),
        (Builtin::Desktop(PopupMenu), "popup\t"),
    ] {
        let ty = l.classes.load_builtin(kind);
        c.extend([
            literal(prefix, l),
            W::LocalGet(node),
            W::RefTestNonNull(HeapType::Concrete(ty)),
            W::I32Eqz,
            W::TypedSelect(PAYLOAD),
        ]);
    }
    field(class, ID, node, c);
    c.extend([W::Call(number), literal("\t", l)]);
    field(class, PARENT, node, c);
    c.extend([
        W::RefIsNull,
        W::If(BlockType::Result(ValType::I32)),
        W::I32Const(0),
        W::Else,
    ]);
    // Menu bars and popup roots have an AWT component as their parent.
    let component = l.classes.load_builtin(COMPONENT);
    field(class, PARENT, node, c);
    c.push(W::LocalSet(scratch));
    if class != component {
        c.extend([
            W::LocalGet(scratch),
            W::RefTestNonNull(HeapType::Concrete(component)),
            W::If(BlockType::Result(ValType::I32)),
        ]);
        field(component, ID, scratch, c);
        c.push(W::Else);
    }
    field(class, ID, scratch, c);
    if class != component {
        c.push(W::End);
    }
    c.extend([W::End, W::Call(number)]);
    for index in [X, Y, WIDTH, HEIGHT] {
        c.push(literal("\t", l));
        if index >= WIDTH && class == component {
            geometry::requested(class, node, index, l, c);
        } else {
            field(class, index, node, c);
        }
        c.push(W::Call(number));
    }
    c.extend([literal("\ttrue\t", l), literal("\tfalse\t", l)]);
    field(class, POSITIONED, node, c);
    c.push(W::TypedSelect(PAYLOAD));
    // Reuse the traversal's isVisible result. MenuComponent shares the
    // display fields but does not implement Component.isVisible().
    if let Some(shown) = visible {
        c.push(literal(if shown { "true\t" } else { "false\t" }, l));
    } else {
        c.extend([literal("false\t", l), literal("true\t", l)]);
        field(class, HIDDEN, node, c);
        c.push(W::TypedSelect(PAYLOAD));
    }
    c.extend([
        literal("false", l),
        literal("true", l),
    ]);
    field(class, DISABLED, node, c);
    c.extend([
        W::TypedSelect(PAYLOAD),
        literal("\ttrue\t", l),
        literal("\tfalse\t", l),
    ]);
    field(class, CHECKED, node, c);
    c.extend([
        W::LocalGet(node),
        W::GlobalGet(l.browser.unwrap().active),
        W::RefEq,
        W::LocalGet(node),
        W::RefTestNonNull(HeapType::Concrete(l.classes.load_builtin(Builtin::Desktop(Window)))),
        W::I32And,
        W::LocalGet(node),
        W::RefTestNonNull(HeapType::Concrete(l.classes.load_builtin(Builtin::Desktop(Dialog)))),
        W::I32Eqz,
        W::I32And,
        W::I32Or,
        W::TypedSelect(PAYLOAD),
    ]);
    layout::name(class, node, l, c);
    border::region(class, node, scratch, l, c)?;
    c.push(literal("\t", l));
    controls::columns(class, node, scratch, l, c);
    c.push(W::Call(number));
    let context =
        Builtin::Accessibility(crate::wasm::bytecode::accessibility::Class::AccessibleContext);
    let replace = virtual_call(Builtin::String, "replace", "(CC)Ljava/lang/String;", l)?;
    for getter in ["getAccessibleName", "getAccessibleDescription"] {
        c.push(literal("\t", l));
        field(class, CONTEXT, node, c);
        c.extend([
            W::RefIsNull,
            W::If(BlockType::Result(PAYLOAD)),
            literal("", l),
            W::Else,
        ]);
        field(class, CONTEXT, node, c);
        c.extend([
            W::Call(virtual_call(context, getter, STRING, l)?),
            W::End,
            W::LocalSet(scratch),
            literal("", l),
            W::LocalGet(scratch),
            W::LocalGet(scratch),
            W::RefIsNull,
            W::TypedSelect(PAYLOAD),
            W::I32Const(9),
            W::I32Const(32),
            W::Call(replace),
            W::I32Const(10),
            W::I32Const(32),
            W::Call(replace),
            W::I32Const(13),
            W::I32Const(32),
            W::Call(replace),
        ]);
    }
    c.extend([literal("\t", l), literal("", l)]);
    field(class, TEXT, node, c);
    field(class, TEXT, node, c);
    c.extend([
        W::RefIsNull,
        W::TypedSelect(PAYLOAD),
        W::Call(l.concatenate_strings(27)),
    ]);
    Ok(())
}

fn assign_id<R: Read + Seek>(
    class: u32,
    node: u32,
    next_id: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) {
    field(class, ID, node, c);
    c.extend([
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::GlobalGet(next_id),
        W::I32Const(65535),
        W::I32GeU,
        W::If(BlockType::Empty),
    ]);
    c.extend(exceptions::throw_new(
        l.exception(Builtin::IllegalStateException),
    ));
    c.extend([
        W::End,
        W::LocalGet(node),
        cast(class),
        W::GlobalGet(next_id),
        W::I32Const(1),
        W::I32Add,
        W::GlobalSet(next_id),
        W::GlobalGet(next_id),
        store(class, ID),
        W::End,
    ]);
}

// Walk the menu hierarchy separately. The owning component's child count,
// layout and traversal order do not include the menu bar or popup.
struct MenuPass {
    owner: u32,
    current: u32,
    next_id: u32,
    event: u32,
    number: u32,
    to_chars: u32,
    exchange: u32,
    id: u32,
    op: u32,
}

impl MenuPass {
    fn emit<R: Read + Seek>(&self, l: &mut Linker<R>, c: &mut Vec<W<'static>>) -> Result<()> {
        let component = l.classes.load_builtin(COMPONENT);
        let menu = l.classes.load_builtin(MENU);
        let node = self.current;
        for slot in [BAR, POPUP] {
            c.push(W::Block(BlockType::Empty));
            field(component, slot, self.owner, c);
            c.extend([W::LocalTee(node), W::RefIsNull, W::BrIf(0)]);
            field(menu, HIDDEN, node, c);
            c.extend([
                W::BrIf(0),
                W::Loop(BlockType::Empty),
                W::LocalGet(self.op),
                W::I32Eqz,
                W::If(BlockType::Empty),
            ]);
            assign_id(menu, node, self.next_id, l, c);
            render(menu, node, self.event, self.number, None, l, c)?;
            send(self.to_chars, self.exchange, c);
            c.extend([W::Else, W::Block(BlockType::Empty)]);
            field(menu, DISABLED, node, c);
            c.extend([W::BrIf(0)]);
            field(menu, ID, node, c);
            c.extend([
                W::LocalGet(self.id),
                W::I32Eq,
                W::LocalGet(self.id),
                W::I32Eqz,
                W::I32Eqz,
                W::I32And,
                W::If(BlockType::Empty),
            ]);
            self.activate(menu, slot, l, c)?;
            // A callback may detach the item or replace the entire bar.
            c.extend([W::Br(4), W::End, W::End, W::End]);
            field(menu, FIRST, node, c);
            c.extend([W::RefIsNull, W::I32Eqz]);
            field(menu, DISABLED, node, c);
            c.extend([
                W::I32Eqz,
                W::LocalGet(self.op),
                W::I32Eqz,
                W::I32Or,
                W::I32And,
                W::If(BlockType::Empty),
            ]);
            field(menu, FIRST, node, c);
            c.extend([
                W::LocalSet(node),
                W::Br(1),
                W::End,
                W::Loop(BlockType::Empty),
            ]);
            field(menu, NEXT, node, c);
            c.extend([W::RefIsNull, W::I32Eqz, W::If(BlockType::Empty)]);
            field(menu, NEXT, node, c);
            c.extend([W::LocalSet(node), W::Br(2), W::End]);
            field(menu, PARENT, node, c);
            c.extend([
                W::LocalTee(node),
                W::RefTestNonNull(HeapType::Concrete(menu)),
                W::BrIf(0),
                W::Br(2),
                W::End,
                W::End,
                W::End,
            ]);
        }
        Ok(())
    }

    fn activate<R: Read + Seek>(
        &self,
        class: u32,
        slot: u32,
        l: &mut Linker<R>,
        c: &mut Vec<W<'static>>,
    ) -> Result<()> {
        let node = self.current;
        let item = l.classes.load_builtin(Builtin::Desktop(MenuItem));
        let submenu = l.classes.load_builtin(Builtin::Desktop(Menu));
        let check = l.classes.load_builtin(Builtin::Desktop(CheckboxMenuItem));
        if slot == POPUP {
            field(l.classes.load_builtin(COMPONENT), POPUP, self.owner, c);
            c.push(W::LocalSet(self.event));
            c.extend([
                W::LocalGet(self.op),
                W::I32Const(9),
                W::I32Eq,
                W::If(BlockType::Empty),
            ]);
            put(class, self.event, HIDDEN, W::I32Const(1), c);
            c.push(W::End);
        }
        // A menu heading is itself a MenuItem in Java, but it is not an action.
        c.extend([
            W::LocalGet(node),
            W::RefTestNonNull(HeapType::Concrete(item)),
            W::LocalGet(node),
            W::RefTestNonNull(HeapType::Concrete(submenu)),
            W::I32Eqz,
            W::I32And,
            literal("-", l),
        ]);
        field(class, TEXT, node, c);
        c.extend([
            W::Call(l.string_equals()),
            W::I32Eqz,
            W::I32And,
            W::If(BlockType::Empty),
        ]);
        for checked in [false, true] {
            c.extend([
                W::LocalGet(node),
                W::RefTestNonNull(HeapType::Concrete(check)),
                W::I32Const(checked as i32),
                W::I32Eq,
                W::LocalGet(self.op),
                W::I32Const(if checked { 3 } else { 1 }),
                W::I32Eq,
                W::I32And,
                W::If(BlockType::Empty),
            ]);
            if slot == POPUP {
                put(class, self.event, HIDDEN, W::I32Const(1), c);
            }
            if checked {
                c.extend([W::LocalGet(node), cast(class)]);
                field(class, CHECKED, node, c);
                c.extend([W::I32Eqz, store(class, CHECKED)]);
            }
            notify(class, node, checked, l, c)?;
            c.push(W::End);
        }
        c.push(W::End);
        Ok(())
    }
}

const RUNNABLE: Builtin = Builtin::Sam(crate::wasm::bytecode::sam::RUNNABLE);

// A command has no browser input loop. Dispatch deferred work in FIFO order
// after main returns, including work posted by callbacks while draining.
#[cfg(feature = "swing")]
#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) struct HeadlessEvents {
    head: u32,
    tail: u32,
    pub dispatching: u32,
    pub(super) events: event_queue::Context,
    link: u32,
    run: u32,
}

#[cfg(feature = "swing")]
impl HeadlessEvents {
    pub(in crate::wasm::bytecode) fn get<R: Read + Seek>(l: &mut Linker<R>) -> Result<Self> {
        if let Some(events) = l.headless_events {
            return Ok(events);
        }
        let object = Value::Ref(crate::wasm::bytecode::classes::OBJECT);
        let events = Self {
            head: l.global(object),
            tail: l.global(object),
            dispatching: l.global(Value::Int),
            events: event_queue::Context::new(l),
            link: l.builtin_instance(LINK),
            run: virtual_call(RUNNABLE, "run", "()V", l)?,
        };
        l.headless_events = Some(events);
        Ok(events)
    }

    pub(in crate::wasm::bytecode) fn finish(self, tmp: u32, c: &mut Vec<W<'static>>) {
        c.extend([W::I32Const(1), W::GlobalSet(self.dispatching)]);
        drain_events(self.events, self.head, self.tail, self.link, self.run, tmp, None, c);
        c.extend([W::I32Const(0), W::GlobalSet(self.dispatching)]);
    }
}

pub(super) fn later<R: Read + Seek>(
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let (head, tail) = if let Some(d) = l.browser {
        (d.head, d.tail)
    } else {
        #[cfg(feature = "swing")]
        {
            let events = HeadlessEvents::get(l)?;
            (events.head, events.tail)
        }
        #[cfg(not(feature = "swing"))]
        {
            c.extend(exceptions::throw_new(
                l.exception(Builtin::UnsupportedOperationException),
            ));
            return Ok(vec![]);
        }
    };
    let link = l.builtin_instance(LINK);
    c.extend([
        W::LocalGet(0),
        NIL,
        W::StructNew(link),
        W::LocalSet(1),
        W::GlobalGet(tail),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::LocalGet(1),
        W::GlobalSet(head),
        W::Else,
        W::GlobalGet(tail),
        cast(link),
        W::LocalGet(1),
        store(link, 1),
        W::End,
        W::LocalGet(1),
        W::GlobalSet(tail),
    ]);
    Ok(vec![PAYLOAD])
}

fn drain<R: Read + Seek>(
    d: Display,
    tmp: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    let link = l.classes.load_builtin(LINK);
    let run = virtual_call(RUNNABLE, "run", "()V", l)?;
    drain_events(d.events, d.head, d.tail, link, run, tmp, None, c);
    Ok(())
}

// A synchronous AWT request goes after the work already in the queue.
// Events posted by those callbacks belong after the synchronous request.
pub(super) fn invoke_and_wait<R: Read + Seek>(
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let (head, tail, active, events) = if let Some(d) = l.browser {
        (d.head, d.tail, d.dispatching, d.events)
    } else {
        #[cfg(feature = "swing")]
        {
            let events = HeadlessEvents::get(l)?;
            (events.head, events.tail, events.dispatching, events.events)
        }
        #[cfg(not(feature = "swing"))]
        {
            c.extend(exceptions::throw_new(l.exception(Builtin::UnsupportedOperationException)));
            return Ok(vec![]);
        }
    };
    let link = l.builtin_instance(LINK);
    let run = virtual_call(RUNNABLE, "run", "()V", l)?;
    c.extend([W::GlobalGet(active), W::If(BlockType::Empty)]);
    let detail = l.string_literal(&"Cannot call invokeAndWait from the event dispatcher thread".encode_utf16().collect::<Vec<_>>()).1;
    exceptions::throw_new_with_message(l.exception(Builtin::Error), W::Call(detail), c);
    c.extend([W::End, W::I32Const(1), W::GlobalSet(active), W::GlobalGet(tail), W::LocalSet(2)]);
    exceptions::open_catch(c);
    drain_events(events, head, tail, link, run, 1, Some(2), c);
    events.clear(c);
    c.extend([W::LocalGet(0), W::Call(run), W::I32Const(0), W::GlobalSet(active), W::Return]);
    exceptions::close_catch(c);
    c.extend([W::LocalSet(1), W::I32Const(0), W::GlobalSet(active)]);
    c.extend(exceptions::new_throwable(l.exception(Builtin::InvocationTargetException), W::LocalGet(1), NIL, true));
    c.push(W::Throw(exceptions::TAG));
    Ok(vec![PAYLOAD, PAYLOAD])
}

fn drain_events(events: event_queue::Context, head: u32, tail: u32, link: u32, run: u32, tmp: u32, stop: Option<u32>, c: &mut Vec<W<'static>>) {
    c.extend([
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::GlobalGet(head),
        W::LocalTee(tmp),
        W::RefIsNull,
        W::BrIf(1),
    ]);
    field(link, 1, tmp, c);
    c.extend([
        W::GlobalSet(head),
        W::GlobalGet(head),
        W::RefIsNull,
        W::If(BlockType::Empty),
        NIL,
        W::GlobalSet(tail),
        W::End,
    ]);
    events.clear(c);
    field(link, 0, tmp, c);
    c.push(W::Call(run));
    if let Some(stop) = stop {
        c.extend([W::LocalGet(tmp), W::LocalGet(stop), W::RefEq, W::BrIf(1)]);
    }
    c.extend([
        W::Br(0),
        W::End,
        W::End,
    ]);
}
