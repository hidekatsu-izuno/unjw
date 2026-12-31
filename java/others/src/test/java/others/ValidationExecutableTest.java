// SPDX-License-Identifier: Apache-2.0
package others;

import java.lang.annotation.*;
import java.time.*;
import java.util.*;
import jakarta.validation.*;
import jakarta.validation.constraints.*;
import jakarta.validation.constraintvalidation.*;
import jakarta.validation.groups.*;
import jakarta.validation.metadata.*;
import jakarta.validation.spi.*;
import jakarta.validation.valueextraction.*;
import org.hibernate.validator.HibernateValidator;
import org.hibernate.validator.HibernateValidatorConfiguration;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;
import static others.InvocationEvidence.observed;

public class ValidationExecutableTest {
    @Target({ElementType.CONSTRUCTOR, ElementType.METHOD})
    @Retention(RetentionPolicy.RUNTIME)
    @Constraint(validatedBy = Increasing.class)
    public @interface Ordered {
        String message() default "reversed";
        Class<?>[] groups() default {};
        Class<? extends Payload>[] payload() default {};
    }

    @SupportedValidationTarget(ValidationTarget.PARAMETERS)
    public static class Increasing implements ConstraintValidator<Ordered, Object[]> {
        public boolean isValid(Object[] args, ConstraintValidatorContext context) {
            return (int) args[0] <= (int) args[1];
        }
    }

    public static class Booking {
        @Ordered public Booking(int start, int end) {}
        @Ordered @NotBlank public String reserve(int start, int end) { return start + ":" + end; }
    }

    @Test void constructorAndMethodFailuresIdentifyTheParameterTupleAndReturnValue() throws Exception {
        try (var factory = Validation.buildDefaultValidatorFactory()) {
            var validator = factory.getValidator();
            var description = validator.getConstraintsForClass(Booking.class);
            var ctor = observed(ConstructorDescriptor.class,
                    description.getConstraintsForConstructor(int.class, int.class));
            var method = observed(MethodDescriptor.class,
                    description.getConstraintsForMethod("reserve", int.class, int.class));
            assertTrue(ctor.hasConstrainedParameters());
            assertFalse(ctor.hasConstrainedReturnValue());
            var result = observed(ReturnValueDescriptor.class, method.getReturnValueDescriptor());
            assertEquals(String.class, result.getElementClass());
            assertTrue(result.hasConstraints());
            assertEquals(Object[].class, method.getCrossParameterDescriptor().getElementClass());
            var executable = validator.forExecutables();
            var constructor = Booking.class.getConstructor(int.class, int.class);
            var invalid = new Object[]{5, 3};
            var valid = new Object[]{3, 5};
            assertTrue(executable.validateConstructorParameters(constructor, valid).isEmpty());
            var failed = executable.validateConstructorParameters(constructor, invalid);
            assertEquals(1, failed.size());
            var violation = failed.iterator().next();
            assertArrayEquals(invalid, violation.getExecutableParameters());
            assertEquals("Booking.<cross-parameter>", violation.getPropertyPath().toString());
            var target = new Booking(3, 5);
            var reserve = Booking.class.getMethod("reserve", int.class, int.class);
            assertTrue(executable.validateParameters(target, reserve, valid).isEmpty());
            var error = executable.validateParameters(target, reserve, invalid).iterator().next();
            var nodes = error.getPropertyPath().iterator();
            assertEquals("reserve", nodes.next().getName());
            assertEquals(ElementKind.CROSS_PARAMETER, observed(Path.CrossParameterNode.class, nodes.next()).getKind());
            assertTrue(executable.validateReturnValue(target, reserve, target.reserve(3, 5)).isEmpty());
            var empty = executable.validateReturnValue(target, reserve, " ").iterator().next();
            assertEquals(" ", empty.getExecutableReturnValue());
            var path = empty.getPropertyPath().iterator();
            assertEquals("reserve", path.next().getName());
            assertEquals(ElementKind.RETURN_VALUE, observed(Path.ReturnValueNode.class, path.next()).getKind());
        }
    }

    public static class Deadline {
        @Future LocalDate day = LocalDate.of(2030, 1, 2);
    }

    @Test void configuredClockAndValidatorFactoryControlValidation() {
        ValidationProvider<HibernateValidatorConfiguration> provider = new HibernateValidator();
        var config = provider.createSpecializedConfiguration(new BootstrapState() {
            public ValidationProviderResolver getValidationProviderResolver() { return () -> List.of(provider); }
            public ValidationProviderResolver getDefaultValidationProviderResolver() { return () -> List.of(provider); }
        });
        var now = Clock.fixed(Instant.parse("2030-01-01T00:00:00Z"), ZoneOffset.UTC);
        var resolver = config.getDefaultTraversableResolver();
        var names = config.getDefaultParameterNameProvider();
        var validators = config.getDefaultConstraintValidatorFactory();
        config.clockProvider(() -> now).traversableResolver(resolver).parameterNameProvider(names)
                .constraintValidatorFactory(validators);
        ConfigurationState state = (ConfigurationState) config;
        assertSame(now, state.getClockProvider().getClock());
        assertSame(resolver, state.getTraversableResolver());
        assertSame(names, state.getParameterNameProvider());
        assertSame(validators, state.getConstraintValidatorFactory());
        try (var factory = config.buildValidatorFactory()) {
            var deadline = new Deadline();
            assertTrue(factory.getValidator().validate(deadline).isEmpty());
            var later = factory.usingContext().clockProvider(() -> Clock.offset(now, Duration.ofDays(2))).getValidator();
            assertEquals(1, later.validate(deadline).size());
            var broken = factory.usingContext().constraintValidatorFactory(new ConstraintValidatorFactory() {
                public <T extends ConstraintValidator<?, ?>> T getInstance(Class<T> type) { return null; }
                public void releaseInstance(ConstraintValidator<?, ?> value) { fail("No instance was created"); }
            }).getValidator();
            assertThrows(ValidationException.class, () -> broken.validate(deadline));
        }
    }

    interface Publish {}
    interface Draft {}
    public static class Author {
        @NotBlank(groups = Publish.class) String name = "";
        @NotNull(groups = Draft.class) String note;
    }
    public static class Document {
        @Valid @ConvertGroup(from = Default.class, to = Publish.class)
        @ConvertGroup(from = Publish.class, to = Draft.class)
        List<Author> authors = List.of(new Author());
    }

    @Test void cascadingAppliesOneGroupConversionAndRetainsListPosition() throws Exception {
        var field = Document.class.getDeclaredField("authors");
        var conversions = field.getAnnotation(ConvertGroup.List.class).value();
        assertEquals(2, conversions.length);
        try (var factory = Validation.buildDefaultValidatorFactory()) {
            var validator = factory.getValidator();
            var document = new Document();
            var descriptor = validator.getConstraintsForClass(Document.class).getConstraintsForProperty("authors");
            assertTrue(descriptor.isCascaded());
            assertNotNull(observed(Valid.class, field.getAnnotation(Valid.class)));
            var errors = validator.validate(document);
            assertEquals(1, errors.size());
            assertEquals("authors[0].name", errors.iterator().next().getPropertyPath().toString());
            assertEquals("authors[0].note", validator.validate(document, conversions[0].to()).iterator()
                    .next().getPropertyPath().toString());
            document.authors.getFirst().name = "Ada";
            assertTrue(validator.validate(document, conversions[0].from()).isEmpty());
        }
    }

    public record Box(String content) {}

    @UnwrapByDefault
    public static class TextExtractor implements ValueExtractor<@ExtractedValue(type = String.class) Box> {
        public void extractValues(Box box, ValueReceiver receiver) { receiver.value(null, box.content()); }
    }

    public static class MissingText implements Payload {
        String explain(String property) { return property + " requires text"; }
    }

    static class Form {
        @NotBlank Box name = new Box(" ");
        @NotNull(payload = Unwrapping.Skip.class) Box wrapper = new Box(null);
        @NotNull(payload = {Unwrapping.Unwrap.class, MissingText.class}) Box value = new Box(null);
    }

    @Test void extractorUsesDefaultAndExplicitUnwrappingButHonorsSkip() throws Exception {
        ValueExtractor<Box> extractor = new TextExtractor();
        var type = (java.lang.reflect.AnnotatedParameterizedType) TextExtractor.class.getAnnotatedInterfaces()[0];
        assertEquals(String.class, type.getAnnotatedActualTypeArguments()[0].getAnnotation(ExtractedValue.class).type());
        var extracted = new ArrayList<Object>();
        extractor.extractValues(new Box("data"), new ValueExtractor.ValueReceiver() {
            public void value(String name, Object value) { extracted.add(value); }
            public void iterableValue(String n, Object v) { fail(); }
            public void indexedValue(String n, int index, Object v) { fail(); }
            public void keyedValue(String n, Object key, Object v) { fail(); }
        });
        assertEquals(List.of("data"), extracted);
        try (var factory = Validation.byDefaultProvider().configure().addValueExtractor(extractor).buildValidatorFactory()) {
            var form = new Form();
            var validator = factory.getValidator();
            var errors = validator.validate(form);
            assertEquals(Set.of("name", "value"), errors.stream().map(v -> v.getPropertyPath().toString())
                    .collect(java.util.stream.Collectors.toSet()));
            assertNotNull(observed(UnwrapByDefault.class, extractor.getClass().getAnnotation(UnwrapByDefault.class)));
            var missing = errors.stream().filter(v -> v.getPropertyPath().toString().equals("value"))
                    .findFirst().orElseThrow();
            assertNull(missing.getInvalidValue());
            var payloads = missing.getConstraintDescriptor().getPayload();
            var custom = payloads.stream().filter(MissingText.class::isAssignableFrom).findFirst().orElseThrow();
            var payload = observed(Payload.class, custom.getConstructor().newInstance());
            assertEquals("value requires text", ((MissingText) payload).explain(missing.getPropertyPath().toString()));
            var policy = payloads.stream().filter(p -> p.getDeclaringClass() == Unwrapping.class)
                    .findFirst().orElseThrow();
            InvocationEvidence.observedType(Unwrapping.class, policy.getDeclaringClass());
            InvocationEvidence.observedType(Unwrapping.Unwrap.class, policy);
            assertEquals(ValidateUnwrappedValue.UNWRAP, missing.getConstraintDescriptor().getValueUnwrapping());
            form.wrapper = null;
            var skipped = validator.validateProperty(form, "wrapper").iterator().next();
            assertEquals(ValidateUnwrappedValue.SKIP, skipped.getConstraintDescriptor().getValueUnwrapping());
            InvocationEvidence.observedType(Unwrapping.Skip.class,
                    skipped.getConstraintDescriptor().getPayload().iterator().next());
            form.wrapper = new Box(null);
            form.name = new Box("valid");
            form.value = new Box("present");
            assertTrue(validator.validate(form).isEmpty());
        }
    }

    static class Checks extends Validation implements AutoCloseable {
        final ValidatorFactory factory;
        Checks() { super(); factory = buildDefaultValidatorFactory(); }
        public void close() { factory.close(); }
        <T> Set<ConstraintViolation<T>> validate(T item, Class<?>... groups) {
            return factory.getValidator().validate(item, groups);
        }
    }

    @Test void groupSelectionUsesTheDefaultGroupOnlyWhenNoOtherGroupIsRequested() {
        class Product {
            @NotBlank String label = "";
            @NotNull(groups = Publish.class) Integer price;
        }
        try (var checks = new Checks()) {
            var product = new Product();
            var violation = checks.validate(product).iterator().next();
            var group = violation.getConstraintDescriptor().getGroups().iterator().next();
            InvocationEvidence.observedType(Default.class, group);
            assertEquals("label", violation.getPropertyPath().toString());
            var publish = checks.validate(product, Publish.class);
            assertEquals(1, publish.size());
            assertEquals("price", publish.iterator().next().getPropertyPath().toString());
            assertEquals(2, checks.validate(product, group, Publish.class).size());
            product.label = "jar";
            assertTrue(checks.validate(product, group).isEmpty());
            assertFalse(checks.validate(product, Publish.class).isEmpty());
        }
    }
}
