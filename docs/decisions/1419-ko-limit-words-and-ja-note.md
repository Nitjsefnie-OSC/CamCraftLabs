---
issue: 1419
summary: "Three text points from the clean reviews: the JA-MONOTO page names 制御コントローラ as well as the PLC name, the ko hinge weld line limit says the hinge should have none, and the ko step-open texts say no limit is set, not that anything goes"
---

<!-- provenance: decision record for the text points of CamCraftLabs#1419; our own text. -->

## CamCraftLabs#1419 - Three text points from the clean reviews of CamCraftLabs#1393 and CamCraftLabs#1394

**Decided.** Three small text changes, all staying marked as not natively reviewed. (1) The decision file of
CamCraftLabs#1310 no longer says コントローラー stands on the JA-MONOTO page only inside the full name of the PLC:
the page uses コントローラ twice, and the second use, 制御コントローラ in its opening line, is named. (2) The Korean
`hinge.weld.limit` of the mold catalog becomes 힌지에 웰드 라인이 없어야 함, the proposal of the review: a limit is
what should hold, not a fact about the part. (3) The Korean `step.open.limit` and `step.open.snap` of the
moldability plugin say the wall limit and the snap-fit limit are not set (한계가 정해져 있지 않습니다) instead of
한계가 없습니다, which a reader can take as "anything goes".

**Why.** The clean reviews of the two merged PRs left these three points (CamCraftLabs#1419). The JA-MONOTO page
(monoto.co.jp/nc/, fetched 2026-12-26) really does hold 制御コントローラ once more, beside the PLC name, so the
old sentence was not true as written; the sentence above it — the only support for コントローラ as the machine's
NC control is a translated manual — still holds, because both uses name something else: a sub-unit of the control,
and the control unit as a part of the machine. A `.limit` text is a criterion the part is measured against
(compare `hinge.weld.measure`, a weld line at the hinge); 없음 states a fact and 없어야 함 states the criterion.
한계가 없습니다 can be read as permission ("any wall goes"); the check reports that no limit is defined for the
material or plastic, so 정해져 있지 않습니다 says what the check knows.

**Dropped.** The other languages: the issue names Korean only, and each language keeps its own wording until its
own review. The English sources: `step.open.limit` and `step.open.snap` carry the same reading in English, but
changing them would re-key `from` in every language and is a wording choice of the owner, not of this issue.
Raising or lowering any glossary row: not this issue.

**Cost to change.** A native Korean reader may reword any of the three texts; each is one line. A later decision
to accept コントローラ would revisit the CamCraftLabs#1310 rows, as that file already says.
