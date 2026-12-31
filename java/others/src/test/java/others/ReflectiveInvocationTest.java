// SPDX-License-Identifier: Apache-2.0
package others;

import java.lang.annotation.*;
import java.lang.reflect.*;
import java.util.*;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class ReflectiveInvocationTest {
    @Test void primitiveArrayAccessWidensButNeverTruncates() {
        var bytes = new byte[]{-127};
        var chars = new char[]{'水'};
        assertEquals(-127, Array.getByte(bytes, 0));
        assertEquals('水', Array.getChar(chars, 0));
        var destination = new double[2];
        Array.setDouble(destination, 0, Array.getByte(bytes, 0));
        Array.setDouble(destination, 1, Array.getChar(chars, 0));
        assertArrayEquals(new double[]{-127, 0x6c34}, destination);
        assertThrows(IllegalArgumentException.class, () -> Array.setDouble(bytes, 0, 1));
        assertThrows(IllegalArgumentException.class, () -> Array.getChar(bytes, 0));
        assertThrows(IllegalArgumentException.class, () -> Array.getByte(chars, 0));
        assertEquals(-127, bytes[0]);
    }

    @Retention(RetentionPolicy.RUNTIME)
    @Repeatable(Names.class)
    @interface Name { String value(); }
    @Retention(RetentionPolicy.RUNTIME)
    @interface Names { Name[] value(); }

    @Test void repeatedAliasesSelectAPrivateVariadicMethodAndBindItsArgument() throws Exception {
        Method method = JoinerFixture.class.getDeclaredMethod("join", String.class, String[].class);
        AccessibleObject member = method;
        assertNull(member.getAnnotation(Name.class));
        assertEquals(1, member.getAnnotations().length);
        assertArrayEquals(member.getAnnotations(), member.getDeclaredAnnotations());
        assertEquals(List.of("concat", "join"), Arrays.stream(member.getAnnotationsByType(Name.class))
                .map(Name::value).toList());
        Executable call = method;
        assertTrue(Modifier.isStatic(call.getModifiers()));
        assertTrue(call.isVarArgs());
        assertEquals("concat", call.getAnnotation(Names.class).value()[0].value());
        var parameter = call.getParameters()[0];
        assertNull(parameter.getDeclaredAnnotation(Name.class));
        var arguments = Map.of("delimiter", "/");
        var separator = Arrays.stream(parameter.getDeclaredAnnotationsByType(Name.class))
                .map(alias -> arguments.get(alias.value())).filter(Objects::nonNull).findFirst().orElseThrow();
        assertThrows(IllegalAccessException.class, () -> method.invoke(null, separator, new String[]{"a"}));
        member.setAccessible(true);
        Object result = method.invoke(null, separator, new String[]{"home", "items"});
        assertEquals("home/items", ((Class<?>) call.getAnnotatedReturnType().getType()).cast(result));
        assertThrows(IllegalArgumentException.class, () -> method.invoke(null, separator, "a", "b"));
    }
}

final class JoinerFixture {
    @ReflectiveInvocationTest.Name("concat") @ReflectiveInvocationTest.Name("join")
    private static String join(@ReflectiveInvocationTest.Name("separator") @ReflectiveInvocationTest.Name("delimiter") String sep, String... words) {
        return String.join(sep, words);
    }
}
