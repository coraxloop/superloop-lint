## Unit test matrix · `tab:superlooplint:bin-superloop-lint-checker-output-unit-test-matrix`

**Table (Unit test matrix)**

|Test|Area|Claim|
|----|----|-----|
|(`test:unit:touch-stamp-creates-empty-and-redates-an-empty-stamp`)|checkeroutput|Touching an absent stamp creates an empty file, and touching an existing empty stamp advances its modification time.|
|(`test:unit:touch-stamp-refuses-a-nonempty-stamp-without-destroying-it`)|checkeroutput|Touching a nonempty stamp refuses while preserving its bytes and modification time.|
|(`test:unit:build-mode-publishes-report-and-stamp`)|checkeroutput|Build mode writes the requested report bytes and creates the success stamp.|
|(`test:unit:build-mode-leaves-an-unchanged-report-untouched-on-rerun`)|checkeroutput|Rerunning build mode with an unchanged report preserves the report's modification time.|
|(`test:unit:build-mode-publishes-a-publicly-readable-report`)|checkeroutput|Build mode publishes an absent, changed, or unchanged report with publicly readable mode 0644.|
|(`test:unit:a-half-specified-output-mode-is-invalid`)|checkeroutput|Build mode rejects both report-only and stamp-only output arguments.|
|(`test:unit:failed-report-write-creates-no-stamp`)|checkeroutput|A failed report write creates no success stamp.|
|(`test:unit:build-mode-rejects-aliased-report-and-stamp`)|checkeroutput|Build mode rejects aliased report and stamp paths before publishing either output.|
|(`test:unit:an-absent-report-is-published-publicly-readable`)|checkeroutput|Publishing an absent report writes the requested bytes with publicly readable mode 0644.|
|(`test:unit:a-current-report-with-a-correct-mode-is-untouched`)|checkeroutput|Publishing a current report with the right mode preserves its modification time.|
|(`test:unit:a-stale-report-is-rewritten`)|checkeroutput|Publishing a stale report replaces its JSON bytes without a mode repair.|
|(`test:unit:an-owner-only-current-report-is-mode-repaired-without-rewriting`)|checkeroutput|Publishing an owner-only current report repairs its mode to 0644 while preserving bytes and modification time; a rerun leaves it unchanged.|
|(`test:unit:missing-working-directory-is-an-io-error`)|checkeroutput|A subprocess whose working directory has been removed reports an I/O error while validating output paths.|
