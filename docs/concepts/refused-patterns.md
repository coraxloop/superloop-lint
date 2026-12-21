# Refused patterns

## Readers and purpose

Authors of layered repositories want statements of intent and design to avoid incidental implementation history. Reviewers need to see why an exception remains; maintainers need a refusal that identifies the offending text and its owner. A layered repository's census found 118 design matches and 11 concept matches at adoption. Its remaining eleven matches were all false positives. This supports a selective mechanical check, not an automatic judge of abstraction.

Offer an explicitly activated owner policy with selected structural classes and repository words. Reuse the linter's partition and participating Markdown prose carrier under (`rule:lintcontracts:ownership`) and (`rule:lintcontracts:references`). Do not build another walker or infer ownership from a label on each line. Unlabelled prose and table text within participating regions has the source owner; absence of a label does not exempt it. Documentation comments, code, data and displayed nonparticipating regions remain outside this check. Existing Markdown readers decide those boundaries. Exclude classified label occurrences before lexical recognition, including segmented imported citations.

## Selection and restraint

Ship date, commit-id, path and relative-link recognizers as selectable structural classes. Repository declarations supply path roots and filename suffixes. Leave file-system words, git words, tool names and library names in explicit repository word lists: their meaning is too dependent on the subject for universal vocabulary. Compiler diagnostic names can be supplied through an augmented Backus–Naur pattern. This follows (`rule:lintcontracts:declarations`); no regular-expression dialect or hidden vocabulary accompanies the policy.

Prefer whole tokens and identifier context to substring recognition. A qualified identifier containing a filename-like component is not itself a filename. A slash-separated pair of ordinary nouns cannot reliably be distinguished from a path with the same spelling; retain that ambiguity visibly rather than claim semantic recognition. Universally permitted names are omitted from the selected word list; this version has no separate permitted-name relation. A subject-specific use of a generally refused word instead needs a counted allowance. Broad permission for an ambiguous word would hide future violations.

## Exceptions and limits

Extend the existing typed allowances with finding kind and reflow-stable logical matched text, counted over the owner's partition. Collapse logical whitespace in phrases and dates while retaining case and spelling. Locations explain findings but do not identify permission. Moving a permitted occurrence preserves its row; replacing it elsewhere with the same kind and text can spend the same capacity. Reviewers must understand that tradeoff. An outside specification's dated edition gets a date allowance: the matcher cannot establish that the surrounding citation makes it an edition. A globally permitted name is unsuitable for a date that may also describe local history.

Apply the existing audit, append and write directions under (`rule:lintcontracts:maintenance`) and the verdict contract (`rule:lintcontracts:verdicts`). Incomplete observation never establishes repaired debt. Append is an explicit adoption action whose diff needs review; excessive false positives are a reason to improve selection, not routinely append everything.

A passing check says only that selected lexical findings are covered. It cannot recognize a sentence reporting repository state without a refused expression, such as “not an observed compiler result”, or a statement saying where something is kept without a recognizable path. It cannot decide whether a dependency fills a contract or belongs to the delivered interface. A compact edition number may evade date recognition. Human review still judges those meanings. No new invariant is needed: the existing ownership, carrier, declaration and maintenance contracts govern this policy.
