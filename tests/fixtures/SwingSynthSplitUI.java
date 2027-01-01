import javax.swing.*;
import javax.swing.plaf.basic.BasicSplitPaneUI;
import javax.swing.plaf.metal.MetalSplitPaneUI;
import javax.swing.plaf.nimbus.NimbusLookAndFeel;
import javax.swing.plaf.synth.Region;
import javax.swing.plaf.synth.SynthContext;
import javax.swing.plaf.synth.SynthSplitPaneUI;

public class SwingSynthSplitUI {
    public static void main(String[] args) throws Exception {
        JSplitPane pane = new JSplitPane(JSplitPane.VERTICAL_SPLIT, true, new JPanel(), new JPanel());
        System.out.println(BasicSplitPaneUI.createUI(pane).getClass()==BasicSplitPaneUI.class);
        System.out.println(MetalSplitPaneUI.createUI(pane).getClass()==MetalSplitPaneUI.class);
        UIManager.setLookAndFeel(new NimbusLookAndFeel());
        SynthSplitPaneUI ui = (SynthSplitPaneUI)SynthSplitPaneUI.createUI(pane);
        pane.setUI(ui);
        SynthContext ctx = ui.getContext(pane);
        System.out.println((ctx.getComponent()==pane)+"/"+(ctx.getRegion()==Region.SPLIT_PANE)+"/"+(ctx.getStyle()!=null));
        System.out.println(ui.getOrientation()+"/"+ui.isContinuousLayout()+"/"+(ui.getDivider().getBasicSplitPaneUI()==ui));
        pane.setUI(null);
        System.out.println(ui.getSplitPane()==null);
    }
}
