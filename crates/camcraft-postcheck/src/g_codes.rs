//! G codes that the control does not have. Each rule cites its control's fact; the number of a G word is
//! read to tenths, as in RS-274/NGC (NIST IR 6556, section 3.5). Our own code (CamCraftLabs#663).

use camcraft_nclint::token::{Block, Code};
use serde::{Deserialize, Serialize};

use crate::binding::Rule;
use crate::run::{Ctx, fmt_num};

/// Which G codes a control does not have.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GCodeSet {
    /// Each G code that is not in this list, which is complete.
    AllBut(Vec<String>),
    /// These G codes. Nothing is said of the others.
    These(Vec<String>),
    /// Each G code with a number above this one.
    Above(u32),
}

impl GCodeSet {
    /// The codes that the set lists.
    pub fn listed(&self) -> &[String] {
        match self {
            Self::AllBut(codes) | Self::These(codes) => codes,
            Self::Above(_) => &[],
        }
    }

    /// What is wrong with a G code, if anything. `listed` are the codes of the set, parsed.
    fn fault(&self, code: Code, listed: &[Code]) -> Option<String> {
        let name = fmt_num(code.1);
        match self {
            Self::AllBut(_) => (!listed.contains(&code))
                .then(|| format!("G{name}: the control has no such G code")),
            Self::These(_) => listed
                .contains(&code)
                .then(|| format!("G{name} is not supported on this control")),
            Self::Above(max) => (code.1 > i64::from(*max) * 10)
                .then(|| format!("G{name}: the highest G number of the control is {max}")),
        }
    }
}

/// Checks each G code of a block. The first rule that a code breaks reports it. The G65 of a macro
/// call is a code like any other: a control without macro calls refuses it.
pub(crate) fn check(cx: &mut Ctx<'_>, b: &Block) {
    let hits: Vec<(&Rule, String)> = b
        .codes('G')
        .filter_map(|code| {
            cx.rules().find_map(|(r, listed)| match r {
                Rule::GCodes { set, .. } => Some((r, set.fault(code, listed)?)),
                _ => None,
            })
        })
        .collect();
    for (r, msg) in hits {
        cx.emit(r, "g-codes", b.line, msg);
    }
}
