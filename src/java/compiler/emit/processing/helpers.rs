use super::files::*;
use super::*;

impl Method<'_> {
    pub(super) fn flag(&mut self, name: &str) -> Result<()> {
        self.load(0)?;
        self.integer(1)?;
        self.put(name, "Z")
    }
    pub(super) fn initialize(&mut self, name: &str, ty: &str, implementation: &str) -> Result<()> {
        self.load(0)?;
        self.create(implementation)?;
        self.put(name, ty)
    }
    pub(super) fn null(&mut self) -> Result<()> {
        self.op(0x01, 0, 1)
    }
    pub(super) fn pop(&mut self) -> Result<()> {
        self.op(0x57, 1, 0)
    }
    pub(super) fn concat(&mut self) -> Result<()> {
        self.call(STR, "concat", &[STR], STR)
    }
    pub(super) fn append(&mut self, s: &str) -> Result<()> {
        self.literal(s)?;
        self.concat()
    }
    pub(super) fn substring(&mut self, start: usize) -> Result<()> {
        self.integer(start.try_into()?)?;
        self.call(STR, "substring", &["I"], STR)
    }
    pub(super) fn text(&mut self) -> Result<()> {
        self.call(OBJ, "toString", &[], STR)
    }
    pub(super) fn equals(&mut self, s: &str) -> Result<()> {
        self.literal(s)?;
        self.call(STR, "equals", &[OBJ], "Z")
    }
    pub(super) fn create(&mut self, ty: &str) -> Result<()> {
        self.new_object(ty)?;
        self.init(ty, &[])
    }
    pub(super) fn init(&mut self, ty: &str, args: &[&str]) -> Result<()> {
        self.call(ty, "<init>", args, "V")
    }
    pub(super) fn raise(&mut self, ty: &str) -> Result<()> {
        self.create(ty)?;
        self.op(0xbf, 1, 0)
    }
    pub(super) fn throw_message(&mut self, ty: &str) -> Result<()> {
        self.init(ty, &[STR])?;
        self.op(0xbf, 1, 0)
    }
    pub(super) fn fail(&mut self, ty: &str, i: u16) -> Result<()> {
        self.new_object(ty)?;
        self.load(i)?;
        self.throw_message(ty)
    }
    pub(super) fn error(&mut self, ty: &str, text: &str) -> Result<()> {
        self.new_object(ty)?;
        self.literal(text)?;
        self.throw_message(ty)
    }
    pub(super) fn change(&mut self, ty: &str, op: &str) -> Result<()> {
        self.interface(ty, op, &[OBJ], "Z")?;
        self.pop()
    }
    pub(super) fn path(&mut self, name: &str) -> Result<()> {
        self.new_object(FILE)?;
        self.literal(name)?;
        self.init(FILE, &[STR])?;
        self.call(FILE, "toPath", &[], PATH)
    }
    pub(super) fn model_field(&mut self, name: &str, ty: &str) -> Result<()> {
        self.get("model", MODEL)?;
        self.read_from(MODEL, name, ty)
    }
}

impl Binding {
    pub(super) fn list_view(&mut self, method: &str, field: &str, ty: &str) -> Result<()> {
        self.method(PUBLIC, method, &[], LIST, |m| {
            m.get(field, LIST)?;
            m.static_call(COLLECTIONS, "unmodifiableList", &[LIST], LIST)?;
            m.ret(LIST)
        })?;
        self.return_signature(LIST, &format!("+L{ty};"));
        Ok(())
    }
    pub(super) fn accessor(
        &mut self,
        method: &str,
        field: &str,
        ty: &str,
        result: &str,
    ) -> Result<()> {
        self.method(PUBLIC, method, &[], result, |m| {
            m.get(field, ty)?;
            m.ret(result)
        })
    }
    pub(super) fn visitor(&mut self, visitor: &str, method: &str, interface: &str) -> Result<()> {
        self.method(PUBLIC, "accept", &[visitor, OBJ], OBJ, |m| {
            m.load(1)?;
            m.load(0)?;
            m.load(2)?;
            m.interface(visitor, method, &[interface, OBJ], OBJ)?;
            m.ret(OBJ)
        })
    }
}

impl Method<'_> {
    pub(super) fn load_all(&mut self, indices: &[u16]) -> Result<()> {
        for &i in indices {
            self.load(i)?;
        }
        Ok(())
    }
    pub(super) fn step(&mut self, local: u16, delta: i32) -> Result<()> {
        self.load(local)?;
        self.integer(delta)?;
        self.op(0x60, 2, 1)?;
        self.store(local, "I")
    }
    pub(super) fn int_local(&mut self, local: u16, value: i32) -> Result<()> {
        self.integer(value)?;
        self.store(local, "I")
    }
    pub(super) fn empty_local(&mut self, local: u16, ty: &str) -> Result<()> {
        self.null()?;
        self.store(local, ty)
    }
    pub(super) fn bool_result(&mut self, value: bool) -> Result<()> {
        self.integer(i32::from(value))?;
        self.ret("Z")
    }
    pub(super) fn item(&mut self, index: u16, ty: &str) -> Result<()> {
        self.load(index)?;
        self.interface(LIST, "get", &["I"], OBJ)?;
        self.cast(ty)
    }
    pub(super) fn map_get(&mut self, key: u16, ty: &str) -> Result<()> {
        self.load(key)?;
        self.interface(MAP, "get", &[OBJ], OBJ)?;
        self.cast(ty)
    }
    pub(super) fn map_put(&mut self) -> Result<()> {
        self.interface(MAP, "put", &[OBJ, OBJ], OBJ)?;
        self.pop()
    }
    pub(super) fn string_at(&mut self, array: u16, index: i32) -> Result<()> {
        self.load(array)?;
        self.integer(index)?;
        self.op(0x32, 2, 1)
    }
    pub(super) fn length(&mut self, s: u16) -> Result<()> {
        self.load(s)?;
        self.call(STR, "length", &[], "I")
    }
    pub(super) fn char_at(&mut self, s: u16, index: u16) -> Result<()> {
        self.load_all(&[s, index])?;
        self.call(STR, "charAt", &["I"], "C")
    }
}
