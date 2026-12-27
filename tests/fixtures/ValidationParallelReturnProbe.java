import jakarta.validation.*;
import jakarta.validation.constraints.*;
import jakarta.validation.metadata.MethodType;

public class ValidationParallelReturnProbe {
    public interface Required {
        @NotNull String read(String key);
    }
    public interface LongEnough {
        @Size(min=3) String read(String key);
    }
    public interface Wide {
        @NotNull Object read(String key);
    }
    public static class Narrow implements Wide, LongEnough {
        public String read(String key) { throw new AssertionError(); }
    }
    public interface Both extends Required, LongEnough {}
    public static class Base implements Required {
        public String read(String key) { throw new AssertionError(); }
        public String read(int key) { throw new AssertionError(); }
    }
    public static class Direct implements Required, LongEnough {
        public String read(String key) { throw new AssertionError(); }
    }
    public static class Inherited extends Base implements LongEnough {}
    public static class Joined implements Both {
        public String read(String key) { throw new AssertionError(); }
    }
    public static class Strict extends Joined {
        @Pattern(regexp="ok.*") public String read(String key) { throw new AssertionError(); }
    }
    public static class Sibling extends Base {}
    public static void main(String[] args) throws Exception {
        try (var factory = Validation.buildDefaultValidatorFactory()) {
            var validator = factory.getValidator();
            var ev = validator.forExecutables();
            for (var bean : new Object[]{new Narrow(), new Direct(), new Inherited(), new Joined(),
                    new Strict(), new Base(), new Sibling()}) {
                var type = bean.getClass();
                var info = validator.getConstraintsForClass(type);
                var md = info.getConstraintsForMethod("read",String.class);
                System.out.println(type.getSimpleName()+"/"+info.getConstrainedMethods(MethodType.NON_GETTER).size()
                    +"/"+md.getReturnValueDescriptor().getConstraintDescriptors().size());
                for (var owner : new Class<?>[]{type, Required.class, LongEnough.class, Wide.class}) {
                    if (!owner.isInstance(bean)) continue;
                    var method = owner.getMethod("read",String.class);
                    for (var value : new String[]{null,"x","abc","okay"})
                        System.out.println(ev.validateReturnValue(bean,method,value).size());
                }
            }
        }
    }
}
