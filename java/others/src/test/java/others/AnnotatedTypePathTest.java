// SPDX-License-Identifier: Apache-2.0
package others;

import java.lang.annotation.*;
import java.lang.reflect.*;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class AnnotatedTypePathTest {
    @Retention(RetentionPolicy.RUNTIME)
    @Target({ElementType.TYPE_USE, ElementType.RECORD_COMPONENT})
    @interface Tag { String value(); }

    record Item(@Tag("id") long id) {
        @Tag("created") Item {}
    }

    static class Outer<T> {
        class Inner<U> {}
        @Tag("owner") Outer<T>.@Tag("member") Inner<@Tag("wild") ? super @Tag("lower") T> @Tag("array") [] entries;
    }

    @Test void typeAnnotationsFollowTheArrayOwnerAndWildcardPath() throws Exception {
        var field = Outer.class.getDeclaredField("entries");
        var array = assertInstanceOf(AnnotatedArrayType.class, field.getAnnotatedType());
        assertNull(array.getAnnotatedOwnerType());
        assertEquals("array", array.getAnnotation(Tag.class).value());
        var member = assertInstanceOf(AnnotatedParameterizedType.class, array.getAnnotatedGenericComponentType());
        assertEquals("member", member.getAnnotation(Tag.class).value());
        AnnotatedType owner = member.getAnnotatedOwnerType();
        assertEquals("owner", ((Tag) owner.getDeclaredAnnotations()[0]).value());
        assertEquals(AnnotatedTypePathTest.class, owner.getAnnotatedOwnerType().getType());
        var wildcard = assertInstanceOf(AnnotatedWildcardType.class, member.getAnnotatedActualTypeArguments()[0]);
        assertNull(wildcard.getAnnotatedOwnerType());
        assertEquals("wild", wildcard.getAnnotation(Tag.class).value());
        var variable = assertInstanceOf(AnnotatedTypeVariable.class, wildcard.getAnnotatedLowerBounds()[0]);
        assertNull(variable.getAnnotatedOwnerType());
        assertEquals("lower", variable.getAnnotation(Tag.class).value());
        var argument = (WildcardType) wildcard.getType();
        var bounds = argument.getLowerBounds();
        assertEquals(variable.getType(), bounds[0]);
        bounds[0] = String.class;
        assertEquals(Outer.class.getTypeParameters()[0], argument.getLowerBounds()[0]);
    }

    @Test void componentAndConstructorReturnTypeHaveSeparateAnnotationSets() throws Exception {
        RecordComponent component = Item.class.getRecordComponents()[0];
        assertEquals("long id", component.toString());
        var annotations = component.getAnnotations();
        assertArrayEquals(component.getDeclaredAnnotations(), annotations);
        assertEquals("id", ((Tag) annotations[0]).value());
        annotations[0] = null;
        assertNotNull(component.getAnnotations()[0]);
        var constructor = Item.class.getDeclaredConstructor(long.class);
        assertEquals("created", constructor.getAnnotatedReturnType().getAnnotation(Tag.class).value());
        assertEquals(9L, component.getAccessor().invoke(constructor.newInstance(9L)));
    }

    static class EmptyMember extends AccessibleObject {
        EmptyMember() { super(); }
    }

    static class MissingTarget extends InvocationTargetException {
        MissingTarget() { super(); }
    }

    @Test @SuppressWarnings("deprecation")
    void baseMemberRequiresMetadataAndEmptyInvocationFailureCannotBeRetargeted() throws Exception {
        var member = new EmptyMember();
        assertFalse(member.isAccessible());
        member.setAccessible(true);
        assertTrue(member.isAccessible());
        assertThrows(UnsupportedOperationException.class, member::getDeclaredAnnotations);
        var failure = new MissingTarget();
        assertNull(failure.getTargetException());
        assertNull(failure.getCause());
        assertThrows(IllegalStateException.class, () -> failure.initCause(new Exception()));
        var element = Tag.class.getDeclaredMethod("value");
        var mismatch = new AnnotationTypeMismatchException(element, "int[42]");
        assertSame(element, mismatch.element());
        assertEquals("int[42]", mismatch.foundType());
        assertTrue(mismatch.getMessage().contains(mismatch.foundType()));
    }
}
