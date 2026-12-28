package example;
import jakarta.validation.*;
import jakarta.validation.constraints.Size;
import jakarta.validation.metadata.ConstraintDescriptor;
import java.lang.annotation.*;
import java.util.*;
import java.io.ByteArrayInputStream;
import java.nio.charset.StandardCharsets;

public class ValidationMappingDefinitionProbe {
    @Retention(RetentionPolicy.RUNTIME)
    @Constraint(validatedBy=OldCode.class)
    public @interface Code {
        String message() default "code";
        Class<?>[] groups() default {};
        Class<? extends Payload>[] payload() default {};
    }
    @Retention(RetentionPolicy.RUNTIME)
    @Constraint(validatedBy=General.class)
    public @interface Allowed {
        String message() default "allowed";
        Class<?>[] groups() default {};
        Class<? extends Payload>[] payload() default {};
    }
    @Code @Retention(RetentionPolicy.RUNTIME)
    @Constraint(validatedBy={})
    public @interface Composite {
        String message() default "composite";
        Class<?>[] groups() default {};
        Class<? extends Payload>[] payload() default {};
    }
    @Composite @Allowed @Size(min=2)
    @ReportAsSingleViolation
    @Retention(RetentionPolicy.RUNTIME)
    @Constraint(validatedBy={})
    public @interface Combined {
        String message() default "combined";
        Class<?>[] groups() default {};
        Class<? extends Payload>[] payload() default {};
    }
    public static class Sample {
        @Combined String value = "old";
        public @Combined String answer() {throw new AssertionError();}
    }
    public static class OldCode implements ConstraintValidator<Code,String> {
        public boolean isValid(String s, ConstraintValidatorContext ctx) {return "old".equals(s);}
    }
    public static class NewCode implements ConstraintValidator<Code,String> {
        public boolean isValid(String s, ConstraintValidatorContext ctx) {return "new".equals(s);}
    }
    public static class General implements ConstraintValidator<Allowed,Object> {
        public boolean isValid(Object s, ConstraintValidatorContext ctx) {return false;}
    }
    public static class Text implements ConstraintValidator<Allowed,String> {
        public boolean isValid(String s, ConstraintValidatorContext ctx) {return true;}
    }
    @Retention(RetentionPolicy.RUNTIME)
    @Constraint(validatedBy=First.class)
    public @interface Clash {
        String message() default "clash";
        Class<?>[] groups() default {};
        Class<? extends Payload>[] payload() default {};
    }
    public static class First implements ConstraintValidator<Clash,String> {
        public boolean isValid(String s, ConstraintValidatorContext ctx) {return true;}
    }
    public static class Second implements ConstraintValidator<Clash,String> {
        public boolean isValid(String s, ConstraintValidatorContext ctx) {return false;}
    }
    public static class Conflicting { @Clash String value = "x"; }
    public static class Exact implements ConstraintValidator<Size,String> {
        int limit;
        public void initialize(Size size) { limit = size.min(); }
        public boolean isValid(String s, ConstraintValidatorContext ctx) {return s.length()==limit;}
    }
    public static class Row {
        @Size(min=2,message="length {min}") String label = "abc";
        @Code String code = "old";
        @Allowed String text = "ok";
        @Allowed Integer number = 1;
        @Composite String composed = "new";
        public @Code String copy(@Code String value) {throw new AssertionError();}
    }
    static String names(ConstraintDescriptor<?> d) {
        var list = new ArrayList<String>();
        for (var type : d.getConstraintValidatorClasses()) list.add(type.getSimpleName());
        return list.toString();
    }
    static void report(Set<? extends ConstraintViolation<?>> failures) {
        var rows = new ArrayList<String>();
        for (var v : failures) rows.add(v.getPropertyPath()+" "+names(v.getConstraintDescriptor()));
        Collections.sort(rows);
        System.out.println(rows);
    }
    static void check(Validator v) throws Exception {
        var info = v.getConstraintsForClass(Row.class);
        var prop = info.getConstraintsForProperty("composed");
        var d = prop.getConstraintDescriptors().iterator().next();
        System.out.println(names(d.getComposingConstraints().iterator().next()));
        var m = info.getConstraintsForMethod("copy",String.class);
        System.out.println(names(m.getReturnValueDescriptor().getConstraintDescriptors().iterator().next()));
        try { report(v.validate(new Conflicting())); }
        catch (UnexpectedTypeException e) { System.out.println(e.getClass().getSimpleName()); }
        var row = new Row();
        report(v.validate(row));
        for (var failure : v.validateProperty(row,"label")) System.out.println(failure.getMessage());
        var method = Row.class.getMethod("copy",String.class);
        report(v.forExecutables().validateParameters(row,method,new Object[]{"new"}));
        report(v.forExecutables().validateReturnValue(row,method,"old"));
    }
    static void leaves(ConstraintDescriptor<?> descriptor, List<String> result) {
        var children = descriptor.getComposingConstraints();
        if (children.isEmpty()) {
            // The built-in Size validator classes belong to the provider.
            // Compare the application override and its behavior on both runtimes.
            if (descriptor.getAnnotation() instanceof Size
                    && !descriptor.getConstraintValidatorClasses().contains(Exact.class)) {
                result.add("Size[builtin]");
            } else {
                result.add(descriptor.getAnnotation().annotationType().getSimpleName() + names(descriptor));
            }
        }
        for (var child : children) leaves(child, result);
    }
    static String tree(ConstraintDescriptor<?> descriptor) {
        List<String> result = new ArrayList<>();
        leaves(descriptor, result);
        Collections.sort(result);
        return result.toString();
    }
    static class Printer implements MessageInterpolator {
        public String interpolate(String message, Context context) {
            return tree(context.getConstraintDescriptor());
        }
        public String interpolate(String message, Context context, Locale locale) {
            return interpolate(message, context);
        }
    }
    static void combined(ValidatorFactory factory) throws Exception {
        var validator = factory.usingContext().messageInterpolator(new Printer()).getValidator();
        var info = validator.getConstraintsForClass(Sample.class);
        var property = info.getConstraintsForProperty("value").getConstraintDescriptors().iterator().next();
        var result = info.getConstraintsForMethod("answer").getReturnValueDescriptor()
            .getConstraintDescriptors().iterator().next();
        System.out.println(tree(property) + "/" + tree(result));
        Sample sample = new Sample();
        var answer = Sample.class.getMethod("answer");
        for (String value : new String[]{"old","new","no"}) {
            sample.value = value;
            var beanErrors = validator.validate(sample);
            var methodErrors = validator.forExecutables().validateReturnValue(sample, answer, value);
            System.out.println(beanErrors.size() + "/" + methodErrors.size());
            for (var failure : beanErrors)
                System.out.println(tree(failure.getConstraintDescriptor()) + "/" + failure.getMessage());
            for (var failure : methodErrors)
                System.out.println(tree(failure.getConstraintDescriptor()) + "/" + failure.getMessage());
        }
    }
    static void subsets() throws Exception {
        String xml;
        try (var stream = ValidationMappingDefinitionProbe.class.getResourceAsStream("/META-INF/constraints.xml")) {
            xml = new String(stream.readAllBytes(), StandardCharsets.UTF_8);
        }
        String prefix = xml.substring(0, xml.indexOf("<constraint-definition"));
        String close = "</constraint-definition>";
        String[] definitions = new String[4];
        int pos = prefix.length();
        for (int i=0; i<definitions.length; i++) {
            int end = xml.indexOf(close, pos) + close.length();
            definitions[i] = xml.substring(pos, end);
            pos = end;
        }
        for (int mask=0; mask<16; mask++) {
            var config = Validation.byDefaultProvider().configure().ignoreXmlConfiguration();
            for (int i=definitions.length-1; i>=0; i--) {
                if ((mask & (1<<i)) != 0) {
                    String document = prefix + definitions[i] + "</constraint-mappings>";
                    config.addMapping(new ByteArrayInputStream(document.getBytes(StandardCharsets.UTF_8)));
                }
            }
            try (var factory = config.buildValidatorFactory()) {
                System.out.println("mask=" + mask);
                check(factory.usingContext().getValidator());
                combined(factory);
            }
        }
    }
    public static void main(String[] args) throws Exception {
        try (var f=Validation.buildDefaultValidatorFactory();
             var g=Validation.byDefaultProvider().configure().ignoreXmlConfiguration().buildValidatorFactory()) {
            check(f.getValidator());
            check(g.getValidator());
            combined(f);
            combined(g);
            subsets();
            combined(f);
            combined(g);
            check(f.usingContext().getValidator());
        }
    }
}
