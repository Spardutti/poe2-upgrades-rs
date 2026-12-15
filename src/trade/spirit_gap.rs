use crate::pob::BuildStats;

pub fn spirit_gap(target: &BuildStats, yours: &BuildStats) -> f64 {
    let reserved = target.spirit - target.spirit_unreserved;
    (reserved - yours.spirit).max(0.0)
}

#[cfg(test)]
#[path = "spirit_gap_tests.rs"]
mod tests;
