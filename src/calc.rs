//! Cálculos baseados no Manual de Contagem de Carboidratos SBD 2023.
//!
//! Referências do Manual:
//! - Bolus alimentar (p. 36): CHO (g) / Relação Insulina:CHO (padrão 1 UI : 15 g)
//! - Bolus de correção (p. 37-38): (Glicemia atual - Glicemia meta) / Fator de Sensibilidade
//! - Regra 1800 (p. 37-38): 1800 / Dose Total Diária (TDD)
//! - Regra de 3 (p. 26): (Peso consumido × CHO da porção) / Peso da porção
//! - Carboidratos Líquidos / Net Carbs (pp. 42-45):
//!     CHO Total - 50% das Fibras (se > 5g) - 50% dos Polióis (se > 5g)
//! - Hipoglicemia (pp. 40-41):
//!     Nível 1 (54 a 70 mg/dL): 15g de CHO rápido + aguardar 15 min
//!     Nível 2 (< 54 mg/dL): 30g de CHO rápido + aguardar 15 min
//! - Tempo no Alvo / TIR (p. 22): 70 a 180 mg/dL

use crate::models::{GlucoseEntry, UserProfile};

#[derive(Debug, Clone)]
pub struct BolusResult {
    pub food_bolus: f64,
    pub correction_bolus: f64,
    pub total_exact: f64,
    pub total_rounded_unit: f64,
    pub total_rounded_half: f64,
    pub rule_1800_fs: f64,
    pub hypo_level: Option<HypoAlert>,
    pub fat_protein_note: bool,
}

#[derive(Debug, Clone)]
pub struct HypoAlert {
    pub level: u8,          // 1 ou 2
    pub cho_to_take_g: u32, // 15 ou 30
    pub wait_minutes: u32,  // 15
    pub message: String,
    pub examples: String,
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct TimeInRange {
    pub total_count: usize,
    pub in_range_count: usize,
    pub low_count: usize,
    pub high_count: usize,
    pub in_range_pct: f64,
    pub low_pct: f64,
    pub high_pct: f64,
    pub average_mg_dl: f64,
    pub min_mg_dl: Option<f64>,
    pub max_mg_dl: Option<f64>,
}

pub fn round1(v: f64) -> f64 {
    (v * 10.0).round() / 10.0
}

pub fn round_half(v: f64) -> f64 {
    (v * 2.0).round() / 2.0
}

/// Regra 1800 (Manual SBD pp. 37-38): 1800 / dose total diária (NPH manhã + NPH noite + Regular).
pub fn rule_1800_sensitivity(total_daily_dose: f64) -> f64 {
    if total_daily_dose <= 0.0 {
        return 0.0;
    }
    round1(1800.0 / total_daily_dose)
}

/// Regra de 3 (Manual SBD p. 26).
pub fn rule_of_three(base_weight_g: f64, base_cho_g: f64, consumed_weight_g: f64) -> f64 {
    if base_weight_g <= 0.0 {
        return 0.0;
    }
    round1((consumed_weight_g * base_cho_g) / base_weight_g)
}

/// Carboidratos líquidos / Net Carbs (Manual SBD pp. 42-45).
/// Desconta 50% das fibras (quando > 5g na porção) e 50% dos polióis (quando > 5g na porção).
pub fn net_carbs(total_cho: f64, fiber_g: f64, polyols_g: f64) -> (f64, f64, f64) {
    let fiber_discount = if fiber_g > 5.0 { fiber_g * 0.5 } else { 0.0 };
    let polyols_discount = if polyols_g > 5.0 {
        polyols_g * 0.5
    } else {
        0.0
    };
    let net = (total_cho - fiber_discount - polyols_discount).max(0.0);
    (round1(net), round1(fiber_discount), round1(polyols_discount))
}

/// Avaliação de hipoglicemia (Manual SBD pp. 40-41).
pub fn evaluate_hypo(glucose_mg_dl: f64, low_threshold: f64) -> Option<HypoAlert> {
    if glucose_mg_dl < 54.0 {
        Some(HypoAlert {
            level: 2,
            cho_to_take_g: 30,
            wait_minutes: 15,
            message: "Hipoglicemia Nível 2 (< 54 mg/dL)! Duplique a dose: ingira 30g de carboidrato de absorção rápida, aguarde 15 minutos e meça novamente.".to_string(),
            examples: "300 mL de refrigerante comum OU 2 colheres de sopa de açúcar OU 2 géis de glicose OU 6 balas".to_string(),
        })
    } else if glucose_mg_dl <= low_threshold {
        Some(HypoAlert {
            level: 1,
            cho_to_take_g: 15,
            wait_minutes: 15,
            message: format!(
                "Hipoglicemia Nível 1 (<= {} mg/dL)! Ingira 15g de carboidrato de absorção rápida, aguarde 15 minutos e meça novamente.",
                low_threshold.round()
            ),
            examples: "150 mL de refrigerante comum OU 1 colher de sopa de açúcar OU 1 gel de glicose OU 3 balas".to_string(),
        })
    } else {
        None
    }
}

/// Calcula o bolus alimentar e de correção de Insulina Regular.
pub fn calculate_bolus(
    profile: &UserProfile,
    cho_g: f64,
    current_glucose: Option<f64>,
    high_fat_protein: bool,
) -> BolusResult {
    let safe_cho = cho_g.max(0.0);
    let ratio = profile.carb_ratio.max(1.0);
    let fs = profile.sensitivity_factor.max(1.0);
    let food_bolus = safe_cho / ratio;

    let mut correction_bolus = 0.0;
    let mut hypo_level = None;

    if let Some(bg) = current_glucose {
        hypo_level = evaluate_hypo(bg, profile.low_threshold);
        if bg > profile.target_glucose {
            correction_bolus = (bg - profile.target_glucose) / fs;
        }
    }

    // Se estiver em hipoglicemia, não recomendar bolus de correção positivo
    let total_exact = if hypo_level.is_some() {
        0.0
    } else {
        (food_bolus + correction_bolus).max(0.0)
    };

    BolusResult {
        food_bolus: round1(food_bolus),
        correction_bolus: round1(correction_bolus),
        total_exact: round1(total_exact),
        total_rounded_unit: total_exact.round(),
        total_rounded_half: round_half(total_exact),
        rule_1800_fs: rule_1800_sensitivity(profile.total_daily_dose()),
        hypo_level,
        fat_protein_note: high_fat_protein,
    }
}

/// Calcula Tempo no Alvo (TIR - Time in Range, Manual SBD p. 22).
pub fn calculate_tir(entries: &[GlucoseEntry], low: f64, high: f64) -> TimeInRange {
    let n = entries.len();
    if n == 0 {
        return TimeInRange {
            total_count: 0,
            in_range_count: 0,
            low_count: 0,
            high_count: 0,
            in_range_pct: 0.0,
            low_pct: 0.0,
            high_pct: 0.0,
            average_mg_dl: 0.0,
            min_mg_dl: None,
            max_mg_dl: None,
        };
    }

    let mut in_range = 0usize;
    let mut low_c = 0usize;
    let mut high_c = 0usize;
    let mut sum = 0.0;
    let mut min_v = f64::MAX;
    let mut max_v = f64::MIN;

    for e in entries {
        let v = e.value_mg_dl;
        sum += v;
        if v < min_v {
            min_v = v;
        }
        if v > max_v {
            max_v = v;
        }
        if v < low {
            low_c += 1;
        } else if v > high {
            high_c += 1;
        } else {
            in_range += 1;
        }
    }

    let nf = n as f64;
    TimeInRange {
        total_count: n,
        in_range_count: in_range,
        low_count: low_c,
        high_count: high_c,
        in_range_pct: round1((in_range as f64 / nf) * 100.0),
        low_pct: round1((low_c as f64 / nf) * 100.0),
        high_pct: round1((high_c as f64 / nf) * 100.0),
        average_mg_dl: round1(sum / nf),
        min_mg_dl: Some(min_v),
        max_mg_dl: Some(max_v),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bolus_food_and_correction() {
        let profile = UserProfile {
            nph_morning_units: 12.0,
            nph_night_units: 24.0,
            typical_regular_daily: 15.0,
            carb_ratio: 15.0,
            sensitivity_factor: 35.0,
            target_glucose: 100.0,
            low_threshold: 70.0,
            high_threshold: 180.0,
            ..UserProfile::default()
        };
        let res = calculate_bolus(&profile, 45.0, Some(170.0), false);
        assert_eq!(res.food_bolus, 3.0);
        assert_eq!(res.correction_bolus, 2.0);
        assert_eq!(res.total_exact, 5.0);
        assert_eq!(res.total_rounded_unit, 5.0);
        assert_eq!(res.rule_1800_fs, 35.3); // 1800 / (12+24+15) = 35.29...
        assert!(res.hypo_level.is_none());
    }

    #[test]
    fn test_hypo_alerts() {
        let profile = UserProfile::default();
        let r1 = calculate_bolus(&profile, 30.0, Some(65.0), false);
        assert_eq!(r1.hypo_level.as_ref().unwrap().level, 1);
        assert_eq!(r1.hypo_level.as_ref().unwrap().cho_to_take_g, 15);
        assert_eq!(r1.total_exact, 0.0);

        let r2 = calculate_bolus(&profile, 30.0, Some(48.0), false);
        assert_eq!(r2.hypo_level.as_ref().unwrap().level, 2);
        assert_eq!(r2.hypo_level.as_ref().unwrap().cho_to_take_g, 30);
    }

    #[test]
    fn test_rule_of_three_sbd_example() {
        // Exemplo p. 26 do Manual SBD: banana prata 40g = 9g CHO; pesou 70g -> 15.75 (arred. 15.8)
        assert_eq!(rule_of_three(40.0, 9.0, 70.0), 15.8);
    }

    #[test]
    fn test_net_carbs_sbd_example() {
        // Exemplo p. 45 do Manual SBD: barra proteina 19g CHO, 10g fibras, 9g polióis -> 9.5g líquido
        let (net, fd, pd) = net_carbs(19.0, 10.0, 9.0);
        assert_eq!(fd, 5.0);
        assert_eq!(pd, 4.5);
        assert_eq!(net, 9.5);
    }

    #[test]
    fn test_tir() {
        let entries = vec![
            GlucoseEntry { id: 1, date: "2026-12-21".into(), time: "07:00".into(), moment: "ao_acordar".into(), value_mg_dl: 95.0, note: "".into() },
            GlucoseEntry { id: 2, date: "2026-12-21".into(), time: "12:00".into(), moment: "antes_almoco".into(), value_mg_dl: 65.0, note: "".into() },
            GlucoseEntry { id: 3, date: "2026-12-21".into(), time: "14:00".into(), moment: "depois_almoco".into(), value_mg_dl: 200.0, note: "".into() },
            GlucoseEntry { id: 4, date: "2026-12-21".into(), time: "19:00".into(), moment: "antes_jantar".into(), value_mg_dl: 120.0, note: "".into() },
        ];
        let tir = calculate_tir(&entries, 70.0, 180.0);
        assert_eq!(tir.total_count, 4);
        assert_eq!(tir.in_range_pct, 50.0);
        assert_eq!(tir.low_pct, 25.0);
        assert_eq!(tir.high_pct, 25.0);
        assert_eq!(tir.average_mg_dl, 120.0);
    }
}
