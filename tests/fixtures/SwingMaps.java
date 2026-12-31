import java.awt.event.ActionEvent;
import javax.swing.*;
import javax.swing.plaf.*;

public class SwingMaps {
    static class Command extends AbstractAction {
        public void actionPerformed(ActionEvent event) {}
    }
    static class Inherited extends InputMap {
        int calls;
        public Object get(KeyStroke stroke) {
            calls++;
            return super.get(stroke);
        }
    }
    static class View extends JComponent {}
    static void reject(Runnable r) {
        try { r.run(); throw new AssertionError(); }
        catch (IllegalArgumentException expected) { System.out.println("rejected"); }
    }
    public static void main(String[] args) {
        View view = new View();
        KeyStroke a = KeyStroke.getKeyStroke("ctrl A");
        KeyStroke b = KeyStroke.getKeyStroke("F3");
        InputMap input = view.getInputMap();
        System.out.println(input == view.getInputMap(0));
        System.out.println(input.keys() == null);
        Inherited parent = new Inherited();
        parent.put(a, "parent");
        parent.put(b, "second");
        input.setParent(parent);
        input.put(a, "local");
        input.put(null, "ignored");
        System.out.println(input.get(a) + "/" + input.get(b) + "/" + parent.calls);
        System.out.println(input.size() + "/" + input.allKeys().length);
        input.put(a, null);
        System.out.println(input.keys().length + "/" + input.get(a));
        InputMap ui = new InputMapUIResource();
        ui.put(b, "ui");
        view.setInputMap(1, ui);
        ComponentInputMap window = (ComponentInputMap)view.getInputMap(2);
        System.out.println(window.getComponent() == view);
        ComponentInputMapUIResource root = new ComponentInputMapUIResource(view);
        window.setParent(root);
        root.put(b, "window");
        System.out.println(window.get(b));
        reject(() -> new ComponentInputMap(null));
        reject(() -> window.setParent(input));
        reject(() -> window.setParent(new ComponentInputMap(new View())));
        reject(() -> view.setInputMap(2, input));
        reject(() -> view.getInputMap(-1));
        ActionMap actions = view.getActionMap();
        Command cmd = new Command();
        ActionMap inherited = new ActionMapUIResource();
        inherited.put("parent", cmd);
        inherited.put("second", cmd);
        actions.setParent(inherited);
        actions.put(new String("parent"), new Command());
        actions.put("ui", cmd);
        System.out.println(actions.size() + "/" + actions.allKeys().length);
        System.out.println(actions.get("parent") == cmd);
        actions.put("parent", null);
        System.out.println(view.getRegisteredKeyStrokes().length);
        System.out.println(view.getConditionForKeyStroke(b));
        System.out.println(view.getActionForKeyStroke(a) == cmd);
        view.unregisterKeyboardAction(b);
        System.out.println(actions.size() + "/" + ui.size() + "/" + parent.size());
        System.out.println(actions.keys() == null);
        view.resetKeyboardActions();
        System.out.println(view.getRegisteredKeyStrokes().length);
        view.setInputMap(0, null);
        view.setActionMap(null);
        System.out.println(view.getInputMap() == null && view.getActionMap() == null);
        System.out.println(view.getConditionForKeyStroke(a));
    }
}
