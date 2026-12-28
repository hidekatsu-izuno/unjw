package probe;

import jakarta.enterprise.context.Dependent;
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
    public static class Service extends Middle implements Off, Generic<String>, Refined {
        int calls;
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
                default: return service.replaced("valid");
            }
        } catch (ConstraintViolationException ex) {
            return "violation";
        } catch (ValidationException ex) {
            return ex.getClass().getSimpleName();
        }
    }

    @Override protected void doGet(HttpServletRequest req, HttpServletResponse res) throws IOException {
        int before = service.calls;
        String result = "";
        for (int i = 0; i < 11; i++) result += call(i) + "/";
        res.getWriter().println(result + (service.calls - before));
    }
}
