// SPDX-License-Identifier: Apache-2.0
package others;

import java.io.Serializable;
import java.lang.constant.*;
import java.lang.invoke.*;
import java.lang.invoke.VarHandle.VarHandleDesc;
import java.util.function.BooleanSupplier;
import java.util.function.IntUnaryOperator;
import org.junit.jupiter.api.Test;
import static java.lang.constant.ConstantDescs.*;
import static org.junit.jupiter.api.Assertions.*;

class HandleLinkageTest {
    int value;
    static int shared;

    private static void retry(BooleanSupplier change) {
        for (int tries = 0; tries < 1000; tries++) {
            if (change.getAsBoolean()) return;
            Thread.onSpinWait();
        }
        fail("weak CAS did not update an uncontended variable");
    }

    @Test void descriptorsResolveToThreeDifferentCoordinateLists() throws Exception {
        var lookup = MethodHandles.lookup();
        var owner = getClass().describeConstable().orElseThrow();
        var field = VarHandleDesc.ofField(owner, "value", CD_int);
        assertEquals("VarHandleDesc[HandleLinkageTest.value:int]", field.toString());
        var instance = field.resolveConstantDesc(lookup);
        assertFalse(instance.weakCompareAndSetPlain(this, 1, 2));
        retry(() -> instance.weakCompareAndSetPlain(this, 0, 2));
        assertEquals(2, value);
        var global = VarHandleDesc.ofStaticField(owner, "shared", CD_int).resolveConstantDesc(lookup);
        assertEquals("VarHandle[varType=int, coord=[]]", global.toString());
        try {
            retry(() -> global.weakCompareAndSetRelease(0, 3));
            assertEquals(3, (int) global.getAcquire());
        } finally { global.set(0); }
        assertThrows(IllegalArgumentException.class, () -> VarHandleDesc.ofArray(CD_int));
        var indexed = VarHandleDesc.ofArray(CD_int.arrayType()).resolveConstantDesc(lookup);
        int[] pair = {1, 2};
        indexed.setRelease(pair, 1, 4);
        retry(() -> indexed.weakCompareAndSetAcquire(pair, 1, 4, 5));
        assertArrayEquals(new int[]{1, 5}, pair);
    }

    @Test void dynamicInvokerTracksReplacementAndRejectsAnIncompatibleType() throws Throwable {
        var initial = MethodHandles.constant(int.class, 1);
        var replacement = MethodHandles.constant(int.class, 2);
        assertEquals("MethodHandle()int", initial.toString());
        var mutable = new MutableCallSite(initial);
        var immediate = new VolatileCallSite(initial);
        for (CallSite site : new CallSite[]{mutable, immediate}) {
            var invoker = site.dynamicInvoker();
            assertEquals(1, (int) invoker.invokeExact());
            site.setTarget(replacement);
            assertEquals(2, (int) invoker.invokeExact());
            assertThrows(WrongMethodTypeException.class, () -> site.setTarget(MethodHandles.constant(long.class, 3L)));
        }
        assertSame(replacement, mutable.getTarget());
        assertSame(replacement, immediate.getTarget());
    }

    static class Literal extends DynamicConstantDesc<String> {
        Literal(String text) { super(BSM_EXPLICIT_CAST, "literal", CD_String, text); }
    }

    @Test void bootstrapDescriptorsResolveACastAndAConcatenation() throws Throwable {
        var lookup = MethodHandles.lookup();
        assertEquals("left", new Literal("left").resolveConstantDesc(lookup));
        var bootstrap = ofCallsiteBootstrap(ClassDesc.of("java.lang.invoke.StringConcatFactory"),
                "makeConcat", CD_CallSite);
        var site = DynamicCallSiteDesc.of(bootstrap, "join", MethodTypeDesc.of(CD_String, CD_String, CD_int));
        assertTrue(site.toString().contains("StringConcatFactory::makeConcat(join/)"));
        var linked = site.resolveCallSiteDesc(lookup);
        assertEquals("left5", (String) linked.dynamicInvoker().invokeExact("left", 5));
    }

    static IntUnaryOperator offset(int offset) {
        return (IntUnaryOperator & Serializable) input -> input + offset;
    }

    @Test void serializedLambdaDescribesItsCapturedArgumentAndFunctionalMethod() throws Exception {
        var add = offset(7);
        var replace = add.getClass().getDeclaredMethod("writeReplace");
        replace.setAccessible(true);
        var lambda = assertInstanceOf(SerializedLambda.class, replace.invoke(add));
        assertEquals(12, add.applyAsInt(5));
        assertEquals(7, lambda.getCapturedArg(0));
        assertTrue(lambda.toString().contains("java/util/function/IntUnaryOperator.applyAsInt:(I)I"));
        assertTrue(lambda.toString().contains("numCaptured=1"));
    }
}
