# Local development

On Linux and WSL, run builds, tests and application comparisons through
`tools/low-load` from this checkout. It schedules at most two jobs across sessions,
with up to four logical CPUs in the primary slot and two in the test slot.
Use plain `tools/low-load cargo build|check|test ...` for Cargo. Leave Cargo's
single build job and the test thread limit to the wrapper.

Use `tools/low-load --test OUTPUT_KEY COMMAND ...` only for independent
tests with no build or shared writes. Use the same key for the same outputs
across sessions. Use `cli` for independent tests reading `target/debug/unjw`
with isolated outputs. Two readers can run together. Use `cli:OUTPUT_KEY`
to serialize readers with the same named outputs. Both forms exclude Cargo
rebuilds. Keep mixed commands, shared writers and size measurements
exclusive (the default for other commands). For long JUnit runs, use
`tools/low-load --each-test OUTPUT_KEY CLASS_LIST COMMAND ...` at top level.
It appends each nonempty line as one argument and releases the slot between
classes. Do not wrap the whole loop in another low-load command.

Batch changes before rebuilding, reuse the CLI and run focused
comparisons sequentially. Source inspection and editing may proceed in parallel.
Use the shared target/debug/unjw directly. Avoid accumulating per-run
CLI copies, new Cargo profiles and separate target directories. If low-load
reports insufficient disk space, leave heavy commands stopped until the
affected volume has enough space. Do not bypass the check.

Keep native size comparisons out of routine builds and functional checks.
Only run `tools/measure-native-size` for a specific size investigation.
Choose a single relevant fixture unless a full comparison is required.

```sh
tools/low-load cargo build --offline --locked --bin unjw
tools/low-load --test cli bash tests/compare-agent-classes.sh
tools/low-load --test scheduler-self-check bash tests/check-low-load.sh
```
