import java.lang.invoke.LambdaMetafactory;
import java.lang.invoke.MethodHandles;
import java.lang.invoke.MethodType;
import java.security.AccessController;
import java.security.PrivilegedAction;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.assertThrows;

class AbstractActionTest {
    private static void perform() {}

    @Test
    @SuppressWarnings("removal")
    void actionWithMissingRunImplementation() throws Throwable {
        var lookup = MethodHandles.lookup();
        var signature = MethodType.methodType(void.class);
        var factory = LambdaMetafactory.metafactory(lookup, "perform",
                MethodType.methodType(Class.forName("DoPrivRunAbstract$VoidPrivActRunAbstract")),
                signature, lookup.findStatic(AbstractActionTest.class, "perform", signature), signature);
        PrivilegedAction<?> action = (PrivilegedAction<?>) factory.getTarget().invoke();
        assertThrows(AbstractMethodError.class, () -> AccessController.doPrivileged(action));
    }
}
