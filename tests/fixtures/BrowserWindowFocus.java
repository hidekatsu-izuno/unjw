package demo;

import java.awt.*;
import java.awt.event.*;

public class BrowserWindowFocus {
    private final Frame menu;
    private final Label trace = new Label("Trial:");
    private String events = "Trial:";
    private boolean active, reset;
    private Window first, second, source;
    private Frame hidden;

    public static void main(String[] args) {
        Frame menu = new Frame("Choose trial");
        menu.setLayout(new FlowLayout());
        menu.setBounds(20, 30, 660, 130);
        for (int i = 0; i < 6; i++) {
            final int which = i;
            Button b = new Button("Case " + i);
            menu.add(b);
            b.addActionListener(e -> new BrowserWindowFocus(menu, which));
        }
        menu.setVisible(true);
    }

    BrowserWindowFocus(Frame menu, int which) {
        this.menu = menu;
        if (which == 0) iconify();
        else if (which == 1) ownerless();
        else modal(which);
        menu.setVisible(false);
    }

    private void log(String code) {
        if (!reset) {
            events += " " + code;
            trace.setText(events);
        }
    }

    private Button setup(Window w, String name) {
        boolean target = w == first;
        w.setLayout(new FlowLayout());
        w.setBounds(target ? 20 : 500, 35, target ? 455 : 330, 155);
        Button b = new Button(name);
        w.add(b);
        if (target) {
            trace.setPreferredSize(new Dimension(425, 30));
            w.add(trace);
            w.addWindowListener(new WindowAdapter() {
                public void windowClosing(WindowEvent e) {
                    reset = true;
                    menu.setVisible(true);
                    if (source != null) source.dispose();
                    second.dispose();
                    first.dispose();
                    if (hidden != null) hidden.dispose();
                }
            });
        }
        return b;
    }

    // 6849364: the foreground button requests focus back even on focusLost.
    private void iconify() {
        first = new Frame("Other frame");
        Frame test = new Frame("Test frame");
        second = test;
        Button other = setup(first, "Other button");
        Button front = setup(test, "Iconify now");
        other.addFocusListener(new FocusAdapter() {
            public void focusGained(FocusEvent e) {
                if (active) log("other+");
            }
        });
        other.addActionListener(e -> {
            if (!active) test.setVisible(true);
            else log(other.hasFocus() ? "space" : "wrong");
        });
        front.addFocusListener(new FocusAdapter() {
            public void focusGained(FocusEvent e) { log("front+"); }
            public void focusLost(FocusEvent e) {
                if (!reset) {
                    log("front-");
                    front.requestFocus();
                }
            }
        });
        front.addActionListener(e -> {
            if (active) return;
            active = true;
            log(front.hasFocus() ? "min" : "invalid");
            test.setExtendedState(Frame.ICONIFIED);
        });
        first.setVisible(true);
    }

    // 7124555: no owner to return focus to, no explicit focus requests.
    private void ownerless() {
        first = new Dialog((Frame)null, "First dialog", false);
        second = new Dialog((Frame)null, "Second dialog", false);
        Button open = setup(first, "Show second");
        Button close = setup(second, "Dispose second");
        first.addWindowListener(new WindowAdapter() {
            public void windowActivated(WindowEvent e) {
                if (active) log("firstA");
            }
        });
        first.addWindowFocusListener(new WindowAdapter() {
            public void windowGainedFocus(WindowEvent e) {
                if (active) log("firstF");
            }
        });
        second.addWindowListener(new WindowAdapter() {
            public void windowDeactivated(WindowEvent e) {
                if (active) log("secondD");
            }
        });
        open.addActionListener(e -> second.setVisible(true));
        close.addActionListener(e -> {
            active = true;
            log(close.hasFocus() ? "dispose" : "invalid");
            second.dispose();
        });
        first.setVisible(true);
    }

    // 2: 6754632. 3/4/5: WDFAppModal1/2/3 respectively.
    private void modal(int which) {
        Frame frame = new Frame("Blocked frame");
        first = frame;
        if (which != 5) hidden = new Frame();
        source = new Window(which == 5 ? frame : hidden);
        source.setLayout(new FlowLayout());
        source.setBounds(30, 230, 270, 110);
        Button launch = new Button("Show modal");
        source.add(launch);
        Dialog dialog;
        if (which == 2) dialog = new Dialog(new Frame(), "Modal", true);
        else if (which == 4) dialog = new Dialog((Dialog)null, "Modal", true);
        else dialog = new Dialog(frame, "Modal", true);
        second = dialog;
        Button target = setup(first, "Frame Close");
        Button open = setup(dialog, "Open frame");
        Button close = new Button("Dismiss modal");
        dialog.add(close);
        target.addFocusListener(new FocusAdapter() {
            public void focusGained(FocusEvent e) { log(active ? "early" : "frame+"); }
        });
        open.addFocusListener(new FocusAdapter() {
            public void focusLost(FocusEvent e) { if (active) log("lost"); }
        });
        launch.addActionListener(e -> dialog.setVisible(true));
        open.addActionListener(e -> {
            active = true;
            log(open.hasFocus() && dialog.isModal() ? "open" : "invalid");
            frame.setVisible(true);
        });
        close.addActionListener(e -> {
            // A click on Dismiss itself normally takes focus from Open.
            active = false;
            log("close");
            dialog.dispose();
        });
        target.addActionListener(e -> log(target.hasFocus() ? "space" : "wrong"));
        source.setVisible(true);
    }
}
