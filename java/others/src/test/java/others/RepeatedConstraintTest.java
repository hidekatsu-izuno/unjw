// SPDX-License-Identifier: Apache-2.0

package others;

import org.junit.jupiter.api.Test;
import jakarta.validation.constraints.*;

import static org.junit.jupiter.api.Assertions.*;

class RepeatedConstraintTest {
    private static class Sample {
        @AssertFalse(message = "first")
        @AssertFalse(message = "second")
        boolean fieldAssertFalse;

        @AssertTrue(message = "first")
        @AssertTrue(message = "second")
        boolean fieldAssertTrue;

        @DecimalMax(value = "12.5", inclusive = false, message = "first")
        @DecimalMax(value = "12.5", inclusive = false, message = "second")
        Integer fieldDecimalMax;

        @DecimalMin(value = "-1.5", inclusive = false, message = "first")
        @DecimalMin(value = "-1.5", inclusive = false, message = "second")
        Integer fieldDecimalMin;

        @Digits(integer = 3, fraction = 2, message = "first")
        @Digits(integer = 3, fraction = 2, message = "second")
        Integer fieldDigits;

        @Email(regexp = ".+@example.org", message = "first")
        @Email(regexp = ".+@example.org", message = "second")
        String fieldEmail;

        @Future(message = "first")
        @Future(message = "second")
        java.time.LocalDate fieldFuture;

        @FutureOrPresent(message = "first")
        @FutureOrPresent(message = "second")
        java.time.LocalDate fieldFutureOrPresent;

        @Max(value = 12, message = "first")
        @Max(value = 12, message = "second")
        Integer fieldMax;

        @Min(value = -1, message = "first")
        @Min(value = -1, message = "second")
        Integer fieldMin;

        @Negative(message = "first")
        @Negative(message = "second")
        Integer fieldNegative;

        @NegativeOrZero(message = "first")
        @NegativeOrZero(message = "second")
        Integer fieldNegativeOrZero;

        @NotBlank(message = "first")
        @NotBlank(message = "second")
        String fieldNotBlank;

        @NotEmpty(message = "first")
        @NotEmpty(message = "second")
        String fieldNotEmpty;

        @NotNull(message = "first")
        @NotNull(message = "second")
        Object fieldNotNull;

        @Null(message = "first")
        @Null(message = "second")
        Object fieldNull;

        @Past(message = "first")
        @Past(message = "second")
        java.time.LocalDate fieldPast;

        @PastOrPresent(message = "first")
        @PastOrPresent(message = "second")
        java.time.LocalDate fieldPastOrPresent;

        @Pattern(regexp = "a+", message = "first")
        @Pattern(regexp = "a+", message = "second")
        String fieldPattern;

        @Positive(message = "first")
        @Positive(message = "second")
        Integer fieldPositive;

        @PositiveOrZero(message = "first")
        @PositiveOrZero(message = "second")
        Integer fieldPositiveOrZero;

        @Size(min = 2, max = 5, message = "first")
        @Size(min = 2, max = 5, message = "second")
        String fieldSize;
    }

    @Test
    void repeatedAssertFalse() throws ReflectiveOperationException {
        var field = Sample.class.getDeclaredField("fieldAssertFalse");
        var container = field.getAnnotation(AssertFalse.List.class);
        assertNotNull(container);
        var values = container.value();
        assertEquals(2, values.length);
        assertEquals("first", values[0].message());
        assertEquals("second", values[1].message());
        assertEquals(0, values[0].groups().length);
        assertEquals(0, values[0].payload().length);
        assertArrayEquals(values, field.getAnnotationsByType(AssertFalse.class));
        values[0] = null;
        assertEquals("first", container.value()[0].message());
    }

    @Test
    void repeatedAssertTrue() throws ReflectiveOperationException {
        var field = Sample.class.getDeclaredField("fieldAssertTrue");
        var container = field.getAnnotation(AssertTrue.List.class);
        assertNotNull(container);
        var values = container.value();
        assertEquals(2, values.length);
        assertEquals("first", values[0].message());
        assertEquals("second", values[1].message());
        assertEquals(0, values[0].groups().length);
        assertEquals(0, values[0].payload().length);
        assertArrayEquals(values, field.getAnnotationsByType(AssertTrue.class));
        values[0] = null;
        assertEquals("first", container.value()[0].message());
    }

    @Test
    void repeatedDecimalMax() throws ReflectiveOperationException {
        var field = Sample.class.getDeclaredField("fieldDecimalMax");
        var container = field.getAnnotation(DecimalMax.List.class);
        assertNotNull(container);
        var values = container.value();
        assertEquals(2, values.length);
        assertEquals("first", values[0].message());
        assertEquals("second", values[1].message());
        assertEquals(0, values[0].groups().length);
        assertEquals(0, values[0].payload().length);
        assertArrayEquals(values, field.getAnnotationsByType(DecimalMax.class));
        assertEquals("12.5", values[0].value());
        assertEquals(false, values[0].inclusive());
        values[0] = null;
        assertEquals("first", container.value()[0].message());
    }

    @Test
    void repeatedDecimalMin() throws ReflectiveOperationException {
        var field = Sample.class.getDeclaredField("fieldDecimalMin");
        var container = field.getAnnotation(DecimalMin.List.class);
        assertNotNull(container);
        var values = container.value();
        assertEquals(2, values.length);
        assertEquals("first", values[0].message());
        assertEquals("second", values[1].message());
        assertEquals(0, values[0].groups().length);
        assertEquals(0, values[0].payload().length);
        assertArrayEquals(values, field.getAnnotationsByType(DecimalMin.class));
        assertEquals("-1.5", values[0].value());
        assertEquals(false, values[0].inclusive());
        values[0] = null;
        assertEquals("first", container.value()[0].message());
    }

    @Test
    void repeatedDigits() throws ReflectiveOperationException {
        var field = Sample.class.getDeclaredField("fieldDigits");
        var container = field.getAnnotation(Digits.List.class);
        assertNotNull(container);
        var values = container.value();
        assertEquals(2, values.length);
        assertEquals("first", values[0].message());
        assertEquals("second", values[1].message());
        assertEquals(0, values[0].groups().length);
        assertEquals(0, values[0].payload().length);
        assertArrayEquals(values, field.getAnnotationsByType(Digits.class));
        assertEquals(3, values[0].integer());
        assertEquals(2, values[0].fraction());
        values[0] = null;
        assertEquals("first", container.value()[0].message());
    }

    @Test
    void repeatedEmail() throws ReflectiveOperationException {
        var field = Sample.class.getDeclaredField("fieldEmail");
        var container = field.getAnnotation(Email.List.class);
        assertNotNull(container);
        var values = container.value();
        assertEquals(2, values.length);
        assertEquals("first", values[0].message());
        assertEquals("second", values[1].message());
        assertEquals(0, values[0].groups().length);
        assertEquals(0, values[0].payload().length);
        assertArrayEquals(values, field.getAnnotationsByType(Email.class));
        assertEquals(".+@example.org", values[0].regexp());
        values[0] = null;
        assertEquals("first", container.value()[0].message());
    }

    @Test
    void repeatedFuture() throws ReflectiveOperationException {
        var field = Sample.class.getDeclaredField("fieldFuture");
        var container = field.getAnnotation(Future.List.class);
        assertNotNull(container);
        var values = container.value();
        assertEquals(2, values.length);
        assertEquals("first", values[0].message());
        assertEquals("second", values[1].message());
        assertEquals(0, values[0].groups().length);
        assertEquals(0, values[0].payload().length);
        assertArrayEquals(values, field.getAnnotationsByType(Future.class));
        values[0] = null;
        assertEquals("first", container.value()[0].message());
    }

    @Test
    void repeatedFutureOrPresent() throws ReflectiveOperationException {
        var field = Sample.class.getDeclaredField("fieldFutureOrPresent");
        var container = field.getAnnotation(FutureOrPresent.List.class);
        assertNotNull(container);
        var values = container.value();
        assertEquals(2, values.length);
        assertEquals("first", values[0].message());
        assertEquals("second", values[1].message());
        assertEquals(0, values[0].groups().length);
        assertEquals(0, values[0].payload().length);
        assertArrayEquals(values, field.getAnnotationsByType(FutureOrPresent.class));
        values[0] = null;
        assertEquals("first", container.value()[0].message());
    }

    @Test
    void repeatedMax() throws ReflectiveOperationException {
        var field = Sample.class.getDeclaredField("fieldMax");
        var container = field.getAnnotation(Max.List.class);
        assertNotNull(container);
        var values = container.value();
        assertEquals(2, values.length);
        assertEquals("first", values[0].message());
        assertEquals("second", values[1].message());
        assertEquals(0, values[0].groups().length);
        assertEquals(0, values[0].payload().length);
        assertArrayEquals(values, field.getAnnotationsByType(Max.class));
        assertEquals(12, values[0].value());
        values[0] = null;
        assertEquals("first", container.value()[0].message());
    }

    @Test
    void repeatedMin() throws ReflectiveOperationException {
        var field = Sample.class.getDeclaredField("fieldMin");
        var container = field.getAnnotation(Min.List.class);
        assertNotNull(container);
        var values = container.value();
        assertEquals(2, values.length);
        assertEquals("first", values[0].message());
        assertEquals("second", values[1].message());
        assertEquals(0, values[0].groups().length);
        assertEquals(0, values[0].payload().length);
        assertArrayEquals(values, field.getAnnotationsByType(Min.class));
        assertEquals(-1, values[0].value());
        values[0] = null;
        assertEquals("first", container.value()[0].message());
    }

    @Test
    void repeatedNegative() throws ReflectiveOperationException {
        var field = Sample.class.getDeclaredField("fieldNegative");
        var container = field.getAnnotation(Negative.List.class);
        assertNotNull(container);
        var values = container.value();
        assertEquals(2, values.length);
        assertEquals("first", values[0].message());
        assertEquals("second", values[1].message());
        assertEquals(0, values[0].groups().length);
        assertEquals(0, values[0].payload().length);
        assertArrayEquals(values, field.getAnnotationsByType(Negative.class));
        values[0] = null;
        assertEquals("first", container.value()[0].message());
    }

    @Test
    void repeatedNegativeOrZero() throws ReflectiveOperationException {
        var field = Sample.class.getDeclaredField("fieldNegativeOrZero");
        var container = field.getAnnotation(NegativeOrZero.List.class);
        assertNotNull(container);
        var values = container.value();
        assertEquals(2, values.length);
        assertEquals("first", values[0].message());
        assertEquals("second", values[1].message());
        assertEquals(0, values[0].groups().length);
        assertEquals(0, values[0].payload().length);
        assertArrayEquals(values, field.getAnnotationsByType(NegativeOrZero.class));
        values[0] = null;
        assertEquals("first", container.value()[0].message());
    }

    @Test
    void repeatedNotBlank() throws ReflectiveOperationException {
        var field = Sample.class.getDeclaredField("fieldNotBlank");
        var container = field.getAnnotation(NotBlank.List.class);
        assertNotNull(container);
        var values = container.value();
        assertEquals(2, values.length);
        assertEquals("first", values[0].message());
        assertEquals("second", values[1].message());
        assertEquals(0, values[0].groups().length);
        assertEquals(0, values[0].payload().length);
        assertArrayEquals(values, field.getAnnotationsByType(NotBlank.class));
        values[0] = null;
        assertEquals("first", container.value()[0].message());
    }

    @Test
    void repeatedNotEmpty() throws ReflectiveOperationException {
        var field = Sample.class.getDeclaredField("fieldNotEmpty");
        var container = field.getAnnotation(NotEmpty.List.class);
        assertNotNull(container);
        var values = container.value();
        assertEquals(2, values.length);
        assertEquals("first", values[0].message());
        assertEquals("second", values[1].message());
        assertEquals(0, values[0].groups().length);
        assertEquals(0, values[0].payload().length);
        assertArrayEquals(values, field.getAnnotationsByType(NotEmpty.class));
        values[0] = null;
        assertEquals("first", container.value()[0].message());
    }

    @Test
    void repeatedNotNull() throws ReflectiveOperationException {
        var field = Sample.class.getDeclaredField("fieldNotNull");
        var container = field.getAnnotation(NotNull.List.class);
        assertNotNull(container);
        var values = container.value();
        assertEquals(2, values.length);
        assertEquals("first", values[0].message());
        assertEquals("second", values[1].message());
        assertEquals(0, values[0].groups().length);
        assertEquals(0, values[0].payload().length);
        assertArrayEquals(values, field.getAnnotationsByType(NotNull.class));
        values[0] = null;
        assertEquals("first", container.value()[0].message());
    }

    @Test
    void repeatedNull() throws ReflectiveOperationException {
        var field = Sample.class.getDeclaredField("fieldNull");
        var container = field.getAnnotation(Null.List.class);
        assertNotNull(container);
        var values = container.value();
        assertEquals(2, values.length);
        assertEquals("first", values[0].message());
        assertEquals("second", values[1].message());
        assertEquals(0, values[0].groups().length);
        assertEquals(0, values[0].payload().length);
        assertArrayEquals(values, field.getAnnotationsByType(Null.class));
        values[0] = null;
        assertEquals("first", container.value()[0].message());
    }

    @Test
    void repeatedPast() throws ReflectiveOperationException {
        var field = Sample.class.getDeclaredField("fieldPast");
        var container = field.getAnnotation(Past.List.class);
        assertNotNull(container);
        var values = container.value();
        assertEquals(2, values.length);
        assertEquals("first", values[0].message());
        assertEquals("second", values[1].message());
        assertEquals(0, values[0].groups().length);
        assertEquals(0, values[0].payload().length);
        assertArrayEquals(values, field.getAnnotationsByType(Past.class));
        values[0] = null;
        assertEquals("first", container.value()[0].message());
    }

    @Test
    void repeatedPastOrPresent() throws ReflectiveOperationException {
        var field = Sample.class.getDeclaredField("fieldPastOrPresent");
        var container = field.getAnnotation(PastOrPresent.List.class);
        assertNotNull(container);
        var values = container.value();
        assertEquals(2, values.length);
        assertEquals("first", values[0].message());
        assertEquals("second", values[1].message());
        assertEquals(0, values[0].groups().length);
        assertEquals(0, values[0].payload().length);
        assertArrayEquals(values, field.getAnnotationsByType(PastOrPresent.class));
        values[0] = null;
        assertEquals("first", container.value()[0].message());
    }

    @Test
    void repeatedPattern() throws ReflectiveOperationException {
        var field = Sample.class.getDeclaredField("fieldPattern");
        var container = field.getAnnotation(Pattern.List.class);
        assertNotNull(container);
        var values = container.value();
        assertEquals(2, values.length);
        assertEquals("first", values[0].message());
        assertEquals("second", values[1].message());
        assertEquals(0, values[0].groups().length);
        assertEquals(0, values[0].payload().length);
        assertArrayEquals(values, field.getAnnotationsByType(Pattern.class));
        assertEquals("a+", values[0].regexp());
        values[0] = null;
        assertEquals("first", container.value()[0].message());
    }

    @Test
    void repeatedPositive() throws ReflectiveOperationException {
        var field = Sample.class.getDeclaredField("fieldPositive");
        var container = field.getAnnotation(Positive.List.class);
        assertNotNull(container);
        var values = container.value();
        assertEquals(2, values.length);
        assertEquals("first", values[0].message());
        assertEquals("second", values[1].message());
        assertEquals(0, values[0].groups().length);
        assertEquals(0, values[0].payload().length);
        assertArrayEquals(values, field.getAnnotationsByType(Positive.class));
        values[0] = null;
        assertEquals("first", container.value()[0].message());
    }

    @Test
    void repeatedPositiveOrZero() throws ReflectiveOperationException {
        var field = Sample.class.getDeclaredField("fieldPositiveOrZero");
        var container = field.getAnnotation(PositiveOrZero.List.class);
        assertNotNull(container);
        var values = container.value();
        assertEquals(2, values.length);
        assertEquals("first", values[0].message());
        assertEquals("second", values[1].message());
        assertEquals(0, values[0].groups().length);
        assertEquals(0, values[0].payload().length);
        assertArrayEquals(values, field.getAnnotationsByType(PositiveOrZero.class));
        values[0] = null;
        assertEquals("first", container.value()[0].message());
    }

    @Test
    void repeatedSize() throws ReflectiveOperationException {
        var field = Sample.class.getDeclaredField("fieldSize");
        var container = field.getAnnotation(Size.List.class);
        assertNotNull(container);
        var values = container.value();
        assertEquals(2, values.length);
        assertEquals("first", values[0].message());
        assertEquals("second", values[1].message());
        assertEquals(0, values[0].groups().length);
        assertEquals(0, values[0].payload().length);
        assertArrayEquals(values, field.getAnnotationsByType(Size.class));
        assertEquals(2, values[0].min());
        assertEquals(5, values[0].max());
        values[0] = null;
        assertEquals("first", container.value()[0].message());
    }
}
