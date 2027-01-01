import javax.swing.*;
import javax.swing.plaf.basic.*;
import javax.swing.plaf.metal.*;

public class SwingInternalFrameUI {
    static class Delegate extends BasicInternalFrameUI {
        String order = "";
        Delegate(JInternalFrame frame) { super(frame); }
        protected void installDefaults() { order += "D"; super.installDefaults(); }
        protected void installListeners() { order += "L"; super.installListeners(); }
        protected void installComponents() { order += "C"; super.installComponents(); }
        protected void installKeyboardActions() { order += "K"; super.installKeyboardActions(); }
        protected void uninstallDefaults() { order += "d"; super.uninstallDefaults(); }
        protected void uninstallListeners() { order += "l"; super.uninstallListeners(); }
        protected void uninstallComponents() { order += "c"; super.uninstallComponents(); }
        protected void uninstallKeyboardActions() { order += "k"; super.uninstallKeyboardActions(); }
        void check() {
            System.out.println(order + "/" + (frame != null) + "/" + (titlePane != null)
                + "/" + (borderListener != null) + "/" + (propertyChangeListener != null));
            System.out.println((getNorthPane() instanceof BasicInternalFrameTitlePane) + "/"
                + (getSouthPane() == null) + "/" + (getEastPane() == null) + "/" + (getWestPane() == null));
        }
    }
    public static void main(String[] args) {
        JInternalFrame frame = new JInternalFrame("Testing", true,true,true,true);
        System.out.println(frame.getUI().getClass().getName());
        Delegate ui = new Delegate(frame);
        frame.setUI(ui);
        ui.check();
        System.out.println(frame.getActionMap().get("showSystemMenu") != null);
        System.out.println(ui.getNorthPane().getParent() == frame);
        frame.setUI(new MetalInternalFrameUI(frame));
        ui.check();
        MetalInternalFrameUI metal = (MetalInternalFrameUI)frame.getUI();
        System.out.println(metal.getNorthPane() instanceof MetalInternalFrameTitlePane);
        System.out.println(metal.getNorthPane().getComponentCount());
        metal.setPalette(true);
        System.out.println(metal.getNorthPane().getComponentCount());
        metal.setPalette(false);
        System.out.println(metal.getNorthPane().getComponentCount());
    }
}
