import javax.swing.JButton;
import javax.swing.event.ChangeEvent;
import javax.swing.event.ChangeListener;

public class SwingButtonRelay extends JButton {
    int factories, events, paints;

    protected ChangeListener createChangeListener() {
        factories++;
        return super.createChangeListener();
    }
    public void repaint() { paints++; }

    static class Event extends ChangeEvent {
        int reads;
        Event(Object source) { super(source); }
        public Object getSource() { reads++; return super.getSource(); }
    }

    void check() {
        setUI(null);
        addChangeListener(e -> { if (e.getSource() == this) events++; });
        Event e = new Event(getModel());
        factories = events = paints = 0;
        changeListener.stateChanged(e);
        System.out.println(factories + "/" + events + "/" + paints + "/" + e.reads);
        try {
            changeListener.stateChanged(null);
        } catch (NullPointerException expected) {
            System.out.println("null");
        }
        getModel().setMnemonic('R');
        System.out.println(factories + "/" + events + "/" + getMnemonic());
    }

    public static void main(String[] args) {
        new SwingButtonRelay().check();
    }
}
