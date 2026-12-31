// SPDX-License-Identifier: Apache-2.0

package others;

import jakarta.enterprise.inject.build.compatible.spi.AnnotationBuilder;
import jakarta.enterprise.inject.spi.BeanManager;
import jakarta.enterprise.lang.model.AnnotationInfo;
import jakarta.enterprise.lang.model.AnnotationMember;
import java.lang.annotation.Annotation;
import java.time.DayOfWeek;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

public class CdiAnnotationValueTest {
    // The embedded provider exposes its factory only during CDI build phases.
    // Construct its package-private builder for values independent of a BeanManager.
    private static AnnotationBuilder builder(Class<? extends Annotation> type) throws Exception {
        var constructor = Class.forName("org.jboss.weld.lite.extension.translator.AnnotationBuilderImpl")
                .getDeclaredConstructor(Class.class, BeanManager.class);
        constructor.setAccessible(true);
        return (AnnotationBuilder) constructor.newInstance(type, null);
    }


    public @interface ByteValue {
        byte value();
        byte named();
    }

    public @interface ByteArray {
        byte[] value();
        byte[] named();
    }

    @Test
    void roundTripByteValues() throws Exception {
        AnnotationInfo info = builder(ByteValue.class)
                .member("named", (byte) -7).value((byte) -7).build();
        assertTrue(info.hasMember("named"));
        assertEquals(2, info.members().size());
        for (String name : info.members().keySet()) {
            AnnotationMember scalar = info.member(name);
            assertTrue(scalar.isByte());
            assertEquals((byte) -7, scalar.asByte());
        }
        byte[] values = {(byte) -7};
        AnnotationInfo arrays = builder(ByteArray.class)
                .member("named", values).value(values).build();
        assertEquals(2, arrays.members().size());
        for (AnnotationMember array : arrays.members().values()) {
            assertEquals(AnnotationMember.Kind.ARRAY, array.kind());
            assertTrue(array.isArray());
            assertEquals(1, array.asArray().size());
            AnnotationMember scalar = array.asArray().getFirst();
            assertTrue(scalar.isByte());
            assertEquals((byte) -7, scalar.asByte());
        }
    }

    public @interface ShortValue {
        short value();
        short named();
    }

    public @interface ShortArray {
        short[] value();
        short[] named();
    }

    @Test
    void roundTripShortValues() throws Exception {
        AnnotationInfo info = builder(ShortValue.class)
                .member("named", (short) 300).value((short) 300).build();
        assertTrue(info.hasMember("named"));
        assertEquals(2, info.members().size());
        for (String name : info.members().keySet()) {
            AnnotationMember scalar = info.member(name);
            assertTrue(scalar.isShort());
            assertEquals((short) 300, scalar.asShort());
        }
        short[] values = {(short) 300};
        AnnotationInfo arrays = builder(ShortArray.class)
                .member("named", values).value(values).build();
        assertEquals(2, arrays.members().size());
        for (AnnotationMember array : arrays.members().values()) {
            assertEquals(AnnotationMember.Kind.ARRAY, array.kind());
            assertTrue(array.isArray());
            assertEquals(1, array.asArray().size());
            AnnotationMember scalar = array.asArray().getFirst();
            assertTrue(scalar.isShort());
            assertEquals((short) 300, scalar.asShort());
        }
    }

    public @interface IntValue {
        int value();
        int named();
    }

    public @interface IntArray {
        int[] value();
        int[] named();
    }

    @Test
    void roundTripIntValues() throws Exception {
        AnnotationInfo info = builder(IntValue.class)
                .member("named", 42).value(42).build();
        assertTrue(info.hasMember("named"));
        assertEquals(2, info.members().size());
        for (String name : info.members().keySet()) {
            AnnotationMember scalar = info.member(name);
            assertTrue(scalar.isInt());
            assertEquals(42, scalar.asInt());
        }
        int[] values = {42};
        AnnotationInfo arrays = builder(IntArray.class)
                .member("named", values).value(values).build();
        assertEquals(2, arrays.members().size());
        for (AnnotationMember array : arrays.members().values()) {
            assertEquals(AnnotationMember.Kind.ARRAY, array.kind());
            assertTrue(array.isArray());
            assertEquals(1, array.asArray().size());
            AnnotationMember scalar = array.asArray().getFirst();
            assertTrue(scalar.isInt());
            assertEquals(42, scalar.asInt());
        }
    }

    public @interface LongValue {
        long value();
        long named();
    }

    public @interface LongArray {
        long[] value();
        long[] named();
    }

    @Test
    void roundTripLongValues() throws Exception {
        AnnotationInfo info = builder(LongValue.class)
                .member("named", 5000000000L).value(5000000000L).build();
        assertTrue(info.hasMember("named"));
        assertEquals(2, info.members().size());
        for (String name : info.members().keySet()) {
            AnnotationMember scalar = info.member(name);
            assertTrue(scalar.isLong());
            assertEquals(5000000000L, scalar.asLong());
        }
        long[] values = {5000000000L};
        AnnotationInfo arrays = builder(LongArray.class)
                .member("named", values).value(values).build();
        assertEquals(2, arrays.members().size());
        for (AnnotationMember array : arrays.members().values()) {
            assertEquals(AnnotationMember.Kind.ARRAY, array.kind());
            assertTrue(array.isArray());
            assertEquals(1, array.asArray().size());
            AnnotationMember scalar = array.asArray().getFirst();
            assertTrue(scalar.isLong());
            assertEquals(5000000000L, scalar.asLong());
        }
    }

    public @interface CharValue {
        char value();
        char named();
    }

    public @interface CharArray {
        char[] value();
        char[] named();
    }

    @Test
    void roundTripCharValues() throws Exception {
        AnnotationInfo info = builder(CharValue.class)
                .member("named", 'Ω').value('Ω').build();
        assertTrue(info.hasMember("named"));
        assertEquals(2, info.members().size());
        for (String name : info.members().keySet()) {
            AnnotationMember scalar = info.member(name);
            assertTrue(scalar.isChar());
            assertEquals('Ω', scalar.asChar());
        }
        char[] values = {'Ω'};
        AnnotationInfo arrays = builder(CharArray.class)
                .member("named", values).value(values).build();
        assertEquals(2, arrays.members().size());
        for (AnnotationMember array : arrays.members().values()) {
            assertEquals(AnnotationMember.Kind.ARRAY, array.kind());
            assertTrue(array.isArray());
            assertEquals(1, array.asArray().size());
            AnnotationMember scalar = array.asArray().getFirst();
            assertTrue(scalar.isChar());
            assertEquals('Ω', scalar.asChar());
        }
    }

    public @interface FloatValue {
        float value();
        float named();
    }

    public @interface FloatArray {
        float[] value();
        float[] named();
    }

    @Test
    void roundTripFloatValues() throws Exception {
        AnnotationInfo info = builder(FloatValue.class)
                .member("named", 1.5f).value(1.5f).build();
        assertTrue(info.hasMember("named"));
        assertEquals(2, info.members().size());
        for (String name : info.members().keySet()) {
            AnnotationMember scalar = info.member(name);
            assertTrue(scalar.isFloat());
            assertEquals(1.5f, scalar.asFloat());
        }
        float[] values = {1.5f};
        AnnotationInfo arrays = builder(FloatArray.class)
                .member("named", values).value(values).build();
        assertEquals(2, arrays.members().size());
        for (AnnotationMember array : arrays.members().values()) {
            assertEquals(AnnotationMember.Kind.ARRAY, array.kind());
            assertTrue(array.isArray());
            assertEquals(1, array.asArray().size());
            AnnotationMember scalar = array.asArray().getFirst();
            assertTrue(scalar.isFloat());
            assertEquals(1.5f, scalar.asFloat());
        }
    }

    public @interface DoubleValue {
        double value();
        double named();
    }

    public @interface DoubleArray {
        double[] value();
        double[] named();
    }

    @Test
    void roundTripDoubleValues() throws Exception {
        AnnotationInfo info = builder(DoubleValue.class)
                .member("named", 0.25d).value(0.25d).build();
        assertTrue(info.hasMember("named"));
        assertEquals(2, info.members().size());
        for (String name : info.members().keySet()) {
            AnnotationMember scalar = info.member(name);
            assertTrue(scalar.isDouble());
            assertEquals(0.25d, scalar.asDouble());
        }
        double[] values = {0.25d};
        AnnotationInfo arrays = builder(DoubleArray.class)
                .member("named", values).value(values).build();
        assertEquals(2, arrays.members().size());
        for (AnnotationMember array : arrays.members().values()) {
            assertEquals(AnnotationMember.Kind.ARRAY, array.kind());
            assertTrue(array.isArray());
            assertEquals(1, array.asArray().size());
            AnnotationMember scalar = array.asArray().getFirst();
            assertTrue(scalar.isDouble());
            assertEquals(0.25d, scalar.asDouble());
        }
    }

    public @interface BooleanValue {
        boolean value();
        boolean named();
    }

    public @interface BooleanArray {
        boolean[] value();
        boolean[] named();
    }

    @Test
    void roundTripBooleanValues() throws Exception {
        AnnotationInfo info = builder(BooleanValue.class)
                .member("named", true).value(true).build();
        assertTrue(info.hasMember("named"));
        assertEquals(2, info.members().size());
        for (String name : info.members().keySet()) {
            AnnotationMember scalar = info.member(name);
            assertTrue(scalar.isBoolean());
            assertEquals(true, scalar.asBoolean());
        }
        boolean[] values = {true};
        AnnotationInfo arrays = builder(BooleanArray.class)
                .member("named", values).value(values).build();
        assertEquals(2, arrays.members().size());
        for (AnnotationMember array : arrays.members().values()) {
            assertEquals(AnnotationMember.Kind.ARRAY, array.kind());
            assertTrue(array.isArray());
            assertEquals(1, array.asArray().size());
            AnnotationMember scalar = array.asArray().getFirst();
            assertTrue(scalar.isBoolean());
            assertEquals(true, scalar.asBoolean());
        }
    }

    public @interface StringValue {
        String value();
        String named();
    }

    public @interface StringArray {
        String[] value();
        String[] named();
    }

    @Test
    void roundTripStringValues() throws Exception {
        AnnotationInfo info = builder(StringValue.class)
                .member("named", "例").value("例").build();
        assertTrue(info.hasMember("named"));
        assertEquals(2, info.members().size());
        for (String name : info.members().keySet()) {
            AnnotationMember scalar = info.member(name);
            assertTrue(scalar.isString());
            assertEquals("例", scalar.asString());
        }
        String[] values = {"例"};
        AnnotationInfo arrays = builder(StringArray.class)
                .member("named", values).value(values).build();
        assertEquals(2, arrays.members().size());
        for (AnnotationMember array : arrays.members().values()) {
            assertEquals(AnnotationMember.Kind.ARRAY, array.kind());
            assertTrue(array.isArray());
            assertEquals(1, array.asArray().size());
            AnnotationMember scalar = array.asArray().getFirst();
            assertTrue(scalar.isString());
            assertEquals("例", scalar.asString());
        }
    }

    public @interface EnumValue {
        DayOfWeek value();
        DayOfWeek named();
    }

    public @interface EnumArray {
        DayOfWeek[] value();
        DayOfWeek[] named();
    }

    @Test
    void roundTripEnumValues() throws Exception {
        AnnotationInfo info = builder(EnumValue.class)
                .member("named", DayOfWeek.MONDAY).value(DayOfWeek.MONDAY).build();
        assertTrue(info.hasMember("named"));
        assertEquals(2, info.members().size());
        for (String name : info.members().keySet()) {
            AnnotationMember scalar = info.member(name);
            assertTrue(scalar.isEnum());
            assertEquals(DayOfWeek.MONDAY, scalar.asEnum(DayOfWeek.class));
        }
        DayOfWeek[] values = {DayOfWeek.MONDAY};
        AnnotationInfo arrays = builder(EnumArray.class)
                .member("named", values).value(values).build();
        assertEquals(2, arrays.members().size());
        for (AnnotationMember array : arrays.members().values()) {
            assertEquals(AnnotationMember.Kind.ARRAY, array.kind());
            assertTrue(array.isArray());
            assertEquals(1, array.asArray().size());
            AnnotationMember scalar = array.asArray().getFirst();
            assertTrue(scalar.isEnum());
            assertEquals(DayOfWeek.MONDAY, scalar.asEnum(DayOfWeek.class));
        }
    }

    public @interface ClassValue {
        Class<?> value();
        Class<?> named();
    }

    public @interface ClassArray {
        Class<?>[] value();
        Class<?>[] named();
    }

    @Test
    void roundTripClassValues() throws Exception {
        AnnotationInfo info = builder(ClassValue.class)
                .member("named", String.class).value(String.class).build();
        assertTrue(info.hasMember("named"));
        assertEquals(2, info.members().size());
        for (String name : info.members().keySet()) {
            AnnotationMember scalar = info.member(name);
            assertTrue(scalar.isClass());
            assertFalse(scalar.isEnum());
        }
        Class<?>[] values = {String.class};
        AnnotationInfo arrays = builder(ClassArray.class)
                .member("named", values).value(values).build();
        assertEquals(2, arrays.members().size());
        for (AnnotationMember array : arrays.members().values()) {
            assertEquals(AnnotationMember.Kind.ARRAY, array.kind());
            assertTrue(array.isArray());
            assertEquals(1, array.asArray().size());
            AnnotationMember scalar = array.asArray().getFirst();
            assertTrue(scalar.isClass());
            assertFalse(scalar.isEnum());
        }
    }

    @java.lang.annotation.Retention(java.lang.annotation.RetentionPolicy.RUNTIME)
    public @interface Nested {
        String value();
    }

    public @interface Outer {
        Nested value();
        Nested[] items();
    }

    @Nested("live")
    static class Sample {}

    @Test
    void nestedMembersKeepTheirOriginalValues() throws Exception {
        AnnotationInfo nested = builder(Nested.class).value("built").build();
        AnnotationInfo copied = builder(Nested.class).value(nested.member("value")).build();
        assertEquals("built", copied.member("value").asString());
        Nested live = Sample.class.getAnnotation(Nested.class);
        assertNotNull(live);
        AnnotationInfo first = builder(Outer.class).value(live).member("items", new Nested[]{live}).build();
        AnnotationInfo second = builder(Outer.class).value(nested).member("items", new Nested[]{live}).build();
        assertTrue(first.member("value").isNestedAnnotation());
        assertEquals("live", first.member("value").asNestedAnnotation().member("value").asString());
        assertEquals("built", second.member("value").asNestedAnnotation().member("value").asString());
        assertEquals("live", first.member("items").asArray().getFirst()
                .asNestedAnnotation().member("value").asString());
    }

    @Test
    void weldInGlassFishEightLosesTheComponentTypeOfAnnotationInfoArrays() throws Exception {
        // Provider regression specific to the bundled Weld translator. It stores
        // Annotation[] where the generated annotation proxy requires Nested[].
        AnnotationInfo nested = builder(Nested.class).value("built").build();
        AnnotationInfo outer = builder(Outer.class).value(nested)
                .member("items", new AnnotationInfo[]{nested}).build();
        assertEquals("built", outer.member("value").asNestedAnnotation().member("value").asString());
        var failure = assertThrows(jakarta.enterprise.inject.spi.DefinitionException.class,
                () -> outer.member("items"));
        var invocation = assertInstanceOf(java.lang.reflect.InvocationTargetException.class, failure.getCause());
        var cast = assertInstanceOf(ClassCastException.class, invocation.getCause());
        assertTrue(cast.getMessage().contains(Nested[].class.getName()));
    }

    public @interface Selections {
        Nested[] value();
        Nested first();
        Nested second();
    }

    @Test void namedAndDefaultMembersKeepTheSourceOfEachNestedAnnotation() throws Exception {
        var live = Sample.class.getAnnotation(Nested.class);
        AnnotationInfo built = builder(Nested.class).value("configured").build();
        var selection = builder(Selections.class).value(new Nested[]{live})
                .member("first", built).member("second", live).build();
        assertEquals("configured", selection.member("first").asNestedAnnotation().value().asString());
        assertEquals("live", selection.member("second").asNestedAnnotation().value().asString());
        assertEquals("live", selection.value().asArray().getFirst().asNestedAnnotation().value().asString());
        var untyped = builder(Selections.class).value(new AnnotationInfo[]{built})
                .member("first", live).member("second", built).build();
        var error = assertThrows(jakarta.enterprise.inject.spi.DefinitionException.class, untyped::value);
        assertInstanceOf(ClassCastException.class, error.getCause().getCause());
    }
}
