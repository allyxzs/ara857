//! Núcleo do ARA 857 Joalheria Design: peça sob medida paramétrica.
//!
//! Modelo (estimativa de bancada, não laudo): o aro do anel é um toro de
//! seção retangular com fator de perfil abaulado; a corrente do colar é um
//! fio cilíndrico com acréscimo de elos/solda; a pedra tem volume por
//! fator de corte sobre a largura. Massa = volume × densidade do material.

use std::f64::consts::PI;

#[derive(Debug, Clone, PartialEq)]
pub struct Pedido {
    pub tipo: String,          // "anel" | "colar"
    pub aro: f64,              // número do aro (anel, padrão BR aprox.)
    pub comprimento_cm: f64,   // corrente (colar)
    pub largura_mm: f64,       // largura do aro / do pingente
    pub espessura_mm: f64,     // espessura do aro / diâmetro do fio
    pub pedra: String,
    pub corte: String,
    pub pedra_mm: f64,         // largura da pedra
    pub metal: String,
}

impl Default for Pedido {
    fn default() -> Self {
        Pedido {
            tipo: "anel".into(),
            aro: 18.0,
            comprimento_cm: 45.0,
            largura_mm: 4.0,
            espessura_mm: 1.6,
            pedra: "safira".into(),
            corte: "oval".into(),
            pedra_mm: 7.0,
            metal: "ouro18k".into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Metal {
    pub id: &'static str,
    pub nome: &'static str,
    pub densidade: f64, // g/cm³ da liga
    pub cor: &'static str,
    pub cor_escura: &'static str,
    pub recozimento_c: u32,
    pub solda: &'static str,
}

pub fn metal(id: &str) -> Result<Metal, String> {
    Ok(match id {
        "ouro18k" => Metal { id: "ouro18k", nome: "Ouro amarelo 18k", densidade: 15.45,
            cor: "#d9a441", cor_escura: "#9c6f1e", recozimento_c: 650, solda: "solda de ouro 18k" },
        "ouro14k" => Metal { id: "ouro14k", nome: "Ouro amarelo 14k", densidade: 13.07,
            cor: "#dcb25e", cor_escura: "#a07c2c", recozimento_c: 620, solda: "solda de ouro 14k" },
        "ouro_rosa18k" => Metal { id: "ouro_rosa18k", nome: "Ouro rosé 18k", densidade: 15.20,
            cor: "#df9a7d", cor_escura: "#a55f42", recozimento_c: 650, solda: "solda rosé 18k" },
        "prata925" => Metal { id: "prata925", nome: "Prata 925", densidade: 10.36,
            cor: "#c9ccd1", cor_escura: "#7e838c", recozimento_c: 600, solda: "solda de prata dura" },
        "platina950" => Metal { id: "platina950", nome: "Platina 950", densidade: 20.80,
            cor: "#d7dade", cor_escura: "#8b9096", recozimento_c: 1000, solda: "solda de platina" },
        "paladio" => Metal { id: "paladio", nome: "Paládio 950", densidade: 12.00,
            cor: "#cfd2d6", cor_escura: "#878d94", recozimento_c: 900, solda: "solda de paládio" },
        outro => return Err(format!(
            "metal desconhecido: {outro} (ouro18k, ouro14k, ouro_rosa18k, prata925, platina950, paladio)")),
    })
}

#[derive(Debug, Clone, PartialEq)]
pub struct Pedra {
    pub id: &'static str,
    pub nome: &'static str,
    pub densidade: f64, // g/cm³
    pub cor: &'static str,
    pub cor_clara: &'static str,
    pub dureza_mohs: f64,
    pub cuidado: &'static str,
}

pub fn pedra(id: &str) -> Result<Pedra, String> {
    Ok(match id {
        "diamante" => Pedra { id: "diamante", nome: "Diamante", densidade: 3.52,
            cor: "#dfe9ee", cor_clara: "#ffffff", dureza_mohs: 10.0,
            cuidado: "aguenta o maçarico, mas proteja de choque térmico" },
        "safira" => Pedra { id: "safira", nome: "Safira azul", densidade: 4.00,
            cor: "#1d4e9e", cor_clara: "#6fa3e8", dureza_mohs: 9.0,
            cuidado: "cravar depois de todas as soldas" },
        "rubi" => Pedra { id: "rubi", nome: "Rubi", densidade: 4.00,
            cor: "#a41230", cor_clara: "#e85d78", dureza_mohs: 9.0,
            cuidado: "cravar depois de todas as soldas" },
        "esmeralda" => Pedra { id: "esmeralda", nome: "Esmeralda", densidade: 2.72,
            cor: "#0e7a4d", cor_clara: "#4fc08a", dureza_mohs: 7.5,
            cuidado: "frágil: nada de ultrassom nem calor; cravação suave" },
        "ametista" => Pedra { id: "ametista", nome: "Ametista", densidade: 2.65,
            cor: "#6d3fa0", cor_clara: "#b18ad9", dureza_mohs: 7.0,
            cuidado: "o calor desbota a cor; cravar por último" },
        "topazio" => Pedra { id: "topazio", nome: "Topázio azul", densidade: 3.53,
            cor: "#3f8fc2", cor_clara: "#9fd0ec", dureza_mohs: 8.0,
            cuidado: "clivagem perfeita: sem pancada na cravação" },
        "perola" => Pedra { id: "perola", nome: "Pérola", densidade: 2.71,
            cor: "#f0e7d8", cor_clara: "#ffffff", dureza_mohs: 3.0,
            cuidado: "colar no pino só no fim; longe de ácido e calor" },
        outro => return Err(format!(
            "pedra desconhecida: {outro} (diamante, safira, rubi, esmeralda, ametista, topazio, perola)")),
    })
}

#[derive(Debug, Clone, PartialEq)]
pub struct Corte {
    pub id: &'static str,
    pub nome: &'static str,
    pub razao_comprimento: f64, // comprimento / largura
    pub fator_volume: f64,      // volume ≈ fator × largura³
    pub facetas: u32,
}

pub fn corte(id: &str) -> Result<Corte, String> {
    Ok(match id {
        "redondo" => Corte { id: "redondo", nome: "Redondo brilhante",
            razao_comprimento: 1.00, fator_volume: 0.29, facetas: 57 },
        "oval" => Corte { id: "oval", nome: "Oval",
            razao_comprimento: 1.35, fator_volume: 0.28, facetas: 57 },
        "quadrado" => Corte { id: "quadrado", nome: "Quadrado (princess)",
            razao_comprimento: 1.00, fator_volume: 0.32, facetas: 49 },
        "gota" => Corte { id: "gota", nome: "Gota (pear)",
            razao_comprimento: 1.50, fator_volume: 0.24, facetas: 58 },
        "retangular" => Corte { id: "retangular", nome: "Retangular (esmeralda)",
            razao_comprimento: 1.40, fator_volume: 0.30, facetas: 57 },
        "cabochão" | "cabochao" => Corte { id: "cabochão", nome: "Cabochão",
            razao_comprimento: 1.30, fator_volume: 0.35, facetas: 0 },
        outro => return Err(format!(
            "corte desconhecido: {outro} (redondo, oval, quadrado, gota, retangular, cabochão)")),
    })
}

/// Diâmetro interno (mm) a partir do número do aro — modelo linear de
/// bancada: aro 10 → 15,4 mm; aro 18 → 17,8 mm; aro 30 → 21,4 mm.
pub fn diametro_interno_mm(aro: f64) -> f64 {
    12.4 + 0.30 * aro
}

#[derive(Debug, Clone, PartialEq)]
pub struct Ficha {
    pub pedido: Pedido,
    pub metal: Metal,
    pub pedra: Pedra,
    pub corte: Corte,
    // dimensões finais (mm, exceto onde indicado)
    pub diametro_interno_mm: f64, // anel; 0 no colar
    pub circunferencia_mm: f64,   // anel; comprimento da corrente no colar
    pub altura_total_mm: f64,
    pub largura_total_mm: f64,
    pub pedra_comprimento_mm: f64,
    pub pedra_altura_mm: f64,
    pub elos: u32, // colar; 0 no anel
    // material
    pub volume_metal_mm3: f64,
    pub volume_pedra_mm3: f64,
    pub massa_metal_g: f64,
    pub massa_pedra_g: f64,
    pub quilates: f64,
    pub massa_total_g: f64,
    pub material_a_separar_g: f64, // metal + 8% de perda de bancada
    pub chapa_ou_fio_mm: f64,      // comprimento a cortar
    pub passos: Vec<String>,
}

fn validar(p: &Pedido) -> Result<(), String> {
    if p.tipo != "anel" && p.tipo != "colar" {
        return Err(format!("tipo desconhecido: {} (anel ou colar)", p.tipo));
    }
    if p.tipo == "anel" && !(8.0..=34.0).contains(&p.aro) {
        return Err("aro fora da faixa de bancada (8 a 34)".into());
    }
    if p.tipo == "colar" && !(30.0..=80.0).contains(&p.comprimento_cm) {
        return Err("comprimento da corrente fora da faixa (30 a 80 cm)".into());
    }
    if !(1.5..=12.0).contains(&p.largura_mm) {
        return Err("largura fora da faixa (1,5 a 12 mm)".into());
    }
    if !(0.5..=3.5).contains(&p.espessura_mm) {
        return Err("espessura/fio fora da faixa (0,5 a 3,5 mm)".into());
    }
    if !(2.0..=20.0).contains(&p.pedra_mm) {
        return Err("pedra fora da faixa (2 a 20 mm)".into());
    }
    if p.pedra_mm > p.largura_mm + 8.0 {
        return Err("pedra larga demais para a largura da peça; alargue a peça ou diminua a pedra".into());
    }
    Ok(())
}

pub fn projetar(p: &Pedido) -> Result<Ficha, String> {
    validar(p)?;
    let metal = metal(&p.metal)?;
    let pedra = pedra(&p.pedra)?;
    let corte = corte(&p.corte)?;
    let pedra_comp = p.pedra_mm * corte.razao_comprimento;
    let pedra_alt = p.pedra_mm * 0.62;
    let volume_pedra = corte.fator_volume * p.pedra_mm.powi(3);
    let massa_pedra = volume_pedra / 1000.0 * pedra.densidade;
    // caixa + garras que seguram a pedra (metal em volta da cintura dela)
    let caixa = pedra_comp * p.pedra_mm * (0.32 * p.pedra_mm) * 0.42;

    let (diam_int, circ, altura, largura_total, elos, volume_metal, corte_mm, mut passos) =
        if p.tipo == "anel" {
            let diam_int = diametro_interno_mm(p.aro);
            let r_medio = diam_int / 2.0 + p.espessura_mm / 2.0;
            let circ_media = 2.0 * PI * r_medio;
            // toro de seção retangular, perfil abaulado (fator 0,92)
            let aro_vol = circ_media * p.largura_mm * p.espessura_mm * 0.92;
            let altura = diam_int + 2.0 * p.espessura_mm + pedra_alt * 0.55;
            let passos = vec![
                format!("Cortar chapa de {} com {:.1} mm de comprimento × {:.1} mm de largura × {:.1} mm de espessura (2 mm a mais para a emenda).",
                    metal.nome, circ_media + 2.0, p.largura_mm, p.espessura_mm),
                format!("Recozar a ~{} °C, curvar no tribulete até o aro {:.0} (Ø interno {:.1} mm) e fechar a emenda com {}.",
                    metal.recozimento_c, p.aro, diam_int, metal.solda),
                "Limar a solda, conferir na aneleira e arredondar as bordas internas (conforto).".into(),
                format!("Montar a caixa para a {} {} de {:.1} × {:.1} mm e soldar sobre o aro.",
                    pedra.nome, corte.nome, pedra_comp, p.pedra_mm),
                format!("Cravar a pedra por último — {} (Mohs {:.1}).",
                    pedra.cuidado, pedra.dureza_mohs),
                "Polir, lavar no ultrassom (se a pedra permitir) e conferir a medida final.".into(),
            ];
            (diam_int, PI * diam_int, altura, (diam_int + 2.0 * p.espessura_mm).max(pedra_comp),
             0, aro_vol + caixa, circ_media + 2.0, passos)
        } else {
            let comp_mm = p.comprimento_cm * 10.0;
            let elo_passo = 3.0 * p.espessura_mm;
            let elos = (comp_mm / elo_passo).round() as u32;
            // fio cilíndrico contínuo + 8% de elos/soldas + fecho + argola
            let fio = PI * (p.espessura_mm / 2.0).powi(2) * comp_mm * 1.08;
            let fecho = 90.0 * p.espessura_mm; // fecho gaveta aprox.
            let argola = PI * 4.0 * PI * (p.espessura_mm / 2.0).powi(2);
            let altura = comp_mm / 2.0 + pedra_comp + 6.0;
            let passos = vec![
                format!("Cortar {:.0} mm de fio de {} de Ø {:.1} mm e formar {} elos de ~{:.1} mm.",
                    comp_mm * 1.08, metal.nome, p.espessura_mm, elos, elo_passo),
                format!("Soldar elo a elo com {} (recozimento ~{} °C), alternando o sentido para a corrente deitar plana.",
                    metal.solda, metal.recozimento_c),
                format!("Montar o pingente: caixa para a {} {} de {:.1} × {:.1} mm, argola de 8 mm e fecho gaveta.",
                    pedra.nome, corte.nome, pedra_comp, p.pedra_mm),
                format!("Cravar a pedra por último — {} (Mohs {:.1}).",
                    pedra.cuidado, pedra.dureza_mohs),
                format!("Conferir o caimento: {:.0} cm de corrente, queda de ~{:.0} mm até a ponta do pingente.",
                    p.comprimento_cm, altura),
                "Polir a corrente esticada no feltro e testar o fecho dez vezes.".into(),
            ];
            (0.0, comp_mm, altura, pedra_comp.max(p.largura_mm), elos,
             fio + fecho + argola + caixa, comp_mm * 1.08, passos)
        };
    let _ = &mut passos;
    let massa_metal = volume_metal / 1000.0 * metal.densidade;
    Ok(Ficha {
        pedido: p.clone(),
        metal,
        pedra,
        corte,
        diametro_interno_mm: diam_int,
        circunferencia_mm: circ,
        altura_total_mm: altura,
        largura_total_mm: largura_total,
        pedra_comprimento_mm: pedra_comp,
        pedra_altura_mm: pedra_alt,
        elos,
        volume_metal_mm3: volume_metal,
        volume_pedra_mm3: volume_pedra,
        massa_metal_g: massa_metal,
        massa_pedra_g: massa_pedra,
        quilates: massa_pedra / 0.2,
        massa_total_g: massa_metal + massa_pedra,
        material_a_separar_g: massa_metal * 1.08,
        chapa_ou_fio_mm: corte_mm,
        passos,
    })
}

pub fn demo() -> Ficha {
    projetar(&Pedido::default()).expect("demo válida")
}

fn esc(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
        .replace('\n', "\\n").replace('\r', "\\r").replace('\t', "\\t")
}

pub fn ficha_json(f: &Ficha) -> String {
    let p = &f.pedido;
    let passos: Vec<String> = f.passos.iter()
        .map(|s| format!("\"{}\"", esc(s))).collect();
    format!(
        "{{\"agente\":\"ara857\",\"tipo\":\"{}\",\"aro\":{:.1},\"comprimento_cm\":{:.1},\
\"largura_mm\":{:.2},\"espessura_mm\":{:.2},\"metal\":\"{}\",\"metal_nome\":\"{}\",\
\"densidade_metal\":{:.2},\"pedra\":\"{}\",\"pedra_nome\":\"{}\",\"corte\":\"{}\",\
\"corte_nome\":\"{}\",\"pedra_mm\":{:.2},\"pedra_comprimento_mm\":{:.2},\
\"pedra_altura_mm\":{:.2},\"diametro_interno_mm\":{:.2},\"circunferencia_mm\":{:.2},\
\"altura_total_mm\":{:.2},\"largura_total_mm\":{:.2},\"elos\":{},\
\"volume_metal_mm3\":{:.2},\"volume_pedra_mm3\":{:.2},\"massa_metal_g\":{:.3},\
\"massa_pedra_g\":{:.3},\"quilates\":{:.3},\"massa_total_g\":{:.3},\
\"material_a_separar_g\":{:.3},\"chapa_ou_fio_mm\":{:.1},\"passos\":[{}],\"svg\":\"{}\"}}",
        p.tipo, p.aro, p.comprimento_cm, p.largura_mm, p.espessura_mm,
        f.metal.id, esc(f.metal.nome), f.metal.densidade,
        f.pedra.id, esc(f.pedra.nome), f.corte.id, esc(f.corte.nome),
        p.pedra_mm, f.pedra_comprimento_mm, f.pedra_altura_mm,
        f.diametro_interno_mm, f.circunferencia_mm, f.altura_total_mm,
        f.largura_total_mm, f.elos, f.volume_metal_mm3, f.volume_pedra_mm3,
        f.massa_metal_g, f.massa_pedra_g, f.quilates, f.massa_total_g,
        f.material_a_separar_g, f.chapa_ou_fio_mm,
        passos.join(","), esc(&peca_svg(f)))
}

/// Extrai texto/numero de JSON simples (sem crates), como nas referências.
pub fn extrair_texto(corpo: &str, chave: &str) -> Option<String> {
    let padrao = format!("\"{chave}\"");
    let ini = corpo.find(&padrao)? + padrao.len();
    let resto = corpo[ini..].trim_start().strip_prefix(':')?.trim_start();
    let resto = resto.strip_prefix('"')?;
    Some(resto[..resto.find('"')?].to_string())
}

pub fn extrair_numero(corpo: &str, chave: &str) -> Option<f64> {
    let padrao = format!("\"{chave}\"");
    let ini = corpo.find(&padrao)? + padrao.len();
    let resto = corpo[ini..].trim_start().strip_prefix(':')?.trim_start();
    let txt: String = resto.chars()
        .take_while(|c| c.is_ascii_digit() || *c == '.' || *c == '-')
        .collect();
    txt.parse().ok()
}

pub fn pedido_de_json(corpo: &str) -> Pedido {
    let d = Pedido::default();
    Pedido {
        tipo: extrair_texto(corpo, "tipo").unwrap_or(d.tipo),
        aro: extrair_numero(corpo, "aro").unwrap_or(d.aro),
        comprimento_cm: extrair_numero(corpo, "comprimento_cm").unwrap_or(d.comprimento_cm),
        largura_mm: extrair_numero(corpo, "largura_mm").unwrap_or(d.largura_mm),
        espessura_mm: extrair_numero(corpo, "espessura_mm").unwrap_or(d.espessura_mm),
        pedra: extrair_texto(corpo, "pedra").unwrap_or(d.pedra),
        corte: extrair_texto(corpo, "corte").unwrap_or(d.corte),
        pedra_mm: extrair_numero(corpo, "pedra_mm").unwrap_or(d.pedra_mm),
        metal: extrair_texto(corpo, "metal").unwrap_or(d.metal),
    }
}

/// Desenho paramétrico da pedra (vista de cima) centrado em (cx, cy),
/// com largura `w` px. Facetas determinísticas por corte.
fn pedra_svg(f: &Ficha, cx: f64, cy: f64, w: f64) -> String {
    let l = w * f.corte.razao_comprimento;
    let (cor, clara) = (f.pedra.cor, f.pedra.cor_clara);
    let mut s = String::new();
    match f.corte.id {
        "redondo" | "cabochão" => {
            s.push_str(&format!(
                "<ellipse cx=\"{cx:.1}\" cy=\"{cy:.1}\" rx=\"{:.1}\" ry=\"{:.1}\" fill=\"{cor}\" stroke=\"{clara}\" stroke-width=\"1.5\"/>\n",
                l / 2.0, w / 2.0));
            if f.corte.id == "redondo" {
                s.push_str(&format!(
                    "<ellipse cx=\"{cx:.1}\" cy=\"{cy:.1}\" rx=\"{:.1}\" ry=\"{:.1}\" fill=\"none\" stroke=\"{clara}\" stroke-width=\"1\" opacity=\"0.8\"/>\n",
                    l * 0.30, w * 0.30));
                for i in 0..8 {
                    let a = i as f64 * PI / 4.0;
                    s.push_str(&format!(
                        "<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"{clara}\" opacity=\"0.55\"/>\n",
                        cx + l * 0.30 * a.cos(), cy + w * 0.30 * a.sin(),
                        cx + l * 0.50 * a.cos(), cy + w * 0.50 * a.sin()));
                }
            } else {
                s.push_str(&format!(
                    "<ellipse cx=\"{:.1}\" cy=\"{:.1}\" rx=\"{:.1}\" ry=\"{:.1}\" fill=\"{clara}\" opacity=\"0.45\"/>\n",
                    cx - l * 0.16, cy - w * 0.18, l * 0.20, w * 0.16));
            }
        }
        "quadrado" | "retangular" => {
            let (x, y) = (cx - l / 2.0, cy - w / 2.0);
            s.push_str(&format!(
                "<rect x=\"{x:.1}\" y=\"{y:.1}\" width=\"{l:.1}\" height=\"{w:.1}\" fill=\"{cor}\" stroke=\"{clara}\" stroke-width=\"1.5\"/>\n"));
            s.push_str(&format!(
                "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" fill=\"none\" stroke=\"{clara}\" opacity=\"0.8\"/>\n",
                x + l * 0.18, y + w * 0.18, l * 0.64, w * 0.64));
            for (fx, fy) in [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)] {
                s.push_str(&format!(
                    "<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"{clara}\" opacity=\"0.55\"/>\n",
                    x + l * fx, y + w * fy,
                    x + l * (0.18 + 0.64 * fx), y + w * (0.18 + 0.64 * fy)));
            }
        }
        "gota" => {
            s.push_str(&format!(
                "<path d=\"M {cx:.1} {:.1} C {:.1} {:.1}, {:.1} {:.1}, {cx:.1} {:.1} C {:.1} {:.1}, {:.1} {:.1}, {cx:.1} {:.1} Z\" fill=\"{cor}\" stroke=\"{clara}\" stroke-width=\"1.5\"/>\n",
                cy - l / 2.0,
                cx + w * 0.62, cy - l * 0.05, cx + w * 0.45, cy + l * 0.42, cy + l / 2.0,
                cx - w * 0.45, cy + l * 0.42, cx - w * 0.62, cy - l * 0.05, cy - l / 2.0));
            s.push_str(&format!(
                "<path d=\"M {cx:.1} {:.1} L {:.1} {:.1} L {cx:.1} {:.1} L {:.1} {:.1} Z\" fill=\"none\" stroke=\"{clara}\" opacity=\"0.7\"/>\n",
                cy - l * 0.28, cx + w * 0.30, cy + l * 0.18,
                cy + l * 0.34, cx - w * 0.30, cy + l * 0.18));
        }
        _ => {
            // oval
            s.push_str(&format!(
                "<ellipse cx=\"{cx:.1}\" cy=\"{cy:.1}\" rx=\"{:.1}\" ry=\"{:.1}\" fill=\"{cor}\" stroke=\"{clara}\" stroke-width=\"1.5\"/>\n",
                w / 2.0, l / 2.0));
            s.push_str(&format!(
                "<ellipse cx=\"{cx:.1}\" cy=\"{cy:.1}\" rx=\"{:.1}\" ry=\"{:.1}\" fill=\"none\" stroke=\"{clara}\" opacity=\"0.8\"/>\n",
                w * 0.30, l * 0.30));
            for i in 0..8 {
                let a = i as f64 * PI / 4.0;
                s.push_str(&format!(
                    "<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"{clara}\" opacity=\"0.55\"/>\n",
                    cx + w * 0.30 * a.cos(), cy + l * 0.30 * a.sin(),
                    cx + w * 0.50 * a.cos(), cy + l * 0.50 * a.sin()));
            }
        }
    }
    s
}

/// SVG paramétrico da peça (determinístico): anel de frente com caixa e
/// garras, ou colar com corrente de elos e pingente. Escala a partir das
/// medidas reais do pedido.
pub fn peca_svg(f: &Ficha) -> String {
    let p = &f.pedido;
    let (metal, escura) = (f.metal.cor, f.metal.cor_escura);
    let mut s = String::from(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"420\" height=\"420\" viewBox=\"0 0 420 420\">\n");
    s.push_str("<rect width=\"420\" height=\"420\" fill=\"#20261f\"/>\n");
    s.push_str(&format!(
        "<text x=\"210\" y=\"34\" text-anchor=\"middle\" font-family=\"Georgia,serif\" font-size=\"19\" fill=\"#e8ddc4\">{} · {} · {}</text>\n",
        if p.tipo == "anel" { "Anel sob medida" } else { "Colar sob medida" },
        f.metal.nome, f.pedra.nome));
    if p.tipo == "anel" {
        // escala: diâmetro externo real -> px (teto para caber no feltro)
        let d_ext = f.diametro_interno_mm + 2.0 * p.espessura_mm;
        let escala = (250.0 / d_ext).min(13.0);
        let r_ext = d_ext / 2.0 * escala;
        let r_int = f.diametro_interno_mm / 2.0 * escala;
        let (cx, cy) = (210.0, 238.0);
        s.push_str(&format!(
            "<circle cx=\"{cx}\" cy=\"{cy}\" r=\"{r_ext:.1}\" fill=\"none\" stroke=\"{metal}\" stroke-width=\"{:.1}\"/>\n",
            (r_ext - r_int) * 2.0));
        s.push_str(&format!(
            "<circle cx=\"{cx}\" cy=\"{cy}\" r=\"{:.1}\" fill=\"none\" stroke=\"{escura}\" stroke-width=\"2\" opacity=\"0.7\"/>\n",
            (r_ext + r_int) / 2.0));
        // brilho do aro (arco claro à esquerda)
        s.push_str(&format!(
            "<path d=\"M {:.1} {:.1} A {:.1} {:.1} 0 0 1 {:.1} {:.1}\" fill=\"none\" stroke=\"#ffffff\" stroke-width=\"3\" opacity=\"0.35\"/>\n",
            cx - r_ext * 0.92, cy + r_ext * 0.30, r_ext, r_ext,
            cx - r_ext * 0.30, cy - r_ext * 0.92));
        // caixa + garras no topo
        let pedra_px = p.pedra_mm * escala * 1.15;
        let py = cy - r_ext - pedra_px * f.corte.razao_comprimento * 0.28;
        s.push_str(&format!(
            "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"10\" fill=\"{escura}\"/>\n",
            cx - pedra_px * 0.34, cy - r_ext - 4.0, pedra_px * 0.68));
        s.push_str(&pedra_svg(f, cx, py, pedra_px));
        for (gx, gy) in [(-0.42, -0.42), (0.42, -0.42), (-0.42, 0.42), (0.42, 0.42)] {
            s.push_str(&format!(
                "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"4\" fill=\"{metal}\" stroke=\"{escura}\"/>\n",
                cx + gx * pedra_px, py + gy * pedra_px * f.corte.razao_comprimento));
        }
        s.push_str(&format!(
            "<text x=\"210\" y=\"404\" text-anchor=\"middle\" font-family=\"monospace\" font-size=\"14\" fill=\"#cbbd97\">aro {:.0} · Ø interno {:.1} mm · aro {:.1}×{:.1} mm · pedra {:.1}×{:.1} mm</text>\n",
            p.aro, f.diametro_interno_mm, p.largura_mm, p.espessura_mm,
            f.pedra_comprimento_mm, p.pedra_mm));
    } else {
        // corrente em U: elos alternados ao longo de uma parábola
        let n = 34;
        for i in 0..n {
            let t = i as f64 / (n - 1) as f64; // 0..1
            let x = 70.0 + t * 280.0;
            let y = 66.0 + 215.0 * (1.0 - (2.0 * t - 1.0).powi(2));
            let ang = (2.0 * t - 1.0) * 62.0;
            let rx = 7.0 + p.espessura_mm * 2.2;
            s.push_str(&format!(
                "<ellipse cx=\"{x:.1}\" cy=\"{y:.1}\" rx=\"{rx:.1}\" ry=\"{:.1}\" fill=\"none\" stroke=\"{metal}\" stroke-width=\"{:.1}\" transform=\"rotate({ang:.1} {x:.1} {y:.1})\"/>\n",
                rx * 0.62, 1.6 + p.espessura_mm));
        }
        // argola + pingente
        let pedra_px = (p.pedra_mm * 9.0).min(120.0);
        s.push_str(&format!(
            "<circle cx=\"210\" cy=\"292\" r=\"11\" fill=\"none\" stroke=\"{metal}\" stroke-width=\"4\"/>\n"));
        let py = 292.0 + 14.0 + pedra_px * f.corte.razao_comprimento / 2.0;
        s.push_str(&pedra_svg(f, 210.0, py.min(372.0), pedra_px));
        for (gx, gy) in [(-0.42, -0.42), (0.42, -0.42), (-0.42, 0.42), (0.42, 0.42)] {
            s.push_str(&format!(
                "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"4\" fill=\"{metal}\" stroke=\"{escura}\"/>\n",
                210.0 + gx * pedra_px,
                py.min(372.0) + gy * pedra_px * f.corte.razao_comprimento));
        }
        s.push_str(&format!(
            "<text x=\"210\" y=\"404\" text-anchor=\"middle\" font-family=\"monospace\" font-size=\"14\" fill=\"#cbbd97\">corrente {:.0} cm · {} elos · fio Ø {:.1} mm · pedra {:.1}×{:.1} mm</text>\n",
            p.comprimento_cm, f.elos, p.espessura_mm, f.pedra_comprimento_mm, p.pedra_mm));
    }
    s.push_str("</svg>\n");
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aro_vira_diametro() {
        assert!((diametro_interno_mm(18.0) - 17.8).abs() < 1e-9);
        assert!(diametro_interno_mm(24.0) > diametro_interno_mm(14.0));
    }

    #[test]
    fn platina_pesa_mais_que_prata() {
        let mut p = Pedido::default();
        p.metal = "prata925".into();
        let prata = projetar(&p).unwrap();
        p.metal = "platina950".into();
        let platina = projetar(&p).unwrap();
        assert!(platina.massa_metal_g > prata.massa_metal_g * 1.9);
        assert_eq!(prata.volume_metal_mm3, platina.volume_metal_mm3);
    }

    #[test]
    fn validacao_recusa_fora_da_faixa() {
        let mut p = Pedido::default();
        p.aro = 60.0;
        assert!(projetar(&p).is_err());
        p = Pedido::default();
        p.metal = "latão".into();
        assert!(projetar(&p).is_err());
    }
}
