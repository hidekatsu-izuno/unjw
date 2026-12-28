package demo;

import java.awt.*;
import java.awt.event.*;

public final class BrowserWindowInput {
    private static Frame frame(String title, int x, int y, int w, int h) {
        Frame frame = new Frame(title);
        frame.setBounds(x, y, w, h);
        frame.setLayout(new FlowLayout());
        return frame;
    }

    private static Button button(Container parent, String name) {
        Button button = new Button(name);
        parent.add(button);
        return button;
    }

    private static void watch(Component target, Label trace, String name) {
        target.addMouseListener(new MouseAdapter() {
            private void record(String event) {
                trace.setText(trace.getText() + " " + name + event);
            }
            public void mouseEntered(MouseEvent e) { record("+"); }
            public void mouseExited(MouseEvent e) { record("-"); }
            public void mouseClicked(MouseEvent e) { record("*"); }
        });
    }

    private static void modal() {
        Frame owner = frame("Owner", 30, 30, 420, 184);
        Label trace = new Label("Events:");
        trace.setPreferredSize(new Dimension(400, 35));
        Button show = button(owner, "Open modal");
        button(owner, "Owner control");
        button(owner, "Auto off").addActionListener(e -> {
            Frame back = frame("Passive", 530, 405, 230, 120);
            back.setAutoRequestFocus(false);
            button(back, "Passive control");
            back.setVisible(true);
        });
        owner.add(trace);
        watch(owner, trace, "O");
        watch(show, trace, "S");
        show.addActionListener(e -> {
            Dialog dialog = new Dialog(owner, "Block", true);
            dialog.setLayout(new FlowLayout());
            dialog.setBounds(80, 60, 280, 100);
            button(dialog, "Return").addActionListener(a -> dialog.dispose());
            dialog.setVisible(true);
        });
        owner.setVisible(true);
        Window child = new Window(owner);
        child.setBounds(35, 245, 330, 90);
        child.setLayout(new FlowLayout());
        button(child, "Child control");
        child.setVisible(true);
    }

    private static void selection() {
        Frame frame = frame("Selection", 490, 25, 400, 335);
        StringBuilder lines = new StringBuilder();
        for (int i = 0; i < 30; i++) lines.append(i).append(" line\n");
        TextArea area = new TextArea(lines.toString(), 5, 24);
        frame.add(area);
        button(frame, "Select line").addActionListener(e -> {
            int i = area.getText().indexOf("23 line");
            area.select(i, i);
        });
        TextField field = new TextField("One two three", 24);
        field.setFocusable(false);
        frame.add(field);
        Label state = new Label("Range:");
        state.setPreferredSize(new Dimension(350, 30));
        frame.add(state);
        button(frame, "Read").addActionListener(e -> state.setText("Range:" + field.getSelectedText()));
        frame.setVisible(true);
    }

    private static void hitTest() {
        Frame frame = frame("Hit", 25, 410, 380, 190);
        frame.setLayout(null);
        Panel top = new Panel(null) {
            public boolean isVisible() { return false; }
        };
        Panel below = new Panel(null);
        top.setBounds(5, 5, 130, 80);
        below.setBounds(5, 5, 130, 80);
        top.setBackground(Color.RED);
        below.setBackground(Color.GREEN);
        frame.add(top);
        frame.add(below);
        Label hits = new Label("Hit:");
        hits.setBounds(0, 92, 340, 35);
        frame.add(hits);
        watch(top, hits, "T");
        watch(below, hits, "B");
        watch(frame, hits, "F");
        frame.setVisible(true);
        hits.setText("Hit:" + (frame.findComponentAt(20, 20) == below));
        Frame drag = frame("Drag me", 490, 420, 250, 150);
        button(drag, "Dispose drag").addActionListener(e -> drag.dispose());
        drag.setVisible(true);
    }

    public static void main(String[] args) {
        modal();
        selection();
        hitTest();
    }
}
