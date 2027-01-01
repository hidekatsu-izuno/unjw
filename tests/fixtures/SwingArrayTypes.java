import javax.swing.event.CaretListener;
import javax.swing.text.*;
public class SwingArrayTypes {
    public static void main(String[] args) throws Exception {
        Object[] listeners = new CaretListener[1];
        Object[] positions = new Position[1];
        System.out.println(listeners.getClass().getComponentType().getName());
        System.out.println(positions.getClass().getComponentType().getName());
        System.out.println(positions.getClass() == listeners.getClass());
        positions[0] = new PlainDocument().getEndPosition();
        System.out.println(((Position)positions[0]).getOffset());
        try { listeners[0] = positions[0]; }
        catch (ArrayStoreException expected) { System.out.println("rejected"); }
    }
}
