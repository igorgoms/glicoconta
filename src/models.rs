//! Modelos de domínio do GlicoConta para Diabetes Tipo 1 (esquema NPH + Regular).

use crate::json::{escape_str, JsonValue};

#[derive(Debug, Clone)]
pub struct UserProfile {
    pub name: String,
    /// Dose fixa de NPH pela manhã (ex.: 12 UI)
    pub nph_morning_units: f64,
    /// Horário habitual da NPH da manhã (ex.: "07:00")
    pub nph_morning_time: String,
    /// Dose fixa de NPH à noite (ex.: 24 UI)
    pub nph_night_units: f64,
    /// Horário habitual da NPH da noite (ex.: "22:00")
    pub nph_night_time: String,
    /// Relação insulina/carboidrato (g de CHO cobertos por 1 UI de Regular). Padrão SBD: 15.
    pub carb_ratio: f64,
    /// Fator de sensibilidade (mg/dL reduzidos por 1 UI de Regular).
    pub sensitivity_factor: f64,
    /// Glicemia meta antes das refeições (mg/dL). Padrão SBD: 100.
    pub target_glucose: f64,
    /// Limite inferior da faixa alvo (mg/dL). Padrão SBD/TIR: 70.
    pub low_threshold: f64,
    /// Limite superior da faixa alvo (mg/dL). Padrão SBD/TIR: 180.
    pub high_threshold: f64,
    /// Estimativa diária de Regular para cálculo informativo da Regra 1800.
    pub typical_regular_daily: f64,
}

impl Default for UserProfile {
    fn default() -> Self {
        Self {
            name: "Meu Perfil DM1".to_string(),
            nph_morning_units: 12.0,
            nph_morning_time: "07:00".to_string(),
            nph_night_units: 24.0,
            nph_night_time: "22:00".to_string(),
            carb_ratio: 15.0,
            sensitivity_factor: 35.0,
            target_glucose: 100.0,
            low_threshold: 70.0,
            high_threshold: 180.0,
            typical_regular_daily: 15.0,
        }
    }
}

impl UserProfile {
    pub fn total_daily_dose(&self) -> f64 {
        (self.nph_morning_units + self.nph_night_units + self.typical_regular_daily).max(1.0)
    }

    pub fn to_json(&self) -> String {
        format!(
            r#"{{"name":{},"nph_morning_units":{},"nph_morning_time":{},"nph_night_units":{},"nph_night_time":{},"carb_ratio":{},"sensitivity_factor":{},"target_glucose":{},"low_threshold":{},"high_threshold":{},"typical_regular_daily":{}}}"#,
            escape_str(&self.name),
            self.nph_morning_units,
            escape_str(&self.nph_morning_time),
            self.nph_night_units,
            escape_str(&self.nph_night_time),
            self.carb_ratio,
            self.sensitivity_factor,
            self.target_glucose,
            self.low_threshold,
            self.high_threshold,
            self.typical_regular_daily
        )
    }

    pub fn from_json(v: &JsonValue) -> Self {
        let mut p = Self::default();
        if let Some(s) = v.get("name").and_then(|x| x.as_str()) {
            p.name = s.to_string();
        }
        if let Some(n) = v.get("nph_morning_units").and_then(|x| x.as_f64()) {
            p.nph_morning_units = n.max(0.0);
        }
        if let Some(s) = v.get("nph_morning_time").and_then(|x| x.as_str()) {
            p.nph_morning_time = s.to_string();
        }
        if let Some(n) = v.get("nph_night_units").and_then(|x| x.as_f64()) {
            p.nph_night_units = n.max(0.0);
        }
        if let Some(s) = v.get("nph_night_time").and_then(|x| x.as_str()) {
            p.nph_night_time = s.to_string();
        }
        if let Some(n) = v.get("carb_ratio").and_then(|x| x.as_f64()) {
            if n > 0.0 {
                p.carb_ratio = n;
            }
        }
        if let Some(n) = v.get("sensitivity_factor").and_then(|x| x.as_f64()) {
            if n > 0.0 {
                p.sensitivity_factor = n;
            }
        }
        if let Some(n) = v.get("target_glucose").and_then(|x| x.as_f64()) {
            if n > 40.0 {
                p.target_glucose = n;
            }
        }
        if let Some(n) = v.get("low_threshold").and_then(|x| x.as_f64()) {
            if n >= 40.0 {
                p.low_threshold = n;
            }
        }
        if let Some(n) = v.get("high_threshold").and_then(|x| x.as_f64()) {
            if n >= 100.0 {
                p.high_threshold = n;
            }
        }
        if let Some(n) = v.get("typical_regular_daily").and_then(|x| x.as_f64()) {
            p.typical_regular_daily = n.max(0.0);
        }
        p
    }
}

#[derive(Debug, Clone)]
pub struct FoodItem {
    pub id: String,
    pub name: String,
    pub measure: String,
    pub weight_g: f64,
    pub cho_g: f64,
    pub kcal: f64,
    pub category: String,
    pub custom: bool,
}

impl FoodItem {
    pub fn to_json(&self) -> String {
        format!(
            r#"{{"id":{},"name":{},"measure":{},"weight_g":{},"cho_g":{},"kcal":{},"category":{},"custom":{}}}"#,
            escape_str(&self.id),
            escape_str(&self.name),
            escape_str(&self.measure),
            self.weight_g,
            self.cho_g,
            self.kcal,
            escape_str(&self.category),
            if self.custom { "true" } else { "false" }
        )
    }

    pub fn from_json(v: &JsonValue) -> Option<Self> {
        Some(Self {
            id: v.get("id")?.as_str()?.to_string(),
            name: v.get("name")?.as_str()?.to_string(),
            measure: v
                .get("measure")
                .and_then(|x| x.as_str())
                .unwrap_or("1 porção")
                .to_string(),
            weight_g: v.get("weight_g").and_then(|x| x.as_f64()).unwrap_or(100.0),
            cho_g: v.get("cho_g").and_then(|x| x.as_f64()).unwrap_or(0.0),
            kcal: v.get("kcal").and_then(|x| x.as_f64()).unwrap_or(0.0),
            category: v
                .get("category")
                .and_then(|x| x.as_str())
                .unwrap_or("Personalizado")
                .to_string(),
            custom: v.get("custom").and_then(|x| x.as_bool()).unwrap_or(true),
        })
    }
}

/// Momento da medição de glicemia capilar
/// Valores: ao_acordar, antes_cafe, depois_cafe, antes_almoco, depois_almoco,
///          antes_lanche, depois_lanche, antes_jantar, depois_jantar, antes_ceia, depois_ceia, extra
#[derive(Debug, Clone)]
pub struct GlucoseEntry {
    pub id: u64,
    pub date: String,      // YYYY-MM-DD
    pub time: String,      // HH:MM
    pub moment: String,    // código do momento
    pub value_mg_dl: f64,  // glicemia mg/dL
    pub note: String,
}

impl GlucoseEntry {
    pub fn to_json(&self) -> String {
        format!(
            r#"{{"id":{},"date":{},"time":{},"moment":{},"value_mg_dl":{},"note":{}}}"#,
            self.id,
            escape_str(&self.date),
            escape_str(&self.time),
            escape_str(&self.moment),
            self.value_mg_dl,
            escape_str(&self.note)
        )
    }

    pub fn from_json(v: &JsonValue) -> Option<Self> {
        Some(Self {
            id: v.get("id")?.as_u64()?,
            date: v.get("date")?.as_str()?.to_string(),
            time: v.get("time")?.as_str()?.to_string(),
            moment: v.get("moment")?.as_str()?.to_string(),
            value_mg_dl: v.get("value_mg_dl")?.as_f64()?,
            note: v
                .get("note")
                .and_then(|x| x.as_str())
                .unwrap_or("")
                .to_string(),
        })
    }
}

/// Registro de aplicação de insulina (NPH ou Regular)
#[derive(Debug, Clone)]
pub struct InsulinEntry {
    pub id: u64,
    pub date: String,
    pub time: String,
    pub insulin_type: String, // "NPH" ou "Regular"
    pub period: String,       // "manha", "noite", "refeicao", "ajuste"
    pub units: f64,
    pub note: String,
}

impl InsulinEntry {
    pub fn to_json(&self) -> String {
        format!(
            r#"{{"id":{},"date":{},"time":{},"insulin_type":{},"period":{},"units":{},"note":{}}}"#,
            self.id,
            escape_str(&self.date),
            escape_str(&self.time),
            escape_str(&self.insulin_type),
            escape_str(&self.period),
            self.units,
            escape_str(&self.note)
        )
    }

    pub fn from_json(v: &JsonValue) -> Option<Self> {
        Some(Self {
            id: v.get("id")?.as_u64()?,
            date: v.get("date")?.as_str()?.to_string(),
            time: v.get("time")?.as_str()?.to_string(),
            insulin_type: v.get("insulin_type")?.as_str()?.to_string(),
            period: v
                .get("period")
                .and_then(|x| x.as_str())
                .unwrap_or("refeicao")
                .to_string(),
            units: v.get("units")?.as_f64()?,
            note: v
                .get("note")
                .and_then(|x| x.as_str())
                .unwrap_or("")
                .to_string(),
        })
    }
}

#[derive(Debug, Clone)]
pub struct MealFoodLine {
    pub name: String,
    pub portion_label: String,
    pub quantity: f64,
    pub cho_g: f64,
    pub kcal: f64,
}

impl MealFoodLine {
    pub fn to_json(&self) -> String {
        format!(
            r#"{{"name":{},"portion_label":{},"quantity":{},"cho_g":{},"kcal":{}}}"#,
            escape_str(&self.name),
            escape_str(&self.portion_label),
            self.quantity,
            self.cho_g,
            self.kcal
        )
    }

    pub fn from_json(v: &JsonValue) -> Option<Self> {
        Some(Self {
            name: v.get("name")?.as_str()?.to_string(),
            portion_label: v
                .get("portion_label")
                .and_then(|x| x.as_str())
                .unwrap_or("porção")
                .to_string(),
            quantity: v.get("quantity").and_then(|x| x.as_f64()).unwrap_or(1.0),
            cho_g: v.get("cho_g").and_then(|x| x.as_f64()).unwrap_or(0.0),
            kcal: v.get("kcal").and_then(|x| x.as_f64()).unwrap_or(0.0),
        })
    }
}

#[derive(Debug, Clone)]
pub struct MealEntry {
    pub id: u64,
    pub date: String,
    pub time: String,
    pub meal_type: String, // "cafe", "almoco", "lanche", "jantar", "ceia", "extra"
    pub items: Vec<MealFoodLine>,
    pub total_cho_g: f64,
    pub total_kcal: f64,
    pub glucose_before: Option<f64>,
    pub food_bolus: f64,
    pub correction_bolus: f64,
    pub applied_regular_units: f64,
    pub note: String,
}

impl MealEntry {
    pub fn to_json(&self) -> String {
        let items_json: Vec<String> = self.items.iter().map(|i| i.to_json()).collect();
        let gb = match self.glucose_before {
            Some(g) => format!("{}", g),
            None => "null".to_string(),
        };
        format!(
            r#"{{"id":{},"date":{},"time":{},"meal_type":{},"items":[{}],"total_cho_g":{},"total_kcal":{},"glucose_before":{},"food_bolus":{},"correction_bolus":{},"applied_regular_units":{},"note":{}}}"#,
            self.id,
            escape_str(&self.date),
            escape_str(&self.time),
            escape_str(&self.meal_type),
            items_json.join(","),
            self.total_cho_g,
            self.total_kcal,
            gb,
            self.food_bolus,
            self.correction_bolus,
            self.applied_regular_units,
            escape_str(&self.note)
        )
    }

    pub fn from_json(v: &JsonValue) -> Option<Self> {
        let items = v
            .get("items")
            .and_then(|x| x.as_array())
            .map(|arr| arr.iter().filter_map(MealFoodLine::from_json).collect())
            .unwrap_or_default();
        Some(Self {
            id: v.get("id")?.as_u64()?,
            date: v.get("date")?.as_str()?.to_string(),
            time: v.get("time")?.as_str()?.to_string(),
            meal_type: v
                .get("meal_type")
                .and_then(|x| x.as_str())
                .unwrap_or("almoco")
                .to_string(),
            items,
            total_cho_g: v.get("total_cho_g").and_then(|x| x.as_f64()).unwrap_or(0.0),
            total_kcal: v.get("total_kcal").and_then(|x| x.as_f64()).unwrap_or(0.0),
            glucose_before: v.get("glucose_before").and_then(|x| x.as_f64()),
            food_bolus: v.get("food_bolus").and_then(|x| x.as_f64()).unwrap_or(0.0),
            correction_bolus: v
                .get("correction_bolus")
                .and_then(|x| x.as_f64())
                .unwrap_or(0.0),
            applied_regular_units: v
                .get("applied_regular_units")
                .and_then(|x| x.as_f64())
                .unwrap_or(0.0),
            note: v
                .get("note")
                .and_then(|x| x.as_str())
                .unwrap_or("")
                .to_string(),
        })
    }
}

pub fn moment_label(code: &str) -> &'static str {
    match code {
        "ao_acordar" => "Ao acordar",
        "antes_cafe" => "Antes do café",
        "depois_cafe" => "Depois do café (2h)",
        "antes_almoco" => "Antes do almoço",
        "depois_almoco" => "Depois do almoço (2h)",
        "antes_lanche" => "Antes do lanche",
        "depois_lanche" => "Depois do lanche (2h)",
        "antes_jantar" => "Antes do jantar",
        "depois_jantar" => "Depois do jantar (2h)",
        "antes_ceia" => "Antes da ceia",
        "depois_ceia" => "Depois da ceia (2h)",
        "extra" => "Hora extra",
        _ => "Outro horário",
    }
}
