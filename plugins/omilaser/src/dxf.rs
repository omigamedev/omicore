//! The LightBurn DXF profile OmiLaser ships (omicore#53), for SolidCraft's own Export Flat Pattern
//! as DXF (`sheet.export_dxf`, `docs/formats/dxf-profiles.md` in SolidCraft 0.51). LightBurn
//! ignores a DXF's layer names and puts each entity on the layer whose colour is nearest its
//! AutoCAD colour index, so each role gets an index that lands on one layer only (the laser notes,
//! section 1): cut 1 on C02, etch 5 on C01, pockets 3 on C03, cut text 6 on C07. Indices 0 and 7
//! (by block, white or black), 30 (C05 and T1 alike) and 42 (C12 and C13) are avoided. The package
//! carries it as `dxf/lightburn.json`; build.sh copies it in.

/// The profile, as the package carries it.
pub const LIGHTBURN: &str = include_str!("../dxf/lightburn.json");

/// The LightBurn layer each colour index the profile uses lands on.
pub const LAYERS: [(u64, &str); 4] = [(1, "C02"), (5, "C01"), (3, "C03"), (6, "C07")];

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    /// The roles SolidCraft 0.51's DXF profiles know.
    const ROLES: [&str; 12] = ["outline", "cut", "cut_text", "etch", "bend_up", "bend_down", "bend_notes", "pockets", "perforation", "roll", "form_up", "form_down"];

    #[test]
    fn the_lightburn_profile_is_one_solidcraft_reads_and_lightburn_sorts_by_colour() {
        let p: Value = serde_json::from_str(LIGHTBURN).unwrap();
        assert_eq!(p["format"], "solidcraft-dxf-profile");
        assert_eq!(p["version"], 1);
        assert!(LIGHTBURN.len() < 1 << 20);
        let roles = p["roles"].as_object().unwrap();
        assert_eq!(roles.len(), ROLES.len(), "every role is given, so the file says what it does with each");
        let mut layers: Vec<(String, u64, String)> = Vec::new();
        for (role, r) in roles {
            assert!(ROLES.contains(&role.as_str()), "{role} is no role SolidCraft knows");
            let fields = r.as_object().unwrap();
            assert!(fields.keys().all(|k| ["on", "layer", "color", "linetype"].contains(&k.as_str())), "{role}: {fields:?}");
            assert!(r["on"].is_boolean(), "{role}");
            if r["on"] == false {
                continue;
            }
            let layer = r["layer"].as_str().unwrap();
            assert!(!layer.is_empty() && layer.len() <= 200 && layer != "0" && layer.bytes().all(|b| b.is_ascii_alphanumeric() || b"-_.#$() ".contains(&b)), "{role}: {layer}");
            let colour = r["color"].as_u64().unwrap();
            assert!((1..=255).contains(&colour) && ![7, 30, 42].contains(&colour), "{role}: ACI {colour} lands on no single LightBurn layer");
            assert!(LAYERS.iter().any(|(c, _)| *c == colour), "{role}: ACI {colour}");
            let linetype = r["linetype"].as_str().unwrap();
            assert!(["continuous", "dashed", "hidden"].contains(&linetype));
            // Roles that share a layer agree on its colour and its linetype.
            let name = layer.to_lowercase();
            if let Some((_, c, l)) = layers.iter().find(|(n, ..)| *n == name) {
                assert!(*c == colour && l == linetype, "{role} disagrees on layer {layer}");
            }
            layers.push((name, colour, linetype.to_owned()));
        }
        // What the laser cuts goes to C02, what it marks elsewhere; bends and notes stay out.
        let on = |role: &str| roles[role]["on"] == true;
        assert_eq!((roles["outline"]["color"].as_u64(), roles["cut"]["color"].as_u64()), (Some(1), Some(1)));
        assert_eq!(roles["pockets"]["color"].as_u64(), Some(3));
        assert!(!on("bend_up") && !on("bend_down") && !on("bend_notes") && !on("roll") && !on("form_up") && !on("form_down"));
        // Every colour lands on another layer than every other.
        let mut seen: Vec<&str> = LAYERS.iter().map(|(_, l)| *l).collect();
        seen.dedup();
        assert_eq!(seen.len(), LAYERS.len());
    }
}
