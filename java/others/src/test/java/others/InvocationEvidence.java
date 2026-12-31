// SPDX-License-Identifier: Apache-2.0
package others;

import java.io.IOException;
import java.io.UncheckedIOException;
import java.lang.classfile.Attributes;
import java.lang.classfile.ClassFile;
import java.lang.classfile.constantpool.MemberRefEntry;
import java.lang.invoke.MethodType;
import java.lang.reflect.Executable;
import java.lang.reflect.Method;

final class InvocationEvidence {
    private InvocationEvidence() {}

    // Use for a value produced by the API under test, including marker interfaces.
    static <T> T observed(Class<T> type, Object value) {
        T result = org.junit.jupiter.api.Assertions.assertInstanceOf(type, value);
        if (Boolean.getBoolean("others.audit")) System.out.println("others-instance\t" + type.getName());
        return result;
    }

    // For API results represented by Class tokens (validation groups, JAXB defaults).
    static void observedType(Class<?> expected, Class<?> actual) {
        org.junit.jupiter.api.Assertions.assertSame(expected, actual);
        if (Boolean.getBoolean("others.audit")) System.out.println("others-type\t" + actual.getName());
    }

    // Some final classes expose protected state with no public accessor.
    static Object readField(Object target, String name) throws ReflectiveOperationException {
        var field = target.getClass().getDeclaredField(name);
        field.setAccessible(true);
        var result = field.get(target);
        if (Boolean.getBoolean("others.audit")) {
            System.out.println(String.join("\t", "others-read", field.getDeclaringClass().getName(),
                    field.getName(), field.getType().descriptorString()));
        }
        return result;
    }

    // Read the actual invokevirtual/invokeinterface in the caller of a callback.
    // This distinguishes an SPI invocation from a direct call to a test implementation.
    static void callback() {
        if (!Boolean.getBoolean("others.audit")) return;
        var frames = StackWalker.getInstance(StackWalker.Option.RETAIN_CLASS_REFERENCE)
                .walk(stack -> stack.skip(1).limit(2).toList());
        var hook = frames.getFirst();
        var caller = frames.getLast();
        String resource = "/" + caller.getClassName().replace('.', '/') + ".class";
        try (var input = caller.getDeclaringClass().getResourceAsStream(resource)) {
            var model = ClassFile.of().parse(input.readAllBytes());
            var method = model.methods().stream().filter(m -> m.methodName().equalsString(caller.getMethodName())
                    && m.methodType().equalsString(caller.getDescriptor())).findFirst().orElseThrow();
            var code = method.findAttribute(Attributes.code()).orElseThrow().codeArray();
            int pc = caller.getByteCodeIndex();
            int opcode = Byte.toUnsignedInt(code[pc]);
            if (opcode != 182 && opcode != 185) throw new AssertionError("Expected virtual call at " + caller);
            int index = Byte.toUnsignedInt(code[pc + 1]) * 256 + Byte.toUnsignedInt(code[pc + 2]);
            var ref = model.constantPool().entryByIndex(index, MemberRefEntry.class);
            if (!ref.name().equalsString(hook.getMethodName()) || !ref.type().equalsString(hook.getDescriptor()))
                throw new AssertionError("Callback signature mismatch at " + caller);
            System.out.println(String.join("\t", "others-invoked", ref.owner().asInternalName().replace('/', '.'),
                    hook.getMethodName(), hook.getDescriptor()));
        } catch (IOException e) {
            throw new UncheckedIOException(e);
        }
    }

    static void record(Executable member) {
        if (!Boolean.getBoolean("others.audit")) return;
        Class<?> result = member instanceof Method method ? method.getReturnType() : void.class;
        var descriptor = MethodType.methodType(result, member.getParameterTypes()).descriptorString();
        System.out.println(String.join("\t", "others-invoked", member.getDeclaringClass().getName(),
                member instanceof Method ? member.getName() : "<init>", descriptor));
    }
}
