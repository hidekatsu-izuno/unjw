# Date style data

Compile both generators with a JDK that supports
`--release 8`. Run both generators on each reference runtime from the repository
root. Set the five home variables to the matching OpenJDK installations.

```bash
work=$(mktemp -d)
javac --release 8 -d "$work" tests/generators/{DateStyleData,TimeNameData}.java
for version in 8 11 17 21 25; do
    home="JAVA${version}_HOME"
    "${!home}/bin/java" -cp "$work" DateStyleData "src/runtime_data/date-styles-$version.tsv" \
        "src/runtime_data/time-styles-$version.tsv"
    "${!home}/bin/java" -cp "$work" TimeNameData "src/runtime_data/date-format-$version.tsv" \
        "src/runtime_data/time-names-$version.tsv"
done
```

The initial tables use Temurin 8u472-b08, 11.0.29+7, 17.0.17+10 and OpenJDK
21.0.2 and 25.0.2. Each UTF-8 row groups the locale tags that share all 24
patterns. After the comma-separated tags, tab-separated columns contain four
date patterns, four time patterns, then sixteen combinations in date-major
order. Each style runs from FULL to SHORT. The last column must match the
short date and time pattern in the corresponding `date-format-*.tsv` table.

The CLI embeds the data. Generating it is independent of building unjw
and running compiled applications.

The `time-styles` and `time-names` files record only the differences between
`java.time` and the existing `java.text` data. Each row stores a locale tag,
a zero-based index, and a replacement value. Style indices use the same order
as the 24 patterns above. Name indices follow the pattern list in
[TimeNameData.java](TimeNameData.java). The Java 8 name table is empty
because no replacements were needed.

## Calendar-specific patterns

For OpenJDK 21.0.2 and 25.0.2, supply a third output path to
`DateStyleData`, for example `"$work/calendar-styles-$version.tsv"`. This
file groups locales by calendar type and their 24 pattern overrides.
An empty column means that the ISO pattern for this locale and style applies.
The four calendars are Buddhist, Japanese, Minguo and Hijrah (Umm al-Qura).

Store the grouped rows in `calendar-styles-releases.tsv` in
`src/runtime_data/date-format.zip` using the flat masks from
`tools/bundle-release-zip.py`. The 8, 11 and 17 inputs are empty.
Keep trailing tab characters because they represent empty overrides.

## Day-period names and intervals

Run the following script through `tools/low-load` on Linux or WSL. The
generator reads OpenJDK's intervals and names for the locales in the date
tables. Only this offline step needs access to JDK internals. The grouped
table is shared by Java 17, 21 and 25. Java 8 and 11 reject the pattern
letter `B`.

```bash
set -eu
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
javac --release 17 -d "$work" tests/generators/{DayPeriodData,CalendarPeriodNames}.java
for version in 17 21 25; do
    home="JAVA${version}_HOME"
    "${!home}/bin/java" -Xmx128m --add-opens java.base/java.time.format=ALL-UNNAMED \
        -cp "$work" DayPeriodData "src/runtime_data/date-format-$version.tsv" \
        "$work/day-period-$version.tsv"
    cut -f1 "src/runtime_data/date-format-$version.tsv" > "$work/$version"
    "${!home}/bin/java" -cp "$work" CalendarPeriodNames "$work/$version" > "$work/labels$version"
done
python3 tests/generators/group_date_labels.py "$work" day-period 17 21 25 |
    python3 tests/generators/index_calendar_periods.py "$work" > "$work/day-period.tsv"
(cd "$work" && zip -q -9 "$OLDPWD/src/runtime_data/runtime-tables.zip" day-period.tsv)
```

The first column groups locale tags by release. The second stores the ten
non-ISO Calendar.AM_PM slots from 2 through 11. Lowercase letters index short
labels in rule order. Uppercase letters index additional labels after the
pipe separator. A dot denotes an empty label and a dash means numeric fallback.
Each successive group of
five columns gives the start and end in minutes, then the short, full and
narrow labels. A leading `~` marks a display-only label whose input maps
to another rule. Equal endpoints denote an exact minute. The end of a range
is exclusive and can wrap past midnight. Rules are stored in matching
order, with more specific periods before overlapping longer periods.

## Calendar era labels

Generate the labels from the same five JDKs and date locale lists as the
style tables. Use `tools/low-load` on Linux or WSL.

```bash
set -eu
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
javac --release 8 -d "$work" tests/generators/CalendarEraData.java
for version in 8 11 17 21 25; do
    home="JAVA${version}_HOME"
    "${!home}/bin/java" -Xmx160m -cp "$work" CalendarEraData \
        "src/runtime_data/date-format-$version.tsv" "$work/calendar-era-$version.tsv"
done
python3 tests/generators/group_date_labels.py "$work" calendar-era 8 11 17 21 25 \
    > "$work/calendar-era.tsv"
python3 tests/generators/pack_calendar_labels.py "$work/calendar-era.tsv"
```

Each row contains the six `TextStyle` labels for each Japanese, Minguo,
Thai Buddhist and Hijrah era in `values()` order. Empty display names are
significant. Java 8 adds 60 columns for the six styles of all ten eras when formatting a date yields different text.
An empty override reuses the corresponding era label.
Next come four chronology names, each checked against all six styles,
and the twelve Hijrah month names for each style. The final twelve columns
give the labels for era zero of application chronologies with the Japanese
and Islamic calendar types. These use the raw calendar era number. The
packer shares these rows across locales and stores a single index for
the combination of built-in and provider era labels. The packer emits
`calendar-labels.bin` with a shared UTF-8 string pool and four indices
per locale in the order of the corresponding `date-format-*.tsv`.
Regenerate the binary whenever those locale rows change.
Verify with `bash tests/compare-runtime.sh --calendar-eras` and
`bash tests/compare-runtime.sh --provider-eras` for each JDK.

## Umm al-Qura month lengths

Use the JDK paths from the previous section. The generated data covers
Hijrah years 1300 through 1600. Each record has a one-byte difference
from a series of 354-day years and a big-endian mask with one bit for
each month that lasts 30 days. The first month uses the least significant
bit. Compare all versions before updating the shared table.

```bash
set -eu
work=$(mktemp -d)
javac --release 8 -d "$work" tests/generators/HijrahMonths.java
for version in 8 11 17 21 25; do
    home="JAVA${version}_HOME"
    "${!home}/bin/java" -cp "$work" HijrahMonths "$work/$version.bin"
    cmp "$work/8.bin" "$work/$version.bin"
done
cp "$work/25.bin" src/runtime_data/hijrah-months.bin
```

Run `bash tests/compare-runtime.sh --hijrah-days` to check every day
and `--hijrah-calendar` for operations and locale-sensitive rendering.

## Shared time-zone names

Run the following through `tools/low-load` on Linux or WSL. Run the block as a single script.
Use a JDK that can compile for Java 8. Each reference JDK
supplies its own display names and resolves ambiguous names via
`DateTimeFormatter.parseUnresolved`. The generator reads the overlap
preference from the parsed result where the JDK exposes it internally.

```bash
set -eu
work=$(mktemp -d)
python3 -B tests/generators/zone_names.py --locales "$work"
javac --release 8 -d "$work" tests/generators/ZoneNameData.java
for version in 8 11 17 21 25; do
    home="JAVA${version}_HOME"
    opts=()
    if [[ $version != 8 ]]; then
        opts=(--add-opens java.base/java.time.format=ALL-UNNAMED)
    fi
    "${!home}/bin/java" -XX:+UseSerialGC -Xmx384m "${opts[@]}" -cp "$work" \
        ZoneNameData "$work/$version.tsv" "$work/$version.gz"
done
python3 tests/generators/zone_names.py "$work" "$work/zone-names.bin"
python3 -B tests/generators/verify_zone_names.py "$work" "$work/zone-names.bin"
wc -c "$work/zone-names.bin"
cp "$work/zone-names.bin" src/runtime_data/zone-names.bin
```

The runtime embeds one `zone-names.bin`. The zlib-compressed index groups
identical locale profiles under a five-bit mask for Java 8, 11, 17, 21 and
25 in ascending bit order. The F profile has six display columns and six
reverse lookup columns. The Z and T profiles reuse the dictionary and
column store for ZoneId and TimeZone. Their generation inputs are
`zone-names.zip` and `legacy-zone-names.zip` from `tools/zone-names.py`.
Run the packer again whenever either input changes. Each column stores differences relative
to at most five earlier columns. Labels share a dictionary split into
independently compressed blocks of 512 strings. The verifier checks all
display names, target zone IDs and overlap preferences against the exports.

## Preferred zone order

Run `tools/low-load java -Xmx512m tests/generators/ZoneOrderData.java src/runtime_data/zone-order-25.zlib`
using OpenJDK 25.0.2. The compressed UTF-8 rows group locale tags by the
order of zone IDs returned from `DateFormatSymbols.getZoneStrings()`.
The last matching preferred ID determines the meaning of an ambiguous label.
