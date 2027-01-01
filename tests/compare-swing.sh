#!/usr/bin/env bash
# Compile the reference from the checkout, and supply only application classes to unjw.
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
fixtures=(SwingRange SwingRangeControls SwingScrollBar SwingRangeEvents SwingSingleSelection SwingSpinner SwingNumericSpinner SwingDateSpinner SwingLists OptionalSwing
          SwingTableTree SwingIntervals SwingSizes SwingContainerLayout SwingBox SwingLayers SwingRoot SwingMenuBar SwingMenuItem SwingMenuToggle SwingPopupItems SwingSubmenu SwingMenuListeners SwingPopupLifecycle SwingAccessibleMenu SwingMenuRoute SwingMenuKeys SwingMenuState SwingMenuMouse SwingMenuFactory SwingMenuPack SwingSpring SwingConstraints SwingSpringLayout SwingLayoutStyle SwingGroups SwingGroupGaps SwingGroupBaseline SwingListWidget SwingListGeometry SwingListRenderer SwingListEvents SwingAccessibleList SwingFieldActions SwingComboWidget SwingComboAccess SwingComboPopup SwingComboKeys SwingTabbedPane SwingTabProperties SwingTabLayout SwingTabTips SwingToolBar SwingToolBarChildren SwingToolBarLayout SwingToolBarAction SwingTabAccess SwingComboEvents SwingComboUI SwingCommandBinding SwingTextViewport SwingAccessibleText SwingUIDefaults SwingManagerDefaults SwingDefaultLayers SwingInstallProperty SwingLookKeys SwingTabs SwingSplit SwingSplitBorder SwingEditor SwingDefaultEditor SwingComboCell SwingCellViews SwingTableSelection SwingTableModels SwingTableShared SwingTableArrays SwingTableRender SwingTreePaint SwingTreeUI SwingTableKeys SwingTableKeyCells SwingTablePaint SwingTableComponent SwingTablePane SwingDropLocation SwingTableTips SwingToolTipManager SwingListTips SwingTableMouse SwingTreeKeys SwingTransferSupport SwingTransferClipboard SwingTransferProperty SwingTransferTable SwingTimerProperties SwingDropModes SwingTreeMouse SwingTimerSchedule SwingToolTipDispatch SwingListInput SwingTreeMouseEdit SwingTransferList SwingTransferTree SwingToolTipUI SwingProgressMonitor SwingAttributes SwingElementIterator SwingElementAttributes SwingHighlighter SwingDefaultCaret SwingNavigationFilter SwingCaretEvents SwingTextContent SwingHtmlKit SwingHtmlTree SwingHtmlLookup SwingHtmlIterator SwingHtmlWriter SwingHtmlRoundTrip SwingLayoutQueue SwingAsyncBox SwingZoneView SwingPlainViews SwingEditorPages SwingEditorAsyncPage SwingTextUtilities SwingTabbedText SwingDtd SwingContentModel SwingDtdRead SwingHtmlInsert SwingRawParser SwingEditorCharset SwingEditorAccessible SwingTextFlow SwingTextInsets SwingParagraphViews SwingElementEdit SwingBoxViews SwingTreeLayoutCache SwingBasicTextUI SwingBasicButtons SwingButtonListener SwingTextUIUpdates SwingTableAccessible SwingDocumentRoots SwingStyleRegistry SwingStyleStreams SwingElementBuffer SwingTextKeys SwingTextDrop SwingHtmlReader SwingHtmlTagActions SwingHtmlActions SwingHtmlLinks SwingCssList SwingCssConversion SwingHtmlTable SwingTextTable SwingCssView SwingFocusManager SwingFocusPolicies SwingFrameFocus SwingHtmlEdit SwingHtmlEvent SwingHtmlViews SwingCssBox SwingCssTranslate SwingStyleSheet SwingHtmlKeys SwingHtmlParser SwingWrappedViewPaint SwingRtfKit SwingEditorKitRegistry SwingWrappedView SwingHyperlink SwingStyledActions SwingStyledHistory SwingStyledViews SwingStyledRemove SwingTextActions SwingEditorKit SwingTextPane SwingElementSpec SwingTextView SwingContentDocument SwingStyledDocument SwingDocumentFilter SwingFilterBypass SwingFilterField SwingStyleContext SwingChooserActions SwingOptionPaneLayout SwingOptionPaneFrame SwingChooserDefaults SwingLayer SwingWorkerRun SwingWorkerEvents SwingDesktopPane SwingFileChooser SwingOptionPane SwingOptionPaneEvents SwingOptionPaneUI SwingTreeSearch SwingTreeRepost SwingListMouse SwingTableRenderers SwingTreeWidgetEdit SwingTreeWidgetVeto SwingTreeWidgetRenderer SwingTreeWidgetBounds SwingTreeWidgetDefaultEdit SwingTableLayout SwingTableScroll SwingTableSorting SwingTableConverter SwingTreeWidgetModel SwingTableEdit SwingTableEditEvents SwingTableHeader SwingTableHeaderTips SwingTableHeaderPaint SwingTableHeaderKeys SwingTreeWidget SwingTreeWidgetSelection SwingTreeWidgetDynamic SwingViewport SwingViewportLayout SwingScrollPane SwingScrollLayout SwingScrollSync SwingMetalScroll SwingAccessibleScroll SwingSizeSequence SwingContracts SwingDelegates SwingPaths SwingResources SwingBorders SwingMatte SwingRelief SwingStroke SwingTitle SwingTitled SwingNimbusBorder SwingFileFilter SwingFileSystem SwingImageIcon SwingGray SwingColorModel SwingColorChooser SwingGeometry SwingButtons SwingButtonText SwingButtonMargin SwingAccessibleButton SwingButtonAction SwingButtonIcons SwingButtonModel SwingButtonGroupAccess SwingButtonInit SwingAction SwingKeyStroke SwingMaps SwingMapUI SwingKeyboard SwingKeyRoute SwingKeyEvents SwingFocusTargets SwingRenderer SwingAccessible SwingAccessibleEvents SwingHierarchy SwingHit SwingBounds SwingVisual SwingRepaint SwingBuffers SwingImmediate SwingComponentEvents SwingAncestor SwingLabelLayout SwingLabel SwingLabelIcons SwingLabelPosition SwingBasicLabel SwingLookInstall SwingLabelKeys SwingAccessibleLabel SwingComponents SwingComponentSize SwingVisible SwingPaint SwingPreview SwingPanel SwingMulti SwingDispatch SwingPopup SwingUIHooks SwingFormatted SwingTextSettings SwingMask SwingFormatBounds SwingSpinnerWidget SwingThemes
          SwingDocument SwingSegment SwingText SwingCaret SwingArrayTypes SwingPositions SwingElements SwingUndo SwingCompoundEdit SwingState SwingEventList SwingEventStrings SwingEvents SwingColumns SwingUndoHooks SwingMenus SwingPropertyEvents SwingLineChanges SwingSorter SwingEnums SwingFilter SwingTableSorter SwingTableData SwingWrappedRows SwingFrame SwingTableVectors SwingTreeSelection)
sources=()
for fixture in "${fixtures[@]}"; do
    sources+=("tests/fixtures/$fixture.java")
done
javac --release 8 -Xlint:-options -d "$work/app" "${sources[@]}"
jar cfe "$work/app.jar" SwingRange -C "$work/app" .
cli=target/debug/unjw
if [[ ${1:-} == disabled ]]; then
    if "$cli" run --java-version 25 "$work/app.jar" >"$work/output" 2>&1; then
        echo "unexpected Swing support without feature" >&2
        exit 1
    fi
    grep -E 'javax[./]swing[./](DefaultBoundedRangeModel|event[./]ChangeListener)' "$work/output"
    exit
fi
javac --release 25 -cp "$work/app" -d "$work/app" tests/fixtures/SwingCreateLook.java tests/fixtures/SwingAnnotation.java tests/fixtures/SwingVerify.java tests/fixtures/SwingTransparency.java tests/fixtures/SwingGrayVariants.java tests/fixtures/SwingFileIcon.java tests/fixtures/SwingSelectedIndices.java tests/fixtures/SwingCallbacks.java
modern=(SwingCreateLook SwingAnnotation SwingSelectedIndices SwingCallbacks SwingFileIcon SwingGrayVariants SwingTransparency SwingVerify)
fixtures+=("${modern[@]}")
# Focused comparisons may share one application and one link per release.
# Use the default separate processes for fixtures requiring fresh global state,
# or those that inspect deferred events after their main method returns.
# --groups "A B" "C" shares compilation while starting a new JVM and
# guest per group. Singletons keep their own entry point and event queue.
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
            if [[ " ${modern[*]} " == *" $fixture "* ]]; then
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
declare -A members=()
if [[ ${1:-} == --groups || ${1:-} == --batch ]]; then
    mode=$1
    shift
    if (( ! $# )); then
        echo 'Specify the Swing fixtures to compare together.' >&2
        exit 2
    fi
    batch=true
    entries=()
    batches=()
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
        if [[ $mode == --groups && ${#names[@]} == 1 ]]; then
            main=${names[0]}
        else
            main=SwingBatch
            if [[ $mode == --groups ]]; then main+=${#entries[@]}; fi
            write_batch "$main" "${names[@]}"
            batches+=("$work/$main.java")
        fi
        entries+=("$main")
        members[$main]=$group
    done
    if (( ${#batches[@]} )); then
        javac --release 8 -Xlint:-options -cp "$work/app" -d "$work/app" "${batches[@]}"
    fi
    fixtures=("${entries[@]}")
elif (( $# )); then
    validate_fixtures "$@"
    fixtures=("$@")
fi
bash tests/compile-swing-reference.sh "$work"
failed=0
for fixture in "${fixtures[@]}"; do
    if $batch; then echo "Comparing together: ${members[$fixture]}"; fi
    jar cfe "$work/app.jar" "$fixture" -C "$work/app" .
    if ! java -Djava.awt.headless=true --patch-module "java.desktop=$work/models:$work/host" \
        -cp "$work/app.jar" javax.swing.SwingHost "$fixture" >"$work/reference"; then
        echo "FAIL $fixture (reference)" >&2
        failed=1
        continue
    fi
    releases=(8 25)
    if [[ " ${modern[*]} " == *" $fixture "* ]]; then releases=(25); fi
    for release in "${releases[@]}"; do
        if "$cli" run --java-version "$release" "$work/app.jar" >"$work/guest" &&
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
