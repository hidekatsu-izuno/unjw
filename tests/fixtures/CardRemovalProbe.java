import java.awt.CardLayout;
import java.awt.Panel;

// JDK-6489350
public class CardRemovalProbe extends Panel {
    int shows;

    public void setVisible(boolean visible) {
        if (visible && !isVisible()) shows++;
        super.setVisible(visible);
    }

    public static void main(String[] args) {
        Panel deck = new Panel(new CardLayout());
        CardRemovalProbe first = new CardRemovalProbe();
        CardRemovalProbe last = new CardRemovalProbe();
        deck.add("first", first);
        deck.add("last", last);
        deck.remove(first);
        if (!last.isVisible() || last.shows != 1) throw new AssertionError("next card");
        deck.remove(last);
        if (last.shows != 1 || last.getParent() != null)
            throw new AssertionError("removed card shown again " + last.shows);
    }
}
