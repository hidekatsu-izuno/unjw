import java.awt.CardLayout;
import java.awt.Panel;

// JDK-6489350
public class CardRemovalProbe extends Panel {
    int shows;

    public void setVisible(boolean visible) {
        if (visible && !isVisible()) shows++;
        super.setVisible(visible);
    }

    // JDK-6446641
    static void reparent() {
        CardLayout cards = new CardLayout();
        Panel deck = new Panel(cards);
        Panel first = new Panel(), second = new Panel();
        deck.add("first", first);
        deck.add("second", second);
        cards.next(deck);
        Panel destination = new Panel(new java.awt.BorderLayout());
        destination.add(second);
        if (!second.isVisible() || !first.isVisible() || second.getParent() != destination)
            throw new AssertionError("moved card");
        first.setVisible(false);
        destination.add(first, java.awt.BorderLayout.NORTH);
        if (first.isVisible()) throw new AssertionError("hidden card");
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
        reparent();
    }
}
