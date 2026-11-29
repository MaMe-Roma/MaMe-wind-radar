//! Cartine degli spot per il pannello della rosa dei venti (4.2), © OpenStreetMap contributors (CC BY-SA).
//! Scaricate una volta sola e messe dentro l'app: il pannello funziona anche senza internet.
//! Ogni immagine e' 1152x896 pixel allo zoom 17, centrata sul centro della rosa (regole::costa).

use std::path::Path;

static CARTINE: &[(&str, &[u8])] = &[
    ("sag", include_bytes!("../cartine/sag.jpg")),
    ("msn", include_bytes!("../cartine/msn.jpg")),
    ("fregene", include_bytes!("../cartine/fregene.jpg")),
    ("ostia", include_bytes!("../cartine/ostia.jpg")),
    ("torva", include_bytes!("../cartine/torva.jpg")),
    ("anzio", include_bytes!("../cartine/anzio.jpg")),
    ("latina", include_bytes!("../cartine/latina.jpg")),
    ("fondi", include_bytes!("../cartine/fondi.jpg")),
    ("vigna", include_bytes!("../cartine/vigna.jpg")),
];

/// Nome del file della cartina dello spot (None per gli spot senza cartina: la pagina la scarica da OpenStreetMap).
pub fn file(id: &str) -> Option<String> {
    CARTINE.iter().any(|(i, _)| *i == id).then(|| format!("cartina-{id}.jpg"))
}

/// Mette le cartine nella cartella dell'app, accanto a report.html (solo se mancano o sono cambiate).
pub fn scrivi(cartella: &Path) {
    for (id, b) in CARTINE {
        let f = cartella.join(format!("cartina-{id}.jpg"));
        if std::fs::metadata(&f).map(|m| m.len() != b.len() as u64).unwrap_or(true) {
            let _ = std::fs::write(&f, b);
        }
    }
}
