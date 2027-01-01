import java.io.File;
import javax.swing.*;
import javax.swing.plaf.metal.MetalFileChooserUI;

public class SwingChooserControls {
    static class Delegate extends MetalFileChooserUI {
        Delegate(JFileChooser box) { super(box); }
        void controls(JFileChooser box) {
            JButton ok = getApproveButton(box);
            System.out.println((ok == getDefaultButton(box)) + "/" + ok.getText()
                    + "/" + (getButtonPanel().getParent() == getBottomPanel()));
        }
        void describe(JFileChooser box) {
            System.out.println(getMinimumSize(box).width + "/" + getMinimumSize(box).height
                    + "/" + getMaximumSize(box).width);
            System.out.println((getActionMap().get("approveSelection") == getApproveSelectionAction())
                    + "/" + (createList(box) != null) + "/" + (createDetailsView(box) != null));
        }
    }
    static class Chooser extends JFileChooser {
        void install(Delegate delegate) { setUI(delegate); }
    }
    public static void main(String[] args) {
        Chooser box = new Chooser();
        Delegate ui = new Delegate(box);
        box.install(ui);
        box.setApproveButtonText("Choose");
        ui.controls(box);
        box.setControlButtonsAreShown(false);
        ui.controls(box);
        box.setControlButtonsAreShown(true);
        ui.controls(box);
        ui.describe(box);
        JPanel extra = new JPanel();
        box.setAccessory(extra);
        System.out.println(extra.getParent() == ui.getAccessoryPanel());
        box.setAccessory(null);
        System.out.println(extra.getParent() == null);
        ui.setFileName("edited");
        System.out.println(ui.getFileName() + "/" + ui.getDirectoryName());
        box.setSelectedFile(new File("one.tmp"));
        System.out.println(ui.getFileName());
        box.setMultiSelectionEnabled(true);
        box.setSelectedFiles(new File[]{new File("one.tmp"), new File("two words.tmp")});
        System.out.println(ui.getFileName());
    }
}
