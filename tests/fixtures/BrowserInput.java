package demo;

import java.awt.*;
import java.awt.event.*;
import java.awt.font.TextHitInfo;
import java.awt.im.*;
import java.text.AttributedCharacterIterator;

public class BrowserInput implements InputMethodListener {
    private final TextField field = new TextField("ABC", 16);
    private final Label status = new Label("Waiting");
    private int edits;
    private AttributedCharacterIterator selection;

    public static void main(String[] args) { new BrowserInput().open(); }

    // JDK-8361109, JDK-7188058
    static void backgrounds() {
        Panel parent = new Panel();
        parent.setBackground(Color.BLUE);
        for (TextComponent text : new TextComponent[] {new TextField(), new TextArea()}) {
            parent.add(text);
            text.setEditable(false);
            if (text.getBackground() != SystemColor.control || text.isBackgroundSet())
                throw new AssertionError("read-only background");
            text.setEditable(true);
            if (text.getBackground() != Color.BLUE) throw new AssertionError("inherited background");
            text.setBackground(Color.GREEN);
            text.setEditable(false);
            if (text.getBackground() != Color.GREEN) throw new AssertionError("explicit background");
            text.setBackground(null);
            if (text.getBackground() != Color.BLUE) throw new AssertionError("explicit inheritance");
        }
    }

    private void open() {
        backgrounds();
        Frame frame = new Frame("Input methods");
        frame.setLayout(new FlowLayout());
        frame.setBounds(30, 40, 560, 170);
        field.getAccessibleContext().setAccessibleName("Input");
        field.select(1, 3);
        field.addInputMethodListener(this);
        field.addTextListener(e -> edits++);
        field.addActionListener(e -> status.setText("Enter " + e.getModifiers() + " " + field.getText()));
        Button disable = new Button("Disable");
        disable.addActionListener(e -> {
            field.enableInputMethods(false);
            status.setText("Disabled");
        });
        frame.add(field);
        frame.add(disable);
        frame.add(status);
        InputMethodRequests requests = field.getInputMethodRequests();
        selection = requests.getSelectedText(null);
        try {
            requests.getCommittedText(0, 4, null);
            throw new AssertionError();
        } catch (IllegalArgumentException expected) {}
        if (requests.getCommittedTextLength() != 3 || requests.getSelectedText(null).first() != 'B' ||
                requests.getCommittedText(0, 1, null).first() != 'A' || field.getInputContext() != frame.getInputContext() ||
                field.getInputMethodListeners()[0] != this || !InputMethodHighlight.SELECTED_RAW_TEXT_HIGHLIGHT.isSelected() ||
                !InputSubset.KANJI.toString().equals("KANJI")) throw new AssertionError();
        try {
            field.getInputContext().reconvert();
            throw new AssertionError();
        } catch (UnsupportedOperationException expected) {}
        try {
            requests.getTextLocation(null);
            throw new AssertionError();
        } catch (UnsupportedOperationException expected) {}
        try {
            field.getInputContext().selectInputMethod(java.util.Locale.getDefault());
            throw new AssertionError();
        } catch (UnsupportedOperationException expected) {}
        MouseEvent event = new MouseEvent(field, MouseEvent.MOUSE_CLICKED, 77, InputEvent.SHIFT_DOWN_MASK,
                2, 3, 24, 32, 1, false, MouseEvent.BUTTON1);
        event.translatePoint(5, 7);
        if (event.getXOnScreen() != 24 || event.getLocationOnScreen().y != 32 || event.getX() != 7 ||
                !event.isShiftDown() || InputEvent.getMaskForButton(2) != InputEvent.BUTTON2_DOWN_MASK)
            throw new AssertionError();
        InputMethodEvent caret = new InputMethodEvent(field, InputMethodEvent.CARET_POSITION_CHANGED,
                TextHitInfo.leading(1), null);
        field.dispatchEvent(caret);
        if (!caret.isConsumed()) throw new AssertionError();
        frame.setVisible(true);
    }
    public void inputMethodTextChanged(InputMethodEvent e) {
        if (e.getID() != InputMethodEvent.INPUT_METHOD_TEXT_CHANGED || e.getSource() != field)
            throw new AssertionError();
        AttributedCharacterIterator it = e.getText();
        String s = "";
        if (it != null) {
            for (char c = it.first(); c != AttributedCharacterIterator.DONE; c = it.next()) s += c;
        }
        if (e.getCommittedCharacterCount() > 0) {
            InputMethodRequests requests = field.getInputMethodRequests();
            if (requests.getInsertPositionOffset() != field.getCaretPosition() ||
                    requests.getCommittedTextLength() != field.getText().length() ||
                    selection.first() != 'B' || selection.next() != 'C') throw new AssertionError();
        }
        status.setText(s + " committed " + e.getCommittedCharacterCount() + " edits " + edits);
    }
    public void caretPositionChanged(InputMethodEvent e) {
        if (e.getCaret().getInsertionIndex() != 1) throw new AssertionError();
        e.consume();
    }
}
