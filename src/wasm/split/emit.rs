use super::*;
use crate::wasm::archive_runtime::{resources, stack_trace};
use std::{borrow::Cow, convert::Infallible};
use wasm_encoder::{
    self as e,
    reencode::{Reencode, RoundtripReencoder},
};
use wasmparser::{FunctionBody, Operator, Parser, Payload, TypeRef};

#[derive(Default)]
struct References {
    functions: BTreeMap<u32, u32>,
    globals: BTreeMap<u32, u32>,
    data: BTreeMap<u32, u32>,
}
type Index = Result<u32, e::reencode::Error<Infallible>>;
impl Reencode for References {
    type Error = Infallible;
    fn function_index(&mut self, i: u32) -> Index {
        Ok(*self.functions.entry(i).or_default())
    }
    fn global_index(&mut self, i: u32) -> Index {
        Ok(*self.globals.entry(i).or_default())
    }
    fn data_index(&mut self, i: u32) -> Index {
        Ok(*self.data.entry(i).or_default())
    }
}

impl References {
    fn collect(&mut self, body: &FunctionBody<'_>, mut called: impl FnMut(u32)) -> Result<()> {
        for op in body.get_operators_reader()? {
            let op = op?;
            match op {
                Operator::Call { function_index }
                | Operator::ReturnCall { function_index }
                | Operator::RefFunc { function_index } => called(function_index),
                _ => {}
            }
            self.instruction(op)?;
        }
        Ok(())
    }
}

// The main module retains its original function and global indices. Its
// bodies are copied verbatim, so only passive segment liveness matters.
fn retain_data(body: &FunctionBody<'_>, retained: &mut [bool]) -> Result<()> {
    if retained.is_empty() {
        return Ok(());
    }
    for op in body.get_operators_reader()? {
        match op? {
            Operator::ArrayNewData {
                array_data_index: i,
                ..
            }
            | Operator::ArrayInitData {
                array_data_index: i,
                ..
            }
            | Operator::DataDrop { data_index: i }
            | Operator::MemoryInit { data_index: i, .. } => retained[i as usize] = true,
            _ => {}
        }
    }
    Ok(())
}

fn custom(module: &mut e::Module, name: &str, data: &[u8]) {
    module.section(&e::CustomSection {
        name: name.into(),
        data: Cow::Borrowed(data),
    });
}
fn finish(m: e::Module) -> Result<Vec<u8>> {
    let bytes = m.finish();
    wasmparser::Validator::new_with_features(wasmparser::WasmFeatures::all())
        .validate_all(&bytes)?;
    Ok(bytes)
}

// Borrow complete records from the linked module until their final write.
// The main section interleaves owner IDs with its records and ends with the
// shared lookup tables. Library sections contain only their own records.
#[derive(Default)]
struct Pack<'a> {
    records: Vec<&'a [u8]>,
    index: Option<(&'a [usize], &'a [u8])>,
    size: u32,
}

impl e::Section for Pack<'_> {
    fn id(&self) -> u8 {
        e::SectionId::Custom.into()
    }
}

impl e::Encode for Pack<'_> {
    fn encode(&self, sink: &mut Vec<u8>) {
        self.size.encode(sink);
        sink.reserve(self.size as usize);
        PACK.encode(sink);
        if let Some((owners, tables)) = self.index {
            sink.extend((owners.len() as u32).to_le_bytes());
            let mut records = self.records.iter();
            for &owner in owners {
                sink.extend((owner as u32).to_le_bytes());
                if owner == 0 {
                    sink.extend_from_slice(records.next().unwrap());
                }
            }
            sink.extend_from_slice(tables);
        } else {
            for record in &self.records {
                sink.extend_from_slice(record);
            }
        }
    }
}

fn packs<'a>(
    mut data: &'a [u8],
    owners: &'a [usize],
    modules: &mut [Part],
) -> Result<Vec<Pack<'a>>> {
    ensure!(
        read_u32(&mut data)? as usize == owners.len(),
        "resource block count mismatch"
    );
    let mut packs: Vec<_> = (0..=modules.len()).map(|_| Pack::default()).collect();
    for &owner in owners {
        let pack = packs.get_mut(owner).context("invalid resource owner")?;
        pack.records.push(record(&mut data)?);
    }
    packs[0].index = Some((owners, data));
    // The section length includes the LEB-prefixed name. Check it before
    // encoding, including the extra owner word for every block in the index.
    const { assert!(PACK.len() < 128) }
    for (id, pack) in packs.iter_mut().enumerate() {
        let mut size = 1 + PACK.len() as u64;
        if id == 0 {
            size += 4 + 4 * owners.len() as u64 + data.len() as u64;
        } else {
            modules[id - 1].resource_blocks = pack.records.len();
        }
        size += pack.records.iter().map(|r| r.len() as u64).sum::<u64>();
        pack.size = u32::try_from(size).context("oversized split resource section")?;
    }
    Ok(packs)
}

// Keep the original index spaces in the main module. Its table slots are
// initialized by active element segments before the host invokes Java.
pub(super) fn partition(bytes: &[u8], mut plan: Plan) -> Result<Output> {
    let mut types = &[][..];
    let mut params = vec![];
    let mut signatures = vec![];
    let mut globals = vec![];
    let mut tables = vec![];
    let mut tags = vec![];
    let mut data = vec![];
    let mut bodies = vec![];
    let mut imports = 0u32;
    let mut re = RoundtripReencoder;
    let mut table_section = e::TableSection::new();
    let mut exports = e::ExportSection::new();
    let mut resources = None;
    let mut traces = None;
    for p in Parser::new(0).parse_all(bytes) {
        match p? {
            Payload::TypeSection(s) => {
                types = &bytes[s.range().start as usize..s.range().end as usize];
                for group in s {
                    for ty in group?.types() {
                        params.push(match &ty.composite_type.inner {
                            wasmparser::CompositeInnerType::Func(f) => f.params().len() as u32,
                            _ => 0,
                        });
                    }
                }
            }
            Payload::ImportSection(s) => {
                for item in s.into_imports() {
                    match item?.ty {
                        TypeRef::Func(t) => {
                            signatures.push(t);
                            imports += 1;
                        }
                        TypeRef::Global(g) => globals.push(re.global_type(g)?),
                        TypeRef::Table(t) => tables.push(re.table_type(t)?),
                        TypeRef::Tag(t) => tags.push(re.tag_type(t)?),
                        _ => anyhow::bail!("unsupported split import"),
                    }
                }
            }
            Payload::FunctionSection(s) => {
                for t in s {
                    signatures.push(t?);
                }
            }
            Payload::TableSection(s) => {
                re.parse_table_section(&mut table_section, s.clone())?;
                for t in s {
                    tables.push(re.table_type(t?.ty)?);
                }
            }
            Payload::GlobalSection(s) => {
                for g in s {
                    globals.push(re.global_type(g?.ty)?);
                }
            }
            Payload::TagSection(s) => {
                for t in s {
                    tags.push(re.tag_type(t?)?);
                }
            }
            Payload::ExportSection(s) => re.parse_export_section(&mut exports, s)?,
            Payload::CodeSectionEntry(b) => bodies.push(b),
            Payload::DataSection(s) => {
                for d in s {
                    let d = d?;
                    ensure!(
                        matches!(d.kind, wasmparser::DataKind::Passive),
                        "active split data"
                    );
                    data.push(d.data);
                }
            }
            Payload::CustomSection(s) if s.name() == stack_trace::SECTION => {
                traces = Some(stack_trace::decode(s.data())?)
            }
            Payload::CustomSection(s) if s.name() == resources::SECTION => {
                resources = Some(packs(s.data(), &plan.blocks, &mut plan.manifest.modules)?)
            }
            Payload::StartSection { .. } | Payload::MemorySection(_) => {
                anyhow::bail!("unsupported split module layout")
            }
            _ => (),
        }
    }
    // Collect directly into each destination. Process callers in function
    // order so a shared literal keeps the first library that references it.
    let mut refs: Vec<_> = plan
        .manifest
        .modules
        .iter()
        .map(|_| References::default())
        .collect();
    let mut literals = BTreeMap::new();
    for (&f, &owner) in &plan.functions {
        refs[owner - 1].collect(&bodies[(f - imports) as usize], |target| {
            if plan.literals.contains(&target) {
                literals.entry(target).or_insert(owner);
            }
        })?;
    }
    // Literal constructors can precede their callers and reference helpers
    // and data segments of their own.
    for (f, owner) in literals {
        if let std::collections::btree_map::Entry::Vacant(slot) = plan.functions.entry(f) {
            slot.insert(owner);
            refs[owner - 1].collect(&bodies[(f - imports) as usize], |_| {})?;
        }
    }
    let mut groups = vec![vec![]; refs.len()];
    for (&f, &owner) in &plan.functions {
        groups[owner - 1].push(f);
    }
    let count = u32::try_from(plan.functions.len())?;
    let dispatch = e::TableType {
        element_type: e::RefType::FUNCREF,
        table64: false,
        minimum: count.into(),
        maximum: Some(count.into()),
        shared: false,
    };
    let table = tables.len() as u32;
    table_section.table(dispatch);
    exports.export(TABLE, e::ExportKind::Table, table);
    for n in 0..tables.len() as u32 {
        exports.export(&format!("unjw.split.t{n}"), e::ExportKind::Table, n);
    }
    for n in 0..tags.len() as u32 {
        exports.export(&format!("unjw.split.e{n}"), e::ExportKind::Tag, n);
    }
    let mut exported = HashSet::new();
    let mut libraries = vec![];
    let mut slots = HashMap::new();
    for (id, (part, mut r)) in plan.manifest.modules.iter_mut().zip(refs).enumerate() {
        let group = &groups[id];
        part.functions = group.len();
        for f in group {
            r.functions.remove(f);
        }
        let mut lib = e::Module::new();
        lib.section(&e::RawSection { id: 1, data: types });
        let mut imp = e::ImportSection::new();
        for (n, (&i, v)) in r.functions.iter_mut().enumerate() {
            *v = n as u32;
            let name = format!("unjw.split.f{i}");
            if exported.insert(name.clone()) {
                exports.export(&name, e::ExportKind::Func, i);
            }
            imp.import(HOST, &name, e::EntityType::Function(signatures[i as usize]));
        }
        for (n, (&i, v)) in r.globals.iter_mut().enumerate() {
            *v = n as u32;
            let name = format!("unjw.split.g{i}");
            if exported.insert(name.clone()) {
                exports.export(&name, e::ExportKind::Global, i);
            }
            imp.import(HOST, &name, globals[i as usize]);
        }
        for (n, &t) in tags.iter().enumerate() {
            imp.import(HOST, &format!("unjw.split.e{n}"), t);
        }
        for (n, &t) in tables.iter().enumerate() {
            imp.import(HOST, &format!("unjw.split.t{n}"), t);
        }
        imp.import(HOST, TABLE, dispatch);
        lib.section(&imp);
        let base = r.functions.len() as u32;
        let offset = slots.len() as i32;
        let mut functions = e::FunctionSection::new();
        for (n, &f) in group.iter().enumerate() {
            r.functions.insert(f, base + n as u32);
            slots.insert(f, offset + n as i32);
            functions.function(signatures[f as usize]);
        }
        lib.section(&functions);
        let mut elements = e::ElementSection::new();
        elements.active(
            Some(table),
            &e::ConstExpr::i32_const(offset),
            e::Elements::Functions(Cow::Owned((base..base + group.len() as u32).collect())),
        );
        elements.declared(e::Elements::Functions(Cow::Owned((0..base).collect())));
        lib.section(&elements);
        let mut passive = e::DataSection::new();
        for (n, (&i, v)) in r.data.iter_mut().enumerate() {
            *v = n as u32;
            passive.passive(data[i as usize].iter().copied());
        }
        lib.section(&e::DataCountSection {
            count: passive.len(),
        });
        let mut code = e::CodeSection::new();
        let mut frames = stack_trace::Frames::new();
        for &f in group {
            let body = &bodies[(f - imports) as usize];
            let Some(mut frame) = traces.as_mut().and_then(|t| t.frames.remove(&f)) else {
                r.parse_function_body(&mut code, body.clone())?;
                continue;
            };
            // Renumbering calls and globals can change the LEB128 widths.
            // Translate Java line boundaries to the new instruction offsets.
            let mut function = r.new_function_with_parsed_locals(body)?;
            let mut reader = body.get_operators_reader()?;
            // Both the source line table and instruction offsets are ordered.
            // Advance them together without building an offset map per method.
            let mut lines = frame.lines.iter_mut().peekable();
            let entry = frame.entry;
            loop {
                let pc = (reader.original_position() - body.range().start) as usize;
                if pc == entry {
                    frame.entry = function.byte_len();
                }
                while lines.next_if(|(offset, _)| *offset < pc).is_some() {}
                while let Some((offset, _)) = lines.next_if(|(offset, _)| *offset == pc) {
                    *offset = function.byte_len();
                }
                if reader.eof() {
                    break;
                }
                function.instruction(&r.parse_instruction(&mut reader)?);
            }
            frames.insert(r.functions[&f], frame);
            code.function(&function);
        }
        if let Some(map) = &traces
            && !frames.is_empty()
        {
            let mut initialization = stack_trace::InitializationFrames::default();
            if !map.initialization.packages.is_empty() {
                for package in stack_trace::traced_packages(&frames) {
                    if let Some(module) = map.initialization.packages.get(package) {
                        initialization
                            .packages
                            .insert(package.to_owned(), module.clone());
                    }
                }
            }
            custom(
                &mut lib,
                stack_trace::SECTION,
                &stack_trace::encode(
                    &frames,
                    map.loader.as_deref(),
                    &Default::default(),
                    &initialization,
                )?,
            );
        }
        lib.section(&code).section(&passive);
        if let Some(packs) = &resources {
            lib.section(&packs[id + 1]);
        }
        let lib = finish(lib).with_context(|| format!("split module {}", part.name))?;
        part.sha256 = digest(&lib)?;
        libraries.push(lib);
    }
    let mut code = e::CodeSection::new();
    let mut retained = vec![false; data.len()];
    for (n, b) in bodies.iter().enumerate() {
        let i = imports + n as u32;
        if let Some(&slot) = slots.get(&i) {
            let mut stub = e::Function::new([]);
            let ty = signatures[i as usize];
            for p in 0..params[ty as usize] {
                stub.instruction(&e::Instruction::LocalGet(p));
            }
            stub.instruction(&e::Instruction::I32Const(slot))
                .instruction(&e::Instruction::CallIndirect {
                    type_index: ty,
                    table_index: table,
                })
                .instruction(&e::Instruction::End);
            code.function(&stub);
        } else {
            retain_data(b, &mut retained)?;
            code.raw(b.as_bytes());
        }
    }
    let mut passive = e::DataSection::new();
    for (i, d) in data.into_iter().enumerate() {
        let d = if retained[i] { d } else { &[] };
        passive.passive(d.iter().copied());
    }
    let mut app = e::Module::new();
    for p in Parser::new(0).parse_all(bytes) {
        let p = p?;
        match p {
            Payload::FunctionSection(s) => {
                app.section(&e::RawSection {
                    id: 3,
                    data: &bytes[s.range().start as usize..s.range().end as usize],
                })
                .section(&table_section);
            }
            Payload::TableSection(_) => (),
            Payload::ExportSection(_) => {
                app.section(&exports);
            }
            Payload::CodeSectionStart { .. } => {
                app.section(&code);
            }
            Payload::DataSection(_) => {
                app.section(&passive);
            }
            Payload::CustomSection(s) if s.name() == stack_trace::SECTION => {
                let map = traces.as_mut().unwrap();
                if !map.initialization.packages.is_empty() {
                    let traced = stack_trace::traced_packages(&map.frames);
                    map.initialization
                        .packages
                        .retain(|p, _| traced.contains(p.as_str()));
                }
                custom(
                    &mut app,
                    stack_trace::SECTION,
                    &stack_trace::encode(
                        &map.frames,
                        map.loader.as_deref(),
                        &map.platform,
                        &map.initialization,
                    )?,
                );
            }
            Payload::CustomSection(s) if s.name() == resources::SECTION => {
                app.section(&resources.as_ref().unwrap()[0]);
            }
            _ => {
                if let Some((id, range)) = p.as_section() {
                    app.section(&e::RawSection {
                        id,
                        data: &bytes[range.start as usize..range.end as usize],
                    });
                }
            }
        }
    }
    custom(&mut app, SECTION, &serde_json::to_vec(&plan.manifest)?);
    Ok(Output {
        main: finish(app)?,
        manifest: plan.manifest,
        libraries,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn main_data_scan_agrees_with_reencoder() -> Result<()> {
        use e::Instruction::*;
        let mut function = e::Function::new([]);
        function
            .instruction(&ArrayNewData {
                array_type_index: 0,
                array_data_index: 4,
            })
            .instruction(&ArrayInitData {
                array_type_index: 0,
                array_data_index: 2,
            })
            .instruction(&MemoryInit {
                mem: 0,
                data_index: 1,
            })
            .instruction(&DataDrop(3))
            .instruction(&GlobalGet(5))
            .instruction(&Call(6))
            .instruction(&End);
        // This tests decoding only. The instruction sequence needs no module.
        let bytes = function.into_raw_body();
        let body = FunctionBody::new(wasmparser::BinaryReader::new(&bytes, 0));
        let mut refs = References::default();
        refs.collect(&body, |_| {})?;
        let mut retained = [false; 7];
        retain_data(&body, &mut retained)?;
        assert_eq!(retained, [false, true, true, true, true, false, false]);
        assert_eq!(
            retained,
            std::array::from_fn(|i| refs.data.contains_key(&(i as u32)))
        );
        Ok(())
    }

    #[test]
    fn split_sections_borrow_records_and_restore_original_order() -> Result<()> {
        for owners in [&[][..], &[1, 0, 2, 1, 0][..]] {
            let mut builder = resources::Builder::default();
            let mut payload = resources::Payload::default();
            for n in 0..owners.len() {
                payload.bytes(&mut builder, &[n as u8; 31])?;
            }
            let key = payload.finish(&mut builder)?;
            let data = builder.finish()?.unwrap();
            let mut modules = [Part::default(), Part::default(), Part::default()];
            let sections = packs(&data, owners, &mut modules)?;
            let mut module = e::Module::new();
            for (id, section) in sections.iter().enumerate() {
                assert_eq!(
                    section.records.len(),
                    owners.iter().filter(|&&o| o == id).count()
                );
                for record in &section.records {
                    assert!(data.as_ptr_range().contains(&record.as_ptr()));
                }
                module.section(section);
            }
            let wasm = finish(module)?;
            let mut parts = Vec::new();
            for payload in Parser::new(0).parse_all(&wasm) {
                if let Payload::CustomSection(section) = payload? {
                    assert_eq!(section.name(), PACK);
                    parts.push(section.data());
                }
            }
            let restored = restore(parts.remove(0), parts)?;
            assert_eq!(restored, data);
            let mut store = resources::Store::default();
            store.register_owned(restored.into())?;
            assert_eq!(store.length(key)?, owners.len() * 31);
        }
        Ok(())
    }
}
