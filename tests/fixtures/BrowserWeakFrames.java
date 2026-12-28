package demo;

import java.awt.*;
import java.awt.event.*;
import java.lang.ref.*;

public final class BrowserWeakFrames {
    private static final ReferenceQueue<Object> queue = new ReferenceQueue<>();
    private static final PhantomReference<?>[] refs = new PhantomReference<?>[10];
    private static Frame owner;

    private static void expect(Window[] actual, Window... wanted) {
        if (actual.length != wanted.length)
            throw new AssertionError("count " + actual.length + " expected " + wanted.length);
        for (int i = 0; i < wanted.length; i++)
            if (actual[i] != wanted[i]) throw new AssertionError("window order " + i);
    }

    private static void show(Window w) {
        w.setSize(150, 90);
        w.setVisible(true);
    }

    private static void create() {
        // JDK-8335453, JDK-8055833. Keep the disposed parent strongly reachable.
        for (int i = 0; i < 3; i++) {
            Dialog child = new Dialog(owner, "Child " + i);
            show(child);
            refs[i] = new PhantomReference<Object>(child, queue);
        }
        owner.dispose();
        if (owner.isDisplayable()) throw new AssertionError("owner peer");
        // JDK-8079069, JDK-8394322. Include a component retained by each frame.
        for (int i = 0; i < 3; i++) {
            Frame frame = new Frame("Temporary");
            Button button = new Button("Child");
            frame.add(button);
            show(frame);
            refs[3 + i] = new PhantomReference<Object>(frame, queue);
            refs[6 + i] = new PhantomReference<Object>(button, queue);
            frame.dispose();
        }
        refs[9] = new PhantomReference<Object>(new Window(owner), queue);
    }

    private static void collect() {
        int remaining = refs.length;
        for (int i = 0; i < 12 && remaining != 0; i++) {
            System.gc();
            Reference<?> ref;
            while ((ref = queue.poll()) != null) {
                for (int n = 0; n < refs.length; n++) {
                    if (refs[n] == ref) {
                        refs[n] = null;
                        remaining--;
                        break;
                    }
                }
            }
        }
        for (int i = 0; i < refs.length; i++)
            if (refs[i] != null) throw new AssertionError("not collected " + i);
    }

    private static WeakReference<Window> hidden(Frame parent) {
        Window w = new Window(parent);
        show(w);
        w.setVisible(false);
        return new WeakReference<>(w);
    }

    public static void main(String[] args) {
        owner = new Frame("Disposed owner");
        Frame anchor = new Frame("Weak frames");
        Frame cold = new Frame("Never shown");
        Dialog held = new Dialog(owner, "Held");
        expect(Window.getWindows(), owner, anchor, cold, held);
        show(owner);
        show(anchor);
        show(held);
        create();
        WeakReference<Window> hidden = hidden(anchor);
        collect();
        Window w = hidden.get();
        if (w == null || w.isVisible() || !w.isDisplayable())
            throw new AssertionError("hidden peer lost");
        if (held.isDisplayable()) throw new AssertionError("child peer");
        expect(Window.getWindows(), owner, anchor, cold, held, w);
        expect(Window.getOwnerlessWindows(), owner, anchor, cold);
        expect(Frame.getFrames(), owner, anchor, cold);
        expect(owner.getOwnedWindows(), held);
        expect(anchor.getOwnedWindows(), w);
        show(held);
        if (!held.isShowing() || !owner.isDisplayable()) throw new AssertionError("reopen");
        expect(Window.getWindows(), owner, anchor, cold, held, w);
        owner.dispose();
        w.dispose();
        anchor.setSize(290, 120);
        anchor.add(new Label("Weak frames OK"));
        anchor.addWindowListener(new WindowAdapter() {
            public void windowClosing(WindowEvent event) { anchor.dispose(); }
        });
        anchor.validate();
    }
}
