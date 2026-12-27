---
issue: 1294
summary: "The plate sizes of the thinner-plate hint are the size lists of two dealers, numbers only; a material without a list gets no hint"
---

## CamCraftLabs#1294 - where the plate sizes come from

**Decided.** The hint "a little less height, and the next thinner plate is enough" takes its sizes from the
public size lists of two dealers, opened on 2026-12-27: aluminium-online-shop.de for metric aluminium
plate, and Midwest Steel & Aluminum for inch plate in 6061, 7075, 2024 and A36. Only the numbers are in
`data/machinability/plate-stock.json`, each list with its page and the day.

**Why a dealer.** The question is what a shop can buy, and a dealer's list answers that. Dealers differ
(metals4u.co.uk also lists 16 mm aluminium), so the hint says to ask one's own.

**The metric list is of EN AW-6082,** the common metric plate, and serves the material 6061. No metric
list was read for the other three, so they get inch sizes only. Every other material gets no hint.

**Both units.** The settings do not say in which unit a shop buys. The hint names both, and is silent when
the part is as thick as a plate of either.

**Dropped.** An allowance for cutting both outer faces: no source gives one, so the hint is silent with
`machine_stock_faces` and else says that it counts with these faces left as the plate comes.
