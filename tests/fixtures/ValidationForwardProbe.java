import jakarta.validation.*;
import jakarta.validation.constraints.*;
import jakarta.validation.metadata.*;
import java.lang.reflect.Method;

public class ValidationForwardProbe {
    public interface Api<T> {
        @NotNull T read(T input);
    }
    public static class Parent {
        @Size(min=3) public String read(String text) { throw new AssertionError(); }
        public String read(Integer other) { throw new AssertionError(); }
    }
    public static class Child extends Parent implements Api<String> {}
    public static class Sibling extends Parent {}
    public static class Deep extends Sibling implements Api<String> {}
    public static void main(String[] args) throws Exception {
        // Run in fresh VMs with 0, 1, 2, 3 and 17 to expose order-dependent metadata.
        boolean spec = args.length != 0 && args[0].equals("spec");
        int count = args.length == 0 || spec ? 0 : Integer.parseInt(args[0]);
        for (int i = 0; i < count; i++) System.identityHashCode(new Object());
        try (ValidatorFactory factory = Validation.buildDefaultValidatorFactory()) {
            Validator validator = factory.getValidator();
            var ev = validator.forExecutables();
            for (Parent bean : new Parent[]{new Child(), new Deep(), new Parent(), new Sibling()}) {
                Class<?> type = bean.getClass();
                boolean generic = bean instanceof Api<?>;
                BeanDescriptor info = validator.getConstraintsForClass(type);
                System.out.println(type.getSimpleName()+" "+info.getConstrainedMethods(MethodType.NON_GETTER).size());
                Class<?> representative = null;
                for (Class<?> arg : new Class<?>[]{Object.class, String.class, Integer.class}) {
                    var md = info.getConstraintsForMethod("read", arg);
                    if (md == null) continue;
                    var p = md.getParameterDescriptors().get(0);
                    // Hibernate can select the parameter and result declarations
                    // independently. Check unjw consistency separately.
                    Class<?> element = p.getElementClass();
                    Class<?> result = md.getReturnValueDescriptor().getElementClass();
                    if (count != 0) System.out.println(element.getName()+" "+result.getName());
                    if (element != String.class && !(generic && element == Object.class)
                            || result != String.class && !(generic && result == Object.class)
                            || spec && (element != result || representative != null && representative != element)) {
                        throw new AssertionError("inconsistent descriptor for " + type+" "+element+" "+result);
                    }
                    representative = element;
                    System.out.println(arg.getSimpleName()+" "+md.getReturnValueDescriptor().getConstraintDescriptors().size());
                    Method method = type.getMethod("read",arg);
                    System.out.println(ev.validateReturnValue(bean,method,null).size()
                            +" "+ev.validateReturnValue(bean,method,"x").size());
                }
            }
        }
    }
}
