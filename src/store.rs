//! Persistência local atômica em JSON (`data/glicoconta.json`) e exportação CSV.

use std::fs;
use std::path::{Path, PathBuf};

use crate::calc::{calculate_tir, rule_1800_sensitivity};
use crate::foods::sbd_foods;
use crate::json::{self, escape_str, JsonValue};
use crate::models::{moment_label, FoodItem, GlucoseEntry, InsulinEntry, MealEntry, UserProfile};

#[derive(Debug, Clone)]
pub struct AppData {
    pub next_id: u64,
    pub profile: UserProfile,
    pub glucose_entries: Vec<GlucoseEntry>,
    pub insulin_entries: Vec<InsulinEntry>,
    pub meal_entries: Vec<MealEntry>,
    pub custom_foods: Vec<FoodItem>,
}

impl Default for AppData {
    fn default() -> Self {
        Self {
            next_id: 1,
            profile: UserProfile::default(),
            glucose_entries: Vec::new(),
            insulin_entries: Vec::new(),
            meal_entries: Vec::new(),
            custom_foods: Vec::new(),
        }
    }
}

impl AppData {
    pub fn alloc_id(&mut self) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        id
    }

    pub fn all_foods(&self) -> Vec<FoodItem> {
        let mut list = self.custom_foods.clone();
        list.extend(sbd_foods());
        list
    }

    pub fn to_json(&self) -> String {
        let g: Vec<String> = self.glucose_entries.iter().map(|e| e.to_json()).collect();
        let ins: Vec<String> = self.insulin_entries.iter().map(|e| e.to_json()).collect();
        let m: Vec<String> = self.meal_entries.iter().map(|e| e.to_json()).collect();
        let cf: Vec<String> = self.custom_foods.iter().map(|e| e.to_json()).collect();
        format!(
            r#"{{"next_id":{},"profile":{},"glucose_entries":[{}],"insulin_entries":[{}],"meal_entries":[{}],"custom_foods":[{}]}}"#,
            self.next_id,
            self.profile.to_json(),
            g.join(","),
            ins.join(","),
            m.join(","),
            cf.join(",")
        )
    }

    pub fn from_json(v: &JsonValue) -> Self {
        let mut data = Self::default();
        if let Some(id) = v.get("next_id").and_then(|x| x.as_u64()) {
            data.next_id = id.max(1);
        }
        if let Some(p) = v.get("profile") {
            data.profile = UserProfile::from_json(p);
        }
        if let Some(arr) = v.get("glucose_entries").and_then(|x| x.as_array()) {
            data.glucose_entries = arr.iter().filter_map(GlucoseEntry::from_json).collect();
        }
        if let Some(arr) = v.get("insulin_entries").and_then(|x| x.as_array()) {
            data.insulin_entries = arr.iter().filter_map(InsulinEntry::from_json).collect();
        }
        if let Some(arr) = v.get("meal_entries").and_then(|x| x.as_array()) {
            data.meal_entries = arr.iter().filter_map(MealEntry::from_json).collect();
        }
        if let Some(arr) = v.get("custom_foods").and_then(|x| x.as_array()) {
            data.custom_foods = arr.iter().filter_map(FoodItem::from_json).collect();
        }
        data
    }

    /// Monta resumo completo do estado para o frontend (inclui TIR e Regra 1800).
    pub fn summary_json(&self, today: &str) -> String {
        let tir_all = calculate_tir(
            &self.glucose_entries,
            self.profile.low_threshold,
            self.profile.high_threshold,
        );
        let today_glucose: Vec<GlucoseEntry> = self
            .glucose_entries
            .iter()
            .filter(|e| e.date == today)
            .cloned()
            .collect();
        let tir_today = calculate_tir(
            &today_glucose,
            self.profile.low_threshold,
            self.profile.high_threshold,
        );

        let nph_morning_done = self
            .insulin_entries
            .iter()
            .any(|e| e.date == today && e.insulin_type == "NPH" && e.period == "manha");
        let nph_night_done = self
            .insulin_entries
            .iter()
            .any(|e| e.date == today && e.insulin_type == "NPH" && e.period == "noite");

        let today_regular_total: f64 = self
            .insulin_entries
            .iter()
            .filter(|e| e.date == today && e.insulin_type == "Regular")
            .map(|e| e.units)
            .sum();

        let today_cho_total: f64 = self
            .meal_entries
            .iter()
            .filter(|e| e.date == today)
            .map(|e| e.total_cho_g)
            .sum();

        let rule_1800 = rule_1800_sensitivity(self.profile.total_daily_dose());

        format!(
            r#"{{"today":{},"profile":{},"rule_1800_fs":{},"total_daily_dose":{},"nph_morning_done":{},"nph_night_done":{},"today_regular_total":{},"today_cho_total":{},"tir_all":{{"total_count":{},"in_range_count":{},"low_count":{},"high_count":{},"in_range_pct":{},"low_pct":{},"high_pct":{},"average_mg_dl":{}}},"tir_today":{{"total_count":{},"in_range_count":{},"low_count":{},"high_count":{},"in_range_pct":{},"low_pct":{},"high_pct":{},"average_mg_dl":{}}}}}"#,
            escape_str(today),
            self.profile.to_json(),
            rule_1800,
            self.profile.total_daily_dose(),
            if nph_morning_done { "true" } else { "false" },
            if nph_night_done { "true" } else { "false" },
            today_regular_total,
            today_cho_total,
            tir_all.total_count,
            tir_all.in_range_count,
            tir_all.low_count,
            tir_all.high_count,
            tir_all.in_range_pct,
            tir_all.low_pct,
            tir_all.high_pct,
            tir_all.average_mg_dl,
            tir_today.total_count,
            tir_today.in_range_count,
            tir_today.low_count,
            tir_today.high_count,
            tir_today.in_range_pct,
            tir_today.low_pct,
            tir_today.high_pct,
            tir_today.average_mg_dl,
        )
    }

    /// Exporta todo o diário (glicemias, insulinas e refeições) em CSV compatível com Excel/consultas.
    pub fn export_csv(&self) -> String {
        let mut csv = String::from("Tipo;Data;Hora;Momento/Refeicao;Valor/Dose/CHO;Detalhe;Observacao\n");
        for g in &self.glucose_entries {
            csv.push_str(&format!(
                "Glicemia;{};{};{};{} mg/dL;;{}\n",
                g.date,
                g.time,
                moment_label(&g.moment),
                g.value_mg_dl,
                csv_safe(&g.note)
            ));
        }
        for i in &self.insulin_entries {
            csv.push_str(&format!(
                "Insulina;{};{};{};{} UI;{};{}\n",
                i.date,
                i.time,
                i.period,
                i.units,
                i.insulin_type,
                csv_safe(&i.note)
            ));
        }
        for m in &self.meal_entries {
            let names: Vec<String> = m
                .items
                .iter()
                .map(|x| format!("{}x {}", x.quantity, x.name))
                .collect();
            csv.push_str(&format!(
                "Refeicao;{};{};{};{} g CHO;Regular {} UI ({});{}\n",
                m.date,
                m.time,
                m.meal_type,
                m.total_cho_g,
                m.applied_regular_units,
                csv_safe(&names.join(", ")),
                csv_safe(&m.note)
            ));
        }
        csv
    }
}

fn csv_safe(s: &str) -> String {
    s.replace(';', ",").replace('\n', " ").replace('\r', "")
}

pub struct Store {
    path: PathBuf,
}

impl Store {
    pub fn new<P: AsRef<Path>>(path: P) -> Self {
        Self {
            path: path.as_ref().to_path_buf(),
        }
    }

    pub fn load(&self) -> AppData {
        if !self.path.exists() {
            return AppData::default();
        }
        match fs::read_to_string(&self.path) {
            Ok(content) => match json::parse(&content) {
                Ok(val) => AppData::from_json(&val),
                Err(_) => AppData::default(),
            },
            Err(_) => AppData::default(),
        }
    }

    pub fn save(&self, data: &AppData) -> std::io::Result<()> {
        if let Some(parent) = self.path.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent)?;
            }
        }
        let tmp = self.path.with_extension("json.tmp");
        fs::write(&tmp, data.to_json())?;
        fs::rename(&tmp, &self.path)?;
        Ok(())
    }
}
