import jakarta.validation.*;
import jakarta.validation.constraints.*;

public class ValidationOverrideErrorProbe {
    interface Base {
        void change(String value);
    }
    interface Required {
        void change(@NotNull String value);
    }
    static class Added implements Base {
        public void change(@NotNull String value) {}
    }
    static class Changed implements Required {
        public void change(@Size(min=1) String value) {}
    }
    static class Same implements Required {
        public void change(@NotNull String value) {}
    }
    interface DefaultLimit {
        void change(@Size(min=2) String value);
    }
    static class ExplicitDefault implements DefaultLimit {
        public void change(@Size(min=2, max=Integer.MAX_VALUE, groups={}, payload={}) String value) {}
    }
    static class Parallel implements Base, Required {
        public void change(String value) {}
    }
    interface Generic<T> {
        void change(T value);
    }
    static class AddedGeneric implements Generic<String> {
        public void change(@NotNull String value) {}
    }
    interface RequiredGeneric<T> {
        void change(@NotNull T value);
    }
    static class SameGeneric implements RequiredGeneric<String> {
        public void change(@NotNull String value) {}
    }
    static class ChangedGeneric implements RequiredGeneric<String> {
        public void change(@Size(min=2) String value) {}
    }
    static class Parent {
        @Valid public Object change(String value) { return null; }
    }
    static class Cascading extends Parent {
        @Valid public Object change(String value) { return null; }
    }
    public static void main(String[] args) throws Exception {
        try (ValidatorFactory factory = Validation.buildDefaultValidatorFactory()) {
            Validator v = factory.getValidator();
            for (Object bean : new Object[]{new Added(), new Changed(), new Same(), new ExplicitDefault(), new Parallel(), new Cascading(),
                    new AddedGeneric(), new SameGeneric(), new ChangedGeneric()}) {
                Class<?> type = bean.getClass();
                System.out.println(type.getSimpleName());
                try {
                    System.out.println(v.validate(bean).size());
                } catch (ConstraintDeclarationException e) { System.out.println("invalid bean"); }
                try {
                    System.out.println(v.getConstraintsForClass(type).isBeanConstrained());
                } catch (ConstraintDeclarationException e) { System.out.println("invalid metadata"); }
                try {
                    System.out.println(v.forExecutables().validateParameters(bean,
                        type.getMethod("change", String.class), new Object[]{"x"}).size());
                } catch (ConstraintDeclarationException e) { System.out.println("invalid method"); }
            }
        }
    }
}
