package probe;

import jakarta.enterprise.context.Dependent;
import jakarta.enterprise.inject.build.compatible.spi.BuildCompatibleExtension;
import jakarta.enterprise.inject.build.compatible.spi.Enhancement;
import jakarta.enterprise.inject.build.compatible.spi.MethodConfig;
import jakarta.inject.Inject;
import jakarta.servlet.annotation.WebServlet;
import jakarta.servlet.http.*;
import jakarta.validation.ConstraintViolationException;
import jakarta.validation.ValidationException;
import jakarta.validation.constraints.NotNull;
import jakarta.validation.executable.*;
import java.io.IOException;

@WebServlet("/")
public class ServletValidationHierarchyProbe extends HttpServlet {
    @ValidateOnExecution(type=ExecutableType.NONE)
    public interface Off {
        String ignored();
        String overloaded(String input);
    }
    public interface On {
        @ValidateOnExecution String checked();
        @ValidateOnExecution String invalid(@NotNull String input);
    }
    @ValidateOnExecution(type=ExecutableType.NONE)
    public interface Generic<T> {
        String generic(@NotNull T input);
    }
    @ValidateOnExecution(type=ExecutableType.NONE)
    public interface GenericOff<T> {
        @NotNull T scoped(T value);
    }
    public interface GenericOn<T> {
        @NotNull T required(T value);
    }
    public interface Specialized extends GenericOff<String>, GenericOn<String> {
        @Override default String scoped(String value) { return value; }
        @Override default String required(String value) { return value; }
        @NotNull default String scoped(Integer value) { return null; }
    }
    public interface Original {
        @NotNull default String inheritedReturn() { throw new AssertionError("parent default"); }
        default String replaced(@NotNull String value) { throw new AssertionError("class override"); }
    }
    public interface Refined extends Original {
        @Override default String inheritedReturn() { return null; }
    }
    public static class Middle implements On {
        public String checked() { return null; }
        @ValidateOnExecution(type=ExecutableType.NONE)
        public String invalid(String input) { throw new AssertionError("invalid override invoked"); }
    }
    @Dependent
    @ValidateOnExecution(type=ExecutableType.ALL)
    public static class Service extends Middle implements Off, Generic<String>, Refined, Specialized {
        int calls;
        @ValidateOnExecution(type={})
        public String empty(@NotNull String value) { return "empty"; }
        @ValidateOnExecution(type={ExecutableType.NONE, ExecutableType.NON_GETTER_METHODS})
        public String explicit(@NotNull String value) { throw new AssertionError(); }
        @ValidateOnExecution(type={ExecutableType.IMPLICIT, ExecutableType.NONE})
        public String mixed(@NotNull String value) { throw new AssertionError(); }
        @Override public String replaced(String value) { calls++; return value; }
        @NotNull public String ignored() { calls++; return null; }
        @NotNull public String overloaded(String input) { calls++; return null; }
        @NotNull public String overloaded(int input) { calls++; return null; }
        public String generic(String input) { calls++; return input; }
        @Override public String invalid(String input) { throw new AssertionError("invalid inherited policy"); }
        @Override @NotNull public String checked() { calls++; return null; }
    }
    @Dependent
    @ValidateOnExecution(type=ExecutableType.NONE)
    public static class Disabled implements On {
        @NotNull public String checked() { return null; }
        @ValidateOnExecution public String invalid(String input) { throw new AssertionError("invalid override"); }
    }
    public interface Forward<T> {
        @NotNull String delegated(T value);
    }
    public static class Base extends other.PackageBase {
        public String separate(String value) { return value; }
        @Override public String visible(String value) { return value; }
        public String delegated(String value) { return value; }
    }
    public static class Between extends Base {
        public String delegated(Integer value) { return "overload"; }
    }
    @Dependent
    public static class Deep extends Between implements Forward<String> {}

    @ValidateOnExecution(type=ExecutableType.NONE)
    public static class PolicyBase {
        @NotNull public String inherited(String input) { return input; }
        @NotNull public String inherited() { return null; }
    }
    @Dependent public static class Enhanced extends PolicyBase {}
    @Dependent public static class Sibling extends PolicyBase {}

    public static class Extension implements BuildCompatibleExtension {
        @Enhancement(types = Enhanced.class)
        public void enable(MethodConfig method) {
            if (method.info().name().equals("inherited") && method.parameters().size() == 1)
                method.addAnnotation(ValidateOnExecution.class);
        }
    }

    @Dependent public static class InvalidConstructor {
        @Inject @NotNull @ValidateOnExecution(type={ExecutableType.IMPLICIT, ExecutableType.ALL})
        public InvalidConstructor() { throw new AssertionError(); }
    }
    @Inject jakarta.enterprise.inject.Instance<InvalidConstructor> invalidConstructor;
    @Inject Enhanced enhanced;
    @Inject Sibling sibling;
    @Inject Deep deep;
    @Inject Service service;
    @Inject Disabled disabled;

    private String call(int index) {
        try {
            switch (index) {
                case 0: return service.ignored();
                case 1: return service.overloaded("x");
                case 2: return service.overloaded(1);
                case 3: return service.generic(null);
                case 4: return service.checked();
                case 5: return disabled.checked();
                case 6: return service.invalid(null);
                case 7: return disabled.invalid(null);
                case 8: return ((Original)service).inheritedReturn();
                case 9: return ((Refined)service).replaced(null);
                case 10: return service.replaced("valid");
                case 11: return deep.delegated((String)null);
                case 12: return ((Forward<String>)deep).delegated(null);
                case 13: return deep.delegated((Integer)null);
                case 14: return deep.delegated("valid");
                case 15: return deep.separate(null);
                case 16: return deep.visible(null);
                case 17: return service.scoped((String)null);
                case 18: return ((GenericOff<String>)service).scoped(null);
                case 19: return service.required(null);
                case 20: return ((GenericOn<String>)service).required(null);
                case 21: return service.scoped((Integer)null);
                case 22: return enhanced.inherited(null);
                case 23: return enhanced.inherited();
                case 24: return sibling.inherited(null);
                case 25: return service.empty(null);
                case 26: return service.explicit(null);
                case 27: return service.mixed(null);
                case 28: invalidConstructor.get(); return "created";
                default: return Boolean.toString(PolicyBase.class
                    .getMethod("inherited", String.class).isAnnotationPresent(ValidateOnExecution.class));
            }
        } catch (NoSuchMethodException ex) {
            throw new AssertionError(ex);
        } catch (ConstraintViolationException ex) {
            return "violation";
        } catch (ValidationException ex) {
            return ex.getClass().getSimpleName();
        }
    }

    @Override protected void doGet(HttpServletRequest req, HttpServletResponse res) throws IOException {
        int before = service.calls;
        String result = "";
        for (int i = 0; i < 30; i++) result += call(i) + "/";
        res.getWriter().println(result + (service.calls - before));
    }
}
