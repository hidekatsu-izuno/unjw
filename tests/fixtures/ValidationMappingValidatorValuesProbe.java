package example;

import jakarta.validation.*;
import jakarta.validation.constraints.*;
import java.io.ByteArrayInputStream;
import java.nio.charset.StandardCharsets;
import java.util.*;

public class ValidationMappingValidatorValuesProbe {
    public static class Input {
        public String minInput = "1";
        public String maxInput = "1";
        public String digitsInput = "1";
        public String decimalminInput = "1";
        public String decimalmaxInput = "1";
        public String patternInput = "1";
        public String emailInput = "1";
    }

    static final List<String> seen = new ArrayList<>();
    public static class ReadMin implements ConstraintValidator<Min, String> {
        private String captured;
        public void initialize(Min rule) {
            captured = "Min/" + rule.value();
        }
        public boolean isValid(String value, ConstraintValidatorContext ctx) {
            seen.add(captured);
            return false;
        }
    }
    public static class ReadMax implements ConstraintValidator<Max, String> {
        private String captured;
        public void initialize(Max rule) {
            captured = "Max/" + rule.value();
        }
        public boolean isValid(String value, ConstraintValidatorContext ctx) {
            seen.add(captured);
            return false;
        }
    }
    public static class ReadDigits implements ConstraintValidator<Digits, String> {
        private String captured;
        public void initialize(Digits rule) {
            captured = "Digits/" + rule.integer() + "/" + rule.fraction();
        }
        public boolean isValid(String value, ConstraintValidatorContext ctx) {
            seen.add(captured);
            return false;
        }
    }
    public static class ReadDecimalMin implements ConstraintValidator<DecimalMin, String> {
        private String captured;
        public void initialize(DecimalMin rule) {
            captured = "DecimalMin/" + rule.value() + "/" + rule.inclusive();
        }
        public boolean isValid(String value, ConstraintValidatorContext ctx) {
            seen.add(captured);
            return false;
        }
    }
    public static class ReadDecimalMax implements ConstraintValidator<DecimalMax, String> {
        private String captured;
        public void initialize(DecimalMax rule) {
            captured = "DecimalMax/" + rule.value() + "/" + rule.inclusive();
        }
        public boolean isValid(String value, ConstraintValidatorContext ctx) {
            seen.add(captured);
            return false;
        }
    }
    public static class ReadPattern implements ConstraintValidator<Pattern, String> {
        private String captured;
        public void initialize(Pattern rule) {
            captured = "Pattern/" + rule.regexp() + "/" + Arrays.toString(rule.flags());
        }
        public boolean isValid(String value, ConstraintValidatorContext ctx) {
            seen.add(captured);
            return false;
        }
    }
    public static class ReadEmail implements ConstraintValidator<Email, String> {
        private String captured;
        public void initialize(Email rule) {
            captured = "Email/" + rule.regexp() + "/" + Arrays.toString(rule.flags());
        }
        public boolean isValid(String value, ConstraintValidatorContext ctx) {
            seen.add(captured);
            return false;
        }
    }

    static ValidatorFactory factory(long limit, int digits, String decimal, boolean inclusive,
                                    String pattern, String flag) {
        String xml = """
            <constraint-mappings xmlns="https://jakarta.ee/xml/ns/validation/mapping" version="3.1">
              <bean class="example.ValidationMappingValidatorValuesProbe$Input">
                <field name="minInput">
                  <constraint annotation="jakarta.validation.constraints.Min">
                    <element name="value">%s</element>
                  </constraint>
                </field>
                <field name="maxInput">
                  <constraint annotation="jakarta.validation.constraints.Max">
                    <element name="value">%s</element>
                  </constraint>
                </field>
                <field name="digitsInput">
                  <constraint annotation="jakarta.validation.constraints.Digits">
                    <element name="integer">%s</element>
                    <element name="fraction">%s</element>
                  </constraint>
                </field>
                <field name="decimalminInput">
                  <constraint annotation="jakarta.validation.constraints.DecimalMin">
                    <element name="value">%s</element>
                    <element name="inclusive">%s</element>
                  </constraint>
                </field>
                <field name="decimalmaxInput">
                  <constraint annotation="jakarta.validation.constraints.DecimalMax">
                    <element name="value">%s</element>
                    <element name="inclusive">%s</element>
                  </constraint>
                </field>
                <field name="patternInput">
                  <constraint annotation="jakarta.validation.constraints.Pattern">
                    <element name="regexp">%s</element>
                    <element name="flags"><value>%s</value></element>
                  </constraint>
                </field>
                <field name="emailInput">
                  <constraint annotation="jakarta.validation.constraints.Email">
                    <element name="regexp">%s</element>
                    <element name="flags"><value>%s</value></element>
                  </constraint>
                </field>
              </bean>
              <constraint-definition annotation="jakarta.validation.constraints.Min">
                <validated-by include-existing-validators="false">
                  <value>example.ValidationMappingValidatorValuesProbe$ReadMin</value>
                </validated-by>
              </constraint-definition>
              <constraint-definition annotation="jakarta.validation.constraints.Max">
                <validated-by include-existing-validators="false">
                  <value>example.ValidationMappingValidatorValuesProbe$ReadMax</value>
                </validated-by>
              </constraint-definition>
              <constraint-definition annotation="jakarta.validation.constraints.Digits">
                <validated-by include-existing-validators="false">
                  <value>example.ValidationMappingValidatorValuesProbe$ReadDigits</value>
                </validated-by>
              </constraint-definition>
              <constraint-definition annotation="jakarta.validation.constraints.DecimalMin">
                <validated-by include-existing-validators="false">
                  <value>example.ValidationMappingValidatorValuesProbe$ReadDecimalMin</value>
                </validated-by>
              </constraint-definition>
              <constraint-definition annotation="jakarta.validation.constraints.DecimalMax">
                <validated-by include-existing-validators="false">
                  <value>example.ValidationMappingValidatorValuesProbe$ReadDecimalMax</value>
                </validated-by>
              </constraint-definition>
              <constraint-definition annotation="jakarta.validation.constraints.Pattern">
                <validated-by include-existing-validators="false">
                  <value>example.ValidationMappingValidatorValuesProbe$ReadPattern</value>
                </validated-by>
              </constraint-definition>
              <constraint-definition annotation="jakarta.validation.constraints.Email">
                <validated-by include-existing-validators="false">
                  <value>example.ValidationMappingValidatorValuesProbe$ReadEmail</value>
                </validated-by>
              </constraint-definition>
            </constraint-mappings>
            """.formatted(limit, limit, digits, digits, decimal, inclusive, decimal, inclusive,
                          pattern, flag, pattern, flag);
        return Validation.byDefaultProvider().configure().addMapping(
                new ByteArrayInputStream(xml.getBytes(StandardCharsets.UTF_8))).buildValidatorFactory();
    }

    public static void main(String[] args) {
        long first = 4294967297L + args.length;
        try (var a = factory(first, 1, "1.2300", false, "ab.*", "CASE_INSENSITIVE");
             var b = factory(-first, 3, "2.0E+3", true, "xy.*", "MULTILINE")) {
            for (var f : new ValidatorFactory[]{a, b, a}) {
                seen.clear();
                var failures = f.getValidator().validate(new Input());
                if (failures.size() != 7) throw new AssertionError(failures.size());
                Collections.sort(seen);
                for (String item : seen) System.out.println(item);
            }
        }
    }
}
