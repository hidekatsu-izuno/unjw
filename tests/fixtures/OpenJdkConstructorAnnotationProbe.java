import java.lang.annotation.Annotation;
import java.lang.annotation.ElementType;
import java.lang.annotation.Retention;
import java.lang.annotation.RetentionPolicy;
import java.lang.annotation.Target;
import java.lang.reflect.AnnotatedType;
import java.lang.reflect.Constructor;

public class OpenJdkConstructorAnnotationProbe {
    @Target(ElementType.TYPE_USE)
    @Retention(RetentionPolicy.RUNTIME)
    public @interface TypeMark {}

    @Target(ElementType.PARAMETER)
    @Retention(RetentionPolicy.RUNTIME)
    public @interface ParamMark {}

    enum Example {
        A(1, "a");
        Example(int count, @TypeMark String label) {}
    }

    Class<?> instanceLocal() {
        class Local {
            Local(@ParamMark @TypeMark String value) {}
        }
        return Local.class;
    }

    static Class<?> staticLocal(final int captured) {
        class Local {
            Local(@ParamMark @TypeMark OpenJdkConstructorAnnotationProbe value) {
                if (captured < 0) throw new AssertionError();
            }
        }
        return Local.class;
    }

    static void check(Class<?> owner, int marked, boolean declaration) {
        Constructor<?> ctor = owner.getDeclaredConstructors()[0];
        AnnotatedType[] types = ctor.getAnnotatedParameterTypes();
        Annotation[][] annotations = ctor.getParameterAnnotations();
        if (annotations.length != ctor.getParameterCount() || types.length != ctor.getParameterCount())
            throw new AssertionError(owner);
        java.lang.reflect.Parameter[] parameters = ctor.getParameters();
        for (int i = 0; i < types.length; i++) {
            if (types[i].isAnnotationPresent(TypeMark.class) != (i == marked))
                throw new AssertionError("type " + owner + " " + i);
            if (parameters[i].getDeclaredAnnotations().length != annotations[i].length)
                throw new AssertionError("parameter view " + owner + " " + i);
            if (annotations[i].length != (declaration && i == marked ? 1 : 0))
                throw new AssertionError("parameter " + owner + " " + i);
        }
    }

    public static void main(String[] args) {
        check(Example.class, 3, false);
        check(new OpenJdkConstructorAnnotationProbe().instanceLocal(), 1, true);
        check(staticLocal(1), 0, true);
    }
}
