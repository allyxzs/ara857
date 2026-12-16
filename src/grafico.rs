//! Gráfico determinístico: a mesma peça da demo pesada em cada metal
//! (massa do metal, g) — para escolher a liga antes de cortar a chapa.

use crate::nucleo::{demo, projetar};

pub fn grafico_svg() -> String {
    let base = demo();
    let metais = ["prata925", "paladio", "ouro14k", "ouro_rosa18k", "ouro18k", "platina950"];
    let mut linhas: Vec<(String, f64, &'static str)> = Vec::new();
    for id in metais {
        let mut p = base.pedido.clone();
        p.metal = id.into();
        let f = projetar(&p).expect("metal conhecido");
        linhas.push((f.metal.nome.to_string(), f.massa_metal_g, f.metal.cor));
    }
    let max = linhas.iter().map(|l| l.1).fold(0.0f64, f64::max);
    let (largura, altura) = (820, 420);
    let (x0, x1) = (210.0f64, 700.0f64);
    let mut svg = String::new();
    svg.push_str(&format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{largura}\" height=\"{altura}\" viewBox=\"0 0 {largura} {altura}\">\n"));
    svg.push_str(&format!("<rect width=\"{largura}\" height=\"{altura}\" fill=\"#20261f\"/>\n"));
    svg.push_str("<text x=\"48\" y=\"44\" font-family=\"Georgia,serif\" font-size=\"22\" fill=\"#e8ddc4\">ARA 857 · Joalheria Design — a mesma peça em cada metal</text>\n");
    svg.push_str(&format!(
        "<text x=\"48\" y=\"70\" font-family=\"monospace\" font-size=\"14\" fill=\"#cbbd97\">anel aro {:.0} · aro {:.1}×{:.1} mm · {} {} {:.1} mm · volume de metal {:.1} mm³</text>\n",
        base.pedido.aro, base.pedido.largura_mm, base.pedido.espessura_mm,
        base.pedra.nome, base.corte.nome, base.pedido.pedra_mm, base.volume_metal_mm3));
    for (i, (nome, massa, cor)) in linhas.iter().enumerate() {
        let y = 104.0 + i as f64 * 46.0;
        let w = massa / max * (x1 - x0);
        svg.push_str(&format!(
            "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"end\" font-family=\"Georgia,serif\" font-size=\"15\" fill=\"#e8ddc4\">{nome}</text>\n",
            x0 - 12.0, y + 19.0));
        svg.push_str(&format!(
            "<rect x=\"{x0}\" y=\"{y:.1}\" width=\"{w:.1}\" height=\"26\" rx=\"4\" fill=\"{cor}\"/>\n"));
        svg.push_str(&format!(
            "<text x=\"{:.1}\" y=\"{:.1}\" font-family=\"monospace\" font-size=\"14\" fill=\"#e8ddc4\">{massa:.2} g</text>\n",
            x0 + w + 10.0, y + 19.0));
    }
    svg.push_str(&format!(
        "<text x=\"48\" y=\"398\" font-family=\"monospace\" font-size=\"13\" fill=\"#cbbd97\">massa só do metal (pedra: {:.2} g · {:.2} ct) · estimativa por volume × densidade da liga</text>\n",
        base.massa_pedra_g, base.quilates));
    svg.push_str("</svg>\n");
    svg
}
