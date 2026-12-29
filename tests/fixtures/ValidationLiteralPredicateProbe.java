import jakarta.validation.Validation;
import jakarta.validation.constraints.Null;

public class ValidationLiteralPredicateProbe {
    public static class Entry {
        String text;
        Boolean visible;
        String calls = "";
        public String getText() { calls += "t"; return text; }
        public Boolean getVisible() { calls += "v"; return visible; }
    }

    @Null(message="${null == validatedValue.text}|${null ne validatedValue.visible}"
        + "|${'yes' eq validatedValue.text}|${'no' != validatedValue.text}"
        + "|${true == validatedValue.visible}|${false ne validatedValue.visible}"
        + "|${empty(validatedValue.text)}|${not(empty(validatedValue.text))}"
        + "|${null == validatedValue.text or 'yes' == validatedValue.text ? 'match':'miss'}"
        + "|${true eq true}|${null != null}|${'apples' eq 'pears'}"
        + "|${'same' == 'same'}|${'10' lt '2'}"
        + "|${'yes' lt validatedValue.text}|${validatedValue.text >= 'yes'}"
        + "|${'🌳' lt 'Ｘ'}|${'Ｘ' gt validatedValue.text}")
    Entry entry = new Entry();

    static class Escaped {
        @Null(message="${'it\\'s fine'}|${\"say \\\"yes\\\"\"}|${'a\\'b' == 'a\\'b'}"
            + "|${validatedValue['can\\'t'] == 'yes' ? 'it\\'s true' : 'no'}"
            + "|${empty ''}/${empty ' '}/${empty(null)}/${empty 0}/${empty false}"
            + "|${null ? 'wrong' : 'right'}/${not null}"
            + "|${formatter.format('it\\'s %s', 'a\\'b')}|${'🌳\\'s' += '!'}")
        java.util.Map<String,String> escaped = java.util.Map.of("can't", "yes");
    }

    public static void main(String[] args) {
        try (var factory = Validation.buildDefaultValidatorFactory()) {
            var validator = factory.getValidator();
            var bean = new ValidationLiteralPredicateProbe();
            for (var violation : validator.validate(new Escaped()))
                System.out.println(violation.getMessage());
            for (String text : new String[]{null, "", "yes", "no", "🌳"}) {
                bean.entry.text = text;
                bean.entry.visible = text == null ? null : Boolean.valueOf(text.equals("yes"));
                bean.entry.calls = "";
                for (var violation : validator.validate(bean))
                    System.out.println(violation.getMessage() + "/" + bean.entry.calls);
            }
        }
    }
}
