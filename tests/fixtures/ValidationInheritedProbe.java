import jakarta.validation.*;
import jakarta.validation.constraints.*;
import jakarta.validation.metadata.*;
import java.io.Serializable;
import java.lang.reflect.Method;
import java.util.List;

public class ValidationInheritedProbe {
    public static class Root<T> {
        @NotNull public T echo(@NotNull T value) { throw new AssertionError(); }
    }
    public static class Mid<K,V> extends Root<V> {}
    public static class Text extends Mid<Integer,String> {}
    public static class Count extends Root<Integer> {}
    public static class Bounded<T extends CharSequence> {
        @NotBlank public T echo(@NotBlank T value) { throw new AssertionError(); }
    }
    public static class Name extends Bounded<String> {}
    public static class Intersection<T extends Serializable & CharSequence> {
        @Size(min=2) T name;
        List<@Size(min=2) T> items;
        @Size(min=2) public T getLabel() { return name; }
        @Size(min=2) public T copy(@Size(min=2) T arg) { throw new AssertionError(); }
    }
    public static class Words extends Intersection<String> {}

    static void intersection(Validator v) throws Exception {
        var bean = new Words();
        bean.name = "x";
        bean.items = List.of(bean.name);
        var method = Words.class.getMethod("copy", Serializable.class);
        var ev = v.forExecutables();
        // Direct constraints see the erasure. The container element retains both bounds.
        for (String site : List.of("name", "label", "argument", "result", "items")) {
            try {
                int count = switch (site) {
                    case "argument" -> ev.validateParameters(bean, method, new Object[]{bean.name}).size();
                    case "result" -> ev.validateReturnValue(bean, method, bean.name).size();
                    default -> v.validateProperty(bean, site).size();
                };
                System.out.println(site + "=" + count);
            } catch (UnexpectedTypeException e) {
                System.out.println(site + "=unexpected");
            }
        }
    }

    static void show(Validator validator, Object bean) throws Exception {
        BeanDescriptor info = validator.getConstraintsForClass(bean.getClass());
        var methods = info.getConstrainedMethods(MethodType.NON_GETTER);
        System.out.println(bean.getClass().getSimpleName()+" "+methods.size());
        for (Class<?> key : new Class<?>[]{Object.class,CharSequence.class,String.class,Integer.class}) {
            var method = info.getConstraintsForMethod("echo",key);
            if(method == null) continue;
            System.out.println(key.getSimpleName()+" "+method.getParameterDescriptors().get(0).getElementClass().getSimpleName()
                +" "+method.getReturnValueDescriptor().getElementClass().getSimpleName());
        }
        Method m = bean instanceof Bounded<?> ? Bounded.class.getMethod("echo",CharSequence.class) : Root.class.getMethod("echo",Object.class);
        var ev = validator.forExecutables();
        for (Object arg : new Object[]{null, "hello", Integer.valueOf(1)}) {
            try {
                var failures = ev.validateParameters(bean,m,new Object[]{arg});
                System.out.println(failures.size());
                for (var f : failures)
                    for (var node : f.getPropertyPath())
                        if(node.getKind()==ElementKind.METHOD)
                            System.out.println(node.as(Path.MethodNode.class).getParameterTypes().get(0).getSimpleName());
            } catch (IllegalArgumentException e) { System.out.println("invalid"); }
        }
    }
    public static void main(String[] args) throws Exception {
        try (ValidatorFactory factory = Validation.buildDefaultValidatorFactory()) {
            Validator v = factory.getValidator();
            show(v,new Root<String>());
            show(v,new Text());
            show(v,new Count());
            show(v,new Name());
            intersection(v);
        }
    }
}
