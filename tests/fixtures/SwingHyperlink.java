import java.awt.event.MouseEvent;
import java.net.URL;
import javax.swing.JEditorPane;
import javax.swing.event.HyperlinkEvent;
import javax.swing.event.HyperlinkListener;
import javax.swing.text.Element;

public class SwingHyperlink {
    static class Watch implements HyperlinkListener {
        final String name;
        final JEditorPane pane;
        HyperlinkListener remove;
        Watch(String name, JEditorPane pane) {
            this.name = name;
            this.pane = pane;
        }
        public void hyperlinkUpdate(HyperlinkEvent e) {
            System.out.println(name + "/" + e.getEventType() + "/" + e.getDescription()
                    + "/" + (e.getSource() == pane));
            if (remove != null) {
                pane.removeHyperlinkListener(remove);
                remove = null;
            }
        }
    }
    public static void main(String[] args) throws Exception {
        JEditorPane pane = new JEditorPane();
        Watch first = new Watch("first", pane);
        Watch second = new Watch("second", pane);
        pane.addHyperlinkListener(first);
        pane.addHyperlinkListener(second);
        pane.addHyperlinkListener(null);
        HyperlinkListener[] snapshot = pane.getHyperlinkListeners();
        System.out.println(snapshot.length + "/" + (snapshot[0] == second)
                + "/" + pane.getListeners(HyperlinkListener.class).length);
        snapshot[0] = null;
        second.remove = first;
        URL target = new URL("https://example.invalid/page#point");
        HyperlinkEvent entered = new HyperlinkEvent(pane, HyperlinkEvent.EventType.ENTERED, target);
        System.out.println((entered.getURL() == target) + "/" + (entered.getInputEvent() == null));
        pane.fireHyperlinkUpdate(entered);
        pane.fireHyperlinkUpdate(new HyperlinkEvent(pane, HyperlinkEvent.EventType.EXITED, null, "exit"));
        Element root = pane.getDocument().getDefaultRootElement();
        HyperlinkEvent ref = new HyperlinkEvent(pane, HyperlinkEvent.EventType.ENTERED,
                target, "anchor", root);
        System.out.println((ref.getSourceElement() == root) + "/" + (ref.getInputEvent() == null));
        MouseEvent click = new MouseEvent(pane, MouseEvent.MOUSE_CLICKED, 1L, 0, 1, 2, 1, false);
        HyperlinkEvent activated = new HyperlinkEvent(pane, HyperlinkEvent.EventType.ACTIVATED,
                target, "activate", root, click);
        System.out.println((activated.getEventType() == HyperlinkEvent.EventType.ACTIVATED)
                + "/" + (activated.getInputEvent() == click));
        pane.addHyperlinkListener(second);
        pane.fireHyperlinkUpdate(activated);
        pane.removeHyperlinkListener(second);
        pane.removeHyperlinkListener(null);
        System.out.println(pane.getHyperlinkListeners().length);
        pane.removeHyperlinkListener(second);
        System.out.println(pane.getHyperlinkListeners().length);
    }
}
