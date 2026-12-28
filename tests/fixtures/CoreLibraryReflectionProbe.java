import java.lang.reflect.AccessFlag;
import java.util.Set;

public class CoreLibraryReflectionProbe {
    public static void main(String[] args) throws Exception {
        Set<AccessFlag> flags = Class.forName("Old").getMethod("strict").accessFlags();
        if (!flags.equals(Set.of(AccessFlag.PUBLIC, AccessFlag.STATIC))) throw new AssertionError(flags);
        if (!Current.class.getMethod("normal").accessFlags().contains(AccessFlag.STATIC)) {
            throw new AssertionError("current flags");
        }
        try {
            Class.forName("Outer$1Inner").getEnclosingMethod();
            throw new AssertionError("enclosing");
        } catch (NoSuchMethodError expected) {}
        try {
            Class.forName("Broken").getRecordComponents()[0].getAccessor();
            throw new AssertionError("accessor");
        } catch (NoSuchMethodError expected) {}
        if (!Current.class.getRecordComponents()[0].getAccessor().getName().equals("value")) {
            throw new AssertionError("valid accessor");
        }
    }
}
class Outer { static void hostMethod() { class Inner {} } }
record Broken(int value) {}
record Current(int value) { public static void normal() {} }
