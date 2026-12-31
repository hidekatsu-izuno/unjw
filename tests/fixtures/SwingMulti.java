import java.util.Vector;
import javax.swing.*;
import javax.swing.plaf.*;
import javax.swing.plaf.metal.MetalLookAndFeel;
import javax.swing.plaf.multi.*;

public class SwingMulti {
    static class Custom extends MultiPanelUI {
        void append(ComponentUI ui) { uis.addElement(ui); }
        void clearVector() { uis = null; }
    }

    static class Auxiliary extends MetalLookAndFeel {
        final PanelUI panel = new PanelUI() {};
        final LabelUI label = new LabelUI() {};
        final SeparatorUI separator = new SeparatorUI() {};
        final ToolTipUI tip = new ToolTipUI() {};
        public UIDefaults getDefaults() {
            return new UIDefaults() {
                public ComponentUI getUI(JComponent c) {
                    if (c instanceof JPanel) return panel;
                    if (c instanceof JLabel) return label;
                    if (c instanceof JSeparator) return separator;
                    if (c instanceof JToolTip) return tip;
                    return null;
                }
            };
        }
    }

    public static void main(String[] args) throws Exception {
        UIManager.setLookAndFeel(new MetalLookAndFeel());
        UIDefaults table = new MultiLookAndFeel().getDefaults();
        System.out.println(table.size() + " " + table.get("RadioButtonUI") + " " + table.get("TextAreaUI"));
        Custom custom = new Custom();
        System.out.println(custom.getUIs() == null);
        System.out.println(new MultiTableUI().getUIs() == null);
        System.out.println(new MultiSpinnerUI().getUIs() == null);
        Auxiliary a = new Auxiliary();
        Auxiliary b = new Auxiliary();
        custom.append(a.panel);
        ComponentUI[] copy = custom.getUIs();
        copy[0] = null;
        System.out.println(custom.getUIs()[0] == a.panel);
        custom.clearVector();
        System.out.println(custom.getUIs().length);
        JPanel p = new JPanel();
        System.out.println(MultiPanelUI.createUI(p) instanceof MultiPanelUI);
        UIManager.addAuxiliaryLookAndFeel(a);
        UIManager.addAuxiliaryLookAndFeel(b);
        p.updateUI();
        ComponentUI[] uis = ((MultiPanelUI)p.getUI()).getUIs();
        System.out.println(uis.length + " " + (uis[1] == a.panel) + " " + (uis[2] == b.panel));
        System.out.println(((MultiLabelUI)new JLabel().getUI()).getUIs()[1] == a.label);
        System.out.println(((MultiToolTipUI)p.createToolTip().getUI()).getUIs()[2] == b.tip);
        System.out.println(((MultiSeparatorUI)new JSeparator().getUI()).getUIs()[2] == b.separator);
        System.out.println(new JButton().getUI() instanceof MultiButtonUI);
        UIManager.removeAuxiliaryLookAndFeel(a);
        Vector<ComponentUI> v = new Vector<>();
        MultiPanelUI wrapper = new MultiPanelUI();
        System.out.println(MultiLookAndFeel.createUIs(wrapper, v, p) == wrapper);
        System.out.println(v.size() + " " + (v.elementAt(1) == b.panel));
        UIManager.removeAuxiliaryLookAndFeel(b);
        p.updateUI();
        System.out.println(p.getUI() instanceof MultiPanelUI);
    }
}
