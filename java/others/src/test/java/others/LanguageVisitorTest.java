// SPDX-License-Identifier: Apache-2.0

package others;

import com.sun.source.util.JavacTask;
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
                }
                record Pair(String left, int right) {}
                enum Color { RED, BLUE }
                """);
        JavacTask task = (JavacTask) compiler.getTask(null, files, null, List.of("-proc:none"), null, List.of(unit));
        task.analyze();
        types = task.getTypes();
        elements = task.getElements();
        sample = elements.getTypeElement("sample.Box");
        record = elements.getTypeElement("sample.Pair");
        enumeration = elements.getTypeElement("sample.Color");
        constant = ElementFilter.fieldsIn(enumeration.getEnclosedElements()).getFirst();
        method = ElementFilter.methodsIn(sample.getEnclosedElements()).getFirst();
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
        var empty = new SimpleTypeVisitor6<String, Void>() {};
        var configured = new SimpleTypeVisitor6<String, Void>("fallback") {};
        assertNull(empty.visit(types.getNullType()));
        assertEquals("fallback", configured.visit(types.getNullType(), null));
    }

    @Test
    void defaultsOfSimpleTypeVisitor7() {
        var empty = new SimpleTypeVisitor7<String, Void>() {};
        var configured = new SimpleTypeVisitor7<String, Void>("fallback") {};
        assertNull(empty.visit(types.getNullType()));
        assertEquals("fallback", configured.visit(types.getNullType(), null));
    }

    @Test
    void defaultsOfSimpleTypeVisitor8() {
        var empty = new SimpleTypeVisitor8<String, Void>() {};
        var configured = new SimpleTypeVisitor8<String, Void>("fallback") {};
        assertNull(empty.visit(types.getNullType()));
        assertEquals("fallback", configured.visit(types.getNullType(), null));
    }

    @Test
    void defaultsOfSimpleTypeVisitor9() {
        var empty = new SimpleTypeVisitor9<String, Void>() {};
        var configured = new SimpleTypeVisitor9<String, Void>("fallback") {};
        assertNull(empty.visit(types.getNullType()));
        assertEquals("fallback", configured.visit(types.getNullType(), null));
    }

    @Test
    void defaultsOfSimpleTypeVisitor14() {
        var empty = new SimpleTypeVisitor14<String, Void>() {};
        var configured = new SimpleTypeVisitor14<String, Void>("fallback") {};
        assertNull(empty.visit(types.getNullType()));
        assertEquals("fallback", configured.visit(types.getNullType(), null));
    }

    @Test
    void defaultsOfTypeKindVisitor6() {
        var empty = new TypeKindVisitor6<String, Void>() {};
        var configured = new TypeKindVisitor6<String, Void>("fallback") {};
        assertNull(empty.visit(types.getPrimitiveType(TypeKind.BYTE)));
        assertEquals("fallback", configured.visit(types.getPrimitiveType(TypeKind.BYTE), null));
    }

    @Test
    void defaultsOfTypeKindVisitor7() {
        var empty = new TypeKindVisitor7<String, Void>() {};
        var configured = new TypeKindVisitor7<String, Void>("fallback") {};
        assertNull(empty.visit(types.getPrimitiveType(TypeKind.BYTE)));
        assertEquals("fallback", configured.visit(types.getPrimitiveType(TypeKind.BYTE), null));
    }

    @Test
    void defaultsOfTypeKindVisitor8() {
        var empty = new TypeKindVisitor8<String, Void>() {};
        var configured = new TypeKindVisitor8<String, Void>("fallback") {};
        assertNull(empty.visit(types.getPrimitiveType(TypeKind.BYTE)));
        assertEquals("fallback", configured.visit(types.getPrimitiveType(TypeKind.BYTE), null));
    }

    @Test
    void defaultsOfTypeKindVisitor9() {
        var empty = new TypeKindVisitor9<String, Void>() {};
        var configured = new TypeKindVisitor9<String, Void>("fallback") {};
        assertNull(empty.visit(types.getPrimitiveType(TypeKind.BYTE)));
        assertEquals("fallback", configured.visit(types.getPrimitiveType(TypeKind.BYTE), null));
    }

    @Test
    void defaultsOfTypeKindVisitor14() {
        var empty = new TypeKindVisitor14<String, Void>() {};
        var configured = new TypeKindVisitor14<String, Void>("fallback") {};
        assertNull(empty.visit(types.getPrimitiveType(TypeKind.BYTE)));
        assertEquals("fallback", configured.visit(types.getPrimitiveType(TypeKind.BYTE), null));
    }

    @Test
    void defaultsOfSimpleElementVisitor6() {
        var empty = new SimpleElementVisitor6<String, Void>() {};
        var configured = new SimpleElementVisitor6<String, Void>("fallback") {};
        assertNull(empty.visit(sample));
        assertEquals("fallback", configured.visit(sample, null));
    }

    @Test
    void defaultsOfSimpleElementVisitor7() {
        var empty = new SimpleElementVisitor7<String, Void>() {};
        var configured = new SimpleElementVisitor7<String, Void>("fallback") {};
        assertNull(empty.visit(sample));
        assertEquals("fallback", configured.visit(sample, null));
    }

    @Test
    void defaultsOfSimpleElementVisitor8() {
        var empty = new SimpleElementVisitor8<String, Void>() {};
        var configured = new SimpleElementVisitor8<String, Void>("fallback") {};
        assertNull(empty.visit(sample));
        assertEquals("fallback", configured.visit(sample, null));
    }

    @Test
    void defaultsOfSimpleElementVisitor9() {
        var empty = new SimpleElementVisitor9<String, Void>() {};
        var configured = new SimpleElementVisitor9<String, Void>("fallback") {};
        assertNull(empty.visit(sample));
        assertEquals("fallback", configured.visit(sample, null));
    }

    @Test
    void defaultsOfSimpleElementVisitor14() {
        var empty = new SimpleElementVisitor14<String, Void>() {};
        var configured = new SimpleElementVisitor14<String, Void>("fallback") {};
        assertNull(empty.visit(sample));
        assertEquals("fallback", configured.visit(sample, null));
    }

    @Test
    void defaultsOfElementKindVisitor6() {
        var empty = new ElementKindVisitor6<String, Void>() {};
        var configured = new ElementKindVisitor6<String, Void>("fallback") {};
        assertNull(empty.visit(sample));
        assertEquals("fallback", configured.visit(sample, null));
    }

    @Test
    void defaultsOfElementKindVisitor7() {
        var empty = new ElementKindVisitor7<String, Void>() {};
        var configured = new ElementKindVisitor7<String, Void>("fallback") {};
        assertNull(empty.visit(sample));
        assertEquals("fallback", configured.visit(sample, null));
    }

    @Test
    void defaultsOfElementKindVisitor8() {
        var empty = new ElementKindVisitor8<String, Void>() {};
        var configured = new ElementKindVisitor8<String, Void>("fallback") {};
        assertNull(empty.visit(sample));
        assertEquals("fallback", configured.visit(sample, null));
    }

    @Test
    void defaultsOfElementKindVisitor9() {
        var empty = new ElementKindVisitor9<String, Void>() {};
        var configured = new ElementKindVisitor9<String, Void>("fallback") {};
        assertNull(empty.visit(sample));
        assertEquals("fallback", configured.visit(sample, null));
    }

    @Test
    void defaultsOfElementKindVisitor14() {
        var empty = new ElementKindVisitor14<String, Void>() {};
        var configured = new ElementKindVisitor14<String, Void>("fallback") {};
        assertNull(empty.visit(sample));
        assertEquals("fallback", configured.visit(sample, null));
    }

    @Test
    void defaultsOfElementScanner6() {
        var empty = new ElementScanner6<String, Void>() {};
        var configured = new ElementScanner6<String, Void>("fallback") {};
        assertNull(empty.scan(List.of(), null));
        assertEquals("fallback", configured.scan(List.of(), null));
    }

    @Test
    void defaultsOfElementScanner7() {
        var empty = new ElementScanner7<String, Void>() {};
        var configured = new ElementScanner7<String, Void>("fallback") {};
        assertNull(empty.scan(List.of(), null));
        assertEquals("fallback", configured.scan(List.of(), null));
    }

    @Test
    void defaultsOfElementScanner8() {
        var empty = new ElementScanner8<String, Void>() {};
        var configured = new ElementScanner8<String, Void>("fallback") {};
        assertNull(empty.scan(List.of(), null));
        assertEquals("fallback", configured.scan(List.of(), null));
    }

    @Test
    void defaultsOfElementScanner9() {
        var empty = new ElementScanner9<String, Void>() {};
        var configured = new ElementScanner9<String, Void>("fallback") {};
        assertNull(empty.scan(List.of(), null));
        assertEquals("fallback", configured.scan(List.of(), null));
    }

    @Test
    void defaultsOfElementScanner14() {
        var empty = new ElementScanner14<String, Void>() {};
        var configured = new ElementScanner14<String, Void>("fallback") {};
        assertNull(empty.scan(List.of(), null));
        assertEquals("fallback", configured.scan(List.of(), null));
    }

    @Test
    void defaultsOfSimpleAnnotationValueVisitor6() {
        var empty = new SimpleAnnotationValueVisitor6<String, Void>() {};
        var configured = new SimpleAnnotationValueVisitor6<String, Void>("fallback") {};
        assertNull(empty.visit(argument));
        assertEquals("fallback", configured.visit(argument, null));
    }

    @Test
    void defaultsOfSimpleAnnotationValueVisitor7() {
        var empty = new SimpleAnnotationValueVisitor7<String, Void>() {};
        var configured = new SimpleAnnotationValueVisitor7<String, Void>("fallback") {};
        assertNull(empty.visit(argument));
        assertEquals("fallback", configured.visit(argument, null));
    }

    @Test
    void defaultsOfSimpleAnnotationValueVisitor8() {
        var empty = new SimpleAnnotationValueVisitor8<String, Void>() {};
        var configured = new SimpleAnnotationValueVisitor8<String, Void>("fallback") {};
        assertNull(empty.visit(argument));
        assertEquals("fallback", configured.visit(argument, null));
    }

    @Test
    void defaultsOfSimpleAnnotationValueVisitor9() {
        var empty = new SimpleAnnotationValueVisitor9<String, Void>() {};
        var configured = new SimpleAnnotationValueVisitor9<String, Void>("fallback") {};
        assertNull(empty.visit(argument));
        assertEquals("fallback", configured.visit(argument, null));
    }

    @Test
    void defaultsOfSimpleAnnotationValueVisitor14() {
        var empty = new SimpleAnnotationValueVisitor14<String, Void>() {};
        var configured = new SimpleAnnotationValueVisitor14<String, Void>("fallback") {};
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
}
