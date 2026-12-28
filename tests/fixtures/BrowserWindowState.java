package demo;

import java.awt.*;
import java.awt.event.*;

public class BrowserWindowState extends WindowAdapter {
    private final Frame frame = new Frame("Window state");
    private final Label status = new Label("Waiting");
    private int icons, restores;

    public static void main(String[] args) { new BrowserWindowState().open(); }

    private void open() {
        if (frame.isDisplayable() || frame.isUndecorated() || frame.getOpacity() != 1f)
            throw new AssertionError();
        try {
            frame.setOpacity(.5f);
            throw new AssertionError();
        } catch (IllegalComponentStateException expected) {}
        Frame bare = new Frame("Tool palette", null);
        if (bare.getType() != Window.Type.NORMAL) throw new AssertionError();
        bare.setType(Window.Type.UTILITY);
        try {
            bare.setType(null);
            throw new AssertionError();
        } catch (IllegalArgumentException expected) {}
        bare.setUndecorated(true);
        bare.setFocusableWindowState(false);
        bare.setOpacity(.75f);
        try {
            bare.setOpacity(1.1f);
            throw new AssertionError();
        } catch (IllegalArgumentException expected) {}
        try {
            bare.setUndecorated(false);
            throw new AssertionError();
        } catch (IllegalComponentStateException expected) {}
        bare.setLayout(new FlowLayout());
        Button dismiss = new Button("Dismiss palette");
        dismiss.addActionListener(e -> {
            bare.dispose();
            // JDK-8024487
            Frame auxiliary = new Frame("Unfocusable");
            auxiliary.setFocusableWindowState(false);
            auxiliary.setBounds(620, 390, 250, 150);
            auxiliary.setVisible(true);
        });
        bare.add(dismiss);
        if (bare.isLocationByPlatform()) throw new AssertionError("default placement");
        bare.setLocationByPlatform(true);
        bare.setSize(250, 100);
        if (!bare.isLocationByPlatform()) throw new AssertionError("resize");
        bare.pack();
        if (!bare.isLocationByPlatform()) throw new AssertionError("pack");
        bare.setLocation(new Point(0, 0));
        if (bare.isLocationByPlatform()) throw new AssertionError("explicit location");
        bare.setLocationByPlatform(true);
        bare.setLocationRelativeTo(null);
        if (bare.isLocationByPlatform()) throw new AssertionError("relative location");
        bare.setLocationByPlatform(true);
        try {
            bare.setType(Window.Type.POPUP);
            throw new AssertionError();
        } catch (IllegalComponentStateException expected) {}
        if (bare.getType() != Window.Type.UTILITY) throw new AssertionError();
        if (!bare.isDisplayable() || !dismiss.isDisplayable() || dismiss.isShowing()) throw new AssertionError();
        try {
            bare.setUndecorated(true);
            throw new AssertionError();
        } catch (IllegalComponentStateException expected) {}
        bare.setBounds(560, 30, 210, 90);
        if (bare.isLocationByPlatform()) throw new AssertionError("explicit bounds");
        GraphicsEnvironment env = GraphicsEnvironment.getLocalGraphicsEnvironment();
        GraphicsDevice screen = env.getDefaultScreenDevice();
        GraphicsConfiguration config = screen.getDefaultConfiguration();
        Dimension screenSize = Toolkit.getDefaultToolkit().getScreenSize();
        Rectangle viewport = new Rectangle(0, 0, screenSize.width, screenSize.height);
        if (screenSize.width <= 0 || screenSize.height <= 0 || env.isHeadlessInstance() || screen.getType() != GraphicsDevice.TYPE_RASTER_SCREEN
                || env.getScreenDevices()[0] != screen || config.getDevice() != screen
                || !config.getBounds().equals(viewport) || !env.getMaximumWindowBounds().equals(viewport)
                || !env.getCenterPoint().equals(new Point(screenSize.width / 2, screenSize.height / 2))
                || screen.getDisplayMode().getWidth() != screenSize.width
                || screen.getDisplayModes()[0].getHeight() != screenSize.height
                || !screen.isWindowTranslucencySupported(GraphicsDevice.WindowTranslucency.TRANSLUCENT)
                || config.getBufferCapabilities().isPageFlipping()
                || bare.getGraphicsConfiguration() != config || dismiss.getGraphicsConfiguration() != config)
            throw new AssertionError("browser screen");
        Rectangle saved = bare.getBounds();
        screen.setFullScreenWindow(bare);
        if (screen.getFullScreenWindow() != bare || !bare.getBounds().equals(viewport)
                || bare.getOpacity() != 1 || !bare.isVisible()) throw new AssertionError("full screen");
        screen.setFullScreenWindow(null);
        if (!saved.equals(bare.getBounds()) || screen.getFullScreenWindow() != null)
            throw new AssertionError("window restore");
        int[] transitions = new int[2];
        ComponentAdapter visibility = new ComponentAdapter() {
            public void componentShown(ComponentEvent e) { transitions[0]++; }
            public void componentHidden(ComponentEvent e) { transitions[1]++; }
        };
        bare.addComponentListener(visibility);
        bare.setVisible(true);
        bare.hide();
        bare.hide();
        bare.show(true);
        bare.setVisible(false);
        bare.removeComponentListener(visibility);
        if (transitions[0] != 1 || transitions[1] != 2) throw new AssertionError("visibility");
        if (!bare.isDisplayable() || dismiss.isShowing()) throw new AssertionError();
        bare.dispose();
        if (bare.isDisplayable() || dismiss.isDisplayable()) throw new AssertionError();
        bare.setType(Window.Type.POPUP);
        if (bare.getType() != Window.Type.POPUP) throw new AssertionError();
        bare.setOpacity(1);
        bare.setUndecorated(false);
        bare.setUndecorated(true);
        bare.setOpacity(.75f);
        Window child = new Window(frame, config);
        child.getAccessibleContext().setAccessibleName("Overlay");
        child.setBounds(560, 140, 210, 70);
        child.setOpacity(.5f);
        Label overlayText = new Label("Overlay text");
        child.add(overlayText);
        if (!child.getFocusableWindowState() || child.isFocusableWindow())
            throw new AssertionError("hidden owner");
        Toolkit toolkit = Toolkit.getDefaultToolkit();
        for (Dialog.ModalityType mode : Dialog.ModalityType.values()) {
            boolean supported = mode == Dialog.ModalityType.MODELESS || mode == Dialog.ModalityType.APPLICATION_MODAL;
            if (toolkit.isModalityTypeSupported(mode) != supported) throw new AssertionError(mode);
        }
        for (Dialog.ModalExclusionType mode : Dialog.ModalExclusionType.values()) {
            if (toolkit.isModalExclusionTypeSupported(mode) != (mode == Dialog.ModalExclusionType.NO_EXCLUDE))
                throw new AssertionError(mode);
            child.setModalExclusionType(mode);
            if (child.getModalExclusionType() != Dialog.ModalExclusionType.NO_EXCLUDE) throw new AssertionError();
        }
        Dialog dialog = new Dialog(frame, "Notice", Dialog.DEFAULT_MODALITY_TYPE, config);
        if (child.getGraphicsConfiguration() != config || dialog.getGraphicsConfiguration() != config)
            throw new AssertionError("window configuration");
        if (!dialog.isModal() || dialog.getModalityType() != Dialog.ModalityType.APPLICATION_MODAL)
            throw new AssertionError();
        dialog.setModalityType(Dialog.ModalityType.DOCUMENT_MODAL);
        if (dialog.isModal()) throw new AssertionError();
        dialog.setModal(true);
        if (dialog.getModalityType() != Dialog.DEFAULT_MODALITY_TYPE) throw new AssertionError();
        dialog.setModalityType(null);
        if (dialog.getModalityType() != Dialog.ModalityType.MODELESS) throw new AssertionError();
        dialog.setUndecorated(true);
        dialog.setOpacity(.875f);
        dialog.setBounds(560, 230, 210, 85);
        dialog.add(new Label("Alert"));
        if (child.getParent() != frame || child.getOwner() != frame || child.getOpacity() != .5f ||
                !dialog.isUndecorated() || bare.getOpacity() != .75f) throw new AssertionError();
        Window nested = new Window(child);
        frame.setAlwaysOnTop(true);
        if (!child.isAlwaysOnTop() || !nested.isAlwaysOnTop() || !dialog.isAlwaysOnTop()
                || bare.isAlwaysOnTop()) throw new AssertionError();
        frame.toBack();
        if (child.isAlwaysOnTop() || nested.isAlwaysOnTop() || dialog.isAlwaysOnTop())
            throw new AssertionError();
        frame.setLocationByPlatform(true);
        frame.setVisible(false);
        if (frame.isLocationByPlatform()) throw new AssertionError("hidden");
        frame.setLayout(new FlowLayout());
        frame.setBounds(90, 70, 200, 180);
        frame.setMinimumSize(new Dimension(320, 150));
        if (!frame.getBounds().equals(new Rectangle(90, 70, 320, 180)))
            throw new AssertionError("minimum must enlarge an existing window");
        frame.setSize(410, 40);
        if (!frame.getSize().equals(new Dimension(410, 150))) throw new AssertionError("size");
        frame.setBounds(20, 30, 50, 60);
        if (!frame.getBounds().equals(new Rectangle(20, 30, 320, 150))) throw new AssertionError("bounds");
        frame.setMinimumSize(null);
        frame.setSize(200, 100);
        if (frame.getWidth() != 200 || frame.getHeight() != 100) throw new AssertionError("clear minimum");
        frame.setBounds(90, 70, 420, 180);
        frame.setMinimumSize(new Dimension(320, 150));
        if (frame.getMaximizedBounds() != null) throw new AssertionError("default maximized bounds");
        frame.setExtendedState(Frame.MAXIMIZED_HORIZ);
        frame.setState(Frame.ICONIFIED);
        if (frame.getExtendedState() != (Frame.MAXIMIZED_HORIZ | Frame.ICONIFIED))
            throw new AssertionError();
        frame.setState(Frame.NORMAL);
        if (frame.getExtendedState() != Frame.MAXIMIZED_HORIZ) throw new AssertionError();
        frame.setExtendedState(Frame.NORMAL);
        frame.addWindowListener(this);
        frame.addWindowStateListener(this);
        WindowStateListener[] copy = frame.getWindowStateListeners();
        copy[0] = null;
        if (frame.getWindowStateListeners()[0] != this) throw new AssertionError();
        frame.removeWindowStateListener(this);
        if (frame.getWindowStateListeners().length != 0) throw new AssertionError();
        frame.addWindowStateListener(this);
        Button width = new Button("Full width");
        width.addActionListener(e -> frame.setExtendedState(Frame.MAXIMIZED_HORIZ));
        Button size = new Button("Size");
        size.addActionListener(e -> status.setText(frame.getWidth() + "x" + frame.getHeight()));
        Button lock = new Button("Toggle resize");
        lock.addActionListener(e -> frame.setResizable(!frame.isResizable()));
        frame.add(width);
        frame.add(size);
        frame.add(lock);
        Button center = new Button("Center");
        center.addActionListener(e -> frame.setLocationRelativeTo(null));
        frame.add(center);
        Button bounds = new Button("Bounds");
        bounds.addActionListener(e -> status.setText(frame.getX() + "," + frame.getY() + " "
                + frame.getWidth() + "x" + frame.getHeight()));
        frame.add(bounds);
        Button show = new Button("Palettes");
        show.addActionListener(e -> {
            bare.setVisible(true);
            child.setVisible(true);
            dialog.setLocationByPlatform(true);
            dialog.setVisible(true);
            if (dialog.isLocationByPlatform() || dialog.getX() != 72 || dialog.getY() != 72)
                throw new AssertionError("dialog cascade");
            dialog.setLocationByPlatform(false);
            try {
                dialog.setLocationByPlatform(true);
                throw new AssertionError("cannot enable while showing");
            } catch (IllegalComponentStateException expected) {}
            if (!dismiss.isShowing() || !dialog.isDisplayable()) throw new AssertionError();
        });
        frame.setIconImage(new java.awt.image.BufferedImage(16, 16, java.awt.image.BufferedImage.TYPE_INT_ARGB));
        if (!child.getIconImages().isEmpty() || !dialog.getIconImages().isEmpty())
            throw new AssertionError("implicit owner icon is not part of child list");
        frame.add(show);
        Button limit = new Button("Limit");
        limit.addActionListener(e -> {
            Rectangle current = frame.getMaximizedBounds();
            if (current == null) {
                Rectangle requested = new Rectangle(35, 25, 710, 440);
                frame.setMaximizedBounds(requested);
                if (frame.getMaximizedBounds() != requested) throw new AssertionError("maximized bounds");
                frame.setExtendedState(Frame.MAXIMIZED_BOTH);
            } else if (current.x == 35) {
                frame.setMaximizedBounds(new Rectangle(32, Integer.MAX_VALUE, 650, 390));
                status.setText("Updated limits");
            } else if (current.x == 32) {
                frame.setMaximizedBounds(new Rectangle(Integer.MAX_VALUE, 40, Integer.MAX_VALUE, 380));
                frame.setExtendedState(Frame.MAXIMIZED_VERT);
            } else {
                frame.setMaximizedBounds(null);
                frame.setExtendedState(Frame.NORMAL);
            }
        });
        frame.add(limit);
        frame.add(status);
        frame.setVisible(true);
        Rectangle overlay = child.getBounds();
        child.setLocationByPlatform(true);
        child.setSize(screenSize);
        child.setVisible(true);
        if (child.getX() != 0 || child.getY() != 0 || child.isLocationByPlatform())
            throw new AssertionError("viewport-sized window");
        if (child.isFocusableWindow()) throw new AssertionError("no traversal target");
        overlayText.setFocusable(true);
        if (!child.isFocusableWindow()) throw new AssertionError("focusable overlay");
        overlayText.setFocusable(false);
        child.setBounds(overlay);
        frame.setVisible(false);
        if (child.isVisible() || !child.isDisplayable()) throw new AssertionError();
        frame.setVisible(true);
        if (!child.isShowing() || dialog.isVisible()) throw new AssertionError();
        child.setVisible(false);
        frame.setVisible(false);
        frame.setVisible(true);
        if (child.isVisible()) throw new AssertionError();
        frame.dispose();
        if (child.isDisplayable() || dialog.isDisplayable() || width.isDisplayable())
            throw new AssertionError();
        frame.setVisible(true);
    }

    public void windowClosing(WindowEvent e) { frame.dispose(); }

    public void windowIconified(WindowEvent e) {
        if (e.getID() != WindowEvent.WINDOW_ICONIFIED || frame.getState() != Frame.ICONIFIED)
            throw new AssertionError();
        icons++;
    }

    public void windowDeiconified(WindowEvent e) {
        if (e.getID() != WindowEvent.WINDOW_DEICONIFIED || frame.getState() != Frame.NORMAL)
            throw new AssertionError();
        restores++;
    }

    public void windowStateChanged(WindowEvent e) {
        if (e.getWindow() != frame || e.getID() != WindowEvent.WINDOW_STATE_CHANGED ||
                e.getNewState() != frame.getExtendedState() || e.getOldState() == e.getNewState())
            throw new AssertionError();
        status.setText(e.getOldState() + " to " + e.getNewState() + " counts " + icons + "/" + restores);
    }
}
