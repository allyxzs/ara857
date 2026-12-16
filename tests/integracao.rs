use ara857::{grafico, nucleo, web};

fn pedido(tipo: &str, metal: &str) -> nucleo::Pedido {
    nucleo::Pedido { tipo: tipo.into(), metal: metal.into(), ..Default::default() }
}

#[test]
fn demo_valores_fixos() {
    let f = nucleo::demo();
    assert_eq!(f.pedido.tipo, "anel");
    assert_eq!(f.metal.id, "ouro18k");
    assert_eq!(f.pedra.id, "safira");
    assert!((f.diametro_interno_mm - 17.8).abs() < 1e-9);
    assert!((f.pedra_comprimento_mm - 9.45).abs() < 1e-9); // oval 7 × 1,35
    assert!(f.massa_metal_g > 5.0 && f.massa_metal_g < 8.0, "{}", f.massa_metal_g);
    assert!(f.massa_total_g > f.massa_metal_g);
    assert_eq!(f.passos.len(), 6);
}

#[test]
fn massa_segue_densidade_do_metal() {
    let prata = nucleo::projetar(&pedido("anel", "prata925")).unwrap();
    let ouro = nucleo::projetar(&pedido("anel", "ouro18k")).unwrap();
    let platina = nucleo::projetar(&pedido("anel", "platina950")).unwrap();
    assert_eq!(prata.volume_metal_mm3, ouro.volume_metal_mm3);
    assert!(prata.massa_metal_g < ouro.massa_metal_g);
    assert!(ouro.massa_metal_g < platina.massa_metal_g);
    // razão das massas = razão das densidades
    let razao = platina.massa_metal_g / prata.massa_metal_g;
    assert!((razao - 20.80 / 10.36).abs() < 1e-9);
    // separar = massa + 8% de perda
    assert!((ouro.material_a_separar_g - ouro.massa_metal_g * 1.08).abs() < 1e-9);
}

#[test]
fn aro_maior_pesa_mais_e_mede_mais() {
    let mut p = pedido("anel", "ouro18k");
    p.aro = 14.0;
    let pequeno = nucleo::projetar(&p).unwrap();
    p.aro = 26.0;
    let grande = nucleo::projetar(&p).unwrap();
    assert!(grande.diametro_interno_mm > pequeno.diametro_interno_mm);
    assert!(grande.massa_metal_g > pequeno.massa_metal_g);
    assert!(grande.chapa_ou_fio_mm > pequeno.chapa_ou_fio_mm);
}

#[test]
fn colar_tem_elos_e_queda() {
    let mut p = pedido("colar", "prata925");
    p.pedra = "esmeralda".into();
    p.corte = "gota".into();
    p.pedra_mm = 6.0;
    p.espessura_mm = 1.2;
    let f = nucleo::projetar(&p).unwrap();
    assert_eq!(f.elos, 125); // 450 mm / (3 × 1,2)
    assert!(f.altura_total_mm > 225.0 && f.altura_total_mm < 260.0);
    assert!(f.massa_metal_g > 3.0 && f.massa_metal_g < 9.0, "{}", f.massa_metal_g);
    assert!(f.passos.iter().any(|s| s.contains("elos")));
    // corrente mais longa = mais metal
    p.comprimento_cm = 60.0;
    assert!(nucleo::projetar(&p).unwrap().massa_metal_g > f.massa_metal_g);
}

#[test]
fn pedra_por_corte_e_quilates() {
    let mut p = pedido("anel", "ouro18k");
    p.pedra = "diamante".into();
    p.corte = "redondo".into();
    p.pedra_mm = 6.5;
    let f = nucleo::projetar(&p).unwrap();
    // volume = 0,29 × 6,5³ ≈ 79,6 mm³; massa ≈ 0,28 g ≈ 1,40 ct
    assert!((f.volume_pedra_mm3 - 79.64).abs() < 0.1, "{}", f.volume_pedra_mm3);
    assert!((f.quilates - f.massa_pedra_g / 0.2).abs() < 1e-9);
    assert!(f.quilates > 1.2 && f.quilates < 1.6, "{}", f.quilates);
    // cabochão da mesma largura tem mais volume que a gota
    p.corte = "cabochão".into();
    let cab = nucleo::projetar(&p).unwrap();
    p.corte = "gota".into();
    assert!(cab.volume_pedra_mm3 > nucleo::projetar(&p).unwrap().volume_pedra_mm3);
}

#[test]
fn validacoes() {
    let mut p = pedido("anel", "ouro18k");
    p.tipo = "brinco".into();
    assert!(nucleo::projetar(&p).is_err());
    p = pedido("anel", "ouro18k");
    p.pedra = "vidro".into();
    assert!(nucleo::projetar(&p).is_err());
    p = pedido("anel", "ouro18k");
    p.corte = "coração".into();
    assert!(nucleo::projetar(&p).is_err());
    p = pedido("colar", "prata925");
    p.comprimento_cm = 120.0;
    assert!(nucleo::projetar(&p).is_err());
    p = pedido("anel", "ouro18k");
    p.pedra_mm = 20.0;
    p.largura_mm = 2.0;
    assert!(nucleo::projetar(&p).is_err());
}

#[test]
fn svg_parametrico_deterministico_e_muda_com_a_peca() {
    let a = nucleo::peca_svg(&nucleo::demo());
    assert_eq!(a, nucleo::peca_svg(&nucleo::demo()));
    assert!(a.contains("Anel sob medida"));
    assert!(a.contains("#1d4e9e")); // cor da safira
    let colar = nucleo::projetar(&pedido("colar", "prata925")).unwrap();
    let svg_colar = nucleo::peca_svg(&colar);
    assert!(svg_colar.contains("Colar sob medida"));
    assert!(svg_colar.contains("elos"));
    assert_ne!(a, svg_colar);
    // aro maior desenha aro maior (raio no SVG muda)
    let mut p = pedido("anel", "ouro18k");
    p.aro = 28.0;
    assert_ne!(a, nucleo::peca_svg(&nucleo::projetar(&p).unwrap()));
}

#[test]
fn grafico_deterministico_com_todos_os_metais() {
    let svg = grafico::grafico_svg();
    assert_eq!(svg, grafico::grafico_svg());
    for nome in ["Prata 925", "Ouro amarelo 18k", "Platina 950", "Paládio 950"] {
        assert!(svg.contains(nome), "faltou {nome}");
    }
    assert!(svg.contains("mesma peça em cada metal"));
}

#[test]
fn json_do_exemplo_e_da_demo() {
    let texto = std::fs::read_to_string("exemplo/peca.json").unwrap();
    let f = nucleo::projetar(&nucleo::pedido_de_json(&texto)).unwrap();
    assert_eq!(f.pedido.tipo, "colar");
    assert_eq!(f.metal.id, "prata925");
    assert_eq!(f.pedra.id, "esmeralda");
    let json = nucleo::ficha_json(&nucleo::demo());
    assert!(json.contains("\"agente\":\"ara857\""));
    assert!(json.contains("\"massa_total_g\""));
    assert!(json.contains("\"svg\":\"<svg"));
    assert_eq!(json, nucleo::ficha_json(&nucleo::demo()));
}

#[test]
fn servidor_rotas() {
    let (status, _, corpo) = web::tratar("GET", "/api/health", "");
    assert_eq!(status, 200);
    assert_eq!(corpo, "{\"ok\":true,\"agente\":\"ara857\",\"porta\":8570}");
    let (status, tipo, corpo) = web::tratar("GET", "/", "");
    assert_eq!(status, 200);
    assert!(tipo.starts_with("text/html"));
    for trecho in ["Bancada de Ourives", "lupa de cabeça", "Maçarico", "pinças", "tribulete"] {
        assert!(corpo.contains(trecho), "página sem {trecho}");
    }
    assert!(!corpo.contains("http://") && !corpo.contains("https://cdn"));
    let (status, _, corpo) = web::tratar("GET", "/api/demo", "");
    assert_eq!(status, 200);
    assert!(corpo.contains("\"metal\":\"ouro18k\""));
    let (status, _, corpo) = web::tratar("POST", "/api/projetar",
        "{\"tipo\":\"colar\",\"comprimento_cm\":50,\"metal\":\"prata925\",\
          \"pedra\":\"ametista\",\"corte\":\"gota\",\"pedra_mm\":8,\"espessura_mm\":1.0,\"largura_mm\":5}");
    assert_eq!(status, 200);
    assert!(corpo.contains("\"tipo\":\"colar\""));
    assert!(corpo.contains("\"pedra\":\"ametista\""));
    let (status, _, corpo) = web::tratar("POST", "/api/projetar", "{\"metal\":\"chumbo\"}");
    assert_eq!(status, 400);
    assert!(corpo.contains("erro"));
    let (status, _, _) = web::tratar("GET", "/nada", "");
    assert_eq!(status, 404);
}
