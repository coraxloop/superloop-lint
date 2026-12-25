## Unit test matrix · `tab:pulldowncmarktocmark:unit-test-matrix`

**Table (Unit test matrix)**

|Test|Area|Claim|
|----|----|-----|
|(`test:unit:deferred-footnote-math-blocks-round-trip`)||With footnotes, tables, and math enabled, deferred math and footnote events survive serialization and streaming produces the same output as writing it at once.|
|(`test:unit:nested-footnote-definition-remains-validation-context`)||When a footnote definition sits in a block quote, serialized events match the source events and streaming matches one-shot output.|
|(`test:unit:deferred-footnote-math-before-reference-dependent-list`)||When deferred footnote math precedes a list with a link definition, the renderer needs a list placeholder and preserves the parsed events.|
|(`test:unit:deferred-footnote-run-refuses-impossible-emphasis`)||When a deferred footnote is followed by empty emphasis, finishing rejects the unrepresentable emphasis and writes no output.|
|(`test:unit:following-block-refusal-keeps-pending-source-start`)||When a second paragraph begins, a first paragraph with unwritable empty emphasis is refused: nothing is written, its source offset stays pending, and the writer stays failed.|
|(`test:unit:code-source-preservation-requires-exact-event-shape`)||A code span keeps its authored delimiters only when its source range holds exactly that span. Table code beside emphasis or references is written back as authored when read literally, and otherwise parses to the same events.|
|(`test:unit:one-paragraph-block-quote-round-trips`)||A one-paragraph block quote starts its text on the marker's first line.|
|(`test:unit:two-paragraph-block-quote-round-trips`)||A blank quote marker separates two paragraphs without trailing whitespace.|
|(`test:unit:nested-block-quote-round-trips`)||Nested quote markers stay adjacent at their authored depth.|
|(`test:unit:note-block-quote-keeps-its-marker-line`)||A GitHub-style note keeps its marker on the alert's first line.|
|(`test:unit:block-quote-inside-list-item-keeps-its-indentation`)||A block quote in a list item retains both structural prefixes.|
|(`test:unit:shortcut-link-with-a-code-span-label-keeps-its-definition`)||A shortcut whose label is a code span keeps that label on its definition.|
|(`test:unit:shortcut-link-with-a-plain-label-keeps-its-definition`)||A shortcut whose label is plain text keeps that label on its definition.|
|(`test:unit:shortcut-link-with-an-emphasized-label-keeps-its-definition`)||A shortcut whose label is emphasized keeps that label on its definition.|
|(`test:unit:shortcut-link-with-a-raw-html-label-keeps-its-definition`)||A shortcut whose label carries raw HTML keeps that label on its definition.|
|(`test:unit:collapsed-link-keeps-its-definition`)||A collapsed reference keeps its label on its definition.|
|(`test:unit:full-reference-link-keeps-its-definition`)||A full reference keeps its identifier on its definition.|
|(`test:unit:reference-style-image-keeps-its-definition`)||A reference-style image keeps its identifier on its definition.|
|(`test:unit:loose-list-round-trips`)||A blank line between two paragraphs of a list item carries no padding.|
|(`test:unit:nested-loose-list-round-trips`)||A blank line before a nested list carries no padding either.|
|(`test:unit:loose-list-inside-a-block-quote-round-trips`)||A loose list in a quote separates its blocks with the marker alone.|
|(`test:unit:tight-list-round-trips`)||A tight list keeps its items adjacent.|
|(`test:unit:thematic-break-after-a-blank-line-in-a-block-quote-round-trips`)||A blank line before a rule in a quote carries the marker alone.|
|(`test:unit:thematic-break-after-a-blank-line-in-a-list-item-round-trips`)||A blank line before a rule in a list item carries no padding.|
|(`test:unit:thematic-break-after-a-blank-line-in-a-quoted-list-item-round-trips`)||A blank line before a rule in a quoted list item stops at the marker.|
|(`test:unit:retained-table-code-offset-after-terminal-raw-definitions`)||After raw link definitions, retained table code still points to the literal code spelling in the output.|
|(`test:unit:footnote-context-does-not-consume-output-content`)||Output that a prepended footnote definition would absorb is rejected; the same text as its own paragraph is accepted.|
|(`test:unit:happens-in-the-entire-string`)||A later shorter run does not reduce the longest matching run found earlier in the whole string.|
