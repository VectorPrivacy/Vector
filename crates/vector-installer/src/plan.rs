//! What a run offers, from what is already installed.

use std::cmp::Ordering;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Existing {
    pub dir: String,
    pub version: String,
    /// The installed exe is present and its hash matches nothing we know to be wrong: the host decides.
    pub exe_intact: bool,
    /// The product code of a Windows Installer (.msi) copy, which this per-user install replaces.
    pub msi: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Offer {
    Install,
    Update,
    Downgrade,
    Repair,
}

/// Dotted numeric versions, a `-n` preview suffix sorting after its release's absence of one.
pub fn compare(a: &str, b: &str) -> Ordering {
    fn parts(v: &str) -> (Vec<u64>, u64, bool) {
        let (core, pre) = v.split_once('-').map_or((v, None), |(c, p)| (c, Some(p)));
        let nums = core.split('.').map(|n| n.parse().unwrap_or(0)).collect();
        (nums, pre.and_then(|p| p.parse().ok()).unwrap_or(0), pre.is_some())
    }
    let (an, ap, apre) = parts(a);
    let (bn, bp, bpre) = parts(b);
    an.cmp(&bn).then_with(|| match (apre, bpre) {
        (true, false) => Ordering::Less,
        (false, true) => Ordering::Greater,
        _ => ap.cmp(&bp),
    })
}

/// The main action for a run: what the interactive window leads with.
pub fn offer(existing: Option<&Existing>, bundled: &str) -> Offer {
    let Some(e) = existing else { return Offer::Install };
    if !e.exe_intact {
        return Offer::Repair;
    }
    match compare(bundled, &e.version) {
        Ordering::Greater => Offer::Update,
        // Moving off an .msi copy is an install, whatever its version.
        Ordering::Equal if e.msi.is_some() => Offer::Update,
        Ordering::Equal => Offer::Repair,
        Ordering::Less => Offer::Downgrade,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn have(v: &str, intact: bool) -> Existing {
        Existing { dir: "d".into(), version: v.into(), exe_intact: intact, msi: None }
    }

    #[test]
    fn versions_order_with_previews_below_their_release() {
        assert_eq!(compare("0.6.0", "0.5.2"), Ordering::Greater);
        assert_eq!(compare("0.6.0-1", "0.6.0"), Ordering::Less);
        assert_eq!(compare("0.6.0-2", "0.6.0-1"), Ordering::Greater);
        assert_eq!(compare("0.10.0", "0.9.9"), Ordering::Greater);
    }

    #[test]
    fn the_offer_follows_what_is_installed() {
        assert_eq!(offer(None, "0.6.0"), Offer::Install);
        assert_eq!(offer(Some(&have("0.5.2", true)), "0.6.0"), Offer::Update);
        assert_eq!(offer(Some(&have("0.6.0", true)), "0.6.0"), Offer::Repair);
        assert_eq!(offer(Some(&have("0.7.0", true)), "0.6.0"), Offer::Downgrade);
        assert_eq!(offer(Some(&have("0.6.0", false)), "0.6.0"), Offer::Repair);
        assert_eq!(offer(Some(&Existing { msi: Some("{X}".into()), ..have("0.6.0", true) }), "0.6.0"), Offer::Update);
    }
}
