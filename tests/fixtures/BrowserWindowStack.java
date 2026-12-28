package demo;

import java.awt.*;
import java.awt.event.*;

public final class BrowserWindowStack {
    private static Button add(Window window, String label) {
        Button button = new Button(label);
        window.add(button);
        return button;
    }

    private static void prepare(Window window, int x, int y) {
        window.setBounds(x, y, 200, 120);
        window.setLayout(new FlowLayout());
    }

    private static void crossings() {
        Frame frame = new Frame("Motion");
        frame.setLayout(null);
        frame.setBounds(495, 225, 280, 200);
        Button button = add(frame, "Point");
        button.setBounds(90, 50, 80, 40);
        Label trace = new Label("Cross:");
        trace.setBounds(5, 110, 240, 25);
        frame.add(trace);
        MouseAdapter listener = new MouseAdapter() {
            private void append(MouseEvent e, String suffix) {
                String name = e.getSource() == button ? "B" : "F";
                trace.setText(trace.getText() + name + suffix);
            }
            public void mouseEntered(MouseEvent e) { append(e, "+"); }
            public void mouseExited(MouseEvent e) { append(e, "-"); }
        };
        button.addMouseListener(listener);
        frame.addMouseListener(listener);
        frame.setVisible(true);
    }

    public static void main(String[] args) {
        Dialog left = new Dialog(new Frame(), "Left");
        Dialog middle = new Dialog(left, "Middle");
        Frame right = new Frame("Right");
        Frame controls = new Frame("Controls");
        prepare(left, 50, 50);
        prepare(middle, 150, 50);
        prepare(right, 250, 50);
        prepare(controls, 495, 50);
        add(left, "Left control");
        add(middle, "Middle control");
        Label log = new Label("Waiting");
        add(right, "Right control").addActionListener(e -> log.setText("Clicked"));
        add(controls, "Front left").addActionListener(e -> left.toFront());
        controls.add(log);
        left.setVisible(true);
        middle.setVisible(true);
        right.setVisible(true);
        controls.setVisible(true);
        crossings();

        Frame owner = new Frame("Owner");
        Dialog first = new Dialog(owner, "First", true);
        Dialog second = new Dialog(owner, "Second", true);
        prepare(owner, 40, 470);
        prepare(first, 260, 470);
        prepare(second, 490, 470);
        add(controls, "Restore").addActionListener(e -> owner.setVisible(true));
        add(owner, "Show first").addActionListener(e -> first.setVisible(true));
        add(first, "Show second").addActionListener(e -> second.setVisible(true));
        add(second, "Hide owner").addActionListener(e -> owner.setVisible(false));
        owner.setVisible(true);
    }
}
