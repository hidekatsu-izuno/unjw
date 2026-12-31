// SPDX-License-Identifier: Apache-2.0

package others;

import com.sun.source.tree.VariableTree;
import com.sun.source.util.JavacTask;
import com.sun.source.util.TreePathScanner;
import com.sun.source.util.Trees;
import java.net.URI;
import java.util.*;
import javax.lang.model.element.*;
import javax.lang.model.type.*;
import javax.lang.model.util.*;
import javax.tools.*;
import org.junit.jupiter.api.*;
import static org.junit.jupiter.api.Assertions.*;

@SuppressWarnings("deprecation")
class LanguageVisitorTest {
    private static StandardJavaFileManager files;
    private static Types types;
    private static Elements elements;
    private static TypeElement sample;
    private static TypeElement record;
    private static TypeElement enumeration;
    private static VariableElement constant;
    private static ExecutableElement method;
    private static VariableElement field;
    private static AnnotationMirror mirror;
    private static AnnotationValue argument;
    private static final Map<String, VariableElement> variables = new HashMap<>();

    @BeforeAll
    static void analyzeSource() throws Exception {
        JavaCompiler compiler = ToolProvider.getSystemJavaCompiler();
        files = compiler.getStandardFileManager(null, Locale.ROOT, null);
        JavaFileObject unit = SimpleJavaFileObject.forSource(URI.create("string:///sample/Box.java"), """
                package sample;
                @Deprecated(since = "9")
                class Box<T extends Number & Runnable> {
                    public int count;
                    public void add(int n) { count += n; }
                    void inspect(Object value) {
                        int local = 1;
                        if (value instanceof String text) count += text.length();
                        try (var input = new java.io.StringReader("a")) {
                            count += input.read() + local;
                        } catch (java.io.IOException | IllegalArgumentException failure) {
                            count = 0;
                        }
                    }
                }
                record Pair(String left, int right) {}
                enum Color { RED, BLUE }
                """);
        JavacTask task = (JavacTask) compiler.getTask(null, files, null, List.of("-proc:none"), null, List.of(unit));
        var units = task.parse();
        task.analyze();
        Trees trees = Trees.instance(task);
        var collect = new TreePathScanner<Void, Void>() {
            @Override public Void visitVariable(VariableTree variable, Void p) {
                if (trees.getElement(getCurrentPath()) instanceof VariableElement e)
                    variables.put(variable.getName().toString(), e);
                return super.visitVariable(variable, p);
            }
        };
        units.forEach(unitTree -> collect.scan(unitTree, null));
        types = task.getTypes();
        elements = task.getElements();
        sample = elements.getTypeElement("sample.Box");
        record = elements.getTypeElement("sample.Pair");
        enumeration = elements.getTypeElement("sample.Color");
        constant = ElementFilter.fieldsIn(enumeration.getEnclosedElements()).getFirst();
        method = ElementFilter.methodsIn(sample.getEnclosedElements()).stream()
                .filter(m -> m.getSimpleName().contentEquals("add")).findFirst().orElseThrow();
        field = ElementFilter.fieldsIn(sample.getEnclosedElements()).getFirst();
        mirror = sample.getAnnotationMirrors().getFirst();
        argument = mirror.getElementValues().values().iterator().next();
    }

    @AfterAll
    static void closeFiles() throws Exception {
        files.close();
    }

    @Test
    void filtersRetainKindsAndDeclarationOrder() {
        var all = record.getEnclosedElements();
        var set = new LinkedHashSet<>(all);
        assertEquals(2, ElementFilter.recordComponentsIn(all).size());
        assertEquals("left", ElementFilter.recordComponentsIn(set).iterator().next().getSimpleName().toString());
        assertEquals(2, ElementFilter.fieldsIn(set).size());
        assertEquals(1, ElementFilter.constructorsIn(set).size());
        assertEquals(5, ElementFilter.methodsIn(set).size());
        assertEquals(3, ElementFilter.typesIn(elements.getPackageElement("sample").getEnclosedElements()).size());
        assertEquals(Set.of(sample), ElementFilter.typesIn(Set.of(field, sample)));
        assertEquals(1, ElementFilter.packagesIn(List.of(sample, elements.getPackageOf(sample))).size());
        assertEquals(1, ElementFilter.packagesIn(Set.of(sample, elements.getPackageOf(sample))).size());
        var base = elements.getModuleElement("java.base");
        assertEquals(List.of(base), ElementFilter.modulesIn(List.of(sample, base)));
        assertEquals(Set.of(base), ElementFilter.modulesIn(Set.of(sample, base)));
        assertFalse(ElementFilter.exportsIn(base.getDirectives()).isEmpty());
        assertFalse(ElementFilter.usesIn(base.getDirectives()).isEmpty());
        assertFalse(ElementFilter.providesIn(base.getDirectives()).isEmpty());
        assertTrue(ElementFilter.requiresIn(base.getDirectives()).isEmpty());
        assertFalse(ElementFilter.requiresIn(elements.getModuleElement("java.sql").getDirectives()).isEmpty());
    }

    @Test
    void defaultsOfSimpleTypeVisitor6() {
        class Arrays extends SimpleTypeVisitor6<String, Void> {
            Arrays() { super(); }
            Arrays(String fallback) { super(fallback); }
            String fallback() { return DEFAULT_VALUE; }
            @Override public String visitArray(ArrayType type, Void p) { return type.getComponentType().toString(); }
        }
        var empty = new Arrays();
        var configured = new Arrays("fallback");
        assertNull(empty.fallback());
        assertEquals("fallback", configured.fallback());
        assertEquals("int", configured.visit(types.getArrayType(field.asType())));
        assertNull(empty.visit(types.getNullType()));
        assertEquals("fallback", configured.visit(types.getNullType(), null));
    }

    @Test
    void defaultsOfSimpleTypeVisitor7() {
        class Arrays extends SimpleTypeVisitor7<String, Void> {
            Arrays() { super(); }
            Arrays(String fallback) { super(fallback); }
            @Override public String visitArray(ArrayType type, Void p) { return type.getComponentType().toString(); }
        }
        var empty = new Arrays();
        var configured = new Arrays("fallback");
        assertEquals("int", configured.visit(types.getArrayType(field.asType())));
        assertNull(empty.visit(types.getNullType()));
        assertEquals("fallback", configured.visit(types.getNullType(), null));
    }

    @Test
    void defaultsOfSimpleTypeVisitor8() {
        class Arrays extends SimpleTypeVisitor8<String, Void> {
            Arrays() { super(); }
            Arrays(String fallback) { super(fallback); }
            @Override public String visitArray(ArrayType type, Void p) { return type.getComponentType().toString(); }
        }
        var empty = new Arrays();
        var configured = new Arrays("fallback");
        assertEquals("int", configured.visit(types.getArrayType(field.asType())));
        assertNull(empty.visit(types.getNullType()));
        assertEquals("fallback", configured.visit(types.getNullType(), null));
    }

    @Test
    void defaultsOfSimpleTypeVisitor9() {
        class Arrays extends SimpleTypeVisitor9<String, Void> {
            Arrays() { super(); }
            Arrays(String fallback) { super(fallback); }
            @Override public String visitArray(ArrayType type, Void p) { return type.getComponentType().toString(); }
        }
        var empty = new Arrays();
        var configured = new Arrays("fallback");
        assertEquals("int", configured.visit(types.getArrayType(field.asType())));
        assertNull(empty.visit(types.getNullType()));
        assertEquals("fallback", configured.visit(types.getNullType(), null));
    }

    @Test
    void defaultsOfSimpleTypeVisitor14() {
        class Arrays extends SimpleTypeVisitor14<String, Void> {
            Arrays() { super(); }
            Arrays(String fallback) { super(fallback); }
            @Override public String visitArray(ArrayType type, Void p) { return type.getComponentType().toString(); }
        }
        var empty = new Arrays();
        var configured = new Arrays("fallback");
        assertEquals("int", configured.visit(types.getArrayType(field.asType())));
        assertNull(empty.visit(types.getNullType()));
        assertEquals("fallback", configured.visit(types.getNullType(), null));
    }

    @Test
    void defaultsOfTypeKindVisitor6() {
        class Integers extends TypeKindVisitor6<String, Void> {
            Integers() { super(); }
            Integers(String fallback) { super(fallback); }
            @Override public String visitPrimitiveAsInt(PrimitiveType type, Void p) { return type.toString(); }
        }
        var empty = new Integers();
        var configured = new Integers("fallback");
        assertEquals("int", configured.visit(field.asType()));
        assertNull(empty.visit(types.getPrimitiveType(TypeKind.BYTE)));
        assertEquals("fallback", configured.visit(types.getPrimitiveType(TypeKind.BYTE), null));
    }

    @Test
    void defaultsOfTypeKindVisitor7() {
        class Integers extends TypeKindVisitor7<String, Void> {
            Integers() { super(); }
            Integers(String fallback) { super(fallback); }
            @Override public String visitPrimitiveAsInt(PrimitiveType type, Void p) { return type.toString(); }
        }
        var empty = new Integers();
        var configured = new Integers("fallback");
        assertEquals("int", configured.visit(field.asType()));
        assertNull(empty.visit(types.getPrimitiveType(TypeKind.BYTE)));
        assertEquals("fallback", configured.visit(types.getPrimitiveType(TypeKind.BYTE), null));
    }

    @Test
    void defaultsOfTypeKindVisitor8() {
        class Integers extends TypeKindVisitor8<String, Void> {
            Integers() { super(); }
            Integers(String fallback) { super(fallback); }
            @Override public String visitPrimitiveAsInt(PrimitiveType type, Void p) { return type.toString(); }
        }
        var empty = new Integers();
        var configured = new Integers("fallback");
        assertEquals("int", configured.visit(field.asType()));
        assertNull(empty.visit(types.getPrimitiveType(TypeKind.BYTE)));
        assertEquals("fallback", configured.visit(types.getPrimitiveType(TypeKind.BYTE), null));
    }

    @Test
    void defaultsOfTypeKindVisitor9() {
        class Integers extends TypeKindVisitor9<String, Void> {
            Integers() { super(); }
            Integers(String fallback) { super(fallback); }
            @Override public String visitPrimitiveAsInt(PrimitiveType type, Void p) { return type.toString(); }
        }
        var empty = new Integers();
        var configured = new Integers("fallback");
        assertEquals("int", configured.visit(field.asType()));
        assertNull(empty.visit(types.getPrimitiveType(TypeKind.BYTE)));
        assertEquals("fallback", configured.visit(types.getPrimitiveType(TypeKind.BYTE), null));
    }

    @Test
    void defaultsOfTypeKindVisitor14() {
        class Integers extends TypeKindVisitor14<String, Void> {
            Integers() { super(); }
            Integers(String fallback) { super(fallback); }
            @Override public String visitPrimitiveAsInt(PrimitiveType type, Void p) { return type.toString(); }
        }
        var empty = new Integers();
        var configured = new Integers("fallback");
        assertEquals("int", configured.visit(field.asType()));
        assertNull(empty.visit(types.getPrimitiveType(TypeKind.BYTE)));
        assertEquals("fallback", configured.visit(types.getPrimitiveType(TypeKind.BYTE), null));
    }

    @Test
    void defaultsOfSimpleElementVisitor6() {
        class Methods extends SimpleElementVisitor6<String, Void> {
            Methods() { super(); }
            Methods(String fallback) { super(fallback); }
            @Override public String visitExecutable(ExecutableElement e, Void p) { return e.getSimpleName().toString(); }
        }
        var empty = new Methods();
        var configured = new Methods("fallback");
        assertEquals("add", configured.visit(method));
        assertNull(empty.visit(sample));
        assertEquals("fallback", configured.visit(sample, null));
    }

    @Test
    void defaultsOfSimpleElementVisitor7() {
        class Methods extends SimpleElementVisitor7<String, Void> {
            Methods() { super(); }
            Methods(String fallback) { super(fallback); }
            @Override public String visitExecutable(ExecutableElement e, Void p) { return e.getSimpleName().toString(); }
        }
        var empty = new Methods();
        var configured = new Methods("fallback");
        assertEquals("add", configured.visit(method));
        assertNull(empty.visit(sample));
        assertEquals("fallback", configured.visit(sample, null));
    }

    @Test
    void defaultsOfSimpleElementVisitor8() {
        class Methods extends SimpleElementVisitor8<String, Void> {
            Methods() { super(); }
            Methods(String fallback) { super(fallback); }
            @Override public String visitExecutable(ExecutableElement e, Void p) { return e.getSimpleName().toString(); }
        }
        var empty = new Methods();
        var configured = new Methods("fallback");
        assertEquals("add", configured.visit(method));
        assertNull(empty.visit(sample));
        assertEquals("fallback", configured.visit(sample, null));
    }

    @Test
    void defaultsOfSimpleElementVisitor9() {
        class Methods extends SimpleElementVisitor9<String, Void> {
            Methods() { super(); }
            Methods(String fallback) { super(fallback); }
            @Override public String visitExecutable(ExecutableElement e, Void p) { return e.getSimpleName().toString(); }
        }
        var empty = new Methods();
        var configured = new Methods("fallback");
        assertEquals("add", configured.visit(method));
        assertNull(empty.visit(sample));
        assertEquals("fallback", configured.visit(sample, null));
    }

    @Test
    void defaultsOfSimpleElementVisitor14() {
        class Methods extends SimpleElementVisitor14<String, Void> {
            Methods() { super(); }
            Methods(String fallback) { super(fallback); }
            @Override public String visitExecutable(ExecutableElement e, Void p) { return e.getSimpleName().toString(); }
        }
        var empty = new Methods();
        var configured = new Methods("fallback");
        assertEquals("add", configured.visit(method));
        assertNull(empty.visit(sample));
        assertEquals("fallback", configured.visit(sample, null));
    }

    @Test
    void defaultsOfElementKindVisitor6() {
        class Fields extends ElementKindVisitor6<String, Void> {
            Fields() { super(); }
            Fields(String fallback) { super(fallback); }
            @Override public String visitVariableAsField(VariableElement e, Void p) { return e.getSimpleName().toString(); }
        }
        var empty = new Fields();
        var configured = new Fields("fallback");
        assertEquals("count", configured.visit(field));
        assertNull(empty.visit(sample));
        assertEquals("fallback", configured.visit(sample, null));
    }

    @Test
    void defaultsOfElementKindVisitor7() {
        class Fields extends ElementKindVisitor7<String, Void> {
            Fields() { super(); }
            Fields(String fallback) { super(fallback); }
            @Override public String visitVariableAsField(VariableElement e, Void p) { return e.getSimpleName().toString(); }
        }
        var empty = new Fields();
        var configured = new Fields("fallback");
        assertEquals("count", configured.visit(field));
        assertNull(empty.visit(sample));
        assertEquals("fallback", configured.visit(sample, null));
    }

    @Test
    void defaultsOfElementKindVisitor8() {
        class Fields extends ElementKindVisitor8<String, Void> {
            Fields() { super(); }
            Fields(String fallback) { super(fallback); }
            @Override public String visitVariableAsField(VariableElement e, Void p) { return e.getSimpleName().toString(); }
        }
        var empty = new Fields();
        var configured = new Fields("fallback");
        assertEquals("count", configured.visit(field));
        assertNull(empty.visit(sample));
        assertEquals("fallback", configured.visit(sample, null));
    }

    @Test
    void defaultsOfElementKindVisitor9() {
        class Fields extends ElementKindVisitor9<String, Void> {
            Fields() { super(); }
            Fields(String fallback) { super(fallback); }
            @Override public String visitVariableAsField(VariableElement e, Void p) { return e.getSimpleName().toString(); }
        }
        var empty = new Fields();
        var configured = new Fields("fallback");
        assertEquals("count", configured.visit(field));
        assertNull(empty.visit(sample));
        assertEquals("fallback", configured.visit(sample, null));
    }

    @Test
    void defaultsOfElementKindVisitor14() {
        class Fields extends ElementKindVisitor14<String, Void> {
            Fields() { super(); }
            Fields(String fallback) { super(fallback); }
            @Override public String visitVariableAsField(VariableElement e, Void p) { return e.getSimpleName().toString(); }
        }
        var empty = new Fields();
        var configured = new Fields("fallback");
        assertEquals("count", configured.visit(field));
        assertNull(empty.visit(sample));
        assertEquals("fallback", configured.visit(sample, null));
    }

    @Test
    void defaultsOfElementScanner6() {
        class Variables extends ElementScanner6<String, Void> {
            Variables() { super(); }
            Variables(String fallback) { super(fallback); }
            String fallback() { return DEFAULT_VALUE; }
            @Override public String visitVariable(VariableElement e, Void p) { return e.getSimpleName().toString(); }
        }
        var empty = new Variables();
        var configured = new Variables("fallback");
        assertNull(empty.fallback());
        assertEquals("fallback", configured.fallback());
        assertEquals("n", configured.scan(method, null));
        assertNull(empty.scan(List.of(), null));
        assertEquals("fallback", configured.scan(List.of(), null));
    }

    @Test
    void defaultsOfElementScanner7() {
        class Variables extends ElementScanner7<String, Void> {
            Variables() { super(); }
            Variables(String fallback) { super(fallback); }
            @Override public String visitVariable(VariableElement e, Void p) { return e.getSimpleName().toString(); }
        }
        var empty = new Variables();
        var configured = new Variables("fallback");
        assertEquals("n", configured.scan(method, null));
        assertNull(empty.scan(List.of(), null));
        assertEquals("fallback", configured.scan(List.of(), null));
    }

    @Test
    void defaultsOfElementScanner8() {
        class Variables extends ElementScanner8<String, Void> {
            Variables() { super(); }
            Variables(String fallback) { super(fallback); }
            @Override public String visitVariable(VariableElement e, Void p) { return e.getSimpleName().toString(); }
        }
        var empty = new Variables();
        var configured = new Variables("fallback");
        assertEquals("n", configured.scan(method, null));
        assertNull(empty.scan(List.of(), null));
        assertEquals("fallback", configured.scan(List.of(), null));
    }

    @Test
    void defaultsOfElementScanner9() {
        class Variables extends ElementScanner9<String, Void> {
            Variables() { super(); }
            Variables(String fallback) { super(fallback); }
            @Override public String visitVariable(VariableElement e, Void p) { return e.getSimpleName().toString(); }
        }
        var empty = new Variables();
        var configured = new Variables("fallback");
        assertEquals("n", configured.scan(method, null));
        assertNull(empty.scan(List.of(), null));
        assertEquals("fallback", configured.scan(List.of(), null));
    }

    @Test
    void defaultsOfElementScanner14() {
        class Variables extends ElementScanner14<String, Void> {
            Variables() { super(); }
            Variables(String fallback) { super(fallback); }
            @Override public String visitVariable(VariableElement e, Void p) { return e.getSimpleName().toString(); }
        }
        var empty = new Variables();
        var configured = new Variables("fallback");
        assertEquals("n", configured.scan(method, null));
        assertNull(empty.scan(List.of(), null));
        assertEquals("fallback", configured.scan(List.of(), null));
    }

    @Test
    void defaultsOfSimpleAnnotationValueVisitor6() {
        class Numbers extends SimpleAnnotationValueVisitor6<String, Void> {
            Numbers() { super(); }
            Numbers(String fallback) { super(fallback); }
            String fallback() { return DEFAULT_VALUE; }
            @Override public String visitInt(int value, Void p) { return Integer.toString(value); }
        }
        var empty = new Numbers();
        var configured = new Numbers("fallback");
        assertNull(empty.fallback());
        assertEquals("fallback", configured.fallback());
        assertEquals("19", configured.visitInt(19, null));
        assertNull(empty.visit(argument));
        assertEquals("fallback", configured.visit(argument, null));
    }

    @Test
    void defaultsOfSimpleAnnotationValueVisitor7() {
        class Numbers extends SimpleAnnotationValueVisitor7<String, Void> {
            Numbers() { super(); }
            Numbers(String fallback) { super(fallback); }
            @Override public String visitInt(int value, Void p) { return Integer.toString(value); }
        }
        var empty = new Numbers();
        var configured = new Numbers("fallback");
        assertEquals("19", configured.visitInt(19, null));
        assertNull(empty.visit(argument));
        assertEquals("fallback", configured.visit(argument, null));
    }

    @Test
    void defaultsOfSimpleAnnotationValueVisitor8() {
        class Numbers extends SimpleAnnotationValueVisitor8<String, Void> {
            Numbers() { super(); }
            Numbers(String fallback) { super(fallback); }
            @Override public String visitInt(int value, Void p) { return Integer.toString(value); }
        }
        var empty = new Numbers();
        var configured = new Numbers("fallback");
        assertEquals("19", configured.visitInt(19, null));
        assertNull(empty.visit(argument));
        assertEquals("fallback", configured.visit(argument, null));
    }

    @Test
    void defaultsOfSimpleAnnotationValueVisitor9() {
        class Numbers extends SimpleAnnotationValueVisitor9<String, Void> {
            Numbers() { super(); }
            Numbers(String fallback) { super(fallback); }
            @Override public String visitInt(int value, Void p) { return Integer.toString(value); }
        }
        var empty = new Numbers();
        var configured = new Numbers("fallback");
        assertEquals("19", configured.visitInt(19, null));
        assertNull(empty.visit(argument));
        assertEquals("fallback", configured.visit(argument, null));
    }

    @Test
    void defaultsOfSimpleAnnotationValueVisitor14() {
        class Numbers extends SimpleAnnotationValueVisitor14<String, Void> {
            Numbers() { super(); }
            Numbers(String fallback) { super(fallback); }
            @Override public String visitInt(int value, Void p) { return Integer.toString(value); }
        }
        var empty = new Numbers();
        var configured = new Numbers("fallback");
        assertEquals("19", configured.visitInt(19, null));
        assertNull(empty.visit(argument));
        assertEquals("fallback", configured.visit(argument, null));
    }

    @Test
    void dispatchTypeVisitor() {
        TypeVisitor<String, Void> visitor = new SimpleTypeVisitor14<>("fallback") {};
        assertEquals("fallback", visitor.visit(sample.asType(), null));
        assertEquals("fallback", visitor.visit(sample.asType()));
        assertEquals("fallback", visitor.visitNull(types.getNullType(), null));
        assertEquals("fallback", visitor.visitArray(types.getArrayType(sample.asType()), null));
        assertEquals("fallback", visitor.visitDeclared((DeclaredType) sample.asType(), null));
        assertEquals("fallback", visitor.visitTypeVariable((TypeVariable) sample.getTypeParameters().getFirst().asType(), null));
        assertEquals("fallback", visitor.visitWildcard(types.getWildcardType(null, null), null));
        assertEquals("fallback", visitor.visitExecutable((ExecutableType) method.asType(), null));
        assertEquals("fallback", visitor.visitNoType(types.getNoType(TypeKind.NONE), null));
        assertEquals("fallback", visitor.visitIntersection((IntersectionType) ((TypeVariable) sample.getTypeParameters().getFirst().asType()).getUpperBound(), null));
    }

    @Test
    void dispatchSimpleTypeVisitor6() {
        SimpleTypeVisitor6<String, Void> visitor = new SimpleTypeVisitor14<>("fallback") {};
        assertEquals("fallback", visitor.visitPrimitive(types.getPrimitiveType(TypeKind.INT), null));
        assertEquals("fallback", visitor.visitNull(types.getNullType(), null));
        assertEquals("fallback", visitor.visitDeclared((DeclaredType) sample.asType(), null));
        assertEquals("fallback", visitor.visitTypeVariable((TypeVariable) sample.getTypeParameters().getFirst().asType(), null));
        assertEquals("fallback", visitor.visitWildcard(types.getWildcardType(null, null), null));
        assertEquals("fallback", visitor.visitExecutable((ExecutableType) method.asType(), null));
        assertEquals("fallback", visitor.visitNoType(types.getNoType(TypeKind.NONE), null));
    }

    @Test
    void dispatchTypeKindVisitor6() {
        TypeKindVisitor6<String, Void> visitor = new TypeKindVisitor14<>("fallback") {};
        assertEquals("fallback", visitor.visitPrimitive(types.getPrimitiveType(TypeKind.INT), null));
        assertEquals("fallback", visitor.visitPrimitiveAsBoolean(types.getPrimitiveType(TypeKind.BOOLEAN), null));
        assertEquals("fallback", visitor.visitPrimitiveAsByte(types.getPrimitiveType(TypeKind.BYTE), null));
        assertEquals("fallback", visitor.visitPrimitiveAsShort(types.getPrimitiveType(TypeKind.SHORT), null));
        assertEquals("fallback", visitor.visitPrimitiveAsInt(types.getPrimitiveType(TypeKind.INT), null));
        assertEquals("fallback", visitor.visitPrimitiveAsLong(types.getPrimitiveType(TypeKind.LONG), null));
        assertEquals("fallback", visitor.visitPrimitiveAsChar(types.getPrimitiveType(TypeKind.CHAR), null));
        assertEquals("fallback", visitor.visitPrimitiveAsFloat(types.getPrimitiveType(TypeKind.FLOAT), null));
        assertEquals("fallback", visitor.visitPrimitiveAsDouble(types.getPrimitiveType(TypeKind.DOUBLE), null));
        assertEquals("fallback", visitor.visitNoType(types.getNoType(TypeKind.NONE), null));
        assertEquals("fallback", visitor.visitNoTypeAsVoid((NoType) method.getReturnType(), null));
        assertEquals("fallback", visitor.visitNoTypeAsPackage((NoType) elements.getPackageOf(sample).asType(), null));
        assertEquals("fallback", visitor.visitNoTypeAsModule((NoType) elements.getModuleElement("java.base").asType(), null));
        assertEquals("fallback", visitor.visitNoTypeAsNone(types.getNoType(TypeKind.NONE), null));
    }

    @Test
    void dispatchAnnotationValueVisitor() {
        AnnotationValueVisitor<String, Void> visitor = new SimpleAnnotationValueVisitor14<>("fallback") {};
        assertEquals("fallback", visitor.visit(argument, null));
        assertEquals("fallback", visitor.visit(argument));
        assertEquals("fallback", visitor.visitBoolean(true, null));
        assertEquals("fallback", visitor.visitByte((byte) 2, null));
        assertEquals("fallback", visitor.visitChar('A', null));
        assertEquals("fallback", visitor.visitDouble(2.5d, null));
        assertEquals("fallback", visitor.visitFloat(2.5f, null));
        assertEquals("fallback", visitor.visitLong(2L, null));
        assertEquals("fallback", visitor.visitShort((short) 2, null));
        assertEquals("fallback", visitor.visitString("sample", null));
        assertEquals("fallback", visitor.visitType(sample.asType(), null));
        assertEquals("fallback", visitor.visitEnumConstant(constant, null));
        assertEquals("fallback", visitor.visitAnnotation(mirror, null));
        assertEquals("fallback", visitor.visitArray(List.of(argument), null));
        assertThrows(UnknownAnnotationValueException.class, () -> visitor.visitUnknown(argument, null));
    }

    @Test
    void dispatchSimpleAnnotationValueVisitor6() {
        SimpleAnnotationValueVisitor6<String, Void> visitor = new SimpleAnnotationValueVisitor14<>("fallback") {};
        assertEquals("fallback", visitor.visitByte((byte) 2, null));
        assertEquals("fallback", visitor.visitChar('A', null));
        assertEquals("fallback", visitor.visitDouble(2.5d, null));
        assertEquals("fallback", visitor.visitFloat(2.5f, null));
        assertEquals("fallback", visitor.visitLong(2L, null));
        assertEquals("fallback", visitor.visitShort((short) 2, null));
        assertEquals("fallback", visitor.visitType(sample.asType(), null));
        assertEquals("fallback", visitor.visitEnumConstant(constant, null));
        assertEquals("fallback", visitor.visitAnnotation(mirror, null));
        assertEquals("fallback", visitor.visitArray(List.of(argument), null));
    }

    @Test
    void dispatchElementVisitor() {
        ElementVisitor<String, Void> visitor = new SimpleElementVisitor14<>("fallback") {};
        assertEquals("fallback", visitor.visit(sample, null));
        assertEquals("fallback", visitor.visit(sample));
        assertEquals("fallback", visitor.visitPackage(elements.getPackageOf(sample), null));
        assertEquals("fallback", visitor.visitType(sample, null));
        assertEquals("fallback", visitor.visitExecutable(method, null));
        assertEquals("fallback", visitor.visitTypeParameter(sample.getTypeParameters().getFirst(), null));
        assertThrows(UnknownElementException.class, () -> visitor.visitUnknown(sample, null));
        assertEquals("fallback", visitor.visitModule(elements.getModuleElement("java.base"), null));
        assertEquals("fallback", visitor.visitRecordComponent(record.getRecordComponents().getFirst(), null));
    }

    @Test
    void dispatchSimpleElementVisitor6() {
        SimpleElementVisitor6<String, Void> visitor = new SimpleElementVisitor14<>("fallback") {};
        assertEquals("fallback", visitor.visitPackage(elements.getPackageOf(sample), null));
        assertEquals("fallback", visitor.visitType(sample, null));
        assertEquals("fallback", visitor.visitVariable(field, null));
        assertEquals("fallback", visitor.visitExecutable(method, null));
        assertEquals("fallback", visitor.visitTypeParameter(sample.getTypeParameters().getFirst(), null));
    }

    @Test
    void dispatchElementKindVisitor6() {
        ElementKindVisitor6<String, Void> visitor = new ElementKindVisitor14<>("fallback") {};
        assertEquals("fallback", visitor.visitPackage(elements.getPackageOf(sample), null));
        assertEquals("fallback", visitor.visitType(sample, null));
        assertEquals("fallback", visitor.visitTypeAsAnnotationType(elements.getTypeElement("java.lang.Deprecated"), null));
        assertEquals("fallback", visitor.visitTypeAsClass(sample, null));
        assertEquals("fallback", visitor.visitTypeAsEnum(enumeration, null));
        assertEquals("fallback", visitor.visitTypeAsInterface(elements.getTypeElement("java.lang.Runnable"), null));
        assertEquals("fallback", visitor.visitTypeAsRecord(record, null));
        assertEquals("fallback", visitor.visitVariable(field, null));
        assertEquals("fallback", visitor.visitVariableAsEnumConstant(constant, null));
        assertEquals("fallback", visitor.visitVariableAsField(field, null));
        assertEquals("fallback", visitor.visitVariableAsParameter(method.getParameters().getFirst(), null));
        assertEquals("fallback", visitor.visitExecutable(method, null));
        assertEquals("fallback", visitor.visitExecutableAsConstructor(ElementFilter.constructorsIn(sample.getEnclosedElements()).getFirst(), null));
        assertEquals("fallback", visitor.visitExecutableAsMethod(method, null));
        assertEquals("fallback", visitor.visitTypeParameter(sample.getTypeParameters().getFirst(), null));
    }

    @Test
    void compilerModelPreservesOwnershipNamesAndModifiers() {
        assertEquals(Elements.Origin.EXPLICIT, elements.getOrigin(sample, mirror));
        Name name = elements.getName("Box");
        assertEquals(name.hashCode(), sample.getSimpleName().hashCode());
        assertTrue(name.contentEquals(sample.getSimpleName()));
        QualifiedNameable qualified = sample;
        assertTrue(qualified.getQualifiedName().contentEquals("sample.Box"));
        assertTrue(sample.getInterfaces().isEmpty());
        assertTrue(sample.getPermittedSubclasses().isEmpty());
        assertFalse(sample.getNestingKind().isNested());
        TypeParameterElement parameter = sample.getTypeParameters().getFirst();
        assertEquals(sample, parameter.getGenericElement());
        assertEquals(sample, parameter.getEnclosingElement());
        assertEquals(record, record.getRecordComponents().getFirst().getEnclosingElement());
        assertFalse(method.isDefault());
        assertTrue(method.getThrownTypes().isEmpty());
        assertEquals(sample, method.getEnclosingElement());
        assertFalse(field.isUnnamed());
        Element member = field;
        assertEquals(Set.of(Modifier.PUBLIC), member.getModifiers());
        assertEquals("public", Modifier.PUBLIC.toString());
        assertEquals(member.hashCode(), ElementFilter.fieldsIn(sample.getEnclosedElements()).getFirst().hashCode());
        assertEquals("sample", elements.getPackageOf(sample).getSimpleName().toString());
        assertFalse(elements.getPackageOf(sample).isUnnamed());
        assertTrue(ElementKind.INTERFACE.isInterface());
        assertTrue(record.getKind().isDeclaredType());
        assertTrue(field.getKind().isField());
        assertTrue(method.getKind().isExecutable());
        assertTrue(ElementKind.STATIC_INIT.isInitializer());
        assertTrue(ElementKind.LOCAL_VARIABLE.isVariable());
        assertFalse(sample.getKind().isVariable());
        assertEquals("\"9\"", argument.toString());
        assertEquals("9", argument.accept(new SimpleAnnotationValueVisitor14<String, Void>() {
            public String visitString(String value, Void ignored) { return value; }
        }, null));
    }

    @Test
    void moduleDirectivesReferToActualServicesAndDependencies() {
        ModuleElement base = elements.getModuleElement("java.base");
        assertTrue(base.getSimpleName().contentEquals("base"));
        assertFalse(base.isOpen());
        assertNull(base.getEnclosingElement());
        assertTrue(base.getEnclosedElements().contains(elements.getPackageElement("java.lang")));
        var requirements = ElementFilter.requiresIn(elements.getModuleElement("java.sql").getDirectives());
        assertTrue(requirements.stream().anyMatch(r -> !r.isStatic() && r.getDependency().equals(base)));
        var uses = ElementFilter.usesIn(base.getDirectives());
        assertTrue(uses.stream().anyMatch(u -> u.getService().getQualifiedName().contentEquals("java.nio.file.spi.FileSystemProvider")));
        var provides = ElementFilter.providesIn(base.getDirectives());
        for (var provision : provides) {
            assertNotNull(provision.getService());
            assertFalse(provision.getImplementations().isEmpty());
        }
    }

    @Test
    void unknownModelExceptionsKeepTheArgumentAndOffendingConstruct() {
        Object token = new Object();
        TypeMirror type = field.asType();
        assertTrue(type.equals(type));
        assertEquals(type.hashCode(), field.asType().hashCode());
        assertNull(type.getAnnotation(Deprecated.class));
        assertEquals(0, type.getAnnotationsByType(Deprecated.class).length);
        var unknownType = new UnknownTypeException(type, token);
        assertSame(type, unknownType.getUnknownType());
        assertSame(token, unknownType.getArgument());
        var unknownElement = new UnknownElementException(field, token);
        assertSame(field, unknownElement.getUnknownElement());
        assertSame(token, unknownElement.getArgument());
        var unknownValue = new UnknownAnnotationValueException(argument, token);
        assertSame(argument, unknownValue.getUnknownAnnotationValue());
        assertSame(token, unknownValue.getArgument());
        var directive = elements.getModuleElement("java.base").getDirectives().getFirst();
        var unknownDirective = new UnknownDirectiveException(directive, token);
        assertSame(directive, unknownDirective.getUnknownDirective());
        assertSame(token, unknownDirective.getArgument());
    }

    @Test
    void olderVisitorsRejectKindsAddedAfterTheirRelease() {
        AbstractElementVisitor6<String, Void> legacy = new SimpleElementVisitor6<>("legacy") {};
        var base = elements.getModuleElement("java.base");
        assertThrows(UnknownElementException.class, () -> legacy.visitModule(base, null));
        assertThrows(UnknownElementException.class, () -> legacy.visitUnknown(sample, null));
        var intersection = (IntersectionType) ((TypeVariable) sample.getTypeParameters().getFirst().asType()).getUpperBound();
        AbstractTypeVisitor6<String, Void> early = new SimpleTypeVisitor6<>("old") {};
        assertThrows(UnknownTypeException.class, () -> early.visitIntersection(intersection, null));
        assertThrows(UnknownTypeException.class, () -> early.visitUnknown(intersection, null));
        TypeKindVisitor8<String, Void> later = new TypeKindVisitor8<>("new") {};
        assertEquals("new", later.visitIntersection(intersection, null));
        var modern = new ElementKindVisitor14<String, Void>("record") {};
        assertEquals("record", modern.visitTypeAsRecord(record, null));
        assertEquals("record", modern.visitRecordComponent(record.getRecordComponents().getFirst(), null));
    }

    @Test void sourceLevelDeterminesWhichVariableKindsCanBeVisited() {
        var local = variables.get("local");
        var text = variables.get("text");
        var input = variables.get("input");
        var failure = variables.get("failure");
        assertEquals(ElementKind.LOCAL_VARIABLE, local.getKind());
        assertEquals(ElementKind.BINDING_VARIABLE, text.getKind());
        assertEquals(ElementKind.RESOURCE_VARIABLE, input.getKind());
        assertEquals(ElementKind.EXCEPTION_PARAMETER, failure.getKind());
        ElementKindVisitor6<String, Void> old = new ElementKindVisitor6<>("old") {};
        assertEquals("old", old.visitVariableAsLocalVariable(local, null));
        assertEquals("old", old.visitVariableAsExceptionParameter(failure, null));
        assertThrows(UnknownElementException.class, () -> old.visitVariableAsResourceVariable(input, null));
        assertThrows(UnknownElementException.class, () -> old.visitVariableAsBindingVariable(text, null));
        ElementKindVisitor7<String, Void> resources = new ElementKindVisitor7<>("resource") {};
        assertEquals("resource", resources.visitVariableAsResourceVariable(input, null));
        SimpleElementVisitor7<String, Void> simple = new SimpleElementVisitor7<>("accepted") {};
        assertEquals("accepted", simple.visitVariable(input, null));
        ElementKindVisitor14<String, Void> patterns = new ElementKindVisitor14<>("binding") {};
        assertEquals("binding", patterns.visitVariableAsBindingVariable(text, null));
    }

    @Test void multiCatchDispatchesToUnionVisitorsFromJavaSevenOnward() {
        var union = assertInstanceOf(UnionType.class, variables.get("failure").asType());
        assertEquals(List.of("java.io.IOException", "java.lang.IllegalArgumentException"),
                union.getAlternatives().stream().map(Object::toString).toList());
        AbstractTypeVisitor6<String, Void> old = new SimpleTypeVisitor6<>("six") {};
        var error = assertThrows(UnknownTypeException.class, () -> old.visitUnion(union, null));
        assertSame(union, error.getUnknownType());
        AbstractTypeVisitor7<String, Void> later = new TypeSummary();
        assertEquals("IOException | IllegalArgumentException", later.visitUnion(union, null));
        TypeKindVisitor7<String, Void> kinds = new TypeKindVisitor7<>("kind") {};
        assertEquals("kind", kinds.visitUnion(union, null));
    }

    private interface BasicTypes extends TypeVisitor<String, Void> {
        default String visitPrimitive(PrimitiveType t, Void p) { return t.toString(); }
        default String visitNull(NullType t, Void p) { return "null"; }
        default String visitArray(ArrayType t, Void p) { return visit(t.getComponentType()) + "[]"; }
        default String visitDeclared(DeclaredType t, Void p) { return t.asElement().getSimpleName().toString(); }
        default String visitError(ErrorType t, Void p) { return "unresolved"; }
        default String visitTypeVariable(TypeVariable t, Void p) { return t.asElement().getSimpleName().toString(); }
        default String visitWildcard(WildcardType t, Void p) { return "?"; }
        default String visitExecutable(ExecutableType t, Void p) { return visit(t.getReturnType()); }
        default String visitNoType(NoType t, Void p) { return t.toString(); }
    }

    private static class TypeSummary extends AbstractTypeVisitor14<String, Void> implements BasicTypes {
        TypeSummary() { super(); }
        public String visitUnion(UnionType t, Void p) {
            return String.join(" | ", t.getAlternatives().stream().map(this::visit).toList());
        }
        public String visitIntersection(IntersectionType t, Void p) {
            return String.join(" & ", t.getBounds().stream().map(this::visit).toList());
        }
    }

    @Test void intersectionVisitorPreservesDeclaredOrderAndRecursesIntoArrayTypes() {
        var type = (TypeVariable) sample.getTypeParameters().getFirst().asType();
        AbstractTypeVisitor8<String, Void> summary = new TypeSummary();
        assertEquals("Number & Runnable", summary.visitIntersection((IntersectionType) type.getUpperBound(), null));
        assertEquals("T[]", summary.visit(types.getArrayType(type)));
        assertEquals("void", summary.visit(method.asType()));
        assertEquals("int[]", summary.visit(types.getArrayType(field.asType())));
    }

    @Test void scannersTrackParameterAndRecordComponentOrder() {
        var visited = new ArrayList<String>();
        ElementScanner14<Void, Void> scanner = new ElementScanner14<>() {
            @Override public Void scan(Element e, Void p) {
                visited.add(e.getKind() + ":" + e.getSimpleName());
                return super.scan(e, p);
            }
        };
        scanner.visitExecutable(method, null);
        assertEquals(List.of("PARAMETER:n"), visited);
        visited.clear();
        scanner.visitType(record, null);
        assertEquals(List.of("RECORD_COMPONENT:left", "RECORD_COMPONENT:right"),
                visited.stream().filter(v -> v.startsWith("RECORD_COMPONENT:")).toList());
        visited.clear();
        assertNull(scanner.visitRecordComponent(record.getRecordComponents().getFirst(), null));
        assertTrue(visited.isEmpty());
    }

    @Test void olderScannersWalkPackageMembersAndStopAtLeaves() {
        var found = new ArrayList<String>();
        ElementScanner6<String, Void> scanner = new ElementScanner6<>("empty") {
            @Override public String scan(Element item, Void context) {
                found.add(item.getSimpleName().toString());
                return super.scan(item, context);
            }
        };
        assertEquals("empty", scanner.visitVariable(field, null));
        assertEquals("empty", scanner.visitTypeParameter(sample.getTypeParameters().getFirst(), null));
        assertEquals("empty", scanner.visitExecutable(method, null));
        assertEquals(List.of("n"), found);
        found.clear();
        scanner.visitType(sample, null);
        assertTrue(found.containsAll(List.of("count", "add", "n", "inspect")));
        var component = record.getRecordComponents().getFirst();
        assertThrows(UnknownElementException.class, () -> scanner.visitRecordComponent(component, null));
        var packageScanner = new ElementScanner6<Void, Void>() {
            @Override public Void visitType(TypeElement e, Void ignored) {
                found.add(e.getSimpleName().toString());
                return null;
            }
        };
        found.clear();
        packageScanner.visitPackage(elements.getPackageOf(sample), null);
        assertEquals(Set.of("Box", "Pair", "Color"), Set.copyOf(found));
    }

    @Test void fallbackHooksRetainTheConfiguredValueWhenNoOverrideMatches() {
        class Names extends SimpleElementVisitor6<String, Void> {
            Names() { super("not a type"); }
            @Override protected String defaultAction(Element e, Void p) {
                return e instanceof TypeElement ? e.getSimpleName().toString() : super.defaultAction(e, p);
            }
        }
        class PrimitiveNames extends SimpleTypeVisitor6<String, Void> {
            PrimitiveNames() { super("other"); }
            @Override protected String defaultAction(TypeMirror t, Void p) {
                return t.getKind().isPrimitive() ? t.toString() : super.defaultAction(t, p);
            }
        }
        class Strings extends SimpleAnnotationValueVisitor6<String, Void> {
            Strings() { super("other"); }
            @Override protected String defaultAction(Object value, Void p) {
                return value instanceof String text ? text : super.defaultAction(value, p);
            }
        }
        assertEquals("not a type", new Names().visit(field));
        assertEquals("Box", new Names().visit(sample));
        assertEquals("int", new PrimitiveNames().visit(field.asType()));
        assertEquals("other", new PrimitiveNames().visit(sample.asType()));
        assertEquals("9", new Strings().visit(argument));
        assertEquals("other", new Strings().visitInt(3, null));
    }

    private interface Names extends ElementVisitor<String, String> {
        default String visitPackage(PackageElement e, String prefix) { return prefix + e.getQualifiedName(); }
        default String visitType(TypeElement e, String prefix) { return prefix + e.getQualifiedName(); }
        default String visitVariable(VariableElement e, String prefix) { return prefix + e.getSimpleName(); }
        default String visitExecutable(ExecutableElement e, String prefix) { return prefix + e.getSimpleName(); }
        default String visitTypeParameter(TypeParameterElement e, String prefix) { return prefix + e.getSimpleName(); }
    }

    @Test void moduleAndRecordDispatchDependsOnTheVisitorSourceLevel() {
        class Six extends AbstractElementVisitor6<String, String> implements Names { Six() { super(); } }
        class Seven extends AbstractElementVisitor7<String, String> implements Names { Seven() { super(); } }
        class Eight extends AbstractElementVisitor8<String, String> implements Names { Eight() { super(); } }
        class Nine extends AbstractElementVisitor9<String, String> implements Names {
            Nine() { super(); }
            public String visitModule(ModuleElement e, String prefix) { return prefix + e.getQualifiedName(); }
        }
        class Fourteen extends AbstractElementVisitor14<String, String> implements Names {
            Fourteen() { super(); }
            public String visitModule(ModuleElement e, String prefix) { return prefix + e.getQualifiedName(); }
            public String visitRecordComponent(RecordComponentElement e, String prefix) {
                return prefix + e.getAccessor().getSimpleName();
            }
        }
        var base = elements.getModuleElement("java.base");
        var component = record.getRecordComponents().getFirst();
        for (var visitor : List.<ElementVisitor<String, String>>of(new Six(), new Seven(), new Eight())) {
            assertEquals("type:sample.Box", visitor.visit(sample, "type:"));
            var error = assertThrows(UnknownElementException.class, () -> visitor.visit(base, "module:"));
            assertSame(base, error.getUnknownElement());
            assertEquals("module:", error.getArgument());
        }
        AbstractElementVisitor9<String, String> nine = new Nine();
        assertEquals("module:java.base", nine.visitModule(base, "module:"));
        assertThrows(UnknownElementException.class, () -> nine.visit(component, "field:"));
        AbstractElementVisitor14<String, String> current = new Fourteen();
        assertEquals("field:left", current.visitRecordComponent(component, "field:"));
        assertEquals("field:left", current.visit(component, "field:"));
    }

    @Test void typeVisitorsDistinguishUnionAndIntersectionSupport() {
        class Six extends AbstractTypeVisitor6<String, Void> implements BasicTypes { Six() { super(); } }
        class Seven extends AbstractTypeVisitor7<String, Void> implements BasicTypes {
            Seven() { super(); }
            public String visitUnion(UnionType t, Void p) { return "either:" + t.getAlternatives().size(); }
        }
        class Eight extends AbstractTypeVisitor8<String, Void> implements BasicTypes {
            Eight() { super(); }
            public String visitUnion(UnionType t, Void p) { return "either:" + t.getAlternatives().size(); }
            public String visitIntersection(IntersectionType t, Void p) { return "all:" + t.getBounds().size(); }
        }
        class Nine extends AbstractTypeVisitor9<String, Void> implements BasicTypes {
            Nine() { super(); }
            public String visitUnion(UnionType t, Void p) { return "either:" + t.getAlternatives().size(); }
            public String visitIntersection(IntersectionType t, Void p) { return "all:" + t.getBounds().size(); }
        }
        var union = (UnionType) variables.get("failure").asType();
        var bounds = ((TypeVariable) sample.getTypeParameters().getFirst().asType()).getUpperBound();
        TypeVisitor<String, Void> old = new Six();
        assertThrows(UnknownTypeException.class, () -> old.visitUnion(union, null));
        TypeVisitor<String, Void> seven = new Seven();
        assertEquals("either:2", seven.visitUnion(union, null));
        assertThrows(UnknownTypeException.class, () -> seven.visit(bounds));
        for (var visitor : List.<TypeVisitor<String, Void>>of(new Eight(), new Nine())) {
            assertEquals("either:2", visitor.visit(union));
            assertEquals("all:2", visitor.visit(bounds));
        }
    }

    @Test void unresolvedFieldTypeDispatchesToErrorRatherThanDeclaredType() throws Exception {
        var compiler = ToolProvider.getSystemJavaCompiler();
        var diagnostics = new DiagnosticCollector<JavaFileObject>();
        var unit = SimpleJavaFileObject.forSource(URI.create("string:///Unknown.java"),
                "class Unknown { MissingType value; }");
        try (var manager = compiler.getStandardFileManager(diagnostics, Locale.ROOT, null)) {
            var task = (JavacTask) compiler.getTask(null, manager, diagnostics, List.of("-proc:none"), null, List.of(unit));
            task.analyze();
            var unknown = task.getElements().getTypeElement("Unknown");
            var missing = ElementFilter.fieldsIn(unknown.getEnclosedElements()).getFirst().asType();
            var error = InvocationEvidence.observed(ErrorType.class, missing);
            assertEquals(1, diagnostics.getDiagnostics().stream().filter(d -> d.getKind() == Diagnostic.Kind.ERROR).count());
            TypeVisitor<String, Void> summary = new TypeSummary();
            assertEquals("unresolved", summary.visitError(error, null));
            assertEquals("unresolved", summary.visit(missing));
            SimpleTypeVisitor6<String, Void> basic = new SimpleTypeVisitor6<>("fallback") {};
            assertEquals("fallback", basic.visitError(error, null));
        }
    }

    private interface Literals extends AnnotationValueVisitor<String, String> {
        default String visitBoolean(boolean v, String p) { return p + v; }
        default String visitByte(byte v, String p) { return p + v; }
        default String visitChar(char v, String p) { return p + v; }
        default String visitDouble(double v, String p) { return p + v; }
        default String visitFloat(float v, String p) { return p + v; }
        default String visitInt(int v, String p) { return p + v; }
        default String visitLong(long v, String p) { return p + v; }
        default String visitShort(short v, String p) { return p + v; }
        default String visitString(String v, String p) { return p + '"' + v + '"'; }
        default String visitType(TypeMirror v, String p) { return p + v + ".class"; }
        default String visitEnumConstant(VariableElement v, String p) { return p + v.getSimpleName(); }
        default String visitAnnotation(AnnotationMirror v, String p) { return p + v; }
        default String visitArray(List<? extends AnnotationValue> values, String p) {
            return p + values.stream().map(v -> visit(v, "")).toList();
        }
    }

    @Test void annotationVisitorsPreserveExplicitValuesAndCompilerSuppliedDefaults() {
        class Six extends AbstractAnnotationValueVisitor6<String, String> implements Literals { Six() { super(); } }
        class Seven extends AbstractAnnotationValueVisitor7<String, String> implements Literals { Seven() { super(); } }
        class Eight extends AbstractAnnotationValueVisitor8<String, String> implements Literals { Eight() { super(); } }
        class Nine extends AbstractAnnotationValueVisitor9<String, String> implements Literals { Nine() { super(); } }
        class Fourteen extends AbstractAnnotationValueVisitor14<String, String> implements Literals {
            Fourteen() { super(); }
        }
        var values = elements.getElementValuesWithDefaults(mirror);
        assertEquals(2, values.size());
        for (Literals visitor : List.<Literals>of(new Six(), new Seven(), new Eight(), new Nine(), new Fourteen())) {
            var output = new HashSet<String>();
            values.forEach((key, value) -> output.add(visitor.visit(value, key.getSimpleName() + "=")));
            assertEquals(Set.of("since=\"9\"", "forRemoval=false"), output);
            var error = assertThrows(UnknownAnnotationValueException.class, () -> visitor.visitUnknown(argument, "key"));
            assertSame(argument, error.getUnknownAnnotationValue());
            assertEquals("key", error.getArgument());
        }
    }

    @Test void primitiveBoxingAndNullAssignmentsUseDifferentModelTypes() {
        var number = InvocationEvidence.observed(PrimitiveType.class, field.asType());
        var box = InvocationEvidence.observed(ReferenceType.class, types.boxedClass(number).asType());
        var nil = InvocationEvidence.observed(NullType.class, types.getNullType());
        var result = InvocationEvidence.observed(NoType.class, method.getReturnType());
        assertEquals(TypeKind.VOID, result.getKind());
        assertTrue(types.isSameType(number, types.unboxedType(box)));
        assertTrue(types.isAssignable(nil, box));
        assertFalse(types.isAssignable(nil, number));
        assertThrows(IllegalArgumentException.class, () -> types.unboxedType(result));
    }

    static class UnhandledKind extends javax.lang.model.UnknownEntityException {
        UnhandledKind(Element element) { super("unhandled " + element.getKind()); }
    }

    @Test void initializerKindsDispatchSeparatelyFromMethods() {
        // javac need not expose initializer blocks through getEnclosedElements.
        class Initializers extends ElementKindVisitor6<String, Void> {
            protected String defaultAction(Element element, Void unused) {
                if (element.getKind() == ElementKind.METHOD) throw new UnhandledKind(element);
                return element.getKind().name();
            }
            public String visitExecutableAsInstanceInit(ExecutableElement element, Void unused) {
                return "instance:" + super.visitExecutableAsInstanceInit(element, unused);
            }
            public String visitExecutableAsStaticInit(ExecutableElement element, Void unused) {
                return "static:" + super.visitExecutableAsStaticInit(element, unused);
            }
        }
        var visitor = new Initializers();
        for (var kind : List.of(ElementKind.STATIC_INIT, ElementKind.INSTANCE_INIT)) {
            var block = (ExecutableElement) java.lang.reflect.Proxy.newProxyInstance(getClass().getClassLoader(),
                    new Class<?>[]{ExecutableElement.class}, (self, operation, args) -> {
                        if (operation.getName().equals("getKind")) return kind;
                        throw new AssertionError(operation);
                    });
            assertEquals(kind == ElementKind.STATIC_INIT ? "static:STATIC_INIT" : "instance:INSTANCE_INIT",
                    visitor.visitExecutable(block, null));
        }
        var error = assertThrows(javax.lang.model.UnknownEntityException.class, () -> visitor.visitExecutable(method, null));
        assertEquals("unhandled METHOD", error.getMessage());
    }
}
