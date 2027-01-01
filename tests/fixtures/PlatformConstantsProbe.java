import java.lang.reflect.Field;
// Reflection prevents javac from inlining the constants of the build JDK.
public class PlatformConstantsProbe {
    static void show(Class<?> owner, String name) throws Exception {
        try {
            Field f = owner.getField(name);
            Object value = f.get(null);
            System.out.println(owner.getName());
            System.out.println(f.getName());
            System.out.println(f.getModifiers());
            System.out.println(f.getType().getName());
            if (value instanceof Double) System.out.println(Double.doubleToRawLongBits((Double)value));
            else if (value instanceof Float) System.out.println(Float.floatToRawIntBits((Float)value));
            else if (value instanceof Character) System.out.println((int)(Character)value);
            else System.out.println(value);
        } catch (NoSuchFieldException e) {
            System.out.println("absent");
        }
    }
    public static void main(String[] args) throws Exception {
        show(Integer.class, "MIN_VALUE");
        show(Long.class, "MAX_VALUE");
        show(Float.class, "NaN");
        show(Double.class, "NEGATIVE_INFINITY");
        show(Character.class, "MAX_VALUE");
        show(Character.class, "DIRECTIONALITY_FIRST_STRONG_ISOLATE");
        show(Double.class, "PRECISION");
        show(java.util.logging.Logger.class, "GLOBAL_LOGGER_NAME");
        show(java.io.ObjectStreamConstants.class, "STREAM_MAGIC");
        show(java.io.File.class, "separator");
    }
}
