package example;

import jakarta.validation.*;
import jakarta.validation.constraints.*;
import java.lang.annotation.*;
import java.util.*;

public class ValidationMappingMultipleBoundsProbe {
    @Retention(RetentionPolicy.RUNTIME)
    @Target(ElementType.TYPE_USE)
    @Constraint(validatedBy = {Any.class, Text.class})
    public @interface Check {
        String message() default "bad";
        Class<?>[] groups() default {};
        Class<? extends Payload>[] payload() default {};
    }
    static int any, text;
    public static class Any implements ConstraintValidator<Check, Object> {
        public boolean isValid(Object value, ConstraintValidatorContext ctx) { any++; return true; }
    }
    public static class Text implements ConstraintValidator<Check, CharSequence> {
        public boolean isValid(CharSequence value, ConstraintValidatorContext ctx) { text++; return false; }
    }
    @Retention(RetentionPolicy.RUNTIME)
    @Target(ElementType.TYPE_USE)
    @Constraint(validatedBy = {ByText.class, BySerializable.class})
    public @interface Ambiguous {
        String message() default "ambiguous";
        Class<?>[] groups() default {};
        Class<? extends Payload>[] payload() default {};
    }
    public static class ByText implements ConstraintValidator<Ambiguous, CharSequence> {
        public boolean isValid(CharSequence value, ConstraintValidatorContext ctx) { throw new AssertionError(); }
    }
    public static class BySerializable implements ConstraintValidator<Ambiguous, java.io.Serializable> {
        public boolean isValid(java.io.Serializable value, ConstraintValidatorContext ctx) { throw new AssertionError(); }
    }
    @Retention(RetentionPolicy.RUNTIME)
    @Target(ElementType.TYPE_USE)
    @Constraint(validatedBy = {GenericText.class, GenericComparable.class})
    public @interface GenericChoice {
        String message() default "generic";
        Class<?>[] groups() default {};
        Class<? extends Payload>[] payload() default {};
    }
    public static class GenericText implements ConstraintValidator<GenericChoice, CharSequence> {
        public boolean isValid(CharSequence value, ConstraintValidatorContext ctx) { return false; }
    }
    public static class GenericComparable implements ConstraintValidator<GenericChoice, Comparable<?>> {
        public boolean isValid(Comparable<?> value, ConstraintValidatorContext ctx) { throw new AssertionError(); }
    }
    public static class GenericRoot<V extends Comparable<V> & CharSequence> {
        List<@GenericChoice V> items;
    }
    public static class GenericChild extends GenericRoot<String> {
        GenericChild() { items = List.of(""); }
    }
    public static class Root<T extends java.io.Serializable & CharSequence, U extends T> {
        List<@NotBlank @NotNull T> values;
        List<@Ambiguous T> ambiguous;
        List<T> xml;
        List<@Check T> custom;
        List<@Size(min=2) U> chained;
        @NotBlank T field;
        @NotBlank public T getText() { return field; }
        public void call(@NotBlank T value) {}
        public <T extends Comparable<T> & CharSequence> List<@Check T> transform(List<@NotBlank T> input) { throw new AssertionError(); }
    }
    public static class Child extends Root<String,String> {
        Child() { values = ambiguous = xml = custom = chained = List.of(""); field = ""; }
    }
    public static void main(String[] args) throws Exception {
        try (var factory = Validation.buildDefaultValidatorFactory()) {
            var validator = factory.getValidator();
            var bean = new Child();
            var info = validator.getConstraintsForClass(Child.class);
            for (String name : new String[]{"field","text","values","custom","chained","ambiguous"}) {
                for (var t : info.getConstraintsForProperty(name).getConstrainedContainerElementTypes())
                    System.out.println(name + "/type=" + t.getElementClass());
                try { System.out.println(name + "/" + validator.validateProperty(bean,name).size()); }
                catch (UnexpectedTypeException e) { System.out.println(name + "/unexpected"); }
            }
            String mapping = """
                <constraint-mappings xmlns="https://jakarta.ee/xml/ns/validation/mapping" version="3.1">
                  <bean class="example.ValidationMappingMultipleBoundsProbe$Root" ignore-annotations="false">
                    <field name="xml">
                      <container-element-type>
                        <constraint annotation="jakarta.validation.constraints.NotBlank"/>
                      </container-element-type>
                    </field>
                  </bean>
                </constraint-mappings>
                """;
            try (var mapped = Validation.byDefaultProvider().configure()
                    .addMapping(new java.io.ByteArrayInputStream(mapping.getBytes(java.nio.charset.StandardCharsets.UTF_8)))
                    .buildValidatorFactory()) {
                System.out.println("xml/" + mapped.getValidator().validateProperty(bean, "xml").size());
                System.out.println("original/" + validator.validateProperty(bean, "xml").size());
            }
            try { System.out.println("generic/" + validator.validate(new GenericChild()).size()); }
            catch (UnexpectedTypeException e) { System.out.println("generic/unexpected"); }
            var exec = validator.forExecutables();
            try { System.out.println("method/" + exec.validateParameters(bean, Root.class.getMethod("call", java.io.Serializable.class), new Object[]{""}).size()); }
            catch (UnexpectedTypeException e) { System.out.println("method/unexpected"); }
            var m = Root.class.getMethod("transform", List.class);
            System.out.println("param/" + exec.validateParameters(bean, m, new Object[]{List.of("")}).size());
            System.out.println("return/" + exec.validateReturnValue(bean, m, List.of("")).size());
            System.out.println("validators/" + any + "/" + text);
        }
    }
}
