// SPDX-License-Identifier: Apache-2.0
package others;

import java.io.*;
import java.lang.classfile.*;
import java.lang.classfile.instruction.InvokeInstruction;
import java.lang.invoke.MethodType;
import java.util.*;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

@SuppressWarnings({"removal", "deprecation"})
class ImplicitConstructorTest {
    // Java forbids an explicit super(...) in enum and canonical record constructors.
    // Check the invokespecial in the active constructor after the implicit call has returned.
    private static void checkParent(Object instance, Class<?> parent, Class<?>... arguments) {
        var caller = StackWalker.getInstance(StackWalker.Option.RETAIN_CLASS_REFERENCE)
                .walk(frames -> frames.skip(1).findFirst().orElseThrow());
        Class<?> type = caller.getDeclaringClass();
        assertSame(type, instance.getClass());
        assertSame(parent, type.getSuperclass());
        assertEquals("<init>", caller.getMethodName());
        var resource = "/" + type.getName().replace('.', '/') + ".class";
        try (var input = type.getResourceAsStream(resource)) {
            var constructor = ClassFile.of().parse(input.readAllBytes()).methods().stream()
                    .filter(method -> method.methodName().equalsString("<init>")
                            && method.methodType().equalsString(caller.getDescriptor())).findFirst().orElseThrow();
            var first = constructor.code().orElseThrow().elementStream()
                    .filter(InvokeInstruction.class::isInstance).map(InvokeInstruction.class::cast)
                    .findFirst().orElseThrow();
            assertEquals(Opcode.INVOKESPECIAL, first.opcode());
            assertEquals(parent.getName().replace('.', '/'), first.owner().asInternalName());
            assertEquals("<init>", first.name().stringValue());
            assertEquals(MethodType.methodType(void.class, arguments).descriptorString(), first.type().stringValue());
            InvocationEvidence.record(parent.getDeclaredConstructor(arguments));
        } catch (ReflectiveOperationException | IOException e) {
            throw new AssertionError(e);
        }
    }

    enum Stage {
        FIRST, SECOND;
        final String initialized;
        Stage() {
            checkParent(this, Enum.class, String.class, int.class);
            initialized = ordinal() + "/" + name();
        }
        void finish() { super.finalize(); }
    }

    @Test void enumNameAndOrdinalAreAlreadyAvailableInTheConstructor() {
        var stage = Stage.SECOND;
        assertEquals("1/SECOND", stage.initialized);
        assertTrue(Stage.FIRST.compareTo(stage) < 0);
        stage.finish();
        assertSame(stage, Stage.valueOf(stage.name()));
        assertEquals(1, stage.ordinal());
    }

    record Coordinate(int x, int y) {
        Coordinate(int x, int y) {
            this.x = x;
            this.y = y;
            checkParent(this, Record.class);
        }
    }

    @Test void recordEqualityAndHashingUseTheInitializedCoordinates() {
        var position = new Coordinate(2, -1);
        var names = Map.of(position, "start");
        assertEquals("start", names.get(new Coordinate(2, -1)));
        assertNull(names.get(new Coordinate(-1, 2)));
        assertEquals("Coordinate[x=2, y=-1]", position.toString());
    }

    static class Copy implements Cloneable {
        int count;
        Copy duplicate() throws CloneNotSupportedException { return (Copy) super.clone(); }
        void finish() throws Throwable { super.finalize(); }
    }

    @Test void cloneAndOriginalKeepIndependentStateAfterTheEmptyCleanupHook() throws Throwable {
        var original = new Copy();
        original.count = 7;
        var copy = original.duplicate();
        InvocationEvidence.observed(Cloneable.class, copy);
        copy.finish();
        assertEquals(7, copy.count);
        copy.count++;
        assertEquals(7, original.count);
        assertEquals(8, copy.count);
    }
}
