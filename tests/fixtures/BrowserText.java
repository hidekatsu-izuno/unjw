package demo;

import java.awt.*;
import javax.accessibility.*;

public class BrowserText {
    private final TextField title = new TextField("Red 42 blue. Next line. End.", 28) {
        public void paint(Graphics g) {
            super.paint(g);
            g.setColor(Color.BLUE);
            g.fillRect(3, 3, 6, 6);
        }
    };
    private final TextArea notes = new TextArea("Line one\nLine two", 3, 24);
    private final Label status = new Label("Waiting");
    private int edits;

    public static void main(String[] args) { new BrowserText().open(); }

    private void open() {
        Frame frame = new Frame("Accessible text");
        frame.setLayout(new GridLayout(4, 1, 2, 4));
        title.setSize(240, 44);
        AccessibleContext context = title.getAccessibleContext();
        context.setAccessibleName("Title");
        notes.getAccessibleContext().setAccessibleName("Notes");
        notes.setEditable(false);
        AccessibleText text = context.getAccessibleText();
        if (text != context || text.getCharCount() != title.getText().length() ||
                !context.getAccessibleStateSet().contains(AccessibleState.SINGLE_LINE) ||
                !context.getAccessibleStateSet().contains(AccessibleState.EDITABLE) ||
                !notes.getAccessibleContext().getAccessibleStateSet().contains(AccessibleState.MULTI_LINE) ||
                notes.getAccessibleContext().getAccessibleStateSet().contains(AccessibleState.EDITABLE))
            throw new AssertionError();
        if (!"R".equals(text.getAtIndex(AccessibleText.CHARACTER, 0)) ||
                !"e".equals(text.getAfterIndex(AccessibleText.CHARACTER, 0)) ||
                text.getBeforeIndex(AccessibleText.CHARACTER, 0) != null ||
                text.getAtIndex(AccessibleText.WORD, -1) != null ||
                !"blue".equals(text.getAtIndex(AccessibleText.WORD, 8)) ||
                !"blue".equals(text.getAfterIndex(AccessibleText.WORD, 0)) ||
                !"Red".equals(text.getBeforeIndex(AccessibleText.WORD, 8)) ||
                !"Red 42 blue. ".equals(text.getAtIndex(AccessibleText.SENTENCE, 0)) ||
                !"Next line. ".equals(text.getAfterIndex(AccessibleText.SENTENCE, 1)) ||
                !"Red 42 blue. ".equals(text.getBeforeIndex(AccessibleText.SENTENCE, 14)))
            throw new AssertionError();
        if (text.getAtIndex(99, 0) != null ||
                text.getAfterIndex(AccessibleText.CHARACTER, text.getCharCount() - 1) != null ||
                text.getBeforeIndex(AccessibleText.WORD, 0) != null ||
                text.getCharacterBounds(0) != null || text.getIndexAtPoint(new Point(0, 0)) != -1)
            throw new AssertionError();
        title.setCaretPosition(500);
        if (text.getCaretPosition() != text.getCharCount() || text.getSelectedText() != null ||
                !title.getSelectedText().isEmpty()) throw new AssertionError();
        title.select(-2, 3);
        if (!"Red".equals(text.getSelectedText())) throw new AssertionError();
        context.addPropertyChangeListener(e -> {
            if (AccessibleContext.ACCESSIBLE_TEXT_PROPERTY.equals(e.getPropertyName())) {
                edits++;
                if (((Integer)e.getNewValue()).intValue() != text.getCaretPosition()) throw new AssertionError();
                status.setText("Edit " + edits + " at " + text.getCaretPosition());
            }
        });
        title.addActionListener(e -> report(title));
        Button inspect = new Button("Inspect notes");
        inspect.setSize(180, 44);
        inspect.addActionListener(e -> {
            Graphics g = inspect.getGraphics();
            if (g == null) throw new AssertionError("button drawing");
            g.setColor(Color.RED);
            g.fillRect(4, 4, 6, 6);
            g.dispose();
            report(notes);
            title.selectAll();
            title.requestFocusInWindow();
        });
        frame.add(title);
        frame.add(notes);
        frame.add(inspect);
        frame.add(status);
        frame.setSize(420, 330);
        frame.setVisible(true);
        // JDK-6316439. A displayed text area follows appended output only
        // while the insertion point is at the end.
        String original = notes.getText();
        notes.setText("");
        notes.append("123");
        if (notes.getCaretPosition() != 3) throw new AssertionError("first append");
        notes.append("456");
        if (notes.getCaretPosition() != 6) throw new AssertionError("second append");
        notes.select(1, 2);
        notes.append("789");
        if (notes.getSelectionStart() != 1 || notes.getSelectionEnd() != 2)
            throw new AssertionError("lost selection");
        notes.setText(original);
        notes.setCaretPosition(0);
    }

    private void report(TextComponent component) {
        AccessibleText text = component.getAccessibleContext().getAccessibleText();
        status.setText(text.getSelectionStart() + "-" + text.getSelectionEnd()
                + " at " + text.getCaretPosition() + " " + text.getSelectedText() + " edits " + edits);
    }
}
