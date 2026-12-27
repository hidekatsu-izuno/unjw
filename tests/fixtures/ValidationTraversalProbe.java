import jakarta.validation.*;
import jakarta.validation.constraints.NotNull;
import java.lang.annotation.ElementType;
import java.util.TreeSet;

public class ValidationTraversalProbe {
    static final class Child {
        @NotNull String text;
    }
    static final class Form {
        @Valid Child child = new Child();
        int reads;
        @NotNull public String getSecret() { reads++; return null; }
    }
    public static final class Policy implements TraversableResolver {
        final TreeSet<String> events = new TreeSet<>();
        boolean readable, cascade, fail;
        @Override public boolean isReachable(Object owner, Path.Node node, Class<?> root,
                                             Path path, ElementType kind) {
            if (fail) throw new IllegalArgumentException("test");
            events.add("read/" + (owner instanceof Form) + "/" + (root == Form.class)
                    + "/" + path + "/" + node.getName() + "/" + kind);
            return readable || !"secret".equals(node.getName());
        }
        @Override public boolean isCascadable(Object owner, Path.Node node, Class<?> root,
                                              Path path, ElementType kind) {
            events.add("cascade/" + path + "/" + node.getName() + "/" + kind);
            return cascade;
        }
    }
    static void checkProperty(Validator validator, Policy policy) {
        Form form = new Form();
        policy.readable = policy.cascade = true;
        var failures = validator.validateProperty(form, "secret");
        if (failures.size() != 1 || form.reads != 1
                || !policy.events.equals(java.util.Set.of("read/true/true//secret/METHOD")))
            throw new AssertionError(policy.events.toString());
        policy.events.clear();
        if (!validator.validateProperty(form, "child").isEmpty() || form.reads != 1)
            throw new AssertionError("validateProperty cascaded");
        if (!validator.validateValue(Form.class, "child", new Child()).isEmpty())
            throw new AssertionError("validateValue cascaded");
        for (String event : policy.events)
            if (event.startsWith("cascade/")) throw new AssertionError(event);
    }
    static void check(Validator validator, Policy policy) {
        Form form = new Form();
        TreeSet<String> paths = new TreeSet<>();
        for (var violation : validator.validate(form)) paths.add(violation.getPropertyPath().toString());
        System.out.println(paths + "/" + form.reads);
        System.out.println(policy.events);
        policy.events.clear();
    }
    public static void main(String[] args) {
        var config = Validation.byDefaultProvider().configure();
        Policy policy = new Policy();
        System.out.println(config.getDefaultTraversableResolver() != null);
        try (ValidatorFactory factory = config.traversableResolver(policy).buildValidatorFactory()) {
            System.out.println(factory.getTraversableResolver() == policy);
            if (args.length != 0) {
                checkProperty(factory.getValidator(), policy);
                return;
            }
            check(factory.getValidator(), policy);
            Policy override = new Policy();
            override.readable = override.cascade = true;
            var context = factory.usingContext();
            System.out.println(context.traversableResolver(override) == context);
            check(context.getValidator(), override);
            check(context.traversableResolver(null).getValidator(), policy);
            policy.fail = true;
            try {
                factory.getValidator().validate(new Form());
            } catch (ValidationException expected) {
                System.out.println(expected.getCause().getClass().getSimpleName());
            }
        }
    }
}
