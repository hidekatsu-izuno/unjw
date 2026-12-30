import java.lang.foreign.Arena;
import java.lang.foreign.SymbolLookup;
import java.lang.reflect.InvocationTargetException;

public class NativeAccessModeProbe {
    private static native int missing();

    public static void main(String[] args) throws Exception {
        boolean disabled = args[0].equals("disabled");
        boolean deny = args[0].equals("deny");
        try {
            missing();
            throw new AssertionError("missing method linked");
        } catch (UnsatisfiedLinkError expected) {
            System.out.println("unresolved");
        }
        try {
            System.loadLibrary("unjwprobe");
            if (disabled || deny) throw new AssertionError("unexpected library load");
            System.out.println("JNI loaded");
        } catch (UnsatisfiedLinkError e) {
            if (!disabled) throw e;
            System.out.println("JNI unavailable");
        } catch (IllegalCallerException e) {
            if (!deny) throw e;
            System.out.println("JNI denied");
        }
        try {
            SymbolLookup.libraryLookup(args[1], Arena.global());
            if (disabled || deny) throw new AssertionError("unexpected library lookup");
            System.out.println("FFM loaded");
        } catch (IllegalArgumentException e) {
            if (!disabled) throw e;
            System.out.println("FFM unavailable");
        } catch (IllegalCallerException e) {
            if (!deny) throw e;
            System.out.println("FFM denied");
        }
        try {
            System.class.getMethod("load", String.class).invoke(null, args[1]);
            if (disabled || deny) throw new AssertionError("unexpected reflective load");
            System.out.println("reflective load");
        } catch (InvocationTargetException e) {
            if (disabled && e.getCause() instanceof UnsatisfiedLinkError) {
                System.out.println("reflection unavailable");
            } else if (deny && e.getCause() instanceof IllegalCallerException) {
                System.out.println("reflection denied");
            } else {
                throw e;
            }
        }
    }
}
