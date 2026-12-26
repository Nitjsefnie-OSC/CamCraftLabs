//! Texts of the advice for the pour (CamCraftLabs#1406, part B), for somebody who casts a part for
//! the first time. Provenance: our own wording; the sources of each step are in pour.rs and in
//! docs/decisions/1406-pour-advice.md.
use findings::catalog::Entries;

#[rustfmt::skip]
pub const ENTRIES: Entries = &[
    // Steps for a beginner who pours metal into a sand mold or a metal mold, in the order of work.
    // `.line` is one short instruction; `.more` opens under it on a click. The feeder (riser) is a
    // store of liquid metal on the part, the sprue the channel down which the metal falls, the
    // runner the channel along the mold, a gate the inlet of the part, the basin the hollow at the
    // top that the metal is poured into. "One founder" is the maker of the video that is linked.
    ("pour.air.line", "Give the air a way out: at the joint of the mold halves and through very small holes."),
    ("pour.air.more", "Such holes let the air out and hold the metal back. No source here gives a size for them."),
    ("pour.basin.line", "Cut the pouring basin beside the sprue, with a low, rounded ridge between them."),
    ("pour.basin.more", "Pour into the basin, never straight down the sprue. The ridge holds the metal back until the basin fills; then the sprue fills at once and takes in no air. One founder makes the ridge only 5 to 10 mm higher than the floor of the basin, because with a higher ridge the sprue never runs full, and puts the basin close to the edge of the box, so that the ladle can come low."),
    ("pour.clamp.line", "Clamp the mold halves together before you pour."),
    ("pour.clamp.more", "The metal pushes the halves apart. When they open, it can run out at the joint."),
    ("pour.coat.line", "Coat the mold, and let the coating dry fully."),
    ("pour.coat.more", "The coating keeps the metal from sticking and keeps the heat in, and its rough face lets air out. A wet coating makes steam."),
    ("pour.cool.line", "Leave the mold closed until the metal is solid and strong."),
    ("pour.cool.more", "A thick part and its feeder can still be liquid inside when they look solid. No source here gives a time: it depends on the thickness."),
    ("pour.feeder.line", "Put the feeder (riser) on the thickest place of the part."),
    ("pour.feeder.more", "Metal shrinks while it freezes. The feeder must freeze last, so that it can still give metal to the thick place."),
    ("pour.gate.line", "Lead the metal through the feeder into the part. Sources differ on this."),
    ("pour.gate.more", "For it: the feeder then gets the hottest metal, and air from the start of the pour goes up the feeder and not into the part. That is one founder's practice. Against it: a university guide leads the metal through the part into a feeder at its side, and says that this works best."),
    ("pour.low.line", "Keep the sprue short: no tall funnel on top of the mold."),
    ("pour.low.more", "The higher the metal falls, the faster it gets. It then takes in air and is pressed into the sand, and the part gets a rough face. That is one founder's practice: a height of about 3 inches was enough for a small part."),
    ("pour.low_metal.more", "The higher the metal falls, the faster it gets, and the more air it takes in. That is one founder's practice."),
    ("pour.open.line", "Take the part out soon after it is solid."),
    ("pour.open.more", "The part shrinks onto the cores of the mold. When it stays in too long, it can tear. No source here gives a time for every part; one founder waits about 20 seconds with small ones. Never open the mold while the metal is still liquid."),
    ("pour.runner.line", "Cut the runner below the gates, and let it run on past the last gate."),
    ("pour.runner.more", "The first metal is the coldest and dirtiest. It runs on into the dead end and stays out of the part. Sources differ on the height: one founder cuts the runner in the lower half of the mold and the gate in the upper half, and metal that comes in from below fills the part quietly. A handbook puts most of the runner in the upper half and the gates at the joint."),
    ("pour.runner_metal.line", "Let the runner run on past the last gate."),
    ("pour.runner_metal.more", "The first metal is the coldest and dirtiest. It runs on into the dead end and stays out of the part."),
    ("pour.stream.line", "Pour low and without a stop, and keep the basin full to the end."),
    ("pour.stream.more", "Hold the lip of the ladle almost on the basin. When the level drops too far, the sprue takes in air. The metal runs faster soon after the start, so be ready to pour faster too. That is one founder's practice."),
    ("pour.tilt.line", "Pour low, calmly and without a stop."),
    ("pour.tilt.more", "Metal that falls far takes in air. Some molds are tilted during the pour: the metal then rolls in quietly and does not fall. That is one founder's practice."),
    ("pour.trial.line", "Close the mold once as a trial, open it again and blow out the loose sand."),
    ("pour.trial.more", "Wear safety glasses and a dust mask for this: dust from the sand can harm your lungs. The trial shakes loose sand off and shows whether the cores fit. Look down the sprue too: it must be clear. Then close the mold. That is one founder's practice."),
    ("pour.trial_metal.line", "Close the mold once as a trial, with its cores, and blow out all loose bits."),
    ("pour.trial_metal.more", "Wear safety glasses and a dust mask for this: the dust can harm your lungs. A loose bit can keep the halves apart or end up in the part. That is one founder's practice."),
    ("pour.vent.line", "Push vents into the sand where thin sand stands between two metal faces."),
    ("pour.vent.more", "Thin sand gets very hot there, and its steam goes into the metal. Push a thin wire through the sand and pull it out again. That is one founder's practice."),
    ("pour.warm.line", "Warm the mold before the first pour."),
    ("pour.warm.more", "Later each casting keeps the mold warm for the next one. One founder says that the first casting is often not good. The note CAST-DRY gives the preheat for your metal when a source has one."),
    ("pour.weight.line", "Put a heavy weight on the upper half of the mold before you pour."),
    ("pour.weight.more", "The metal lifts the upper half. When it lifts, metal can run out at the joint."),
    ("pour.well.line", "Foot of the sprue: a smooth turn or a well. Sources differ on this."),
    ("pour.well.more", "For a well, a pocket under the sprue: it takes the force of the falling metal before the metal turns into the runner. Against it: the metal churns in the well and takes in air and oxide. A university guide therefore sees more use in a narrow turn, and one founder calls the well nonsense."),
    // Safety lines, always first. They must stay as strict in every language.
    ("pour.safe.air.line", "Pour outdoors or with good ventilation, and do not breathe the fumes."),
    ("pour.safe.air.more", "Metals with zinc, such as brass, and metals with lead give harmful fumes. Wear a respirator for metal fumes with them."),
    ("pour.safe.dry.line", "Everything that the metal touches must be dry: mold, tools, ladle and added metal."),
    ("pour.safe.dry.metal", "Water under molten metal turns to steam at once and throws the metal out. Heat a metal mold well above the boiling point of water before the first pour, and warm each tool before it touches the metal."),
    ("pour.safe.dry.sand", "Water under molten metal turns to steam at once and throws the metal out. Warm each tool before it touches the metal. Sources differ on green sand, which is always a little damp: one source says that the mold must be dried before the pour; one founder pours into it as it is and dries it only for fine detail. For a first casting, dry the mold."),
    ("pour.safe.floor.line", "Pour over a thick bed of dry sand, never over bare concrete or wet ground."),
    ("pour.safe.floor.more", "Molten metal makes concrete explode. Two handouts ask for at least 3 inches of sand under the whole work area."),
    ("pour.safe.people.line", "Nobody stands in line with the pour. Only those who pour are near the mold."),
    ("pour.safe.people.more", "Spilled metal can run very far. The sources keep everybody else away and out of the path of the metal; that nobody stands in line with the pour or leans over the mold is our own conclusion from this."),
    ("pour.safe.water.line", "Never bring water near molten metal, and never put water on a metal fire."),
    ("pour.safe.water.more", "It explodes. Keep a pile of dry sand and a shovel ready, for a fire and for spilled metal."),
    ("pour.safe.wear.line", "Wear a face shield over safety glasses, a leather apron, gloves and leather shoes."),
    ("pour.safe.wear.more", "Wear cotton, wool or leather under this gear: synthetic cloth melts onto the skin. No boots with an open top: metal falls in."),
    // The headings, and the name of a video with the minute and second of the place.
    ("pour.intro", "Advice for somebody who casts for the first time. It is no finding and does not change the score. It does not make a pour safe: have somebody with experience there."),
    ("pour.order", "In the order of work"),
    ("pour.safety", "Safety first"),
    ("pour.title", "Before you pour"),
    ("pour.video", "video by olfoundryman, at {at}"),
];
