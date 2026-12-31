<!-- SPDX-License-Identifier: Apache-2.0 -->
# Supplemental JUnit 5 tests

The tests in this Maven module are original work under the [Apache License 2.0](LICENSE).
Run them with JDK 25 from the repository root.

```sh
tools/low-load mvn -f java/pom.xml -pl others test
tools/low-load mvn -f java/pom.xml -pl others test -Dtest=JdbcReadTest,JdbcMutationTest
```

## What runs by default

The behavior tests check results, state transitions, exceptions and callbacks.
For example, the JDBC tests create in-memory H2 databases, the compression
tests decode data with and without a matching dictionary, and the JDK compiler
tests analyze a small source unit in memory. The file tests use a temporary
directory on a filesystem supporting hard links and symbolic links.

Jakarta tests use the API and providers bundled with GlassFish Embedded 8.0.0.
REST client tests intercept requests before transport. Servlet wrapper and
JNDI tests use local test doubles to observe the arguments sent to the provider.
These tests cover delegation. They do not exercise a deployed application,
a live directory service or a remote HTTP endpoint.

CdiAnnotationValueTest constructs the Weld translator's internal annotation
builder directly for cases that do not require a BeanManager. One test records
a provider defect observed in GlassFish 8.0.0. Passing an AnnotationInfo array
loses its component type and an attempt to read the nested array raises a
DefinitionException caused by a ClassCastException. A passing reproduction
confirms this problem is present. The independent typed-array case checks a
successful round trip. Revisit the reproduction when updating Weld.

ConstantValueTest checks 3,543 public constant and enum values against
[constants.tsv](src/test/resources/others/constants.tsv).
It reads the values through reflection to avoid compiler inlining. Count these
cases separately from method behavior.

## Finding remaining work

The [supplemental evidence archive](../../docs/api-audit/others.zip) contains
one UTF-8 tab-separated row per ID from gaps.tsv in the
[original API audit](../../docs/api-audit/README.md). Join on id. The level
column retains the original assessment. Filter it to none and indirect to
select the 16,140 declarations without direct use in the original tests.

The additional_evidence column records one example from this module per ID.
Method and field references use the declaring type, member name and JVM
descriptor resolved by javac. A member-reference associates a type with a
reference to one of its members. A value-check identifies a runtime constant
check when there is no direct field reference. Pending means the scan found
none of these. The file and line columns locate the example under
[src/test/java/others](src/test/java/others). The context column distinguishes
references inside assertions from other uses, including setup and helpers.
A reference alone cannot establish execution or full behavioral coverage.
