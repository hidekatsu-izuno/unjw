import jakarta.validation.*;
import jakarta.validation.constraints.*;
import jakarta.validation.metadata.*;
public class ValidationCovariantProbe {
    public interface Source<T> {
        @NotNull T read();
        @NotNull T getValue();
        @NotNull T map(@NotNull String input);
    }
    public static class Plain implements Source<String> {
        public String read() { throw new AssertionError(); }
        public String getValue() { throw new AssertionError(); }
        public String map(String input) { throw new AssertionError(); }
    }
    public static class ViaPlain extends Plain {}
    public static class Sequence implements Source<CharSequence> {
        public CharSequence read() { throw new AssertionError(); }
        public CharSequence getValue() { throw new AssertionError(); }
        public CharSequence map(String input) { throw new AssertionError(); }
    }
    public static class Narrow extends Sequence {
        public String read() { throw new AssertionError(); }
        public String getValue() { throw new AssertionError(); }
        public String map(String input) { throw new AssertionError(); }
    }
    public static class Extra implements Source<String> {
        @Size(min = 2) public String read() { throw new AssertionError(); }
        @Size(min = 2) public String getValue() { throw new AssertionError(); }
        @Size(min = 2) public String map(String input) { throw new AssertionError(); }
    }
    public interface Unbounded<T> {
        @NotBlank T getText();
    }
    public static class Concrete implements Unbounded<String> {
        public String getText() { return ""; }
    }

    public static class AlsoConstrained implements Unbounded<String> {
        @Size(min = 1) public String getText() { return ""; }
    }

    public static void main(String[] args) throws Exception {
        try (var factory = Validation.buildDefaultValidatorFactory()) {
            var validator = factory.getValidator();
            var checks = validator.forExecutables();
            // The descriptor reports String, but @NotBlank was declared on
            // an unbounded type variable. Do not dispatch it as a String rule.
            for (var concrete : new Unbounded<?>[]{new Concrete(), new AlsoConstrained()}) {
                var type = concrete.getClass();
                var text = validator.getConstraintsForClass(type).getConstraintsForProperty("text");
                System.out.println("text/" + text.getElementClass().getName());
                try { System.out.println("property/" + validator.validate(concrete).size()); }
                catch (UnexpectedTypeException e) { System.out.println("property/type"); }
                for (var owner : new Class<?>[]{type, Unbounded.class}) {
                    try {
                        var method = owner.getMethod("getText");
                        System.out.println("return/" + checks.validateReturnValue(concrete, method, "").size());
                    } catch (UnexpectedTypeException e) {
                        System.out.println("return/type");
                    }
                }
            }
            for (Object bean : new Object[]{new Plain(), new ViaPlain(), new Sequence(), new Narrow(), new Extra()}) {
                var info = validator.getConstraintsForClass(bean.getClass());
                System.out.println(bean.getClass().getSimpleName() + "/"
                        + info.getConstrainedMethods(MethodType.GETTER).size() + "/"
                        + info.getConstrainedMethods(MethodType.NON_GETTER).size());
                System.out.println(info.getConstraintsForProperty("value").getElementClass().getName());
                for (String name : new String[]{"read", "getValue", "map"}) {
                    var types = name.equals("map") ? new Class<?>[]{String.class} : new Class<?>[0];
                    var result = info.getConstraintsForMethod(name, types).getReturnValueDescriptor();
                    System.out.println(name + "/" + result.getElementClass().getName() + "/"
                            + result.getConstraintDescriptors().size());
                    var method = Source.class.getMethod(name, types);
                    System.out.println(checks.validateReturnValue(bean, method, null).size());
                    if (types.length > 0)
                        System.out.println(checks.validateParameters(bean, method, new Object[]{null}).size());
                }
            }
        }
    }
}
