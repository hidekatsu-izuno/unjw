// SPDX-License-Identifier: Apache-2.0

package others;

import java.lang.classfile.*;
import java.lang.classfile.Signature.*;
import java.lang.classfile.attribute.*;
import java.lang.classfile.constantpool.ConstantPoolBuilder;
import java.lang.classfile.instruction.*;
import java.lang.classfile.instruction.DiscontinuedInstruction.*;
import java.lang.constant.*;
import java.util.List;
import java.util.Optional;
import java.util.Set;
import org.junit.jupiter.api.Test;
import static java.lang.classfile.Opcode.*;
import static java.lang.constant.ConstantDescs.*;
import static org.junit.jupiter.api.Assertions.*;

class ClassfileStructureTest {
    private final ConstantPoolBuilder pool = ConstantPoolBuilder.of();

    @Test
    void moduleFactoriesPreservePackageAndQualifiedTarget() {
        var pkg = PackageDesc.of("demo.api");
        var mod = ModuleDesc.of("demo.client");
        var symbol = pool.packageEntry(pkg);
        var target = pool.moduleEntry(mod);
        for (var export : List.of(
                ModuleExportInfo.of(symbol, 0, List.of(target)),
                ModuleExportInfo.of(symbol, Set.of(), List.of(target)),
                ModuleExportInfo.of(symbol, Set.of(), target),
                ModuleExportInfo.of(pkg, Set.of(), List.of(mod)),
                ModuleExportInfo.of(pkg, 0, mod),
                ModuleExportInfo.of(pkg, Set.of(), mod))) {
            assertEquals(pkg, export.exportedPackage().asSymbol());
            assertEquals(0, export.exportsFlagsMask());
            assertEquals(1, export.exportsTo().size());
            assertEquals(mod, export.exportsTo().getFirst().asSymbol());
        }
        for (var open : List.of(
                ModuleOpenInfo.of(symbol, Set.of(), List.of(target)),
                ModuleOpenInfo.of(symbol, 0, target),
                ModuleOpenInfo.of(symbol, Set.of(), target),
                ModuleOpenInfo.of(pkg, 0, List.of(mod)),
                ModuleOpenInfo.of(pkg, 0, mod),
                ModuleOpenInfo.of(pkg, Set.of(), mod))) {
            assertEquals(pkg, open.openedPackage().asSymbol());
            assertEquals(0, open.opensFlagsMask());
            assertEquals(1, open.opensTo().size());
            assertEquals(mod, open.opensTo().getFirst().asSymbol());
        }
        assertEquals(pkg, ModulePackagesAttribute.of(symbol).packages().getFirst().asSymbol());
        var api = ClassDesc.of("demo.api.Service");
        var impl = ClassDesc.of("demo.impl.Provider");
        for (var provider : List.of(ModuleProvideInfo.of(api, impl),
                ModuleProvideInfo.of(pool.classEntry(api), pool.classEntry(impl)))) {
            assertEquals(api, provider.provides().asSymbol());
            assertEquals(impl, provider.providesWith().getFirst().asSymbol());
        }
    }

    @Test
    void classListsKeepTheirOriginalOrder() {
        var host = ClassDesc.of("demo.Host");
        var inner = host.nested("Member");
        var entry = pool.classEntry(inner);
        assertEquals(host, NestHostAttribute.of(pool.classEntry(host)).nestHost().asSymbol());
        assertEquals(inner, NestMembersAttribute.of(entry).nestMembers().getFirst().asSymbol());
        assertEquals(inner, NestMembersAttribute.ofSymbols(List.of(inner)).nestMembers().getFirst().asSymbol());
        assertEquals(inner, PermittedSubclassesAttribute.of(entry).permittedSubclasses().getFirst().asSymbol());
        assertEquals(inner, PermittedSubclassesAttribute.of(List.of(entry)).permittedSubclasses().getFirst().asSymbol());
        var first = ClassDesc.of("java.io.IOException");
        var second = ClassDesc.of("java.lang.InterruptedException");
        for (var exceptions : List.of(ExceptionsAttribute.of(List.of(pool.classEntry(first), pool.classEntry(second))),
                ExceptionsAttribute.ofSymbols(List.of(first, second)))) {
            assertEquals(first, exceptions.exceptions().get(0).asSymbol());
            assertEquals(second, exceptions.exceptions().get(1).asSymbol());
        }
    }

    @Test
    void signatureFactoriesEncodePrimitiveArraysAndGenericBounds() {
        assertEquals('I', BaseTypeSig.of(CD_int).baseType());
        assertEquals("[J", ArrayTypeSig.of(BaseTypeSig.of('J')).signatureString());
        var variable = TypeVarSig.of("Element");
        assertEquals("Element", variable.identifier());
        var list = ClassTypeSig.of(ClassDesc.of("java.util.List"), TypeArg.of(variable));
        assertEquals("Ljava/util/List<TElement;>;", list.signatureString());
        var bound = TypeArg.bounded(TypeArg.Bounded.WildcardIndicator.EXTENDS, ClassTypeSig.of(CD_Number));
        var bounded = ClassTypeSig.of(ClassDesc.of("java.util.List"), bound);
        assertEquals("Ljava/util/List<+Ljava/lang/Number;>;", bounded.signatureString());
        var descriptor = pool.utf8Entry(bounded.signatureString());
        assertEquals(bounded.signatureString(), SignatureAttribute.of(descriptor).signature().stringValue());
        assertThrows(IllegalArgumentException.class, () -> BaseTypeSig.of(CD_String));
    }

    @Test
    void buildersWriteInterfaceAndSuperclassEntries() {
        var file = ClassFile.of();
        var symbol = ClassDesc.of("java.io.Serializable");
        var base = ClassDesc.of("demo.Base");
        for (int mode = 0; mode < 3; mode++) {
            int choice = mode;
            byte[] bytes = file.build(ClassDesc.of("demo.Child"), builder -> {
                var cp = builder.constantPool();
                builder.withSuperclass(cp.classEntry(base));
                switch (choice) {
                    case 0 -> builder.withInterfaces(List.of(cp.classEntry(symbol)));
                    case 1 -> builder.withInterfaces(cp.classEntry(symbol));
                    default -> builder.withInterfaceSymbols(List.of(symbol));
                }
            });
            var model = file.parse(bytes);
            assertEquals(base, model.superclass().orElseThrow().asSymbol());
            assertEquals(symbol, model.interfaces().getFirst().asSymbol());
        }
    }

    @Test
    void localScopesAndExceptionHandlersRetainLabels() {
        ClassFile.of().build(ClassDesc.of("demo.Labels"), builder ->
                builder.withMethodBody("sample", MethodTypeDesc.of(CD_void), ClassFile.ACC_STATIC, code -> {
                    var start = code.newBoundLabel();
                    code.nop();
                    var end = code.newBoundLabel();
                    var handler = code.newLabel();
                    var name = pool.utf8Entry("item");
                    var type = pool.utf8Entry("Ljava/lang/String;");
                    var signature = ClassTypeSig.of(CD_String);
                    for (var local : List.of(LocalVariable.of(2, name, type, start, end),
                            LocalVariable.of(2, "item", CD_String, start, end))) {
                        assertEquals(CD_String, local.typeSymbol());
                    }
                    for (var local : List.of(LocalVariableType.of(2, name, type, start, end),
                            LocalVariableType.of(2, "item", signature, start, end))) {
                        assertEquals(2, local.slot());
                        assertSame(start, local.startScope());
                        assertSame(end, local.endScope());
                        assertEquals(signature.signatureString(), local.signatureSymbol().signatureString());
                    }
                    for (var catcher : List.of(ExceptionCatch.of(handler, start, end),
                            ExceptionCatch.of(handler, start, end, Optional.empty()))) {
                        assertSame(start, catcher.tryStart());
                        assertSame(end, catcher.tryEnd());
                    }
                    assertSame(handler, JsrInstruction.of(JSR, handler).target());
                    assertSame(handler, JsrInstruction.of(handler).target());
                    assertEquals(4, RetInstruction.of(RET, 4).slot());
                    assertSame(end, SwitchCase.of(3, end).target());
                    code.return_();
                }));
    }

    @Test
    void instructionOperandsKeepTheirKindsAndOwners() {
        assertEquals(2, StoreInstruction.of(ISTORE, 2).slot());
        assertEquals(TypeKind.INT, StoreInstruction.of(ISTORE, 2).typeKind());
        assertEquals(TypeKind.LONG, ConvertInstruction.of(I2L).toType());
        assertEquals(CD_String, TypeCheckInstruction.of(CHECKCAST, CD_String).type().asSymbol());
        assertEquals(CD_String, TypeCheckInstruction.of(INSTANCEOF, pool.classEntry(CD_String)).type().asSymbol());
        var field = FieldInstruction.of(GETSTATIC, pool.classEntry(CD_Integer),
                pool.utf8Entry("MAX_VALUE"), pool.utf8Entry("I"));
        assertEquals(CD_int, field.typeSymbol());
        var call = InvokeInstruction.of(INVOKEVIRTUAL, pool.classEntry(CD_String),
                pool.nameAndTypeEntry("length", MethodTypeDesc.of(CD_int)), false);
        assertEquals(CD_String, call.owner().asSymbol());
        assertEquals(2, NewMultiArrayInstruction.of(pool.classEntry(CD_int.arrayType().arrayType()), 2).dimensions());
    }
}
