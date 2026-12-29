package example;
import jakarta.validation.*;
import jakarta.validation.constraints.Size;
import jakarta.validation.constraintvalidation.*;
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
    @Retention(RetentionPolicy.RUNTIME)
    @Constraint(validatedBy=Pass.class)
    public @interface Extra {
        String message() default "extra";
        Class<?>[] groups() default {};
        Class<? extends Payload>[] payload() default {};
    }
    public static class Pass implements ConstraintValidator<Extra,String> {
        public boolean isValid(String s, ConstraintValidatorContext ctx) { return true; }
    }
    public static class Fail implements ConstraintValidator<Extra,String> {
        public boolean isValid(String s, ConstraintValidatorContext ctx) { return false; }
    }
    @Extra @ReportAsSingleViolation @Retention(RetentionPolicy.RUNTIME)
    @Constraint(validatedBy={})
    public @interface OnlyExtra {
        String message() default "only";
        Class<?>[] groups() default {};
        Class<? extends Payload>[] payload() default {};
    }
    public static class Additional {
        String text = "test";
    }
    public static class Methods {
        @OnlyExtra String grouped = "test";
        public @Extra String echo(@Extra String input) { return input; }
    }
    static void checkAlternatives(Validator v) throws Exception {
        Methods target = new Methods();
        var descriptor = v.getConstraintsForClass(Methods.class).getConstraintsForMethod("echo", String.class);
        System.out.println(names(descriptor.getParameterDescriptors().get(0).getConstraintDescriptors().iterator().next())
            + "/" + names(descriptor.getReturnValueDescriptor().getConstraintDescriptors().iterator().next()));
        var method = Methods.class.getMethod("echo", String.class);
        var exec = v.forExecutables();
        System.out.println(exec.validateParameters(target, method, new Object[]{"test"}).size()
            + "/" + exec.validateReturnValue(target, method, "test").size());
        for (var violation : v.validate(target)) {
            System.out.println(violation.getMessage() + "/" + tree(violation.getConstraintDescriptor()));
        }
    }
    @Composite @Allowed @Size(min=2) @Extra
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
    @Target(ElementType.METHOD)
    @Retention(RetentionPolicy.RUNTIME)
    @Constraint(validatedBy=CheckOutput.class)
    public @interface Inspect {
        String message() default "inspect";
        Class<?>[] groups() default {};
        Class<? extends Payload>[] payload() default {};
    }
    public static class CheckOutput implements ConstraintValidator<Inspect,Object[]> {
        public boolean isValid(Object[] values, ConstraintValidatorContext ctx) {
            return values.length == 2;
        }
    }
    @SupportedValidationTarget(ValidationTarget.PARAMETERS)
    public static class CheckInputs implements ConstraintValidator<Inspect,Object[]> {
        public boolean isValid(Object[] values, ConstraintValidatorContext ctx) {
            return values.length == 2;
        }
    }
    public static class Endpoint {
        @Inspect public Object[] handle(String value) { throw new AssertionError(); }
    }
    public static class BaseEndpoint {
        public Object[] handle(String value) { throw new AssertionError(); }
    }
    public static class OverrideEndpoint extends BaseEndpoint {
        @Override @Inspect public Object[] handle(String value) { throw new AssertionError(); }
    }
    public static class NoInputs {
        String label;
        @Inspect public Object[] handle() { throw new AssertionError(); }
    }
    static void targetSelection(boolean spec) throws Exception {
        String xml = """
            <constraint-mappings xmlns="https://jakarta.ee/xml/ns/validation/mapping" version="3.1">
              <default-package>example</default-package>
              <constraint-definition annotation="ValidationMappingDefinitionProbe$Inspect">
                <validated-by include-existing-validators="false">
                  <value>ValidationMappingDefinitionProbe$CheckInputs</value>
                </validated-by>
              </constraint-definition>
            </constraint-mappings>
            """;
        String selected = """
            <constraint-mappings xmlns="https://jakarta.ee/xml/ns/validation/mapping" version="3.1">
              <default-package>example</default-package>
              <bean class="ValidationMappingDefinitionProbe$NoInputs" ignore-annotations="false">
                <field name="label"><constraint annotation="jakarta.validation.constraints.NotNull"/></field>
                <method name="handle" ignore-annotations="true">
                  <return-value><constraint annotation="jakarta.validation.constraints.NotNull"/></return-value>
                </method>
              </bean>
            </constraint-mappings>
            """;
        String omitted = selected.substring(0, selected.indexOf("<method")) + selected.substring(selected.indexOf("</bean>"));
        // Jakarta Validation 3.1, method-level ignore-annotations applies
        // to both targets. HV 9.1.6 still rejects the suppressed @Inspect.
        for (String member : spec ? new String[]{selected, omitted, selected} : new String[]{omitted}) {
            try (var factory = Validation.byDefaultProvider().configure()
                    .addMapping(new ByteArrayInputStream(xml.getBytes(StandardCharsets.UTF_8)))
                    .addMapping(new ByteArrayInputStream(member.getBytes(StandardCharsets.UTF_8)))
                    .buildValidatorFactory()) {
                var v = factory.getValidator();
                try {
                    var d = v.getConstraintsForClass(NoInputs.class).getConstraintsForMethod("handle");
                    var descriptors = d.getReturnValueDescriptor().getConstraintDescriptors();
                    if (member == omitted || d.hasConstrainedParameters() || descriptors.size() != 1
                            || descriptors.iterator().next().getAnnotation().annotationType()
                                != jakarta.validation.constraints.NotNull.class
                            || v.forExecutables().validateReturnValue(
                                new NoInputs(), NoInputs.class.getMethod("handle"), null).size() != 1)
                        throw new AssertionError("unexpected method constraints");
                } catch (ConstraintDeclarationException expected) {
                    if (member != omitted) throw expected;
                    System.out.println("selected=invalid");
                }
            }
        }
        if (spec) return;
        try (var normal = Validation.buildDefaultValidatorFactory();
             var switched = Validation.byDefaultProvider().configure()
                 .addMapping(new ByteArrayInputStream(xml.getBytes(StandardCharsets.UTF_8))).buildValidatorFactory()) {
            var endpoint = new Endpoint();
            var method = Endpoint.class.getMethod("handle", String.class);
            for (var factory : new ValidatorFactory[]{normal, switched, normal}) {
                var v = factory.getValidator();
                var d = v.getConstraintsForClass(Endpoint.class).getConstraintsForMethod("handle", String.class);
                System.out.println("targets=" + d.hasConstrainedParameters() + "/" + d.hasConstrainedReturnValue()
                    + "/" + d.getCrossParameterDescriptor().getConstraintDescriptors().size()
                    + "/" + d.getReturnValueDescriptor().getConstraintDescriptors().size());
                report(v.forExecutables().validateParameters(endpoint, method, new Object[]{"x"}));
                report(v.forExecutables().validateReturnValue(endpoint, method, new Object[]{"x"}));
                try {
                    System.out.println("override=" + v.getConstraintsForClass(OverrideEndpoint.class)
                        .getConstraintsForMethod("handle", String.class).hasConstrainedReturnValue());
                } catch (ConstraintDeclarationException expected) {
                    System.out.println("invalid override");
                }
                try {
                    System.out.println("no args=" + v.getConstraintsForClass(NoInputs.class)
                        .getConstraintsForMethod("handle").hasConstrainedReturnValue());
                } catch (ConstraintDeclarationException expected) {
                    System.out.println("invalid target");
                }
            }
        }
    }
    static String replacement(Class<?> constraint, Class<?> validator) {
        return """
            <constraint-mappings xmlns="https://jakarta.ee/xml/ns/validation/mapping" version="3.1">
              <constraint-definition annotation="%s">
                <validated-by include-existing-validators="false">
                  <value>%s</value>
                </validated-by>
              </constraint-definition>
            </constraint-mappings>
            """.formatted(constraint.getName(), validator.getName());
    }
    static void additional() throws Exception {
        String xml = """
            <constraint-mappings xmlns="https://jakarta.ee/xml/ns/validation/mapping" version="3.1">
              <default-package>example</default-package>
              <bean class="ValidationMappingDefinitionProbe$Additional">
                <field name="text"><constraint annotation="ValidationMappingDefinitionProbe$Extra"/></field>
              </bean>
              <constraint-definition annotation="example.ValidationMappingDefinitionProbe$Extra">
                <validated-by include-existing-validators="false">
                  <value>ValidationMappingDefinitionProbe$Fail</value>
                </validated-by>
              </constraint-definition>
            </constraint-mappings>
            """;
        String alternative = replacement(Extra.class, Pass.class);
        byte[] bytes = xml.getBytes(StandardCharsets.UTF_8);
        byte[] passing = alternative.getBytes(StandardCharsets.UTF_8);
        String bean = xml.substring(0, xml.indexOf("<constraint-definition")) + "</constraint-mappings>";
        try (var failed = Validation.byDefaultProvider().configure()
                 .addMapping(new ByteArrayInputStream(bytes)).buildValidatorFactory();
             var passed = Validation.byDefaultProvider().configure()
                 .addMapping(new ByteArrayInputStream(passing))
                 .addMapping(new ByteArrayInputStream(bean.getBytes(StandardCharsets.UTF_8))).buildValidatorFactory()) {
            for (var f : new ValidatorFactory[]{failed, passed, failed}) {
                var v = f.getValidator();
                var d = v.getConstraintsForClass(Additional.class).getConstraintsForProperty("text")
                    .getConstraintDescriptors().iterator().next();
                System.out.println("alternative=" + names(d) + "/" + v.validate(new Additional()).size());
                checkAlternatives(v);
                combined(f);
            }
        }
        try (var f = Validation.byDefaultProvider().configure()
                .addMapping(new ByteArrayInputStream(bytes))
                .addMapping(new ByteArrayInputStream(passing)).buildValidatorFactory()) {
            throw new AssertionError("conflicting validator lists accepted");
        } catch (ValidationException expected) {
            System.out.println("alternatives rejected together");
        }
        for (boolean ignore : new boolean[]{false, true}) {
            var config = Validation.byDefaultProvider().configure();
            if (ignore) config.ignoreXmlConfiguration();
            config.addMapping(new ByteArrayInputStream(bytes));
            try (var factory = config.buildValidatorFactory()) {
                report(factory.getValidator().validate(new Additional()));
                combined(factory);
            }
        }
        // Supply only the definition, with no bean mapping.
        String definition = xml.substring(0, xml.indexOf("<bean")) + xml.substring(xml.indexOf("<constraint-definition"));
        var config = Validation.byDefaultProvider().configure();
        config.addMapping(new ByteArrayInputStream(definition.getBytes(StandardCharsets.UTF_8)));
        try (var factory = config.buildValidatorFactory()) {
            report(factory.getValidator().validate(new Additional()));
            combined(factory);
        }
        config.addMapping(new ByteArrayInputStream(bytes));
        try (var factory = config.buildValidatorFactory()) {
            throw new AssertionError("duplicate validator definition accepted");
        } catch (ValidationException expected) {
            System.out.println("duplicate rejected");
        }
    }
    public static void main(String[] args) throws Exception {
        if (args.length == 1 && args[0].equals("spec")) {
            targetSelection(true);
            return;
        }
        try (var f=Validation.buildDefaultValidatorFactory();
             var g=Validation.byDefaultProvider().configure().ignoreXmlConfiguration().buildValidatorFactory()) {
            check(f.getValidator());
            check(g.getValidator());
            combined(f);
            combined(g);
            subsets();
            additional();
            targetSelection(false);
            checkAlternatives(f.getValidator());
            checkAlternatives(g.getValidator());
            report(f.getValidator().validate(new Additional()));
            report(g.getValidator().validate(new Additional()));
            combined(f);
            combined(g);
            check(f.usingContext().getValidator());
        }
    }
}
