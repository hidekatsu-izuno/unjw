import javax.swing.*;

public class SwingVerify {
    static class Check extends InputVerifier {
        int calls;
        public boolean verify(JComponent input) {calls++; return input.isEnabled();}
        public boolean verifyTarget(JComponent target) {calls += 10; return target.isEnabled();}
    }
    public static void main(String[] args) {
        JPanel source = new JPanel(), target = new JPanel();
        Check check = new Check();
        source.setInputVerifier(check);
        System.out.println(source.getInputVerifier() == check);
        System.out.println(target.getVerifyInputWhenFocusTarget());
        target.setVerifyInputWhenFocusTarget(false);
        System.out.println(target.getVerifyInputWhenFocusTarget());
        System.out.println(target.isRequestFocusEnabled());
        target.setRequestFocusEnabled(false);
        System.out.println(target.isRequestFocusEnabled());
        System.out.println(check.shouldYieldFocus(source,target) + "/" + check.calls);
        target.setEnabled(false);
        System.out.println(check.shouldYieldFocus(source,target) + "/" + check.calls);
        source.setEnabled(false);
        System.out.println(check.shouldYieldFocus(source,target) + "/" + check.calls);
        source.setInputVerifier(null);
        System.out.println(source.getInputVerifier() == null);
    }
}
