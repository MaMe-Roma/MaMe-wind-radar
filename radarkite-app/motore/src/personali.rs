//! Regole personali per spot (4.2): direzioni buone scelte sulla rosa dei venti, vento minimo e ore di fila.
//! Finche' uno spot non ha una regola salvata vale quella di partenza: le direzioni scelte da Mattia (29/11/2026).
//! Le regole stanno nel file regole-spot.json della cartella dell'app, accanto a impostazioni.txt.

use std::collections::HashMap;
use std::path::Path;
use std::sync::{OnceLock, RwLock};

use serde_json::{json, Value};

use crate::regole::{Spot, ORE_MIN, PUNTI, SOGLIA};

pub const FILE: &str = "regole-spot.json";
const N8: [&str; 8] = ["N", "NE", "E", "SE", "S", "SW", "W", "NW"];

#[derive(Clone, Debug, PartialEq)]
pub struct Regola {
    /// 8 o 16 spicchi
    pub settori: usize,
    /// spicchi accesi, in senso orario da nord
    pub dir: Vec<bool>,
    pub soglia: f64,
    pub ore: i64,
    /// centro della rosa scelto con "Sposta il centro"
    pub centro: Option<(f64, f64)>,
}

pub fn nomi(settori: usize) -> Vec<&'static str> {
    if settori == 16 { PUNTI.to_vec() } else { N8.to_vec() }
}

impl Regola {
    /// Vero se il vento che arriva da deg (gradi, convenzione meteo) cade in uno spicchio acceso.
    /// Sul confine tra due spicchi vale quello dopo, in senso orario.
    pub fn buona(&self, deg: f64) -> bool {
        let w = 360.0 / self.settori as f64;
        let d = ((deg % 360.0) + 360.0) % 360.0;
        let i = ((d + w / 2.0) / w).floor() as usize % self.settori;
        self.dir.get(i).copied().unwrap_or(false)
    }

    fn da_json(v: &Value) -> Option<Regola> {
        let settori = if v["settori"].as_u64() == Some(16) { 16 } else { 8 };
        let scelte: Vec<String> = v["dir"].as_array()?.iter().filter_map(|x| x.as_str().map(|s| s.trim().to_uppercase())).collect();
        let dir = nomi(settori).iter().map(|n| scelte.iter().any(|s| s == n)).collect();
        let soglia = v["soglia"].as_f64().filter(|x| (5.0..=40.0).contains(x)).unwrap_or(SOGLIA);
        let ore = v["ore"].as_i64().filter(|x| (1..=6).contains(x)).unwrap_or(ORE_MIN);
        let centro = v["centro"].as_array().and_then(|c| Some((c.first()?.as_f64()?, c.get(1)?.as_f64()?)));
        Some(Regola { settori, dir, soglia, ore, centro })
    }

    pub fn json(&self) -> Value {
        let dir: Vec<&str> = nomi(self.settori).into_iter().zip(&self.dir).filter(|(_, b)| **b).map(|(n, _)| n).collect();
        json!({ "settori": self.settori, "dir": dir, "soglia": self.soglia, "ore": self.ore,
                "centro": self.centro.map(|(a, b)| json!([a, b])).unwrap_or(Value::Null) })
    }
}

/// Regole di partenza di Radar kite (4.2): le rose di Mattia, 16 spicchi, 15 kts per 2 ore di fila.
/// Valgono per tutti finche' non salvano la loro rosa. Gli spot nuovi senza riga qui usano ok/terra di regole.rs.
const PARTENZA: &[(&str, &[&str])] = &[
    ("sag", &["SE", "SSE", "S", "SSW", "SW", "WSW", "W", "WNW", "NW"]),
    ("msn", &["SE", "SSE", "S", "SSW", "SW", "WSW", "W", "WNW", "NW"]),
    ("fregene", &["SSE", "S", "SSW", "SW", "WSW", "W", "WNW", "NW", "NNW"]),
    ("ostia", &["SE", "SSE", "S", "SSW", "SW", "WSW", "W", "WNW"]),
    ("torva", &["SSE", "S", "SSW", "SW", "WSW", "W", "WNW", "NW"]),
    ("anzio", &["NE", "ENE", "E", "ESE", "SE", "SSE", "S", "SSW", "SW"]),
    ("latina", &["SE", "SSE", "S", "SSW", "SW", "WSW", "W", "WNW"]),
    ("fondi", &["ESE", "SE", "SSE", "S", "SSW", "SW", "WSW", "W"]),
    ("vigna", &["N", "NNE", "NE", "ENE", "E", "NW", "NNW"]),
];

fn partenza(id: &str) -> Option<Regola> {
    PARTENZA.iter().find(|(i, _)| *i == id).map(|(_, d)| Regola {
        settori: 16, dir: nomi(16).iter().map(|n| d.contains(n)).collect(), soglia: SOGLIA, ore: ORE_MIN, centro: None,
    })
}

fn tutte() -> &'static RwLock<HashMap<String, Regola>> {
    static R: OnceLock<RwLock<HashMap<String, Regola>>> = OnceLock::new();
    R.get_or_init(|| RwLock::new(HashMap::new()))
}

fn leggi(cartella: &Path) -> HashMap<String, Regola> {
    let t = std::fs::read_to_string(cartella.join(FILE)).unwrap_or_default();
    let v: Value = serde_json::from_str(&t).unwrap_or(Value::Null);
    v.as_object().map(|o| o.iter().filter_map(|(k, x)| Some((k.clone(), Regola::da_json(x)?))).collect()).unwrap_or_default()
}

/// Carica le regole salvate. None (confronto con la 3.4) = regole di Radar kite per tutti.
pub fn carica(cartella: Option<&Path>) {
    *tutte().write().unwrap() = cartella.map(leggi).unwrap_or_default();
}

/// Regola in uso per lo spot: quella salvata da chi usa l'app, altrimenti quella di partenza.
pub fn di(id: &str) -> Option<Regola> {
    tutte().read().unwrap().get(id).cloned().or_else(|| partenza(id))
}

/// Vero se lo spot ha una rosa salvata da chi usa l'app.
pub fn tua(id: &str) -> bool {
    tutte().read().unwrap().contains_key(id)
}

pub fn soglia(s: &Spot) -> f64 {
    di(s.id).map(|r| r.soglia).unwrap_or(SOGLIA)
}

pub fn ore_min(s: &Spot) -> i64 {
    di(s.id).map(|r| r.ore).unwrap_or(ORE_MIN)
}

/// Firma delle regole: quando cambia si rifanno i calcoli dei giorni passati.
pub fn firma() -> String {
    let m = tutte().read().unwrap();
    let mut k: Vec<String> = m.iter().map(|(id, r)| format!("{id}:{}", r.json())).collect();
    k.sort();
    k.join("|")
}

/// Pulsante Salva del pannello: radarkite://regola?id=..&s=8&d=SE,S&k=15&o=2&c=lat,lon
/// (reset=1 = torna alla regola di Radar kite). Restituisce cosa e' stato salvato, per il registro.
pub fn salva(cartella: &Path, q: &HashMap<String, String>) -> Result<String, String> {
    let id = q.get("id").cloned().unwrap_or_default();
    let mut m = leggi(cartella);
    let testo = if q.contains_key("reset") {
        m.remove(&id);
        format!("{id}: regola di Radar kite")
    } else {
        let c = q.get("c").and_then(|c| c.split_once(',')).and_then(|(a, b)| Some(json!([a.trim().parse::<f64>().ok()?, b.trim().parse::<f64>().ok()?])));
        let v = json!({
            "settori": q.get("s").and_then(|x| x.parse::<u64>().ok()).unwrap_or(8),
            "dir": q.get("d").map(|d| d.split(',').filter(|x| !x.is_empty()).collect::<Vec<_>>()).unwrap_or_default(),
            "soglia": q.get("k").and_then(|x| x.parse::<f64>().ok()),
            "ore": q.get("o").and_then(|x| x.parse::<i64>().ok()),
            "centro": c,
        });
        let r = Regola::da_json(&v).ok_or("regola non valida")?;
        let t = format!("{id}: {}", r.json());
        m.insert(id.clone(), r);
        t
    };
    let out: serde_json::Map<String, Value> = m.iter().map(|(k, r)| (k.clone(), r.json())).collect();
    std::fs::write(cartella.join(FILE), serde_json::to_string_pretty(&Value::Object(out)).unwrap_or_default()).map_err(|e| format!("file non scritto: {e}"))?;
    *tutte().write().unwrap() = m;
    Ok(testo)
}

#[cfg(test)]
mod prove {
    use super::*;

    fn r(settori: usize, accesi: &[&str]) -> Regola {
        let dir = nomi(settori).iter().map(|n| accesi.contains(n)).collect();
        Regola { settori, dir, soglia: SOGLIA, ore: ORE_MIN, centro: None }
    }

    #[test]
    fn partenza_per_tutti_gli_spot() {
        for s in crate::regole::spot() {
            let r = partenza(s.id).expect(s.id);
            assert_eq!((r.settori, r.soglia, r.ore), (16, SOGLIA, ORE_MIN));
        }
        let v = partenza("vigna").unwrap();
        assert!(v.buona(0.0) && v.buona(90.0) && !v.buona(112.5) && !v.buona(292.5) && v.buona(315.0));
    }

    #[test]
    fn spicchi_e_confini() {
        let x = r(8, &["N", "SW"]);
        assert!(x.buona(0.0) && x.buona(350.0) && x.buona(359.9) && x.buona(-5.0) && x.buona(365.0));
        assert!(!x.buona(22.5)); // confine N/NE: vale NE (senso orario)
        assert!(x.buona(337.5)); // confine NW/N: vale N
        assert!(x.buona(225.0) && !x.buona(247.5) && x.buona(202.5));
        let y = r(16, &["NNW"]);
        assert!(y.buona(337.5) && y.buona(326.25) && !y.buona(348.75));
    }

    #[test]
    fn salva_e_rilegge() {
        let d = std::env::temp_dir().join(format!("rk-prova-regole-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let q: HashMap<String, String> = [("id", "fregene"), ("s", "16"), ("d", "SE,s,SSW"), ("k", "17"), ("o", "3"), ("c", "41.86846,12.18100")]
            .iter().map(|(a, b)| (a.to_string(), b.to_string())).collect();
        salva(&d, &q).unwrap();
        carica(Some(&d));
        let g = di("fregene").unwrap();
        assert_eq!((g.settori, g.soglia, g.ore, g.centro), (16, 17.0, 3, Some((41.86846, 12.181))));
        assert!(g.buona(180.0) && g.buona(202.5) && !g.buona(225.0));
        let reset: HashMap<String, String> = [("id".to_string(), "fregene".to_string()), ("reset".to_string(), "1".to_string())].into();
        salva(&d, &reset).unwrap();
        assert!(!tua("fregene") && di("fregene") == partenza("fregene"));
        carica(None);
        let _ = std::fs::remove_dir_all(&d);
    }
}
