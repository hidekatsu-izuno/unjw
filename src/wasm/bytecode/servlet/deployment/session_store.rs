//! Optional session store. Restore before application request listeners and
//! before security checks, without restoring the container authentication cache.
mod binding;
use super::*;
use crate::java::binary_archive::session_store::{LISTENER, SNAPSHOT};
pub(in crate::wasm::bytecode) use binding::native;

pub(super) struct Adapter {
    listener: u32,
    load: u32,
    save: u32,
    state: u32,
    remove: u32,
    stop: u32,
    session: u32,
    chars: u32,
    created: u32,
    accessed: u32,
    interval: u32,
    restore: u32,
    apply: u32,
}

impl Adapter {
    pub(super) fn link<R: Read + Seek>(listener: u32, linker: &mut Linker<R>) -> Result<Self> {
        let session = linker.builtin_instance(Builtin::Servlet(Class::SessionImpl));
        let chars = linker.classes.load("[C")?;
        let restore = linker.import(Import::ServletRestoreSession);
        let state = linker.import(Import::ServletSessionState);
        let mut method = |owner: &str, name: &str, descriptor: &str| -> Result<u32> {
            Ok(linker
                .virtual_call(
                    OBJECT,
                    &MethodRef {
                        class: owner.into(),
                        name: name.into(),
                        descriptor: descriptor.into(),
                    },
                    false,
                )?
                .0)
        };
        Ok(Self {
            listener,
            session,
            chars,
            restore,
            load: method(
                LISTENER,
                "load",
                "(Ljakarta/servlet/http/HttpServletRequest;)Lunjw/internal/session/Snapshot;",
            )?,
            state,
            save: method(LISTENER, "save", "(Ljakarta/servlet/http/HttpSession;)V")?,
            remove: method(LISTENER, "remove", "(Ljakarta/servlet/http/HttpSession;Z)V")?,
            stop: method(LISTENER, "stopping", "()V")?,
            created: method(SNAPSHOT, "creationTime", "()J")?,
            accessed: method(SNAPSHOT, "accessTime", "()J")?,
            interval: method(SNAPSHOT, "timeout", "()I")?,
            apply: method(SNAPSHOT, "apply", "(Ljakarta/servlet/http/HttpSession;)V")?,
        })
    }

    pub(super) fn restore(&self, context: u32, code: &mut Vec<W<'static>>) {
        // These reference locals are free after the initial TLS attributes
        // and before the first application callback.
        const ROW: u32 = 4;
        const SESSION: u32 = HANDLE_TLS_TEXT;
        use W::*;
        code.extend([
            GlobalGet(self.listener),
            LocalGet(HANDLE_REQUEST),
            Call(self.load),
            LocalTee(ROW),
            RefIsNull,
            I32Eqz,
            If(BlockType::Empty),
            LocalGet(1),
            I64Const(0),
            GlobalGet(context),
            RefNull(NULL_REF),
            RefNull(NULL_REF),
            StructNew(self.session),
            LocalTee(SESSION),
            emit::cast(self.session),
            I32Const(0),
            ArrayNewDefault(self.chars),
            LocalGet(ROW),
            Call(self.created),
            LocalGet(ROW),
            Call(self.accessed),
            LocalGet(ROW),
            Call(self.interval),
            Call(self.restore),
            If(BlockType::Empty),
            LocalGet(ROW),
            LocalGet(SESSION),
            Call(self.apply),
            LocalGet(SESSION),
            emit::cast(self.session),
            StructGet { struct_type_index: self.session, field_index: abi::SESSION_HANDLE_FIELD },
            I32Const(abi::SESSION_STORE_RESTORED),
            I32Const(0),
            Call(self.state),
            Drop,
            End,
            RefNull(NULL_REF),
            LocalSet(SESSION),
            RefNull(NULL_REF),
            LocalSet(ROW),
            End,
        ]);
    }

    pub(super) fn writer(&self) -> (u32, u32) {
        (self.listener, self.save)
    }

    pub(super) fn removal(&self) -> (u32, u32) {
        (self.listener, self.remove)
    }

    pub(super) fn stopping(&self, code: &mut Vec<W<'static>>) {
        code.extend([
            W::GlobalGet(self.listener),
            W::RefIsNull,
            W::I32Eqz,
            W::If(BlockType::Empty),
            W::GlobalGet(self.listener),
            W::Call(self.stop),
            W::End,
        ]);
    }
}
