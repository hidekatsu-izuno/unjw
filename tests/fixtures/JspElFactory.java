import jakarta.el.*;

public class JspElFactory extends ExpressionFactory {
    private int calls;

    public <T> T coerceToType(Object value, Class<T> type) { return type.cast(value); }
    public ValueExpression createValueExpression(ELContext context, String text, Class<?> type) {
        if (context == null) throw new AssertionError("no page context");
        return new Expression(context, text, ++calls);
    }
    public ValueExpression createValueExpression(Object value, Class<?> type) {
        throw new AssertionError("literal");
    }
    public MethodExpression createMethodExpression(ELContext context, String text,
            Class<?> type, Class<?>[] parameters) { throw new AssertionError("method"); }

    static class Expression extends ValueExpression {
        final ELContext owner;
        final String text;
        final int number;

        Expression(ELContext owner, String text, int number) {
            this.owner = owner;
            this.text = text;
            this.number = number;
        }
        @SuppressWarnings("unchecked")
        public <T> T getValue(ELContext context) {
            if (context != owner) throw new AssertionError("different context");
            if (text.equals("#{paramValues.q}")) return (T) new String[]{"first", "second"};
            return (T) (number + ":" + text);
        }
        public void setValue(ELContext context, Object value) { throw new UnsupportedOperationException(); }
        public boolean isReadOnly(ELContext context) { return true; }
        public Class<?> getType(ELContext context) { return Object.class; }
        public Class<?> getExpectedType() { return Object.class; }
        public String getExpressionString() { return text; }
        public boolean isLiteralText() { return false; }
        public int hashCode() { return text.hashCode(); }
        public boolean equals(Object value) { return value == this; }
    }
}
