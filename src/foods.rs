//! Base de alimentos extraída do Manual de Contagem de Carboidratos SBD 2023.
//! Contém alimentos do dia a dia brasileiro e itens das tabelas de Festas e Comemorações.

use crate::models::FoodItem;

/// Remove acentos e converte para minúsculas para busca rápida (ex: "pao" encontra "Pão francês").
pub fn normalize(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        let mapped = match ch {
            'á' | 'à' | 'ã' | 'â' | 'ä' | 'Á' | 'À' | 'Ã' | 'Â' | 'Ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' | 'É' | 'È' | 'Ê' | 'Ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' | 'Í' | 'Ì' | 'Î' | 'Ï' => 'i',
            'ó' | 'ò' | 'õ' | 'ô' | 'ö' | 'Ó' | 'Ò' | 'Õ' | 'Ô' | 'Ö' => 'o',
            'ú' | 'ù' | 'û' | 'ü' | 'Ú' | 'Ù' | 'Û' | 'Ü' => 'u',
            'ç' | 'Ç' => 'c',
            'ñ' | 'Ñ' => 'n',
            c => c.to_ascii_lowercase(),
        };
        out.push(mapped);
    }
    out
}

pub fn search_foods<'a>(foods: &'a [FoodItem], query: &str, category: &str) -> Vec<&'a FoodItem> {
    let q = normalize(query.trim());
    let cat = normalize(category.trim());
    foods
        .iter()
        .filter(|f| {
            let cat_ok = cat.is_empty() || cat == "todas" || normalize(&f.category) == cat;
            if !cat_ok {
                return false;
            }
            if q.is_empty() {
                return true;
            }
            normalize(&f.name).contains(&q) || normalize(&f.category).contains(&q)
        })
        .collect()
}

pub fn default_categories() -> Vec<&'static str> {
    vec![
        "Todas",
        "Pães e Cereais",
        "Arroz, Feijão e Massas",
        "Frutas e Sucos",
        "Laticínios",
        "Carnes, Ovos e Peixes",
        "Verduras, Legumes e Raízes",
        "Bebidas",
        "Doces e Sobremesas",
        "Lanches e Salgados",
        "Pizzas e Festas",
        "Comida Japonesa e Árabe",
        "Personalizado",
    ]
}

fn item(
    id: &str,
    name: &str,
    measure: &str,
    weight_g: f64,
    cho_g: f64,
    kcal: f64,
    category: &str,
) -> FoodItem {
    FoodItem {
        id: id.to_string(),
        name: name.to_string(),
        measure: measure.to_string(),
        weight_g,
        cho_g,
        kcal,
        category: category.to_string(),
        custom: false,
    }
}

/// Tabela curada com valores fiéis ao Manual SBD 2023 (pp. 49–190).
pub fn sbd_foods() -> Vec<FoodItem> {
    vec![
        // Pães e Cereais
        item("pao_01", "Pão francês", "1 unidade", 50.0, 29.0, 135.0, "Pães e Cereais"),
        item("pao_02", "Pão de forma branco", "1 fatia", 25.0, 12.0, 62.0, "Pães e Cereais"),
        item("pao_03", "Pão de forma integral", "1 fatia", 25.0, 11.0, 58.0, "Pães e Cereais"),
        item("pao_04", "Pão de forma 100% integral Wickbold", "1 fatia", 25.0, 8.0, 68.0, "Pães e Cereais"),
        item("pao_05", "Pão de forma de aveia", "1 fatia", 25.0, 15.0, 85.0, "Pães e Cereais"),
        item("pao_06", "Pão de centeio integral", "1 unidade média", 50.0, 23.0, 116.0, "Pães e Cereais"),
        item("pao_07", "Pão de queijo pequeno", "1 unidade pequena", 20.0, 9.0, 87.0, "Pães e Cereais"),
        item("pao_08", "Pão de queijo light Forno de Minas", "1 unidade média", 27.0, 9.0, 55.0, "Pães e Cereais"),
        item("pao_09", "Pão de queijo super lanche", "1 unidade", 90.0, 40.0, 391.0, "Pães e Cereais"),
        item("pao_10", "Pão italiano", "1 fatia", 50.0, 28.0, 125.0, "Pães e Cereais"),
        item("pao_11", "Pão sírio Pita Bread", "1 unidade média", 58.0, 33.0, 158.0, "Pães e Cereais"),
        item("pao_12", "Pão sírio integral Pita Bread", "1 unidade", 50.0, 24.0, 124.0, "Pães e Cereais"),
        item("pao_13", "Pão de cachorro-quente", "1 unidade", 58.0, 31.0, 170.0, "Pães e Cereais"),
        item("pao_14", "Pão de batata-inglesa", "1 unidade média", 50.0, 29.0, 137.0, "Pães e Cereais"),
        item("pao_15", "Pão doce", "1 unidade", 50.0, 28.0, 134.0, "Pães e Cereais"),
        item("pao_16", "Bisnaguinha Pullman", "1 unidade", 20.0, 14.0, 77.0, "Pães e Cereais"),
        item("pao_17", "Baguete congelada Qualitá", "1 unidade pequena", 50.0, 25.0, 124.0, "Pães e Cereais"),
        item("pao_18", "Torrada de pão francês caseira", "1 unidade", 8.0, 5.9, 29.0, "Pães e Cereais"),
        item("pao_19", "Torrada Integral Bauducco", "1 unidade", 10.0, 6.0, 35.0, "Pães e Cereais"),
        item("pao_20", "Rap 10 tradicional (Wrap)", "1 unidade", 40.0, 20.0, 117.0, "Pães e Cereais"),
        item("pao_21", "Rap 10 integral (Wrap)", "1 unidade", 40.0, 18.0, 116.0, "Pães e Cereais"),
        item("pao_22", "Rap 10 fit (Wrap)", "1 unidade", 40.0, 21.0, 101.0, "Pães e Cereais"),
        item("pao_23", "Tapioca com manteiga (Beiju)", "1 unidade pequena", 80.0, 50.0, 282.0, "Pães e Cereais"),
        item("pao_24", "Tapioca com queijo coalho e mussarela", "1 unidade média", 110.0, 57.0, 327.0, "Pães e Cereais"),
        item("pao_25", "Goma de tapioca Yoki", "1 colher de sopa cheia", 17.0, 10.0, 37.0, "Pães e Cereais"),
        item("pao_26", "Cuscuz de milho com sal", "1 pedaço pequeno", 85.0, 21.0, 96.0, "Pães e Cereais"),
        item("pao_27", "Cuscuz de milho com sal (médio)", "1 pedaço médio", 135.0, 34.0, 152.0, "Pães e Cereais"),
        item("pao_28", "Aveia em flocos crua", "1 colher de sopa cheia", 15.0, 10.0, 56.0, "Pães e Cereais"),
        item("pao_29", "Farelo de aveia", "1 colher de sopa", 15.0, 10.0, 60.0, "Pães e Cereais"),
        item("pao_30", "Granola sem açúcar", "1 colher de sopa", 11.0, 8.0, 42.0, "Pães e Cereais"),
        item("pao_31", "Granola tradicional Kelloggs", "1/2 xícara", 40.0, 24.0, 158.0, "Pães e Cereais"),
        item("pao_32", "Corn flakes Kelloggs", "1 xícara", 30.0, 24.0, 108.0, "Pães e Cereais"),
        item("pao_33", "Sucrilhos Kelloggs", "1 xícara", 30.0, 26.0, 109.0, "Pães e Cereais"),
        item("pao_34", "Biscoito cream cracker (média)", "1 unidade", 5.0, 4.0, 22.0, "Pães e Cereais"),
        item("pao_35", "Biscoito de água e sal", "1 unidade", 8.0, 5.0, 34.0, "Pães e Cereais"),
        item("pao_36", "Biscoito maisena Nestlé", "1 unidade", 5.0, 4.0, 22.0, "Pães e Cereais"),
        item("pao_37", "Biscoito maria Nestlé", "1 unidade", 6.0, 4.0, 26.0, "Pães e Cereais"),
        item("pao_38", "Biscoito de arroz Camil", "1 unidade pequena", 2.0, 2.0, 9.0, "Pães e Cereais"),
        item("pao_39", "Biscoito de polvilho (rosquinha)", "1 unidade", 3.0, 2.0, 13.0, "Pães e Cereais"),
        item("pao_40", "Croissant médio", "1 unidade média", 40.0, 19.0, 165.0, "Pães e Cereais"),
        item("pao_41", "Mingau de aveia sem açúcar", "1 xícara de chá", 200.0, 25.0, 145.0, "Pães e Cereais"),
        item("pao_42", "Mingau de maisena sem açúcar", "1 prato raso", 195.0, 44.0, 268.0, "Pães e Cereais"),
        item("pao_43", "Waffle tradicional Forno de Minas", "1 e 1/2 unidade", 50.0, 19.0, 161.0, "Pães e Cereais"),
        item("pao_44", "Barra de cereal comum (média)", "1 unidade", 25.0, 18.0, 97.0, "Pães e Cereais"),
        item("pao_45", "Barra de proteínas (média)", "1 unidade", 30.0, 10.0, 100.0, "Pães e Cereais"),

        // Arroz, Feijão e Massas
        item("arr_01", "Arroz branco cozido (colher sopa)", "1 colher de sopa cheia", 20.0, 6.0, 26.0, "Arroz, Feijão e Massas"),
        item("arr_02", "Arroz branco cozido (colher servir)", "1 colher de servir arroz", 45.0, 15.0, 74.0, "Arroz, Feijão e Massas"),
        item("arr_03", "Arroz integral cozido", "1 colher de sopa cheia", 20.0, 5.0, 25.0, "Arroz, Feijão e Massas"),
        item("arr_04", "Arroz à grega", "1 colher de servir", 60.0, 18.0, 75.0, "Arroz, Feijão e Massas"),
        item("arr_05", "Arroz carreteiro", "1 colher de servir", 45.0, 5.0, 70.0, "Arroz, Feijão e Massas"),
        item("arr_06", "Arroz com lentilha", "1 colher de servir arroz", 45.0, 12.0, 71.0, "Arroz, Feijão e Massas"),
        item("arr_07", "Baião de dois", "1 escumadeira cheia", 100.0, 20.0, 136.0, "Arroz, Feijão e Massas"),
        item("arr_08", "Feijão carioca cozido (colher)", "1 colher de sopa cheia", 17.0, 3.0, 19.0, "Arroz, Feijão e Massas"),
        item("arr_09", "Feijão carioca cozido (concha)", "1 concha média rasa", 80.0, 14.0, 89.0, "Arroz, Feijão e Massas"),
        item("arr_10", "Feijão preto cozido (colher)", "1 colher de sopa cheia", 17.0, 2.0, 13.0, "Arroz, Feijão e Massas"),
        item("arr_11", "Feijão preto cozido (concha rasa)", "1 concha média rasa", 80.0, 10.0, 61.0, "Arroz, Feijão e Massas"),
        item("arr_12", "Feijão preto cozido (concha cheia)", "1 concha média cheia", 140.0, 18.0, 107.0, "Arroz, Feijão e Massas"),
        item("arr_13", "Feijão tropeiro", "1 colher de sopa cheia", 15.0, 7.0, 50.0, "Arroz, Feijão e Massas"),
        item("arr_14", "Feijoada caseira", "1 concha média cheia", 225.0, 24.0, 346.0, "Arroz, Feijão e Massas"),
        item("arr_15", "Lentilha cozida", "1 colher de sopa cheia", 18.0, 3.0, 17.0, "Arroz, Feijão e Massas"),
        item("arr_16", "Grão-de-bico cozido sem caldo", "1 colher de sopa cheia", 22.0, 5.0, 25.0, "Arroz, Feijão e Massas"),
        item("arr_17", "Grão-de-bico cozido (concha)", "1 concha cheia", 120.0, 25.0, 138.0, "Arroz, Feijão e Massas"),
        item("arr_18", "Ervilha verde cozida", "1 colher de sopa cheia", 30.0, 4.0, 26.0, "Arroz, Feijão e Massas"),
        item("arr_19", "Farofa simples", "1 colher de sopa cheia", 15.0, 12.0, 71.0, "Arroz, Feijão e Massas"),
        item("arr_20", "Farofa com bacon", "1 colher de sopa cheia", 45.0, 26.0, 206.0, "Arroz, Feijão e Massas"),
        item("arr_21", "Farinha de mandioca", "1 colher de sopa cheia", 16.0, 14.0, 57.0, "Arroz, Feijão e Massas"),
        item("arr_22", "Espaguete cozido", "1 pegador médio", 110.0, 39.0, 112.0, "Arroz, Feijão e Massas"),
        item("arr_23", "Espaguete com molho de tomate", "1 pegador médio", 110.0, 24.0, 112.0, "Arroz, Feijão e Massas"),
        item("arr_24", "Espaguete de trigo integral", "1 pegador médio", 110.0, 19.0, 86.0, "Arroz, Feijão e Massas"),
        item("arr_25", "Macarrão cozido sem molho", "1 escumadeira cheia", 110.0, 30.0, 138.0, "Arroz, Feijão e Massas"),
        item("arr_26", "Macarrão à bolonhesa", "1 escumadeira cheia", 110.0, 25.0, 135.0, "Arroz, Feijão e Massas"),
        item("arr_27", "Macarrão ao alho e óleo", "1 escumadeira cheia", 110.0, 28.0, 195.0, "Arroz, Feijão e Massas"),
        item("arr_28", "Macarrão instantâneo Nissin Lámen", "1 pacote", 80.0, 49.0, 374.0, "Arroz, Feijão e Massas"),
        item("arr_29", "Lasanha à bolonhesa", "1 escumadeira", 170.0, 28.0, 312.0, "Arroz, Feijão e Massas"),
        item("arr_30", "Nhoque", "1 escumadeira cheia", 100.0, 37.0, 184.0, "Arroz, Feijão e Massas"),
        item("arr_31", "Ravióli de carne", "1 escumadeira cheia", 100.0, 18.0, 191.0, "Arroz, Feijão e Massas"),
        item("arr_32", "Polenta mole", "1 concha pequena", 100.0, 8.0, 59.0, "Arroz, Feijão e Massas"),
        item("arr_33", "Risoto (média)", "1 colher de sopa", 25.0, 6.0, 41.0, "Arroz, Feijão e Massas"),
        item("arr_34", "Tutu de feijão", "1 colher de servir cheia", 60.0, 9.0, 92.0, "Arroz, Feijão e Massas"),

        // Frutas e Sucos
        item("fru_01", "Abacate", "1 fatia", 90.0, 5.0, 86.0, "Frutas e Sucos"),
        item("fru_02", "Abacaxi polpa congelada", "1 unidade", 100.0, 8.0, 31.0, "Frutas e Sucos"),
        item("fru_03", "Abacaxi em calda", "1 fatia média", 64.0, 19.0, 78.0, "Frutas e Sucos"),
        item("fru_04", "Açaí polpa com guaraná e glicose", "1 taça pequena", 100.0, 21.0, 110.0, "Frutas e Sucos"),
        item("fru_05", "Ameixa preta fresca", "1 unidade média", 42.0, 4.0, 18.0, "Frutas e Sucos"),
        item("fru_06", "Banana-prata crua", "1 unidade pequena", 40.0, 9.0, 40.0, "Frutas e Sucos"),
        item("fru_07", "Banana-nanica (caturra)", "1 unidade média", 86.0, 20.0, 79.0, "Frutas e Sucos"),
        item("fru_08", "Banana-maçã", "1 unidade média", 65.0, 17.0, 72.0, "Frutas e Sucos"),
        item("fru_09", "Banana-da-terra crua", "1 unidade grande", 100.0, 27.0, 117.0, "Frutas e Sucos"),
        item("fru_10", "Banana-ouro", "1 unidade média", 40.0, 9.0, 42.0, "Frutas e Sucos"),
        item("fru_11", "Caqui", "1 unidade média", 110.0, 21.0, 78.0, "Frutas e Sucos"),
        item("fru_12", "Goiaba inteira", "1 unidade média", 100.0, 14.0, 50.0, "Frutas e Sucos"),
        item("fru_13", "Kiwi", "1 unidade média", 94.0, 11.0, 48.0, "Frutas e Sucos"),
        item("fru_14", "Laranja baía ou lima", "1 unidade média", 180.0, 20.0, 82.0, "Frutas e Sucos"),
        item("fru_15", "Maçã com casca", "1 unidade pequena", 90.0, 14.0, 58.0, "Frutas e Sucos"),
        item("fru_16", "Maçã verde", "1 unidade média", 130.0, 17.0, 62.0, "Frutas e Sucos"),
        item("fru_17", "Mamão papaia", "1/2 unidade", 160.0, 16.0, 68.0, "Frutas e Sucos"),
        item("fru_18", "Mamão formosa", "1 fatia média", 100.0, 12.0, 47.0, "Frutas e Sucos"),
        item("fru_19", "Manga", "1 porção média", 100.0, 16.0, 64.0, "Frutas e Sucos"),
        item("fru_20", "Manga Palmer", "1 porção média", 100.0, 19.0, 77.0, "Frutas e Sucos"),
        item("fru_21", "Melancia", "1 fatia média", 200.0, 13.0, 58.0, "Frutas e Sucos"),
        item("fru_22", "Melão", "1 fatia grande", 115.0, 9.0, 33.0, "Frutas e Sucos"),
        item("fru_23", "Mexerica (bergamota/tangerina)", "1 unidade grande", 100.0, 15.0, 58.0, "Frutas e Sucos"),
        item("fru_24", "Morango", "1 unidade", 12.0, 1.0, 4.0, "Frutas e Sucos"),
        item("fru_25", "Pêra crua", "1 unidade média", 130.0, 19.0, 80.0, "Frutas e Sucos"),
        item("fru_26", "Pêssego amarelo", "1 unidade média", 60.0, 6.0, 29.0, "Frutas e Sucos"),
        item("fru_27", "Salada de frutas sem açúcar", "1 copo pequeno", 150.0, 24.0, 99.0, "Frutas e Sucos"),
        item("fru_28", "Uva Vitória / Niágara", "1 cacho pequeno", 100.0, 17.0, 67.0, "Frutas e Sucos"),
        item("fru_29", "Uva passa", "1 colher de sopa", 15.0, 12.0, 44.0, "Frutas e Sucos"),
        item("fru_30", "Suco de laranja sem açúcar", "1 copo", 200.0, 21.0, 90.0, "Frutas e Sucos"),
        item("fru_31", "Suco de abacaxi sem açúcar", "1 copo duplo cheio", 240.0, 10.0, 41.0, "Frutas e Sucos"),
        item("fru_32", "Suco de uva integral", "1 copo duplo cheio", 240.0, 35.4, 146.0, "Frutas e Sucos"),
        item("fru_33", "Suco de maçã sem açúcar", "1 copo", 200.0, 12.5, 51.0, "Frutas e Sucos"),
        item("fru_34", "Suco de maracujá natural sem açúcar", "1 copo", 200.0, 2.0, 14.0, "Frutas e Sucos"),
        item("fru_35", "Água-de-coco verde", "1 copo", 200.0, 11.0, 44.0, "Frutas e Sucos"),
        item("fru_36", "Vitamina de frutas com leite sem açúcar", "1 copo duplo cheio", 240.0, 20.0, 160.0, "Frutas e Sucos"),

        // Laticínios
        item("lac_01", "Leite de vaca integral", "1 copo duplo cheio", 240.0, 11.0, 154.0, "Laticínios"),
        item("lac_02", "Leite de vaca semidesnatado", "1 copo médio", 240.0, 11.0, 97.0, "Laticínios"),
        item("lac_03", "Leite de vaca desnatado", "1 copo duplo cheio", 240.0, 11.0, 78.0, "Laticínios"),
        item("lac_04", "Leite semidesnatado sem lactose", "1 copo médio", 240.0, 11.0, 98.0, "Laticínios"),
        item("lac_05", "Leite em pó integral", "1 colher sopa cheia", 16.0, 6.0, 80.0, "Laticínios"),
        item("lac_06", "Leite de aveia", "1 copo", 200.0, 15.0, 87.0, "Laticínios"),
        item("lac_07", "Leite de amêndoa", "1 copo", 200.0, 4.0, 66.0, "Laticínios"),
        item("lac_08", "Leite achocolatado (Toddynho/pronto)", "1 caixinha", 200.0, 26.0, 161.0, "Laticínios"),
        item("lac_09", "Iogurte natural integral (média)", "1 copo", 170.0, 10.0, 126.0, "Laticínios"),
        item("lac_10", "Iogurte natural desnatado (média)", "1 copo", 170.0, 11.0, 82.0, "Laticínios"),
        item("lac_11", "Iogurte de frutas (média)", "1 pote", 100.0, 17.0, 90.0, "Laticínios"),
        item("lac_12", "Iogurte de frutas light (média)", "1 pote", 100.0, 7.0, 42.0, "Laticínios"),
        item("lac_13", "Iogurte Grego zero Vigor", "1 unidade", 90.0, 5.0, 49.0, "Laticínios"),
        item("lac_14", "Iogurte YoPRO morango", "1/2 copo", 100.0, 5.0, 51.0, "Laticínios"),
        item("lac_15", "YoPRO Bebida Láctea 15g proteína", "1 unidade", 250.0, 19.0, 158.0, "Laticínios"),
        item("lac_16", "YoPRO Bebida Láctea 25g proteína", "1 unidade", 250.0, 13.0, 188.0, "Laticínios"),
        item("lac_17", "Yakult", "1 unidade", 80.0, 11.0, 50.0, "Laticínios"),
        item("lac_18", "Yakult light", "1 unidade", 80.0, 5.8, 30.0, "Laticínios"),
        item("lac_19", "Requeijão cremoso (média)", "1 colher de sopa cheia", 30.0, 1.0, 106.0, "Laticínios"),
        item("lac_20", "Cream cheese", "1 colher de sopa", 30.0, 1.0, 70.0, "Laticínios"),
        item("lac_21", "Queijo muçarela", "1 fatia média", 20.0, 0.0, 65.0, "Laticínios"),
        item("lac_22", "Queijo prato", "1 fatia média", 15.0, 0.0, 59.0, "Laticínios"),
        item("lac_23", "Queijo minas frescal", "1 fatia média", 30.0, 1.0, 73.0, "Laticínios"),
        item("lac_24", "Queijo coalho", "1 fatia fina", 35.0, 0.0, 117.0, "Laticínios"),
        item("lac_25", "Manteiga", "1 colher de chá rasa", 4.0, 0.0, 26.0, "Laticínios"),

        // Carnes, Ovos e Peixes (muitos com 0g CHO)
        item("car_01", "Bife de boi grelhado", "1 unidade média", 100.0, 0.0, 228.0, "Carnes, Ovos e Peixes"),
        item("car_02", "Carne de boi moída cozida", "1 colher de sopa cheia", 25.0, 0.0, 49.0, "Carnes, Ovos e Peixes"),
        item("car_03", "Bife à milanesa", "1 unidade média", 80.0, 8.0, 230.0, "Carnes, Ovos e Peixes"),
        item("car_04", "Bife à parmegiana", "1 unidade média", 150.0, 13.0, 490.0, "Carnes, Ovos e Peixes"),
        item("car_05", "Estrogonofe de carne", "1 concha média cheia", 170.0, 7.0, 266.0, "Carnes, Ovos e Peixes"),
        item("car_06", "Estrogonofe de frango", "1 concha média cheia", 170.0, 7.0, 293.0, "Carnes, Ovos e Peixes"),
        item("car_07", "Frango assado (1/2 peito médio)", "1/2 peito médio", 85.0, 0.0, 237.0, "Carnes, Ovos e Peixes"),
        item("car_08", "Frango filé cozido", "1 filé pequeno", 100.0, 0.0, 163.0, "Carnes, Ovos e Peixes"),
        item("car_09", "Frango à milanesa", "1 filé médio", 140.0, 9.0, 310.0, "Carnes, Ovos e Peixes"),
        item("car_10", "Nuggets de frango Sadia", "1 unidade", 22.0, 3.0, 40.0, "Carnes, Ovos e Peixes"),
        item("car_11", "Peixe grelhado (posta ou filé)", "1 posta ou filé", 100.0, 0.0, 180.0, "Carnes, Ovos e Peixes"),
        item("car_12", "Salmão grelhado", "1 fatia média", 100.0, 0.0, 243.0, "Carnes, Ovos e Peixes"),
        item("car_13", "Ovo de galinha inteiro cozido", "1 unidade média", 45.0, 0.0, 71.0, "Carnes, Ovos e Peixes"),
        item("car_14", "Omelete (1 ovo)", "1 ovo", 65.0, 2.0, 110.0, "Carnes, Ovos e Peixes"),
        item("car_15", "Presunto cozido", "1 fatia média", 15.0, 0.0, 22.0, "Carnes, Ovos e Peixes"),
        item("car_16", "Peito de peru defumado light", "1 fatia", 20.0, 0.0, 21.0, "Carnes, Ovos e Peixes"),
        item("car_17", "Linguiça calabresa", "1 unidade", 50.0, 0.0, 150.0, "Carnes, Ovos e Peixes"),
        item("car_18", "Bacon", "1 fatia média", 15.0, 0.0, 99.0, "Carnes, Ovos e Peixes"),

        // Verduras, Legumes e Raízes
        item("veg_01", "Batata inglesa cozida", "1 colher de sopa cheia", 30.0, 6.0, 26.0, "Verduras, Legumes e Raízes"),
        item("veg_02", "Batata inglesa frita", "1 escumadeira média cheia", 65.0, 23.0, 182.0, "Verduras, Legumes e Raízes"),
        item("veg_03", "Purê de batata", "1 colher de sopa cheia", 45.0, 8.0, 56.0, "Verduras, Legumes e Raízes"),
        item("veg_04", "Purê de batata (concha)", "1 concha", 140.0, 22.0, 152.0, "Verduras, Legumes e Raízes"),
        item("veg_05", "Batata-doce cozida", "1 colher de sopa cheia", 42.0, 10.0, 43.0, "Verduras, Legumes e Raízes"),
        item("veg_06", "Batata-baroa / mandioquinha cozida", "1 colher de sopa", 30.0, 5.0, 33.0, "Verduras, Legumes e Raízes"),
        item("veg_07", "Mandioca / aipim cozido", "1 pedaço grande", 100.0, 30.0, 120.0, "Verduras, Legumes e Raízes"),
        item("veg_08", "Mandioca / aipim frito", "1 pedaço grande", 100.0, 50.0, 304.0, "Verduras, Legumes e Raízes"),
        item("veg_09", "Inhame cozido", "1 fatia média", 100.0, 28.0, 116.0, "Verduras, Legumes e Raízes"),
        item("veg_10", "Cará cozido", "1 colher de sopa cheia", 35.0, 7.0, 27.0, "Verduras, Legumes e Raízes"),
        item("veg_11", "Milho verde cozido debulhado", "1 colher de sopa cheia", 24.0, 6.0, 33.0, "Verduras, Legumes e Raízes"),
        item("veg_12", "Milho verde espiga", "1 unidade grande", 100.0, 29.0, 138.0, "Verduras, Legumes e Raízes"),
        item("veg_13", "Abóbora cabotian cozida", "1 colher de sopa", 36.0, 3.0, 14.0, "Verduras, Legumes e Raízes"),
        item("veg_14", "Cenoura cozida", "1 colher de sopa", 25.0, 2.0, 8.0, "Verduras, Legumes e Raízes"),
        item("veg_15", "Beterraba cozida (picada)", "1 colher de sopa cheia", 20.0, 2.0, 9.0, "Verduras, Legumes e Raízes"),
        item("veg_16", "Brócolis cozido (picado)", "1 colher de sopa cheia", 10.0, 0.0, 4.0, "Verduras, Legumes e Raízes"),
        item("veg_17", "Couve-flor cozida", "1 ramo médio", 60.0, 2.0, 11.0, "Verduras, Legumes e Raízes"),
        item("veg_18", "Abobrinha italiana cozida", "1 colher de sopa", 20.0, 0.0, 3.0, "Verduras, Legumes e Raízes"),
        item("veg_19", "Chuchu cozido (picado)", "1 colher de sopa", 20.0, 1.0, 4.0, "Verduras, Legumes e Raízes"),
        item("veg_20", "Alface americana/crespa crua", "1 folha média", 10.0, 0.0, 1.0, "Verduras, Legumes e Raízes"),
        item("veg_21", "Tomate", "1 unidade pequena", 50.0, 2.0, 10.0, "Verduras, Legumes e Raízes"),
        item("veg_22", "Sopa caldo verde", "1 concha média", 130.0, 8.0, 104.0, "Verduras, Legumes e Raízes"),
        item("veg_23", "Sopa canja de galinha", "1 concha média", 130.0, 8.0, 90.0, "Verduras, Legumes e Raízes"),
        item("veg_24", "Sopa de legumes com carne", "1 concha média", 130.0, 4.0, 103.0, "Verduras, Legumes e Raízes"),

        // Bebidas
        item("beb_01", "Café coado sem açúcar", "1 xícara de café", 50.0, 0.0, 4.0, "Bebidas"),
        item("beb_02", "Café com leite sem açúcar", "1 xícara de chá cheia", 200.0, 7.0, 88.0, "Bebidas"),
        item("beb_03", "Café com leite com açúcar", "1 xícara de chá cheia", 200.0, 17.0, 128.0, "Bebidas"),
        item("beb_04", "Chá mate sem açúcar", "1 xícara de chá", 200.0, 1.0, 6.0, "Bebidas"),
        item("beb_05", "Cappuccino clássico pó (3 Corações)", "2 colheres de sopa", 20.0, 14.0, 87.0, "Bebidas"),
        item("beb_06", "Refrigerante comum (média)", "1 copo duplo", 240.0, 24.0, 96.0, "Bebidas"),
        item("beb_07", "Refrigerante zero (média)", "1 copo duplo", 240.0, 0.0, 0.0, "Bebidas"),
        item("beb_08", "Coca-Cola comum", "1 copo", 200.0, 21.0, 85.0, "Bebidas"),
        item("beb_09", "Guaraná Antarctica", "1 lata", 350.0, 20.0, 80.0, "Bebidas"),
        item("beb_10", "Gatorade (média sabores)", "1 garrafa", 500.0, 12.0, 48.0, "Bebidas"),
        item("beb_11", "Cerveja comum", "1 lata", 350.0, 12.0, 143.0, "Bebidas"),
        item("beb_12", "Cerveja 0% carboidrato", "1 lata", 350.0, 0.0, 112.0, "Bebidas"),
        item("beb_13", "Vinho tinto seco", "1 taça", 150.0, 2.0, 108.0, "Bebidas"),
        item("beb_14", "Caldo de cana", "1 copo", 200.0, 36.0, 130.0, "Bebidas"),

        // Doces e Sobremesas (inclui itens úteis para correção de hipoglicemia!)
        item("doc_01", "Açúcar branco refinado (hipo: 1 col. sopa)", "1 colher de sopa rasa", 15.0, 15.0, 58.0, "Doces e Sobremesas"),
        item("doc_02", "Açúcar branco refinado (col. cheia)", "1 colher de sopa cheia", 30.0, 30.0, 116.0, "Doces e Sobremesas"),
        item("doc_03", "Mel", "1 colher de sopa rasa", 15.0, 12.0, 48.0, "Doces e Sobremesas"),
        item("doc_04", "Glinstan sachê (gel de glicose)", "1 sachê", 15.0, 15.0, 55.0, "Doces e Sobremesas"),
        item("doc_05", "Bala de goma / caramelo (média)", "1 unidade", 6.0, 5.0, 22.0, "Doces e Sobremesas"),
        item("doc_06", "Achocolatado Nescau tradicional", "1 colher de sopa", 10.0, 9.0, 37.0, "Doces e Sobremesas"),
        item("doc_07", "Brigadeiro pequeno", "1 unidade pequena", 15.0, 9.0, 60.0, "Doces e Sobremesas"),
        item("doc_08", "Brigadeiro médio", "1 unidade média", 30.0, 16.0, 103.0, "Doces e Sobremesas"),
        item("doc_09", "Beijinho", "1 unidade", 25.0, 11.0, 105.0, "Doces e Sobremesas"),
        item("doc_10", "Bolo simples (sem cobertura)", "1 fatia média", 60.0, 31.0, 214.0, "Doces e Sobremesas"),
        item("doc_11", "Bolo de cenoura", "1 fatia média", 60.0, 38.0, 227.0, "Doces e Sobremesas"),
        item("doc_12", "Bolo de chocolate (recheio/cobertura)", "1 fatia média", 100.0, 54.0, 320.0, "Doces e Sobremesas"),
        item("doc_13", "Bolo de festa (recheio/cobertura)", "1 fatia média", 100.0, 54.0, 320.0, "Doces e Sobremesas"),
        item("doc_14", "Pudim de leite", "1 fatia média", 50.0, 12.0, 91.0, "Doces e Sobremesas"),
        item("doc_15", "Chocolate ao leite (média)", "1 barra pequena", 25.0, 15.0, 135.0, "Doces e Sobremesas"),
        item("doc_16", "Chocolate 70% cacau Lindt", "1/4 barra", 25.0, 8.0, 141.0, "Doces e Sobremesas"),
        item("doc_17", "Bombom Sonho de Valsa", "1 unidade", 20.0, 13.0, 105.0, "Doces e Sobremesas"),
        item("doc_18", "Paçoquita", "1 unidade", 20.0, 10.0, 103.0, "Doces e Sobremesas"),
        item("doc_19", "Nutella", "1 colher de sopa", 20.0, 12.0, 107.0, "Doces e Sobremesas"),
        item("doc_20", "Doce de leite", "1 colher de sopa cheia", 40.0, 24.0, 122.0, "Doces e Sobremesas"),
        item("doc_21", "Sorvete (média)", "1 bola média", 60.0, 19.0, 161.0, "Doces e Sobremesas"),
        item("doc_22", "Sorvete diet/light (média)", "1 bola média", 60.0, 10.0, 62.0, "Doces e Sobremesas"),
        item("doc_23", "Gelatina comum pronta", "1 potinho", 100.0, 13.0, 62.0, "Doces e Sobremesas"),
        item("doc_24", "Gelatina diet pronta", "1 potinho", 100.0, 1.0, 9.0, "Doces e Sobremesas"),

        // Lanches e Salgados
        item("lan_01", "Misto quente", "1 unidade", 85.0, 29.0, 212.0, "Lanches e Salgados"),
        item("lan_02", "Misto quente integral", "1 unidade", 110.0, 26.0, 257.0, "Lanches e Salgados"),
        item("lan_03", "Sanduíche de pão francês c/ presunto e queijo", "1 unidade média", 140.0, 33.0, 287.0, "Lanches e Salgados"),
        item("lan_04", "Cheeseburger caseiro", "1 unidade", 140.0, 40.0, 358.0, "Lanches e Salgados"),
        item("lan_05", "Big Mac McDonald's", "1 unidade", 210.0, 41.0, 503.0, "Lanches e Salgados"),
        item("lan_06", "Cachorro-quente (média)", "1 unidade", 125.0, 31.0, 330.0, "Lanches e Salgados"),
        item("lan_07", "Coxinha de frango média", "1 unidade média", 50.0, 17.0, 141.0, "Lanches e Salgados"),
        item("lan_08", "Coxinha de frango pequena (festa)", "1 unidade pequena", 20.0, 7.0, 57.0, "Lanches e Salgados"),
        item("lan_09", "Empada de frango média", "1 unidade média", 55.0, 26.0, 197.0, "Lanches e Salgados"),
        item("lan_10", "Empada de palmito média", "1 unidade média", 55.0, 14.0, 129.0, "Lanches e Salgados"),
        item("lan_11", "Pastel de carne médio", "1 unidade média", 32.0, 5.0, 84.0, "Lanches e Salgados"),
        item("lan_12", "Risole (salgado)", "1 unidade média", 35.0, 14.0, 145.0, "Lanches e Salgados"),
        item("lan_13", "Quibe frito médio", "1 unidade média", 50.0, 9.0, 127.0, "Lanches e Salgados"),
        item("lan_14", "Pipoca salgada", "1 saco médio", 20.0, 14.0, 90.0, "Lanches e Salgados"),
        item("lan_15", "Batata frita média (McDonald's)", "1 porção média", 100.0, 35.0, 295.0, "Lanches e Salgados"),
        item("lan_16", "Acarajé", "1 unidade média", 100.0, 22.0, 282.0, "Lanches e Salgados"),

        // Pizzas e Festas (Manual SBD pp. 168–187)
        item("piz_01", "Pizza de mussarela", "1 fatia média", 100.0, 22.0, 278.0, "Pizzas e Festas"),
        item("piz_02", "Pizza de calabresa", "1 fatia média", 100.0, 21.0, 240.0, "Pizzas e Festas"),
        item("piz_03", "Pizza portuguesa", "1 fatia média", 125.0, 24.0, 246.0, "Pizzas e Festas"),
        item("piz_04", "Pizza de frango com catupiry", "1 fatia média", 111.0, 25.0, 274.0, "Pizzas e Festas"),
        item("piz_05", "Pizza de marguerita", "1 fatia média", 119.0, 27.0, 274.0, "Pizzas e Festas"),
        item("piz_06", "Pizza quatro queijos", "1 fatia média", 100.0, 27.0, 277.0, "Pizzas e Festas"),
        item("piz_07", "Pizza de chocolate ao leite", "1 fatia média", 100.0, 54.0, 483.0, "Pizzas e Festas"),
        item("piz_08", "Chocotone Bauducco (Natal)", "1 fatia média", 40.0, 18.0, 144.0, "Pizzas e Festas"),
        item("piz_09", "Panettone frutas", "1 fatia pequena", 25.0, 14.0, 88.0, "Pizzas e Festas"),
        item("piz_10", "Pamonha (Festa Junina)", "1 unidade", 160.0, 69.0, 413.0, "Pizzas e Festas"),
        item("piz_11", "Canjica pronta (Festa Junina)", "1 concha média", 120.0, 28.0, 134.0, "Pizzas e Festas"),
        item("piz_12", "Curau de milho (Festa Junina)", "2/3 xícara de chá", 140.0, 19.0, 109.0, "Pizzas e Festas"),
        item("piz_13", "Bem casado (Casamento)", "1 unidade", 40.0, 25.0, 160.0, "Pizzas e Festas"),
        item("piz_14", "Quentão (Festa Junina)", "1/2 copo", 100.0, 34.0, 295.0, "Pizzas e Festas"),

        // Comida Japonesa e Árabe (Manual SBD pp. 188–190)
        item("jap_01", "Sushi de salmão", "1 unidade", 30.0, 7.0, 38.0, "Comida Japonesa e Árabe"),
        item("jap_02", "Niguiri de salmão", "1 unidade", 30.0, 10.0, 57.0, "Comida Japonesa e Árabe"),
        item("jap_03", "Temaki de salmão", "1 unidade", 100.0, 18.0, 190.0, "Comida Japonesa e Árabe"),
        item("jap_04", "Hossomaki de pepino", "1 unidade", 15.0, 5.0, 24.0, "Comida Japonesa e Árabe"),
        item("jap_05", "Uramaki filadélfia", "1 unidade", 20.0, 16.0, 81.0, "Comida Japonesa e Árabe"),
        item("jap_06", "Uramaki califórnia", "1 unidade", 20.0, 10.0, 47.0, "Comida Japonesa e Árabe"),
        item("jap_07", "Sashimi de salmão", "1 fatia", 10.0, 0.0, 15.0, "Comida Japonesa e Árabe"),
        item("jap_08", "Esfiha de carne aberta", "1 unidade média", 75.0, 18.0, 125.0, "Comida Japonesa e Árabe"),
        item("jap_09", "Esfiha de carne fechada", "1 unidade média", 80.0, 29.0, 203.0, "Comida Japonesa e Árabe"),
        item("jap_10", "Quibe assado", "1 porção/pedaço médio", 100.0, 15.0, 172.0, "Comida Japonesa e Árabe"),
        item("jap_11", "Homus", "1 colher de sopa cheia", 30.0, 14.0, 94.0, "Comida Japonesa e Árabe"),
        item("jap_12", "Yakisoba", "1 porção média", 120.0, 22.0, 146.0, "Comida Japonesa e Árabe"),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_accent_insensitive_search() {
        let foods = sbd_foods();
        let res = search_foods(&foods, "pao frances", "Todas");
        assert!(!res.is_empty());
        assert_eq!(res[0].name, "Pão francês");

        let res2 = search_foods(&foods, "maca", "Frutas e Sucos");
        assert!(res2.iter().any(|f| f.name.contains("Maçã")));
    }
}
