#!/usr/bin/env bash
# Compile the reference from the checkout, and supply only application classes to unjw.
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
fixtures=(SwingRange SwingRangeControls SwingScrollBar SwingRangeEvents SwingSingleSelection SwingSpinner SwingNumericSpinner SwingDateSpinner SwingLists OptionalSwing
          SwingTableTree SwingIntervals SwingSizes SwingContainerLayout SwingBox SwingLayers SwingRoot SwingMenuBar SwingMenuItem SwingMenuToggle SwingPopupItems SwingSubmenu SwingMenuListeners SwingPopupLifecycle SwingAccessibleMenu SwingMenuRoute SwingMenuKeys SwingMenuState SwingMenuMouse SwingMenuFactory SwingMenuPack SwingSpring SwingConstraints SwingSpringLayout SwingLayoutStyle SwingGroups SwingGroupGaps SwingGroupBaseline SwingListWidget SwingListGeometry SwingListRenderer SwingListEvents SwingAccessibleList SwingFieldActions SwingComboWidget SwingComboAccess SwingComboPopup SwingComboKeys SwingTabbedPane SwingTabProperties SwingTabLayout SwingTabTips SwingToolBar SwingToolBarChildren SwingToolBarLayout SwingToolBarAction SwingTabAccess SwingComboEvents SwingComboUI SwingCommandBinding SwingTextViewport SwingAccessibleText SwingUIDefaults SwingManagerDefaults SwingDefaultLayers SwingInstallProperty SwingLookKeys SwingTabs SwingSplit SwingSplitBorder SwingEditor SwingDefaultEditor SwingComboCell SwingCellViews SwingViewport SwingViewportLayout SwingScrollPane SwingScrollLayout SwingScrollSync SwingMetalScroll SwingAccessibleScroll SwingSizeSequence SwingContracts SwingDelegates SwingPaths SwingResources SwingBorders SwingMatte SwingRelief SwingStroke SwingTitle SwingTitled SwingNimbusBorder SwingFileFilter SwingFileSystem SwingImageIcon SwingGray SwingColorModel SwingColorChooser SwingGeometry SwingButtons SwingButtonText SwingButtonMargin SwingAccessibleButton SwingButtonAction SwingButtonIcons SwingButtonModel SwingButtonGroupAccess SwingButtonInit SwingAction SwingKeyStroke SwingMaps SwingMapUI SwingKeyboard SwingKeyRoute SwingKeyEvents SwingFocusTargets SwingRenderer SwingAccessible SwingAccessibleEvents SwingHierarchy SwingHit SwingBounds SwingVisual SwingRepaint SwingBuffers SwingImmediate SwingComponentEvents SwingAncestor SwingLabelLayout SwingLabel SwingLabelIcons SwingLabelPosition SwingBasicLabel SwingLookInstall SwingLabelKeys SwingAccessibleLabel SwingComponents SwingComponentSize SwingVisible SwingPaint SwingPreview SwingPanel SwingMulti SwingDispatch SwingPopup SwingUIHooks SwingFormatted SwingTextSettings SwingMask SwingFormatBounds SwingSpinnerWidget SwingThemes
          SwingDocument SwingSegment SwingText SwingCaret SwingPositions SwingElements SwingUndo SwingCompoundEdit SwingState SwingEventList SwingEventStrings SwingEvents SwingColumns SwingUndoHooks SwingMenus SwingPropertyEvents SwingLineChanges SwingSorter SwingEnums SwingFilter SwingTableSorter SwingTableData SwingWrappedRows SwingFrame SwingTableVectors SwingTreeSelection)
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
fixtures+=(SwingCreateLook SwingAnnotation SwingSelectedIndices SwingCallbacks SwingFileIcon SwingGrayVariants SwingTransparency SwingVerify)
# A focused run still uses the same patched reference and application JAR.
if (( $# )); then
    for requested in "$@"; do
        if [[ " ${fixtures[*]} " != *" $requested "* ]]; then
            echo "Unknown Swing fixture: $requested" >&2
            exit 2
        fi
    done
    fixtures=("$@")
fi
bash tests/compile-swing-reference.sh "$work"
failed=0
for fixture in "${fixtures[@]}"; do
    jar cfe "$work/app.jar" "$fixture" -C "$work/app" .
    java -Djava.awt.headless=true --patch-module "java.desktop=$work/models:$work/host" \
        -cp "$work/app.jar" javax.swing.SwingHost "$fixture" >"$work/reference"
    releases=(8 25)
    if [[ $fixture == SwingCreateLook || $fixture == SwingAnnotation || $fixture == SwingSelectedIndices || $fixture == SwingCallbacks || $fixture == SwingFileIcon || $fixture == SwingGrayVariants || $fixture == SwingTransparency || $fixture == SwingVerify ]]; then releases=(25); fi
    for release in "${releases[@]}"; do
        if "$cli" run --java-version "$release" "$work/app.jar" >"$work/guest" &&
            diff -u "$work/reference" "$work/guest"; then
            echo "PASS $fixture (Java $release)"
        else
            echo "FAIL $fixture (Java $release)" >&2
            failed=1
            break
        fi
    done
done
exit "$failed"
