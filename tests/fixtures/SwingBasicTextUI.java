import javax.swing.*;
import javax.swing.plaf.basic.*;
import javax.swing.text.*;

public class SwingBasicTextUI {
    static class AreaUI extends BasicTextAreaUI {
        void show(JTextArea area) {
            System.out.println(getPropertyPrefix() + ":" + (getComponent() == area));
            View root = getRootView(area);
            View view = root.getView(0);
            System.out.println(root.getViewCount() + ":" + (view.getParent() == root)
                    + ":" + (root.getContainer() == area) + ":" + (root.getDocument() == area.getDocument()));
            System.out.println((view instanceof PlainView) + ":" + (view instanceof WrappedPlainView));
            System.out.println(root.getStartOffset() + "-" + root.getEndOffset());
            System.out.println(getBaselineResizeBehavior(area));
        }
    }
    static class FieldUI extends BasicTextFieldUI {
        void show(JTextField field) {
            System.out.println(getPropertyPrefix() + ":" + (getComponent() == field));
            System.out.println(getRootView(field).getView(0) instanceof FieldView);
            System.out.println(getBaselineResizeBehavior(field));
        }
    }
    public static void main(String[] args) throws Exception {
        JTextField field = new JTextField("hello");
        Element line = field.getDocument().getDefaultRootElement();
        System.out.println(BasicTextFieldUI.createUI(field) instanceof BasicTextFieldUI);
        System.out.println(BasicFormattedTextFieldUI.createUI(null) instanceof BasicTextFieldUI);
        System.out.println(BasicPasswordFieldUI.createUI(null) instanceof BasicTextFieldUI);
        System.out.println(BasicTextAreaUI.createUI(null) instanceof BasicTextAreaUI);
        System.out.println(BasicEditorPaneUI.createUI(null) instanceof BasicEditorPaneUI);
        System.out.println(BasicTextPaneUI.createUI(null) instanceof BasicEditorPaneUI);
        System.out.println(new BasicFormattedTextFieldUI().create(line) instanceof FieldView);
        System.out.println(new BasicPasswordFieldUI().create(line) instanceof PasswordView);
        FieldUI ui = new FieldUI();
        field.setUI(ui);
        ui.show(field);

        JTextArea area = new JTextArea("one\ntwo");
        AreaUI a = new AreaUI();
        System.out.println(a.create(area.getDocument().getDefaultRootElement()) == null);
        area.setUI(a);
        a.show(area);
        area.setSize(180, 70);
        java.awt.Rectangle r = a.modelToView(area, 4, Position.Bias.Forward);
        System.out.println(a.viewToModel(area, r.getLocation()));
        System.out.println(a.getPreferredSize(area).height > 0);
        area.setLineWrap(true);
        area.setWrapStyleWord(true);
        AreaUI wrapped = new AreaUI();
        area.setUI(wrapped);
        wrapped.show(area);
        System.out.println(a.getRootView(area).getView(0) == null);
        JEditorPane pane = new JEditorPane();
        BasicEditorPaneUI editor = new BasicEditorPaneUI();
        pane.setUI(editor);
        System.out.println(editor.getEditorKit(null) == pane.getEditorKit());
        System.out.println(editor.getRootView(pane).getView(0) instanceof WrappedPlainView);
        JTextPane rich = new JTextPane();
        BasicTextPaneUI styled = new BasicTextPaneUI();
        rich.setUI(styled);
        System.out.println(styled.getEditorKit(null) == rich.getEditorKit());
        System.out.println(styled.getRootView(rich).getView(0) instanceof BoxView);
    }
}
