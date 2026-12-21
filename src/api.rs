//! Roteamento de API compartilhado entre o servidor HTTP/PWA e o app Android (Tauri v2).

use crate::calc::{self, calculate_bolus, evaluate_hypo, net_carbs, rule_of_three};
use crate::foods::{default_categories, search_foods};
use crate::json::{self, escape_str};
use crate::models::{FoodItem, GlucoseEntry, InsulinEntry, MealEntry, MealFoodLine, UserProfile};
use crate::store::{AppData, Store};

pub struct ApiResponse {
    pub status: u16,
    pub status_text: &'static str,
    pub content_type: &'static str,
    pub body: String,
    pub download_name: Option<&'static str>,
}

impl ApiResponse {
    fn json(status: u16, status_text: &'static str, body: String) -> Self {
        Self {
            status,
            status_text,
            content_type: "application/json; charset=utf-8",
            body,
            download_name: None,
        }
    }
}

pub fn handle_api(
    method: &str,
    path: &str,
    query: &str,
    body: &str,
    store: &Store,
    data: &mut AppData,
) -> Option<ApiResponse> {
    let resp = match (method, path) {
        ("GET", "/api/state") => {
            let today = get_query_param(query, "today").unwrap_or_else(|| "2026-12-21".to_string());
            ApiResponse::json(200, "OK", data.summary_json(&today))
        }
        ("GET", "/api/history") => ApiResponse::json(200, "OK", data.to_json()),
        ("PUT", "/api/profile") | ("POST", "/api/profile") => {
            let parsed = match json::parse(body) {
                Ok(v) => v,
                Err(e) => {
                    return Some(ApiResponse::json(
                        400,
                        "Bad Request",
                        format!(r#"{{"error":{}}}"#, escape_str(&e.to_string())),
                    ))
                }
            };
            data.profile = UserProfile::from_json(&parsed);
            let _ = store.save(data);
            ApiResponse::json(200, "OK", data.profile.to_json())
        }
        ("GET", "/api/foods") => {
            let q = get_query_param(query, "q").unwrap_or_default();
            let cat = get_query_param(query, "cat").unwrap_or_else(|| "Todas".to_string());
            let all = data.all_foods();
            let found = search_foods(&all, &q, &cat);
            let items: Vec<String> = found.iter().map(|f| f.to_json()).collect();
            let cats: Vec<String> = default_categories().iter().map(|c| escape_str(c)).collect();
            let out = format!(
                r#"{{"categories":[{}],"foods":[{}]}}"#,
                cats.join(","),
                items.join(",")
            );
            ApiResponse::json(200, "OK", out)
        }
        ("POST", "/api/foods") => {
            let parsed = match json::parse(body) {
                Ok(v) => v,
                Err(e) => {
                    return Some(ApiResponse::json(
                        400,
                        "Bad Request",
                        format!(r#"{{"error":{}}}"#, escape_str(&e.to_string())),
                    ))
                }
            };
            let name = match parsed.get("name").and_then(|x| x.as_str()) {
                Some(s) if !s.trim().is_empty() => s.trim().to_string(),
                _ => {
                    return Some(ApiResponse::json(
                        400,
                        "Bad Request",
                        r#"{"error":"Nome obrigatório"}"#.to_string(),
                    ))
                }
            };
            let id = format!("custom_{}", data.alloc_id());
            let food = FoodItem {
                id,
                name,
                measure: parsed
                    .get("measure")
                    .and_then(|x| x.as_str())
                    .unwrap_or("1 porção")
                    .to_string(),
                weight_g: parsed.get("weight_g").and_then(|x| x.as_f64()).unwrap_or(100.0),
                cho_g: parsed.get("cho_g").and_then(|x| x.as_f64()).unwrap_or(0.0),
                kcal: parsed.get("kcal").and_then(|x| x.as_f64()).unwrap_or(0.0),
                category: parsed
                    .get("category")
                    .and_then(|x| x.as_str())
                    .unwrap_or("Personalizado")
                    .to_string(),
                custom: true,
            };
            let json = food.to_json();
            data.custom_foods.push(food);
            let _ = store.save(data);
            ApiResponse::json(201, "Created", json)
        }
        ("POST", "/api/glucose") => {
            let parsed = match json::parse(body) {
                Ok(v) => v,
                Err(e) => {
                    return Some(ApiResponse::json(
                        400,
                        "Bad Request",
                        format!(r#"{{"error":{}}}"#, escape_str(&e.to_string())),
                    ))
                }
            };
            let value = match parsed.get("value_mg_dl").and_then(|x| x.as_f64()) {
                Some(n) if n > 0.0 => n,
                _ => {
                    return Some(ApiResponse::json(
                        400,
                        "Bad Request",
                        r#"{"error":"Glicemia inválida"}"#.to_string(),
                    ))
                }
            };
            let id = data.alloc_id();
            let entry = GlucoseEntry {
                id,
                date: parsed
                    .get("date")
                    .and_then(|x| x.as_str())
                    .unwrap_or("2026-12-21")
                    .to_string(),
                time: parsed
                    .get("time")
                    .and_then(|x| x.as_str())
                    .unwrap_or("07:00")
                    .to_string(),
                moment: parsed
                    .get("moment")
                    .and_then(|x| x.as_str())
                    .unwrap_or("extra")
                    .to_string(),
                value_mg_dl: value,
                note: parsed
                    .get("note")
                    .and_then(|x| x.as_str())
                    .unwrap_or("")
                    .to_string(),
            };
            let hypo_json = match evaluate_hypo(entry.value_mg_dl, data.profile.low_threshold) {
                Some(h) => format!(
                    r#"{{"level":{},"cho_to_take_g":{},"wait_minutes":{},"message":{},"examples":{}}}"#,
                    h.level,
                    h.cho_to_take_g,
                    h.wait_minutes,
                    escape_str(&h.message),
                    escape_str(&h.examples)
                ),
                None => "null".to_string(),
            };
            let entry_json = entry.to_json();
            data.glucose_entries.push(entry);
            let _ = store.save(data);
            ApiResponse::json(
                201,
                "Created",
                format!(r#"{{"entry":{},"hypo":{}}}"#, entry_json, hypo_json),
            )
        }
        ("POST", "/api/insulin") => {
            let parsed = match json::parse(body) {
                Ok(v) => v,
                Err(e) => {
                    return Some(ApiResponse::json(
                        400,
                        "Bad Request",
                        format!(r#"{{"error":{}}}"#, escape_str(&e.to_string())),
                    ))
                }
            };
            let units = match parsed.get("units").and_then(|x| x.as_f64()) {
                Some(n) if n > 0.0 => n,
                _ => {
                    return Some(ApiResponse::json(
                        400,
                        "Bad Request",
                        r#"{"error":"Dose inválida"}"#.to_string(),
                    ))
                }
            };
            let id = data.alloc_id();
            let entry = InsulinEntry {
                id,
                date: parsed
                    .get("date")
                    .and_then(|x| x.as_str())
                    .unwrap_or("2026-12-21")
                    .to_string(),
                time: parsed
                    .get("time")
                    .and_then(|x| x.as_str())
                    .unwrap_or("07:00")
                    .to_string(),
                insulin_type: parsed
                    .get("insulin_type")
                    .and_then(|x| x.as_str())
                    .unwrap_or("Regular")
                    .to_string(),
                period: parsed
                    .get("period")
                    .and_then(|x| x.as_str())
                    .unwrap_or("ajuste")
                    .to_string(),
                units,
                note: parsed
                    .get("note")
                    .and_then(|x| x.as_str())
                    .unwrap_or("")
                    .to_string(),
            };
            let json = entry.to_json();
            data.insulin_entries.push(entry);
            let _ = store.save(data);
            ApiResponse::json(201, "Created", json)
        }
        ("POST", "/api/meals") => {
            let parsed = match json::parse(body) {
                Ok(v) => v,
                Err(e) => {
                    return Some(ApiResponse::json(
                        400,
                        "Bad Request",
                        format!(r#"{{"error":{}}}"#, escape_str(&e.to_string())),
                    ))
                }
            };
            let id = data.alloc_id();
            let items: Vec<MealFoodLine> = parsed
                .get("items")
                .and_then(|x| x.as_array())
                .map(|arr| arr.iter().filter_map(MealFoodLine::from_json).collect())
                .unwrap_or_default();
            let total_cho_g: f64 = parsed
                .get("total_cho_g")
                .and_then(|x| x.as_f64())
                .unwrap_or_else(|| items.iter().map(|i| i.cho_g).sum());
            let total_kcal: f64 = items.iter().map(|i| i.kcal).sum();
            let glucose_before = parsed.get("glucose_before").and_then(|x| x.as_f64());
            let applied_regular = parsed
                .get("applied_regular_units")
                .and_then(|x| x.as_f64())
                .unwrap_or(0.0);
            let date = parsed
                .get("date")
                .and_then(|x| x.as_str())
                .unwrap_or("2026-12-21")
                .to_string();
            let time = parsed
                .get("time")
                .and_then(|x| x.as_str())
                .unwrap_or("12:00")
                .to_string();
            let meal_type = parsed
                .get("meal_type")
                .and_then(|x| x.as_str())
                .unwrap_or("almoco")
                .to_string();
            let note = parsed
                .get("note")
                .and_then(|x| x.as_str())
                .unwrap_or("")
                .to_string();

            let bolus = calculate_bolus(&data.profile, total_cho_g, glucose_before, false);
            let entry = MealEntry {
                id,
                date: date.clone(),
                time: time.clone(),
                meal_type: meal_type.clone(),
                items,
                total_cho_g: calc::round1(total_cho_g),
                total_kcal: calc::round1(total_kcal),
                glucose_before,
                food_bolus: bolus.food_bolus,
                correction_bolus: bolus.correction_bolus,
                applied_regular_units: applied_regular,
                note,
            };

            if let Some(bg) = glucose_before {
                let g_id = data.alloc_id();
                data.glucose_entries.push(GlucoseEntry {
                    id: g_id,
                    date: date.clone(),
                    time: time.clone(),
                    moment: format!("antes_{}", meal_type),
                    value_mg_dl: bg,
                    note: format!("Registrada com refeição ({})", meal_type),
                });
            }

            if applied_regular > 0.0 {
                let i_id = data.alloc_id();
                data.insulin_entries.push(InsulinEntry {
                    id: i_id,
                    date,
                    time,
                    insulin_type: "Regular".to_string(),
                    period: "refeicao".to_string(),
                    units: applied_regular,
                    note: format!("Refeição: {} ({}g CHO)", meal_type, calc::round1(total_cho_g)),
                });
            }

            let json = entry.to_json();
            data.meal_entries.push(entry);
            let _ = store.save(data);
            ApiResponse::json(201, "Created", json)
        }
        ("POST", "/api/calc/bolus") => {
            let parsed = match json::parse(body) {
                Ok(v) => v,
                Err(e) => {
                    return Some(ApiResponse::json(
                        400,
                        "Bad Request",
                        format!(r#"{{"error":{}}}"#, escape_str(&e.to_string())),
                    ))
                }
            };
            let cho_g = parsed.get("cho_g").and_then(|x| x.as_f64()).unwrap_or(0.0);
            let current_glucose = parsed.get("glucose_mg_dl").and_then(|x| x.as_f64());
            let high_fat = parsed
                .get("high_fat_protein")
                .and_then(|x| x.as_bool())
                .unwrap_or(false);
            let res = calculate_bolus(&data.profile, cho_g, current_glucose, high_fat);
            let hypo_json = match res.hypo_level {
                Some(h) => format!(
                    r#"{{"level":{},"cho_to_take_g":{},"wait_minutes":{},"message":{},"examples":{}}}"#,
                    h.level,
                    h.cho_to_take_g,
                    h.wait_minutes,
                    escape_str(&h.message),
                    escape_str(&h.examples)
                ),
                None => "null".to_string(),
            };
            let out = format!(
                r#"{{"food_bolus":{},"correction_bolus":{},"total_exact":{},"total_rounded_unit":{},"total_rounded_half":{},"rule_1800_fs":{},"fat_protein_note":{},"hypo":{}}}"#,
                res.food_bolus,
                res.correction_bolus,
                res.total_exact,
                res.total_rounded_unit,
                res.total_rounded_half,
                res.rule_1800_fs,
                if res.fat_protein_note { "true" } else { "false" },
                hypo_json
            );
            ApiResponse::json(200, "OK", out)
        }
        ("POST", "/api/calc/rule3") => {
            let parsed = match json::parse(body) {
                Ok(v) => v,
                Err(_) => {
                    return Some(ApiResponse::json(
                        400,
                        "Bad Request",
                        r#"{"error":"JSON inválido"}"#.to_string(),
                    ))
                }
            };
            let bw = parsed.get("base_weight_g").and_then(|x| x.as_f64()).unwrap_or(0.0);
            let bc = parsed.get("base_cho_g").and_then(|x| x.as_f64()).unwrap_or(0.0);
            let cw = parsed
                .get("consumed_weight_g")
                .and_then(|x| x.as_f64())
                .unwrap_or(0.0);
            let result = rule_of_three(bw, bc, cw);
            ApiResponse::json(200, "OK", format!(r#"{{"cho_g":{}}}"#, result))
        }
        ("POST", "/api/calc/netcarbs") => {
            let parsed = match json::parse(body) {
                Ok(v) => v,
                Err(_) => {
                    return Some(ApiResponse::json(
                        400,
                        "Bad Request",
                        r#"{"error":"JSON inválido"}"#.to_string(),
                    ))
                }
            };
            let total = parsed
                .get("total_cho_g")
                .and_then(|x| x.as_f64())
                .unwrap_or(0.0);
            let fiber = parsed.get("fiber_g").and_then(|x| x.as_f64()).unwrap_or(0.0);
            let polyols = parsed
                .get("polyols_g")
                .and_then(|x| x.as_f64())
                .unwrap_or(0.0);
            let (net, fd, pd) = net_carbs(total, fiber, polyols);
            ApiResponse::json(
                200,
                "OK",
                format!(
                    r#"{{"net_cho_g":{},"fiber_discount_g":{},"polyols_discount_g":{}}}"#,
                    net, fd, pd
                ),
            )
        }
        ("DELETE", p) if p.starts_with("/api/glucose/") => {
            let id: u64 = p.trim_start_matches("/api/glucose/").parse().unwrap_or(0);
            data.glucose_entries.retain(|e| e.id != id);
            let _ = store.save(data);
            ApiResponse::json(200, "OK", r#"{"deleted":true}"#.to_string())
        }
        ("DELETE", p) if p.starts_with("/api/insulin/") => {
            let id: u64 = p.trim_start_matches("/api/insulin/").parse().unwrap_or(0);
            data.insulin_entries.retain(|e| e.id != id);
            let _ = store.save(data);
            ApiResponse::json(200, "OK", r#"{"deleted":true}"#.to_string())
        }
        ("DELETE", p) if p.starts_with("/api/meals/") => {
            let id: u64 = p.trim_start_matches("/api/meals/").parse().unwrap_or(0);
            data.meal_entries.retain(|e| e.id != id);
            let _ = store.save(data);
            ApiResponse::json(200, "OK", r#"{"deleted":true}"#.to_string())
        }
        ("GET", "/api/export/csv") => ApiResponse {
            status: 200,
            status_text: "OK",
            content_type: "text/csv; charset=utf-8",
            body: data.export_csv(),
            download_name: Some("glicoconta_diario.csv"),
        },
        _ => return None,
    };
    Some(resp)
}

pub fn get_query_param(query: &str, key: &str) -> Option<String> {
    for pair in query.split('&') {
        if let Some((k, v)) = pair.split_once('=') {
            if k == key {
                return Some(url_decode(v));
            }
        }
    }
    None
}

fn url_decode(s: &str) -> String {
    let mut out = Vec::with_capacity(s.len());
    let bytes = s.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'+' => {
                out.push(b' ');
                i += 1;
            }
            b'%' if i + 2 < bytes.len() => {
                if let Ok(hex) = std::str::from_utf8(&bytes[i + 1..i + 3]) {
                    if let Ok(val) = u8::from_str_radix(hex, 16) {
                        out.push(val);
                        i += 3;
                        continue;
                    }
                }
                out.push(bytes[i]);
                i += 1;
            }
            b => {
                out.push(b);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).to_string()
}
