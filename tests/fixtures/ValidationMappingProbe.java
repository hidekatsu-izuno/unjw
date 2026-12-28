package example;
import jakarta.validation.*;
import jakarta.validation.constraints.*;
import java.util.*;

public class ValidationMappingProbe {
    public interface Later {}
    public static class Plain {
        String code="X";
        long amount=4;
        int reads;
        public String getName(){reads++; return "";}
    }
    public static class Child {
        @NotNull String missing;
    }
    public static class Mixed {
        @NotNull String omitted;
        @NotNull String retained;
        @Size(min=10) String value="x";
        Child child=new Child();
    }
    static void report(Set<? extends ConstraintViolation<?>> failures) {
        var rows=new ArrayList<String>();
        for(var failure:failures){
            var d=failure.getConstraintDescriptor();
            rows.add(failure.getPropertyPath()+" "+d.getAnnotation().annotationType().getSimpleName()
                +" "+failure.getMessage()+" "+d.getAttributes().get("min"));
        }
        Collections.sort(rows);
        System.out.println(rows);
    }
    static void check(Validator v) throws Exception {
        var descriptor = v.getConstraintsForClass(Plain.class).getConstraintsForMethod("getName");
        System.out.println(descriptor != null && descriptor.hasConstrainedReturnValue());
        System.out.println(v.getConstraintsForClass(Plain.class).getConstrainedProperties().size());
        System.out.println(v.getConstraintsForClass(Mixed.class).getConstrainedProperties().size());
        report(v.validate(new Plain()));
        report(v.validate(new Plain(),Later.class));
        report(v.validate(new Mixed()));
        report(v.validateProperty(new Mixed(),"value"));
        report(v.validateValue(Mixed.class,"value","xx"));
    }
    // Jakarta Validation 3.1 section 6.1.2 takes the supplied return value.
    static void checkReturn(Validator validator, boolean xml) throws Exception {
        Plain owner = new Plain();
        var method = Plain.class.getMethod("getName");
        var executable = validator.forExecutables();
        for (String value : new String[]{"valid", "", null}) {
            var failures = executable.validateReturnValue(owner, method, value);
            boolean invalid = xml && (value == null || value.isEmpty());
            if (failures.size() != (invalid ? 1 : 0)) throw new AssertionError("violation count");
            for (var failure : failures) {
                if (failure.getRootBean() != owner || failure.getLeafBean() != owner
                        || failure.getInvalidValue() != value || failure.getExecutableReturnValue() != value
                        || !"getName.<return value>".equals(failure.getPropertyPath().toString()))
                    throw new AssertionError("incorrect return violation");
            }
        }
        if (owner.reads != 0) throw new AssertionError("getter executed");
    }
    static void programmatic(boolean spec) throws Exception {
        byte[] data;
        try (var resource = ValidationMappingProbe.class.getResourceAsStream("/META-INF/constraints.xml")) {
            data = new String(resource.readAllBytes(), java.nio.charset.StandardCharsets.UTF_8)
                .replace("<constraint-mappings ", "<!-- supplied -->\n<constraint-mappings ")
                .getBytes(java.nio.charset.StandardCharsets.UTF_8);
        }
        var input = new java.io.ByteArrayInputStream(data);
        var config = Validation.byDefaultProvider().configure().ignoreXmlConfiguration().addMapping(input);
        try (var factory = config.buildValidatorFactory()) {
            if (spec) {
                checkReturn(factory.usingContext().getValidator(), true);
                if (input.available() != data.length) throw new AssertionError("stream not reset");
            } else check(factory.getValidator());
        }
        for (byte[] bad : new byte[][] {data, new byte[]{60}}) {
            try (var factory = Validation.byDefaultProvider().configure()
                    .addMapping(new java.io.ByteArrayInputStream(bad)).buildValidatorFactory()) {
                throw new AssertionError("duplicate or malformed mapping accepted");
            } catch (ValidationException expected) { System.out.println("rejected"); }
        }
    }
    public static void main(String[] args) throws Exception {
        Locale.setDefault(Locale.US);
        programmatic(args.length != 0);
        var c=Validation.byDefaultProvider().configure();
        System.out.println(c.getBootstrapConfiguration().getConstraintMappingResourcePaths());
        try(var f=c.buildValidatorFactory();var g=Validation.byDefaultProvider().configure().ignoreXmlConfiguration().buildValidatorFactory()){
            if (args.length != 0) {
                checkReturn(f.getValidator(), true);
                checkReturn(g.getValidator(), false);
                checkReturn(f.usingContext().getValidator(), true);
                return;
            }
            check(f.getValidator());
            check(g.getValidator());
            check(f.usingContext().getValidator());
        }
    }
}
