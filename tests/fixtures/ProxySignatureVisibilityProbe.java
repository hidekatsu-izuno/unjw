import java.io.IOException;
import java.io.InputStream;
import java.lang.reflect.Proxy;

public final class ProxySignatureVisibilityProbe {
    static final class Loader extends ClassLoader {
        final ClassLoader declaring;
        Loader(ClassLoader declaring) { this.declaring = declaring; }
        @Override protected Class<?> findClass(String name) throws ClassNotFoundException {
            if (declaring != null && name.equals("ProxySignatureInterface")) return declaring.loadClass(name);
            try (InputStream in = ProxySignatureVisibilityProbe.class.getResourceAsStream("/" + name + ".bin")) {
                if (in == null) throw new ClassNotFoundException(name);
                byte[] bytes = in.readAllBytes();
                return defineClass(name, bytes, 0, bytes.length);
            } catch (IOException failure) {
                throw new ClassNotFoundException(name, failure);
            }
        }
    }
    public static void main(String[] args) throws Exception {
        Loader declaring = new Loader(null);
        Loader requester = new Loader(declaring);
        Class<?> left = Class.forName("ProxySignatureValue", false, declaring);
        Class<?> right = Class.forName("ProxySignatureValue", false, requester);
        Class<?> type = Class.forName("ProxySignatureInterface", false, declaring);
        System.out.println("distinct:" + (left != right));
        try {
            Proxy.newProxyInstance(requester, new Class<?>[]{type}, (p, m, a) -> null);
            throw new AssertionError("invisible signature type was accepted");
        } catch (IllegalArgumentException expected) {
            String message = expected.getMessage();
            String id = " @" + Integer.toHexString(System.identityHashCode(requester));
            if (message != null && message.endsWith(id)) {
                message = message.substring(0, message.length() - id.length()) + " @<loader>";
            }
            System.out.println("rejected-signature:" + message);
        }
        Object good = Proxy.newProxyInstance(declaring, new Class<?>[]{type}, (p, m, a) -> null);
        System.out.println("accepted:" + (good.getClass().getInterfaces()[0] == type));
        Class<?> a = Class.forName("ProxyReturnInt", false, declaring);
        Class<?> b = Class.forName("ProxyReturnLong", false, declaring);
        try {
            Proxy.newProxyInstance(new ClassLoader(declaring) {}, new Class<?>[]{a}, (p,m,arguments) -> null);
            throw new AssertionError("private interface accepted from another loader");
        } catch (IllegalArgumentException expected) {
            System.out.println("rejected-loader:" + expected.getMessage());
        }
        conflict(declaring, a, b);
        conflict(declaring, b, a);
        Class<?> number = Class.forName("ProxyReturnNumber", false, declaring);
        Class<?> integer = Class.forName("ProxyReturnInteger", false, declaring);
        Class<?> text = Class.forName("ProxyReturnText", false, declaring);
        // Both test() and select(String[],int) conflict. Report the first
        // signature visited by this JDK, not the alphabetically first name.
        conflict(declaring, a, b, number, text);
        conflict(declaring, number, text, a, b);
        conflict(declaring, text, b, number, a);
        conflict(declaring, number, integer, text);
        conflict(declaring, number, text, integer);
        conflict(declaring, text, integer, number);
        Object compatible = Proxy.newProxyInstance(declaring, new Class<?>[]{number, integer},
                (p,m,arguments) -> null);
        System.out.println("covariant:" + Proxy.isProxyClass(compatible.getClass()));
    }

    static void conflict(ClassLoader declaring, Class<?>... types) {
        try {
            Proxy.newProxyInstance(declaring, types, (p,m,arguments) -> null);
            throw new AssertionError("incompatible return types were accepted");
        } catch (IllegalArgumentException expected) {
            System.out.println("rejected-returns:" + expected.getMessage());
        }
    }
}
class ProxySignatureValue {}
interface ProxyReturnInt { int test(); }
interface ProxyReturnLong { long test(); }
interface ProxyReturnNumber { Number select(String[] names, int value); }
interface ProxyReturnInteger { Integer select(String[] names, int value); }
interface ProxyReturnText { CharSequence select(String[] names, int value); }
