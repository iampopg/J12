//! Cousin / typosquat / visual-confusable domain detection for BEC investigations.

fn visual_skeleton(label: &str) -> String {
    label
        .replace("rn", "m")
        .replace("vv", "w")
        .replace('0', "o")
        .replace('1', "l")
        .replace('-', "")
}

fn edit_distance_le_1(a: &str, b: &str) -> bool {
    let ac: Vec<char> = a.chars().collect();
    let bc: Vec<char> = b.chars().collect();
    if ac.len().abs_diff(bc.len()) > 1 {
        return false;
    }
    let (mut i, mut j, mut diffs) = (0usize, 0usize, 0usize);
    while i < ac.len() && j < bc.len() {
        if ac[i] == bc[j] {
            i += 1;
            j += 1;
        } else {
            diffs += 1;
            if diffs > 1 {
                return false;
            }
            if ac.len() > bc.len() {
                i += 1;
            } else if bc.len() > ac.len() {
                j += 1;
            } else {
                i += 1;
                j += 1;
            }
        }
    }
    if i < ac.len() || j < bc.len() {
        diffs += 1;
    }
    diffs == 1
}

/// Returns true if `candidate` is a likely typosquat, TLD-swap, or homoglyph lookalike of `protected`.
pub fn is_lookalike_domain(candidate: &str, protected: &str) -> bool {
    let cand_base = candidate.split('.').next().unwrap_or("");
    let prot_base = protected.split('.').next().unwrap_or("");
    if cand_base.len() < 4 || prot_base.len() < 4 || candidate.ends_with(&format!(".{}", protected)) {
        return false;
    }
    if cand_base == prot_base && candidate != protected {
        return true;
    }
    if visual_skeleton(cand_base) == visual_skeleton(prot_base) {
        return true;
    }
    edit_distance_le_1(cand_base, prot_base)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bec_lookalike_domains() {
        assert!(is_lookalike_domain("enr0n.com", "enron.com"));
        assert!(is_lookalike_domain("rnicrosoft.com", "microsoft.com"));
        assert!(is_lookalike_domain("enron.co", "enron.com"));
        assert!(is_lookalike_domain("acmecorp.com", "acmec0rp.com"));
        assert!(!is_lookalike_domain("mail.enron.com", "enron.com"));
        assert!(!is_lookalike_domain("google.com", "enron.com"));
    }
}
