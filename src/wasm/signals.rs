//! Java signal dispatch through the embedded runtime.

use wasm_encoder::PrimitiveValType;
#[cfg(feature = "compiler")]
use wasm_encoder::{
    ComponentBuilder, ComponentExportKind, ComponentTypeRef, ExportKind, InstanceType,
};

pub const MODULE: &str = "unjw:runtime/signals";
pub const INTERFACE: &str = "unjw:runtime/signals@0.1.0";

/// The guest uses the same signal numbers on every host.
pub const NAMES: &[&str] = &[
    "", "HUP", "INT", "QUIT", "ILL", "TRAP", "ABRT", "BUS", "FPE", "KILL", "USR1", "SEGV", "USR2",
    "PIPE", "ALRM", "TERM", "STKFLT", "CHLD", "CONT", "STOP", "TSTP", "TTIN", "TTOU", "URG",
    "XCPU", "XFSZ", "VTALRM", "PROF", "WINCH", "IO", "PWR", "SYS",
];

// Linux guest numbers, independent of the host's libc constants. A single
// mask keeps the generated registration check and the host import in sync.
// BUS may be handled inside the guest but is never mapped to a host signal.
pub const RESERVED: u32 = (1 << 3) // QUIT
    | (1 << 4) // ILL
    | (1 << 8) // FPE
    | (1 << 9) // KILL
    | (1 << 11) // SEGV
    | (1 << 19); // STOP
const _: () = assert!(NAMES.len() <= u32::BITS as usize);

#[derive(Clone, Copy, Eq, Hash, PartialEq)]
pub(in crate::wasm) enum Host {
    Register,
    #[cfg(feature = "compiler")]
    Disposition,
    Pending,
    LimitWait,
}

impl Host {
    #[cfg(feature = "compiler")]
    const ALL: [Self; 4] = [
        Self::Register,
        Self::Disposition,
        Self::Pending,
        Self::LimitWait,
    ];

    pub(in crate::wasm) fn binding(self) -> (&'static str, &'static str) {
        let descriptor = match self {
            Self::Register => "(IJ)J",
            #[cfg(feature = "compiler")]
            Self::Disposition => "(I)I",
            Self::Pending => "()I",
            Self::LimitWait => "(J)J",
        };
        (self.signature().0, descriptor)
    }

    fn signature(
        self,
    ) -> (
        &'static str,
        &'static [(&'static str, PrimitiveValType)],
        PrimitiveValType,
    ) {
        use PrimitiveValType::{S32, S64};
        match self {
            Self::Register => ("register", &[("signal", S32), ("disposition", S64)], S64),
            #[cfg(feature = "compiler")]
            Self::Disposition => ("disposition", &[("signal", S32)], S32),
            Self::Pending => ("pending", &[], S32),
            Self::LimitWait => ("limit-wait", &[("duration", S64)], S64),
        }
    }
}

#[cfg(feature = "compiler")]
pub(super) fn component_instance(builder: &mut ComponentBuilder) -> u32 {
    let mut ty = InstanceType::new();
    for (index, operation) in Host::ALL.into_iter().enumerate() {
        let (name, params, result) = operation.signature();
        ty.ty()
            .function()
            .params(params.iter().copied())
            .result(Some(result.into()));
        ty.export(name, ComponentTypeRef::Func(index as u32));
    }
    let ty = builder.type_instance(None, &ty);
    let instance = builder.import(INTERFACE, ComponentTypeRef::Instance(ty));
    let exports = Host::ALL.map(|operation| {
        let (name, _, _) = operation.signature();
        let func = builder.alias_export(instance, name, ComponentExportKind::Func);
        (name, ExportKind::Func, builder.lower_func(None, func, []))
    });
    builder.core_instantiate_exports(None, exports)
}
