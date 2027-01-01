#!/usr/bin/env bash
# Compile the reference from the project history, and supply only application classes to unjw.
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
fixtures=(SwingRange SwingRangeControls SwingScrollBar SwingRangeEvents SwingSingleSelection SwingSpinner SwingNumericSpinner SwingDateSpinner SwingLists OptionalSwing
          SwingTableTree SwingIntervals SwingSizes SwingContainerLayout SwingBox SwingLayers SwingRoot SwingMenuBar SwingMenuItem SwingMenuToggle SwingPopupItems SwingSubmenu SwingMenuListeners SwingPopupLifecycle SwingAccessibleMenu SwingMenuRoute SwingMenuKeys SwingMenuState SwingMenuMouse SwingMenuFactory SwingMenuPack SwingSpring SwingConstraints SwingSpringLayout SwingLayoutStyle SwingGroups SwingGroupGaps SwingGroupBaseline SwingListWidget SwingListGeometry SwingListRenderer SwingListEvents SwingAccessibleList SwingFieldActions SwingComboWidget SwingComboAccess SwingComboPopup SwingComboKeys SwingTabbedPane SwingTabProperties SwingTabLayout SwingTabTips SwingToolBar SwingToolBarChildren SwingToolBarLayout SwingToolBarAction SwingTabAccess SwingComboEvents SwingComboUI SwingCommandBinding SwingTextViewport SwingAccessibleText SwingUIDefaults SwingManagerDefaults SwingDefaultLayers SwingInstallProperty SwingLookKeys SwingTabs SwingSplit SwingSplitBorder SwingEditor SwingDefaultEditor SwingComboCell SwingCellViews SwingTableSelection SwingTableModels SwingTableShared SwingTableArrays SwingTableRender SwingTreePaint SwingTreeUI SwingTableKeys SwingTableKeyCells SwingTablePaint SwingTableComponent SwingTablePane SwingDropLocation SwingTableTips SwingToolTipManager SwingListTips SwingTableMouse SwingTreeKeys SwingTransferSupport SwingTransferClipboard SwingTransferProperty SwingTransferTable SwingTimerProperties SwingDropModes SwingTreeMouse SwingTimerSchedule SwingToolTipDispatch SwingListInput SwingTreeMouseEdit SwingTransferList SwingTransferTree SwingToolTipUI SwingProgressMonitor SwingAttributes SwingElementIterator SwingElementAttributes SwingHighlighter SwingDefaultCaret SwingNavigationFilter SwingCaretEvents SwingTextContent SwingHtmlKit SwingHtmlTree SwingHtmlLookup SwingHtmlIterator SwingHtmlWriter SwingHtmlRoundTrip SwingLayoutQueue SwingAsyncBox SwingZoneView SwingPlainViews SwingEditorPages SwingEditorAsyncPage SwingTextUtilities SwingTabbedText SwingDtd SwingContentModel SwingDtdRead SwingHtmlInsert SwingRawParser SwingEditorCharset SwingEditorAccessible SwingTextFlow SwingTextInsets SwingParagraphViews SwingElementEdit SwingBoxViews SwingTreeLayoutCache SwingBasicTextUI SwingTextIO SwingPlainHooks SwingDocumentListeners SwingTextIme SwingTreeSupport SwingTreeAccessible SwingTableKeyBinding SwingNimbusPainter SwingTreeNavigation SwingDebugGraphics SwingNimbusStyle SwingMetalButtons SwingMetalMenu SwingStyleListeners SwingStyledHooks SwingDocumentEvent SwingDocumentDump SwingMenuColumns SwingTablePrint SwingSynthLoad SwingTextPrint SwingPasswordEdits SwingBasicMenus SwingBasicMenuBar SwingTextThemes SwingSynthMetrics SwingTableHeaderMouse SwingTableRenderer SwingBasicButtons SwingButtonListener SwingTextUIUpdates SwingTableAccessible SwingDocumentRoots SwingStyleRegistry SwingStyleStreams SwingElementBuffer SwingTextKeys SwingTextDrop SwingHtmlReader SwingHtmlTagActions SwingHtmlActions SwingHtmlLinks SwingCssList SwingCssConversion SwingHtmlTable SwingTextTable SwingCssView SwingFocusManager SwingFocusPolicies SwingFrameFocus SwingHtmlEdit SwingHtmlEvent SwingHtmlViews SwingCssBox SwingCssTranslate SwingStyleSheet SwingHtmlKeys SwingHtmlParser SwingWrappedViewPaint SwingRtfKit SwingEditorKitRegistry SwingWrappedView SwingHyperlink SwingStyledActions SwingStyledHistory SwingStyledViews SwingStyledRemove SwingTextActions SwingEditorKit SwingTextPane SwingElementSpec SwingTextView SwingContentDocument SwingStyledDocument SwingDocumentFilter SwingFilterBypass SwingFilterField SwingStyleContext SwingChooserActions SwingOptionPaneLayout SwingOptionPaneFrame SwingChooserDefaults SwingLayer SwingWorkerRun SwingWorkerEvents SwingDesktopPane SwingFileChooser SwingOptionPane SwingOptionPaneEvents SwingOptionPaneUI SwingTreeSearch SwingTreeRepost SwingListMouse SwingTableRenderers SwingTreeWidgetEdit SwingTreeWidgetVeto SwingTreeWidgetRenderer SwingTreeWidgetBounds SwingTreeWidgetDefaultEdit SwingTableLayout SwingTableScroll SwingTableSorting SwingTableConverter SwingTreeWidgetModel SwingTableEdit SwingTableEditEvents SwingTableHeader SwingTableHeaderTips SwingTableHeaderPaint SwingTableHeaderKeys SwingTreeWidget SwingTreeWidgetSelection SwingTreeWidgetDynamic SwingViewport SwingViewportLayout SwingScrollPane SwingScrollLayout SwingScrollSync SwingMetalScroll SwingAccessibleScroll SwingSizeSequence SwingContracts SwingDelegates SwingPaths SwingResources SwingBorders SwingMatte SwingRelief SwingStroke SwingTitle SwingTitled SwingNimbusBorder SwingFileFilter SwingFileSystem SwingImageIcon SwingGray SwingColorModel SwingColorChooser SwingGeometry SwingButtons SwingButtonText SwingButtonMargin SwingAccessibleButton SwingButtonAction SwingButtonIcons SwingButtonModel SwingButtonGroupAccess SwingButtonInit SwingAction SwingKeyStroke SwingMaps SwingMapUI SwingKeyboard SwingKeyRoute SwingKeyEvents SwingFocusTargets SwingRenderer SwingAccessible SwingAccessibleEvents SwingHierarchy SwingHit SwingBounds SwingVisual SwingRepaint SwingBuffers SwingImmediate SwingComponentEvents SwingAncestor SwingLabelLayout SwingLabel SwingLabelIcons SwingLabelPosition SwingBasicLabel SwingLookInstall SwingLabelKeys SwingAccessibleLabel SwingComponents SwingComponentSize SwingVisible SwingPaint SwingPreview SwingPanel SwingMulti SwingDispatch SwingPopup SwingUIHooks SwingFormatted SwingTextSettings SwingMask SwingFormatBounds SwingSpinnerWidget SwingThemes
          SwingDocument SwingSegment SwingText SwingCaret SwingArrayTypes SwingPositions SwingElements SwingUndo SwingCompoundEdit SwingState SwingEventList SwingEventStrings SwingEvents SwingColumns SwingUndoHooks SwingMenus SwingPropertyEvents SwingLineChanges SwingSorter SwingEnums SwingFilter SwingTableSorter SwingTableData SwingWrappedRows SwingFrame SwingTableVectors SwingTreeSelection)
fixtures+=(SwingTopLevel SwingComponentDescription SwingAutoScroll SwingFrameWindow SwingFrameValue SwingSynthImage SwingNimbusStates SwingTreeModelRegistry SwingTreeSelectionExtras SwingTreeRendererPaint SwingTreeEditorTimer SwingTableModelRegistry SwingTreeUIActions SwingTreeUIAppearance SwingToolBarUI SwingMetalToolBar SwingMetalBorders SwingBasicBorders SwingBasicGraphics)
fixtures+=(SwingSeparatorUI SwingTreeUILayout)
fixtures+=(SwingSliderLabels SwingAccessibleRange SwingChooserAccess SwingDesktopPlacement SwingNimbusArtwork SwingNimbusPalette SwingNimbusFactory SwingTreeUILegs SwingTreeTableDescription SwingTreeUIHandlers SwingTreeUIEditor SwingPanelUI SwingSynthPanel SwingViewportUI SwingSynthSeparator SwingSpinnerEditor SwingSpinnerAccess SwingAccessibleTextActions SwingAccessibleTextEvents)
fixtures+=(SwingWait)
fixtures+=(SwingNimbusSelectors SwingNimbusDeveloper SwingNimbusLifecycle SwingBasicSpinner SwingArrowButton SwingSpinnerDateActions SwingSynthSpinner SwingTreeUIState SwingListUIState SwingListUIPaint SwingSynthTextDefaults SwingTextStyleDefaults SwingFormatterHooks SwingFormatterField SwingUtilityEvents SwingCaption SwingModelRegistry SwingProxyLazy SwingLazyDefaults SwingBundleDefaults)
fixtures+=(SwingDefaultsKeys SwingMetalTreeLines)
fixtures+=(SwingGlyphBreaks)
fixtures+=(SwingBasicLook SwingMetalTheme SwingDefaultViews SwingBasicHtml SwingIconFactories SwingGroupDescription SwingDirectoryModel SwingChooserSelection SwingChooserCombo SwingSynthViews SwingSynthButtons SwingBasicPopup SwingSynthMenus SwingSynthLabels SwingHtmlLabels SwingRootPaneUI SwingSynthContainers SwingCompositeCoordinates SwingParagraphMeasure)
fixtures+=(SwingScrollBarUI SwingMetalScrollButtons SwingBasicSlider SwingMetalSlider SwingSliderMouse SwingBasicTabs SwingMetalTabs SwingTabEvents SwingTabPaint SwingComboUIState SwingComboLayout SwingComboPopupHooks SwingComboPaint SwingSynthSlider SwingScrollDelegate SwingSynthScroll SwingProgressUI SwingSynthProgress SwingBasicSplitUI SwingSplitDrag SwingSplitButtons SwingSynthSplitUI SwingDesktopActions SwingInternalFrameUI SwingInternalFrameLayout SwingFrameTitle SwingColorChooserUI SwingResourceBundles SwingHtmlComponent SwingSynthTabs SwingSynthCombo SwingSynthComboPaint SwingTabGeometry SwingHtmlHooks SwingHtmlNodes SwingHtmlBoxes SwingChooserControls SwingSynthChooser SwingHtmlImageSize SwingHtmlTableAccess SwingDefaultIndent SwingLockedEdit SwingHeaderSortIcon SwingChooserViews SwingFormImageClick SwingDesktopIconUI SwingDesktopIconMouse SwingBundleAliases SwingHtmlButtons SwingGroupPaddingDescription SwingSliderThumb SwingButtonUIIcons SwingComboPopupDrag)
fixtures+=(SwingComponentFactory SwingMetalProgress SwingNamedStyle)
fixtures+=(SwingComboRenderer)
fixtures+=(SwingPackageAssets)
fixtures+=(SwingActionContext)
fixtures+=(SwingImeDispatch)
fixtures+=(SwingComboReentry)
fixtures+=(SwingButtonRelay)
sources=()
for fixture in "${fixtures[@]}"; do
    sources+=("tests/fixtures/$fixture.java")
done
javac --release 8 -Xlint:-options -d "$work/app" "${sources[@]}"
cp crates/unjw-swing/resources/plaf/basic/icons/JavaCup16.png "$work/app/swing-icon.png"
cli=target/debug/unjw
if [[ ${1:-} == disabled ]]; then
    jar cfe "$work/app.jar" SwingRange -C "$work/app" .
    if "$cli" run --java-version 25 "$work/app.jar" >"$work/output" 2>&1; then
        echo "unexpected Swing support without feature" >&2
        exit 1
    fi
    grep -E 'javax[./]swing[./](DefaultBoundedRangeModel|event[./]ChangeListener)' "$work/output"
    exit
fi
shared=false
modern_app=$work/app
if [[ ${1:-} == --shared-groups ]]; then
    shared=true
    # No Java 25 classes, including batch launchers, in the release 8 JAR.
    modern_app=$work/modern
fi
javac --release 25 -cp "$work/app" -d "$modern_app" tests/fixtures/SwingCreateLook.java tests/fixtures/SwingAnnotation.java tests/fixtures/SwingVerify.java tests/fixtures/SwingTransparency.java tests/fixtures/SwingGrayVariants.java tests/fixtures/SwingFileIcon.java tests/fixtures/SwingSelectedIndices.java tests/fixtures/SwingCallbacks.java tests/fixtures/SwingTextCoordinates.java tests/fixtures/SwingToggleFocus.java
modern=(SwingCreateLook SwingAnnotation SwingSelectedIndices SwingCallbacks SwingFileIcon SwingGrayVariants SwingTransparency SwingVerify SwingTextCoordinates SwingToggleFocus)
fixtures+=("${modern[@]}")
# Focused comparisons may share one application and one link per release.
# Use the default separate processes for fixtures requiring fresh global state,
# or those that inspect deferred events after their main method returns.
# --groups "A B" "C" shares compilation while starting a new JVM and
# guest per group. Singletons keep their own entry point and event queue.
# --shared-groups "A B" "C" links all requested groups together once per
# release. Each group still runs in its own host JVM and guest process.
# Groups containing Java 25 fixtures run only on 25. Guest files are private
# to each process under /tmp. Use --groups for tests needing host files.
validate_fixtures() {
    local requested
    for requested in "$@"; do
        if [[ ! $requested =~ ^[A-Za-z][A-Za-z0-9]*$ || " ${fixtures[*]} " != *" $requested "* ]]; then
            echo "Unknown Swing fixture: $requested" >&2
            exit 2
        fi
    done
}
write_batch() {
    local main=$1 fixture
    shift
    {
        printf 'public class %s { public static void main(String[] args) throws Throwable {\n' "$main"
        echo '    javax.swing.LookAndFeel initial = javax.swing.UIManager.getLookAndFeel();'
        for fixture in "$@"; do
            if ! $shared && [[ " ${modern[*]} " == *" $fixture "* ]]; then
                echo "Run Java 25 fixture $fixture individually." >&2
                exit 2
            fi
            printf '    System.out.println("== %s ==");\n' "$fixture"
            printf '    %s.main(new String[0]);\n' "$fixture"
            echo '    if (javax.swing.UIManager.getLookAndFeel() != initial) javax.swing.UIManager.setLookAndFeel(initial);'
        done
        echo '} }'
    } >"$work/$main.java"
}
batch=false
declare -A members=() only25=() linked=()
if $shared || [[ ${1:-} == --groups || ${1:-} == --batch ]]; then
    mode=$1
    shift
    if (( ! $# )); then
        echo 'Specify the Swing fixtures to compare together.' >&2
        exit 2
    fi
    batch=true
    entries=()
    batches=()
    modern_batches=()
    if [[ $mode == --batch ]]; then
        validate_fixtures "$@"
        set -- "$*"
    fi
    for group in "$@"; do
        read -r -a names <<<"$group"
        if (( ! ${#names[@]} )); then
            echo 'Empty Swing comparison group.' >&2
            exit 2
        fi
        validate_fixtures "${names[@]}"
        modern_group=false
        for name in "${names[@]}"; do
            if [[ " ${modern[*]} " == *" $name "* ]]; then modern_group=true; fi
        done
        if [[ $mode != --batch && ${#names[@]} == 1 ]]; then
            main=${names[0]}
        else
            main=SwingBatch
            if [[ $mode != --batch ]]; then main+=${#entries[@]}; fi
            write_batch "$main" "${names[@]}"
            if $modern_group; then
                modern_batches+=("$work/$main.java")
            else
                batches+=("$work/$main.java")
            fi
        fi
        if $modern_group; then only25[$main]=1; fi
        entries+=("$main")
        members[$main]=$group
    done
    if (( ${#batches[@]} )); then
        javac --release 8 -Xlint:-options -cp "$work/app" -d "$work/app" "${batches[@]}"
    fi
    if (( ${#modern_batches[@]} )); then
        javac --release 25 -cp "$work/app:$modern_app" -d "$modern_app" "${modern_batches[@]}"
    fi
    fixtures=("${entries[@]}")
elif (( $# )); then
    validate_fixtures "$@"
    fixtures=("$@")
fi
# Stable indices let the same group use the same selector on both releases.
# Keep the switch and all host-only classes out of the application directories.
link_shared() {
    local release=$1 id main entry=SwingGroups$1 cp=$work/app
    local -a ids=() classes=(-C "$work/app" .)
    for id in "${!fixtures[@]}"; do
        main=${fixtures[id]}
        if [[ $release == 8 && ${only25[$main]:-} ]]; then continue; fi
        ids+=("$id")
    done
    if (( ! ${#ids[@]} )); then return 0; fi
    if [[ $release == 25 ]]; then
        classes+=(-C "$modern_app" .)
        cp+=:$modern_app
    fi
    {
        printf 'public class %s { public static void main(String[] args) throws Throwable {\n' "$entry"
        echo '    switch (Integer.parseInt(args[0])) {'
        for id in "${ids[@]}"; do
            printf '    case %d: %s.main(new String[0]); return;\n' "$id" "${fixtures[id]}"
        done
        echo '    default: throw new IllegalArgumentException(args[0]);'
        echo '    } } }'
    } >"$work/$entry.java"
    javac --release "$release" -Xlint:-options -cp "$cp" \
        -d "$work/entry-$release" "$work/$entry.java"
    jar cfe "$work/app-$release.jar" "$entry" -C "$work/entry-$release" . "${classes[@]}"
    echo "Linking ${#ids[@]} Swing groups (Java $release)"
    if "$cli" wasm --java-version "$release" "$work/app-$release.jar" -o "$work/app-$release.wasm"; then
        linked[$release]=1
    else
        echo "FAIL shared Swing module (Java $release). Retry affected groups with --groups:" >&2
        for id in "${ids[@]}"; do
            printf '  [%s] %s\n' "$id" "${members[${fixtures[id]}]}" >&2
        done
        failed=1
    fi
}

bash tests/compile-swing-reference.sh "$work"
failed=0
host_cp=$work/app.jar
if $shared; then
    # The AOT cache must neither contain nor sit inside a guest mount.
    mkdir -m 700 "$work/aot"
    link_shared 8
    link_shared 25
    host_cp=$work/host-batches:$work/app:$modern_app
fi
for id in "${!fixtures[@]}"; do
    fixture=${fixtures[id]}
    if $batch; then echo "Comparing together: ${members[$fixture]}"; fi
    if ! $shared; then jar cfe "$work/app.jar" "$fixture" -C "$work/app" .; fi
    access=()
    if [[ ${members[$fixture]:-$fixture} == *SwingPackageAssets* ]]; then
        # The host JDK encapsulates these java.desktop resource packages.
        for pkg in plaf.basic.icons plaf.metal.icons plaf.metal.sounds text.rtf.charsets; do
            access+=(--add-opens "java.desktop/javax.swing.$pkg=ALL-UNNAMED")
        done
    fi
    host_main=$fixture
    if [[ $fixture == SwingResourceBundles ]] ||
        { $shared && [[ ${members[$fixture]} == *SwingResourceBundles* ]]; }; then
        # ResourceBundle rejects class bundles from another named module
        # even with --add-opens. Run this probe inside the reference module.
        { echo 'package javax.swing;'; cat tests/fixtures/SwingResourceBundles.java; } >"$work/SwingResourceBundles.java"
        javac --patch-module "java.desktop=$work/models:$work" -d "$work/host" "$work/SwingResourceBundles.java"
        if [[ $fixture == SwingResourceBundles ]]; then
            host_main=javax.swing.SwingResourceBundles
        else
            # Replace only this host batch's call. The guest still uses the
            # unqualified probe and cannot see the patched desktop module.
            mkdir -p "$work/host-batches"
            sed 's/^    SwingResourceBundles\.main/    javax.swing.SwingResourceBundles.main/' \
                "$work/$fixture.java" >"$work/host-batches/$fixture.java"
            javac --patch-module "java.desktop=$work/models:$work/host" -cp "$work/app:$modern_app" \
                -d "$work/host-batches" "$work/host-batches/$fixture.java"
        fi
    fi
    if ! java -Djava.awt.headless=true "${access[@]}" --patch-module "java.desktop=$work/models:$work/host" \
        -cp "$host_cp" javax.swing.SwingHost "$host_main" >"$work/reference"; then
        echo "FAIL $fixture (reference)" >&2
        failed=1
        continue
    fi
    releases=(8 25)
    if [[ ${only25[$fixture]:-} || " ${modern[*]} " == *" $fixture "* ]]; then releases=(25); fi
    for release in "${releases[@]}"; do
        if $shared; then
            if [[ ! ${linked[$release]:-} ]]; then continue; fi
            fs=$work/fs-$release-$id
            mkdir -m 700 "$fs"
            run=(run --aot-cache-dir "$work/aot" --allow-process '' --allow-dir "$fs::/tmp"
                 -Djava.io.tmpdir=/tmp -Duser.dir=/tmp "$work/app-$release.wasm" -- "$id")
        else
            run=(run --java-version "$release" "$work/app.jar")
        fi
        if "$cli" "${run[@]}" >"$work/guest" &&
            diff -u "$work/reference" "$work/guest"; then
            echo "PASS $fixture (Java $release)"
        else
            echo "FAIL $fixture (Java $release)" >&2
            if [[ -s "$work/guest" ]]; then tail -n 8 "$work/guest" >&2; fi
            failed=1
            if ! $batch; then break; fi
        fi
    done
done
exit "$failed"
