package example;

import jakarta.validation.*;
import java.io.ByteArrayInputStream;
import java.nio.charset.StandardCharsets;
import java.util.*;

public class ValidationMappingCombinedProbe {
    public static class Input {
        String text = "";
        List<String> list = List.of("");
        public Input(String input) {}
        public String getTitle() { return ""; }
        public String copy(String input) { throw new AssertionError(); }
    }

    public static class Parent {
        public void change(String name) {}
    }
    public static class Child extends Parent {
        @Override public void change(String name) {}
    }
    public static class Limits {
        public void accept(String name) {}
    }
    public static class Narrow extends Limits {
        @Override public void accept(String name) {}
    }
    public static class Base {
        public Input result() { throw new AssertionError(); }
    }
    public static class Derived extends Base {
        @Override public Input result() { throw new AssertionError(); }
    }

    static void hierarchy(Validator validator) throws Exception {
        for (Object bean : new Object[]{new Child(), new Derived()}) {
            try {
                System.out.print(validator.getConstraintsForClass(bean.getClass())
                    .getConstrainedMethods(jakarta.validation.metadata.MethodType.NON_GETTER).size());
            } catch (ConstraintDeclarationException e) {
                System.out.print("invalid");
            }
            try {
                System.out.print("/" + validator.validate(bean).size());
            } catch (ConstraintDeclarationException e) {
                System.out.print("/invalid");
            }
            try {
                var exec = validator.forExecutables();
                int count = bean instanceof Child
                    ? exec.validateParameters(bean, Parent.class.getMethod("change", String.class),
                        new Object[]{null}).size()
                    : exec.validateReturnValue(bean, Base.class.getMethod("result"), null).size();
                System.out.println("/" + count);
            } catch (ConstraintDeclarationException e) {
                System.out.println("/invalid");
            }
        }
    }

    static String read(String path) throws Exception {
        try (var in = Input.class.getResourceAsStream(path)) {
            return new String(in.readAllBytes(), StandardCharsets.UTF_8);
        }
    }

    static ValidatorFactory factory(String xml) {
        return Validation.byDefaultProvider().configure().ignoreXmlConfiguration()
            .addMapping(new ByteArrayInputStream(xml.getBytes(StandardCharsets.UTF_8))).buildValidatorFactory();
    }

    static String combine(String first, String second) {
        int start = second.indexOf("<constraint ");
        int end = second.indexOf("</constraint>", start) + "</constraint>".length();
        return first.replace("</constraint>", "</constraint>" + second.substring(start, end));
    }

    static void report(Set<? extends ConstraintViolation<?>> violations) {
        var messages = new ArrayList<String>();
        for (var v : violations) messages.add(v.getPropertyPath() + "/" + v.getMessage());
        Collections.sort(messages);
        System.out.println(messages);
    }

    static void check(ValidatorFactory factory) throws Exception {
        var v = factory.getValidator();
        var type = Input.class;
        var bean = v.getConstraintsForClass(type);
        var names = new ArrayList<String>();
        for (var d : bean.getConstraintsForProperty("text").getConstraintDescriptors()) {
            names.add(d.getAnnotation().annotationType().getSimpleName());
        }
        Collections.sort(names);
        System.out.println(names);
        var input = new Input("");
        report(v.validate(input));
        var exec = v.forExecutables();
        report(exec.validateConstructorParameters(type.getConstructor(String.class), new Object[]{""}));
        var method = type.getMethod("copy", String.class);
        report(exec.validateParameters(input, method, new Object[]{""}));
        report(exec.validateReturnValue(input, method, ""));
    }

    public static void main(String[] args) throws Exception {
        for (int mask : new int[]{0, 1, 2, 3, 2, 0}) {
            System.out.println("hierarchy " + mask);
            var config = Validation.byDefaultProvider().configure().ignoreXmlConfiguration();
            try (var parent = Input.class.getResourceAsStream("/META-INF/parent.xml");
                 var child = Input.class.getResourceAsStream("/META-INF/child.xml")) {
                if ((mask & 1) != 0) config.addMapping(parent);
                if ((mask & 2) != 0) config.addMapping(child);
                try (var active = config.buildValidatorFactory()) {
                    hierarchy(active.getValidator());
                }
            }
        }
        String limits = read("/META-INF/limits.xml");
        int split = limits.indexOf("<bean class=\"example.ValidationMappingCombinedProbe$Narrow");
        String parentLimits = limits.substring(0, split);
        String childLimits = limits.substring(split);
        String equal = childLimits.replace(">3</element>", ">2</element>");
        String flags = "<value>DOTALL</value><value>COMMENTS</value>";
        String reversedFlags = "<value>COMMENTS</value><value>DOTALL</value>";
        String notBlank = "<constraint annotation=\"jakarta.validation.constraints.NotBlank\"/>";
        for (String child : new String[]{childLimits, equal,
                equal.replace(flags, reversedFlags), equal.replace("abc", "ABC"),
                equal.replace(flags, flags + "<value>DOTALL</value>"),
                equal.replace(">true<", ">false<"), equal.replace("9.00", "9.0"),
                equal.replace("4294967297", "1"), equal.replace(notBlank, ""), equal}) {
            try (var active = factory(parentLimits + child)) {
                Validator v = active.getValidator();
                try {
                    var type = Narrow.class;
                    System.out.print(v.getConstraintsForClass(type)
                        .getConstraintsForMethod("accept", String.class).hasConstrainedParameters());
                    System.out.println("/" + v.forExecutables().validateParameters(
                        new Narrow(), type.getMethod("accept", String.class), new Object[]{"abc"}).isEmpty());
                } catch (ConstraintDeclarationException e) {
                    System.out.println("invalid limit");
                }
            }
        }
        // Hibernate Validator 9.1.6 treats an empty XML regexp as absent.
        // Check that unjw preserves the actual empty value, not the default.
        if (args.length == 1 && args[0].equals("spec")) {
            try (var active = factory((parentLimits + equal).replace("abc", ""))) {
                var param = active.getValidator().getConstraintsForClass(Narrow.class)
                    .getConstraintsForMethod("accept", String.class).getParameterDescriptors().get(0);
                boolean found = false;
                for (var constraint : param.getConstraintDescriptors()) {
                    if (constraint.getAnnotation() instanceof jakarta.validation.constraints.Pattern pattern) {
                        if (!pattern.regexp().isEmpty()) throw new AssertionError(pattern.regexp());
                        found = true;
                    }
                }
                if (!found) throw new AssertionError("empty regexp omitted");
            }
            return;
        }
        for (String pattern : new String[]{"(?:)", "日本語", "α".repeat(64)}) {
            String same = (parentLimits + equal).replace("abc", pattern).replace(">true<", ">false<");
            try (var active = factory(same)) {
                System.out.println(active.getValidator().getConstraintsForClass(Narrow.class)
                    .getConstraintsForMethod("accept", String.class).hasConstrainedParameters());
            }
        }
        String a = read("/META-INF/blank.xml");
        String b = read("/META-INF/length.xml").replace(">2</element>", ">7</element>");
        try (var base = Validation.buildDefaultValidatorFactory();
             var both = factory(combine(a,b));
             var reversed = factory(combine(b,a));
             var size = factory(b)) {
            check(base);
            check(both);
            check(size);
            check(reversed);
            check(base);
        }
    }
}
