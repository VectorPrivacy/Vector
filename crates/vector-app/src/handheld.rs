//! Whether this is a handheld gaming PC (a Steam Deck, an Ally), by the names its firmware gives.

/// Matched by maker and model: several of these firms also sell laptops and mini PCs.
fn is_handheld(maker: &str, model: &str) -> bool {
    let (maker, model) = (maker.trim().to_ascii_lowercase(), model.trim().to_ascii_lowercase());
    let has = |names: &[&str]| names.iter().any(|n| model.contains(n));
    match maker.as_str() {
        "valve" => matches!(model.as_str(), "jupiter" | "galileo"),
        "lenovo" => matches!(model.as_str(), "83e1" | "83l3" | "83n6" | "83q2" | "83q3" | "83n0" | "83n1"), // Legion Go, Go S, Go 2
        "gpd" => ["g1617-", "g1618-", "g1619-"].iter().any(|n| model.starts_with(n)), // Win Mini, Win 4, Win Max 2
        "ayaneo" | "ayadevice" => !model.starts_with("am") && !model.contains("mini pc"), // i18n-exempt: firmware names
        "ayn" => model.starts_with("loki"),
        m if m.starts_with("micro-star") => model.starts_with("claw"),
        _ => has(&["rog ally", "rog xbox ally", "onexplayer", "one xplayer", "onexfly", "aokzoe", "zotac gaming zone", "nitro blaze", "win600"]), // i18n-exempt: firmware names
    }
}

#[cfg(target_os = "linux")]
fn firmware() -> Option<(String, String)> {
    let read = |name: &str| std::fs::read_to_string(format!("/sys/class/dmi/id/{name}")).ok();
    Some((read("sys_vendor")?, read("product_name")?))
}

#[cfg(windows)]
fn firmware() -> Option<(String, String)> {
    use windows::Win32::System::Registry::{HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ, RegGetValueW};
    use windows::core::{PCWSTR, w};
    let read = |name: PCWSTR| {
        let mut data = [0u16; 128];
        let mut size = size_of_val(&data) as u32;
        // SAFETY: a string read into a buffer of the size passed.
        let got = unsafe {
            RegGetValueW(HKEY_LOCAL_MACHINE, w!("HARDWARE\\DESCRIPTION\\System\\BIOS"), name, RRF_RT_REG_SZ, None, Some(data.as_mut_ptr().cast()), Some(&mut size)) // i18n-exempt: registry path
        };
        let len = data.iter().position(|&c| c == 0).unwrap_or(data.len());
        got.is_ok().then(|| String::from_utf16_lossy(&data[..len]))
    };
    Some((read(w!("SystemManufacturer"))?, read(w!("SystemProductName"))?))
}

#[cfg(not(any(target_os = "linux", windows)))]
fn firmware() -> Option<(String, String)> {
    None
}

pub fn this_device() -> bool {
    firmware().is_some_and(|(maker, model)| is_handheld(&maker, &model))
}

#[cfg(test)]
mod tests {
    use super::is_handheld;

    #[test]
    fn handhelds_are_told_from_their_makers_other_computers() {
        for (maker, model) in [
            ("Valve", "Jupiter\n"),
            ("Valve", "Galileo"),
            ("ASUSTeK COMPUTER INC.", "ROG Ally RC71L_RC71L"),
            ("ASUSTeK COMPUTER INC.", "ROG Xbox Ally X RC73XA"),
            ("LENOVO", "83E1"),
            ("Micro-Star International Co., Ltd.", "Claw 8 AI+ A2VM"),
            ("GPD", "G1618-04"),
            ("AYANEO", "AIR Plus"),
            ("ayn", "Loki Zero"),
            ("ONE-NETBOOK", "ONEXPLAYER X1 A"),
            ("ZOTAC", "ZOTAC GAMING ZONE"),
        ] {
            assert!(is_handheld(maker, model), "{maker} {model}");
        }
        for (maker, model) in [
            ("Valve", "Fremont"),
            ("ASUSTeK COMPUTER INC.", "ROG Strix G16"),
            ("LENOVO", "82WQ"),
            ("Micro-Star International Co., Ltd.", "Katana 15"),
            ("GPD", "G1628-04"),
            ("AYANEO", "AM01"),
            ("Apple Inc.", "Mac16,5"),
        ] {
            assert!(!is_handheld(maker, model), "{maker} {model}");
        }
    }
}
