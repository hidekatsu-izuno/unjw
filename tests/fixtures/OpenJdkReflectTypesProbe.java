import java.lang.annotation.Annotation;
import java.lang.annotation.ElementType;
import java.lang.annotation.Retention;
import java.lang.annotation.RetentionPolicy;
import java.lang.annotation.Target;
import java.lang.reflect.AnnotatedType;
import java.lang.reflect.ParameterizedType;
import java.lang.reflect.Type;
import java.lang.reflect.TypeVariable;

public class OpenJdkReflectTypesProbe<T> {
    @Target(ElementType.TYPE_USE)
    @Retention(RetentionPolicy.RUNTIME)
    @interface Mark {}

    private void localReceiver() {
        class Local {
            Local(@Mark OpenJdkReflectTypesProbe<T> OpenJdkReflectTypesProbe.this) {}
        }
        AnnotatedType receiver = Local.class.getDeclaredConstructors()[0].getAnnotatedReceiverType();
        if (receiver == null || !receiver.isAnnotationPresent(Mark.class))
            throw new AssertionError("local receiver");
        ParameterizedType type = (ParameterizedType) receiver.getType();
        if (type.getRawType() != OpenJdkReflectTypesProbe.class ||
                !type.getActualTypeArguments()[0].equals(OpenJdkReflectTypesProbe.class.getTypeParameters()[0]))
            throw new AssertionError("enclosing type");
    }

    static class Variable implements TypeVariable<Class<?>> {
        final Class<?> owner;
        final String name;
        Variable(Class<?> owner, String name) {
            this.owner = owner;
            this.name = name;
        }
        public Class<?> getGenericDeclaration() { return owner; }
        public String getName() { return name; }
        public Type[] getBounds() { return new Type[]{Object.class}; }
        public AnnotatedType[] getAnnotatedBounds() { return owner.getTypeParameters()[0].getAnnotatedBounds(); }
        public Annotation[] getAnnotations() { return new Annotation[0]; }
        public Annotation[] getDeclaredAnnotations() { return new Annotation[0]; }
        public <A extends Annotation> A getAnnotation(Class<A> annotation) { return null; }
        public int hashCode() { return name.hashCode() ^ owner.hashCode(); }
        public boolean equals(Object o) {
            if (!(o instanceof TypeVariable<?>)) return false;
            TypeVariable<?> t = (TypeVariable<?>) o;
            return owner == t.getGenericDeclaration() && name.equals(t.getName());
        }
    }

    public static void main(String[] args) {
        new OpenJdkReflectTypesProbe<>().localReceiver();
        class StaticLocal {
            StaticLocal(OpenJdkReflectTypesProbe<?> ordinary) {}
        }
        if (StaticLocal.class.getDeclaredConstructors()[0].getAnnotatedReceiverType() != null)
            throw new AssertionError("ordinary argument");
        Class<?> owner = OpenJdkReflectTypesProbe.class;
        TypeVariable<?> variable = owner.getTypeParameters()[0];
        Variable copy = new Variable(owner, "T");
        if (!copy.equals(variable) || !variable.equals(copy) || variable.hashCode() != copy.hashCode()
                || variable.equals(new Variable(owner, "U")) || variable.equals(new Variable(Class.class, "T"))
                || variable.equals(null) || variable.equals("T"))
            throw new AssertionError("type variable equality");
    }
}
