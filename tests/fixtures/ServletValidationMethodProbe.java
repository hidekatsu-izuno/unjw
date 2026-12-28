package probe;

import jakarta.enterprise.context.Dependent;
import jakarta.inject.Inject;
import jakarta.annotation.Priority;
import jakarta.interceptor.*;
import java.lang.annotation.*;
import jakarta.servlet.annotation.WebServlet;
import jakarta.servlet.http.*;
import jakarta.validation.ConstraintViolationException;
import jakarta.validation.constraints.*;
import jakarta.validation.executable.*;
import java.io.IOException;

@Dependent
@WebServlet("/methods")
public class ServletValidationMethodProbe extends HttpServlet {
    @InterceptorBinding @Retention(RetentionPolicy.RUNTIME)
    @Target({ElementType.TYPE,ElementType.METHOD})
    public @interface Traced {}

    static String trace = "";
    @Traced @Interceptor @Priority(4700)
    public static class Outer {
        @AroundInvoke public Object run(InvocationContext ctx) throws Exception {
            trace+="A";
            try {return ctx.proceed();} finally {trace+="a";}
        }
    }
    @Traced @Interceptor @Priority(4900)
    public static class Inner {
        @AroundInvoke public Object run(InvocationContext ctx) throws Exception {
            trace+="B";
            try {return ctx.proceed();} finally {trace+="b";}
        }
    }
    @ValidateOnExecution(type=ExecutableType.NONE)
    public interface Disabled {
        String ignored(@NotNull String input);
    }
    public interface Parent {
        @ValidateOnExecution(type=ExecutableType.NONE)
        String ignoredMethod(@NotNull String input);
        String inherited(@NotNull(message="inherited") String input);
    }
    public interface Defaults {
        @NotNull(message="default-return")
        default String inheritedBody(@NotNull(message="default-parameter") String input) {
            trace += "D";
            return "bad".equals(input) ? null : input;
        }
        @ValidateOnExecution(type=ExecutableType.NONE)
        default String notChecked(@NotNull String value) { return "off"; }
    }
    public interface Indirect extends Defaults {}
    @Dependent
    public static class Service implements Parent, Disabled, Indirect {
        int calls;
        @Traced @NotNull(message="return")
        public String convert(@NotNull(message="parameter") String text) {
            calls++;
            return "bad".equals(text) ? null : text;
        }
        @Min(value=1,message="minimum")
        public int doubleValue(@Positive(message="positive") int n) {
            calls++;
            return n*2;
        }
        @NotNull(message="getter")
        public String getName() { calls++; return null; }
        @ValidateOnExecution(type=ExecutableType.GETTER_METHODS)
        @NotNull(message="explicit")
        public String getCode() { calls++; return null; }
        public String ignored(String input) { calls++; return "ignored"; }
        public String ignoredMethod(String input) { calls++; return "ignoredMethod"; }
        public String inherited(String input) { calls++; return input; }
        public String convert(int n) { calls++; return "overload"; }
        @ValidateOnExecution(type=ExecutableType.NONE)
        public void skip(@NotNull String value) { calls++; }
    }

    @Inject Service service;
    private String invoke(int n) {
        try {
            switch (n) {
                case 0: return service.convert(null);
                case 1: return service.convert("bad");
                case 2: return service.convert("ok");
                case 3: return ""+service.doubleValue(0);
                case 4: return ""+service.doubleValue(4);
                case 5: return service.getName();
                case 6: return service.getCode();
                case 7: return service.inherited(null);
                case 8: return service.convert(1);
                case 9: return service.ignored(null);
                case 10: return service.ignoredMethod(null);
                case 11: service.skip(null); return "skip";
                case 12: return service.inheritedBody(null);
                case 13: return ((Defaults)service).inheritedBody("bad");
                case 14: return service.inheritedBody("ok");
                default: return service.notChecked(null);
            }
        } catch (ConstraintViolationException ex) {
            var v=ex.getConstraintViolations().iterator().next();
            return v.getPropertyPath()+":"+v.getMessage()+":"+ex.getConstraintViolations().size()
                +":"+(v.getRootBean()==service)+":"+(v.getLeafBean()==service);
        }
    }
    public String check() {
        trace="";
        String result="";
        for(int n=0;n<16;n++) result+=invoke(n)+"/";
        return result+service.calls+"/"+trace;
    }
    @Override protected void doGet(HttpServletRequest request, HttpServletResponse response) throws IOException {
        response.getWriter().println(check());
    }
}
