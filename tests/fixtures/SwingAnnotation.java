import javax.swing.SwingContainer;
import java.lang.annotation.Retention;
import java.lang.annotation.Target;

@SwingContainer
public class SwingAnnotation {
    @SwingContainer(value=false, delegate="getContentPane")
    static class Nested {}
    static void print(Class<?> type) {
        SwingContainer annotation = type.getAnnotation(SwingContainer.class);
        System.out.println(annotation.value() + "/" + annotation.delegate());
    }
    public static void main(String[] args) throws Exception {
        print(SwingAnnotation.class);
        print(Nested.class);
        print(javax.swing.JButton.class);
        print(javax.swing.JMenuBar.class);
        print(javax.swing.JInternalFrame.class);
        Class<SwingContainer> type = SwingContainer.class;
        System.out.println(type.isAnnotation());
        System.out.println(type.getMethod("value").getDefaultValue());
        System.out.println(type.getAnnotation(Retention.class).value());
        System.out.println(type.getAnnotation(Target.class).value()[0]);
    }
}
