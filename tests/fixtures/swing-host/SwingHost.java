package javax.swing;

import java.lang.reflect.InvocationTargetException;
import java.util.Arrays;
import sun.swing.SwingAccessor;

/**
 * OpenJDK 25 calls back into its own Swing implementation from AWTKeyStroke
 * and Component.writeObject. Install those callbacks in the host JVM only.
 * This launcher is compiled separately and never linked into the library.
 */
public final class SwingHost {
    public static void main(String[] args) throws Throwable {
        SwingAccessor.setKeyStrokeAccessor(KeyStroke::new);
        SwingAccessor.setJComponentAccessor(new SwingAccessor.JComponentAccessor() {
            public boolean getFlag(JComponent c, int flag) {
                return c.getFlag(flag);
            }

            public void compWriteObjectNotify(JComponent c) {
                c.compWriteObjectNotify();
            }
        });

        Class<?> test = Class.forName(args[0], true, ClassLoader.getSystemClassLoader());
        try {
            test.getMethod("main", String[].class).invoke(null,
                    (Object) Arrays.copyOfRange(args, 1, args.length));
        } catch (InvocationTargetException e) {
            throw e.getCause();
        }
    }
}
