//! The Portuguese catalogs of Moldability, in Brazilian Portuguese, say what the English says
//! (CamCraftLabs#1107): one word for one thing, no word that names another thing or is European
//! Portuguese, no article at a filled value, and meanings that a reading corrected. tests/marks
//! compares numbers and codes; it cannot see these faults.
//! Provenance: our own tests; the words are those of data/glossary and scripts/plugin-text/senses.

mod catalog_words;

/// An English term, and the starts of the Portuguese words that name it.
const TERMS: [(&str, &[&str]); 25] = [
    ("boss", &["ressalto"]),
    ("riser", &["massalote"]),
    ("gusset", &["reforço"]),
    ("rib", &["nervura"]),
    ("undercut", &["contrassaída"]),
    ("lifter", &["extrator"]),
    ("side action", &["movimento"]),
    ("shut-off", &["vedação"]),
    ("parting line", &["partição"]),
    ("parting plane", &["partição"]),
    ("weld line", &["linha de solda", "linhas de solda"]),
    ("sink mark", &["rechupe"]),
    ("ingate", &["ataque"]),
    ("cosmetic face", &["aparente"]),
    ("projected area", &["projetada"]),
    ("living hinge", &["integra"]),
    ("texture", &["textur"]),
    ("crucible", &["cadinho"]),
    ("blind hole", &["cego"]),
    ("flow leader", &["guia de fluxo", "guias de fluxo"]),
    ("ejector", &["extrator"]),
    ("elongation at break", &["ruptura"]),
    ("draft", &["saída"]),
    ("cavity", &["cavidade"]),
    // The sand core of a casting is a macho.
    ("core", &["núcleo", "macho"]),
];

#[test]
fn one_thing_has_one_word() {
    catalog_words::one_word_for_one_thing("pt", &TERMS);
}

/// Words that name another thing here, and words of Portugal.
const NEVER: [(&str, &str); 17] = [
    ("amassado", "a blow makes one; a dent is a depressão"),
    ("faceamento", "a face is a surface: face"),
    ("distância de segurança", "clearance is folga"),
    ("passe de acabamento", "a finish is the surface"),
    ("pastilha", "an insert of a mold is inserto"),
    ("congel", "metal freezes: solidificar"),
    ("insegur", "it can mean uncertain: perigoso"),
    ("nervura de fluxo", "a flow leader is no rib"),
    (
        "reduzida pela contração",
        "a scaled cavity is larger than the part",
    ),
    ("constataç", "a finding is an achado, as in Machinability"),
    ("contradesmolde", "an undercut is a contrassaída"),
    ("saliência", "a boss is a ressalto"),
    ("ficheiro", "a file is an arquivo in Brazil"),
    ("ecrã", "a screen is a tela in Brazil"),
    ("soldadura", "a weld is a solda in Brazil"),
    ("elastómero", "elastômero in Brazil"),
    (
        "força de fecho",
        "the clamp force is the força de fechamento",
    ),
];

#[test]
fn a_word_for_another_thing_is_not_used() {
    catalog_words::never_says("pt", &NEVER);
}

/// The values that are words. Their gender and number are not known.
const NAMED: [&str; 14] = [
    "{material}",
    "{silicone}",
    "{epoxy}",
    "{metal}",
    "{mold}",
    "{side}",
    "{place}",
    "{places}",
    "{faces}",
    "{name}",
    "{machine}",
    "{process}",
    "{crucible}",
    "{braced}",
];

/// Neither an article nor a preposition joined with one stands right before such a value: "do
/// {material}" is wrong for "resina".
#[test]
fn no_article_stands_before_a_filled_value() {
    let articles = [
        "o", "a", "os", "as", "um", "uma", "do", "da", "dos", "das", "no", "na", "nos", "nas",
        "ao", "à", "aos", "às", "pelo", "pela", "num", "numa",
    ];
    let mut wrong = Vec::new();
    for (id, _, text) in catalog_words::texts("pt") {
        for value in NAMED {
            for (at, _) in text.match_indices(value) {
                let Some(before) = text[..at].strip_suffix(' ') else {
                    continue;
                };
                let word = before.rsplit([' ', '\n', '(']).next().unwrap_or_default();
                if articles.contains(&word.to_lowercase().as_str()) {
                    wrong.push(format!("{id}: {word} {value}: {text}"));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Texts whose meaning a reading corrected, with the words that carry the meaning.
const SAYS: [(&str, &str); 17] = [
    // Past the elastic strain it stays deformed; "além disso" is "moreover".
    ("mold.rule.MOLD-STRIP.why", "acima desse limite"),
    // No round was found, so the radius is too small, and all is not well.
    ("hinge.radius.none.what", "o raio está abaixo do mínimo"),
    // A flat narrower than 0.25 mm is a knife edge too, and not every flat.
    (
        "mold.rule.RUBBER-KNIFE-EDGE.numbers",
        "termina com menos de 0.25 mm de largura",
    ),
    // A harder rubber: an undercut has no hardness.
    ("mold.rule.RUBBER-UNDERCUT.why", "em borracha mais dura"),
    // As a cost, and with no limit given: not a cost without limit.
    ("cli.check.usage", "como custo (sem limite definido)"),
    // Weld lines round the holes, and no circular holes.
    ("cli.check.usage", "em volta de furos"),
    // The parting plane that the check takes is flat.
    ("mcp.check_part.about", "plano de partição plano"),
    // Four times the wall, and not four walls.
    (
        "mold.rule.ROTO-PASSAGE.suggestions.1f5dfa47.fix",
        "4 vezes a espessura da parede",
    ),
    // The shot reached the flow length, and not the wall.
    (
        "field.measured_ratio",
        "comprimento de fluxo que a sua própria injetada",
    ),
    // The rib is read as wide as a step, not wider by one.
    ("air.thin", "como se tivesse um passo inteiro de largura"),
    // The plastic that froze in the runner is taken out, not the channel.
    (
        "make.three_plate.plates",
        "o plástico solidificado no canal",
    ),
    // Ready to make; "pronto" alone can be finished.
    ("score.ready", "pronto para fabricar"),
    // Joined to the wall, and not melted with it.
    ("mold.rule.MOLD-BOSS.why", "unido a uma parede"),
    // Larger by the shrinkage.
    ("mold.rule.MOLD-SHRINK.why", "a cavidade é feita maior"),
    // Pour into the basin, never down the sprue.
    ("pour.basin.more", "nunca direto no canal de descida"),
    // Not a safe stretch.
    ("cli.stretch.limits", "não um estiramento seguro"),
    // A silicone mold is poured, so its gate is no point of injection.
    ("silicone.piece.gate", "entrada"),
];

#[test]
fn a_corrected_meaning_stays() {
    catalog_words::says("pt", &SAYS);
}

/// `1 local`, `2 locais`: the noun after a count.
const COUNTS: [(&str, &str); 6] = [
    ("summary.findings.one", "{n} achado:"),
    ("summary.findings.other", "{n} achados:"),
    ("step.places.one", "{n} local"),
    ("step.places.other", "{n} locais"),
    ("step.stay.one", "{n} local permanece"),
    ("step.stay.other", "{n} locais permanecem"),
];

#[test]
fn a_count_has_the_form_of_its_noun() {
    catalog_words::says("pt", &COUNTS);
}
