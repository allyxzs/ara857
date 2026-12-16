use ara857::{grafico, nucleo, web, VERSAO};
use std::process::ExitCode;

const AJUDA: &str = "\
ARA 857 Joalheria Design — peças sob medida, na sua bancada.

Uso:
  ara857 demo [--json]                 anel de safira em ouro 18k (determinístico)
  ara857 projetar [pedido.json] [--svg peca.svg] [--json]
                                       ficha de bancada a partir do JSON
                                       (sem arquivo, usa exemplo/peca.json)
  ara857 grafico [arquivo]             a mesma peça pesada em cada metal (SVG)
  ara857 serve [--porta 8570]          bancada de ourives em 127.0.0.1:8570
  ara857 --version | --help

Pedido JSON: {\"tipo\":\"anel\",\"aro\":18,\"largura_mm\":4.0,\"espessura_mm\":1.6,
  \"metal\":\"ouro18k\",\"pedra\":\"safira\",\"corte\":\"oval\",\"pedra_mm\":7.0}
  colar troca \"aro\" por \"comprimento_cm\":45.
";

fn valor(args: &[String], nome: &str) -> Option<String> {
    args.windows(2).find(|p| p[0] == nome).map(|p| p[1].clone())
}

fn imprimir(f: &nucleo::Ficha) {
    let p = &f.pedido;
    if p.tipo == "anel" {
        println!("Anel sob medida · {} · {} {} de {:.1} × {:.1} mm",
            f.metal.nome, f.pedra.nome, f.corte.nome, f.pedra_comprimento_mm, p.pedra_mm);
        println!("  aro {:.0} · Ø interno {:.1} mm · circunferência interna {:.1} mm · aro {:.1} × {:.1} mm",
            p.aro, f.diametro_interno_mm, f.circunferencia_mm, p.largura_mm, p.espessura_mm);
    } else {
        println!("Colar sob medida · {} · pingente de {} {} de {:.1} × {:.1} mm",
            f.metal.nome, f.pedra.nome, f.corte.nome, f.pedra_comprimento_mm, p.pedra_mm);
        println!("  corrente {:.0} cm · {} elos · fio Ø {:.1} mm · queda ~{:.0} mm",
            p.comprimento_cm, f.elos, p.espessura_mm, f.altura_total_mm);
    }
    println!("  dimensões finais: {:.1} mm de altura × {:.1} mm de largura",
        f.altura_total_mm, f.largura_total_mm);
    println!("  metal: {:.1} mm³ × {:.2} g/cm³ = {:.2} g (separar {:.2} g com 8% de perda)",
        f.volume_metal_mm3, f.metal.densidade, f.massa_metal_g, f.material_a_separar_g);
    println!("  pedra: {:.1} mm³ = {:.2} g = {:.2} ct (Mohs {:.1})",
        f.volume_pedra_mm3, f.massa_pedra_g, f.quilates, f.pedra.dureza_mohs);
    println!("  massa total estimada: {:.2} g · cortar {:.1} mm de {}",
        f.massa_total_g, f.chapa_ou_fio_mm,
        if p.tipo == "anel" { "chapa" } else { "fio" });
    println!("Ficha de bancada:");
    for (i, passo) in f.passos.iter().enumerate() {
        println!("  {}. {passo}", i + 1);
    }
}

fn rodar() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(|s| s.as_str()) {
        None | Some("demo") => {
            let f = nucleo::demo();
            if args.iter().any(|a| a == "--json") {
                println!("{}", nucleo::ficha_json(&f));
            } else {
                println!("ARA 857 · Joalheria Design — demo determinística (2026-12-16, dados fictícios)");
                imprimir(&f);
            }
        }
        Some("projetar") => {
            let arquivo = args.get(1).filter(|a| !a.starts_with("--"))
                .cloned().unwrap_or_else(|| "exemplo/peca.json".into());
            let texto = std::fs::read_to_string(&arquivo)
                .map_err(|e| format!("não consegui ler {arquivo}: {e}"))?;
            let f = nucleo::projetar(&nucleo::pedido_de_json(&texto))?;
            if args.iter().any(|a| a == "--json") {
                println!("{}", nucleo::ficha_json(&f));
            } else {
                imprimir(&f);
            }
            if let Some(svg) = valor(&args, "--svg") {
                if let Some(pasta) = std::path::Path::new(&svg).parent() {
                    if !pasta.as_os_str().is_empty() {
                        std::fs::create_dir_all(pasta).map_err(|e| e.to_string())?;
                    }
                }
                std::fs::write(&svg, nucleo::peca_svg(&f)).map_err(|e| e.to_string())?;
                println!("desenho paramétrico escrito em {svg}");
            }
        }
        Some("grafico") => {
            let arquivo = args.get(1).cloned().unwrap_or_else(|| "assets/grafico.svg".into());
            if let Some(pasta) = std::path::Path::new(&arquivo).parent() {
                if !pasta.as_os_str().is_empty() {
                    std::fs::create_dir_all(pasta).map_err(|e| e.to_string())?;
                }
            }
            std::fs::write(&arquivo, grafico::grafico_svg()).map_err(|e| e.to_string())?;
            println!("gráfico escrito em {arquivo}");
        }
        Some("serve") => {
            let porta: u16 = valor(&args, "--porta")
                .map(|v| v.parse().map_err(|_| "porta inválida".to_string()))
                .transpose()?
                .unwrap_or(8570);
            web::servir(porta).map_err(|e| e.to_string())?;
        }
        Some("--version") | Some("-V") => {
            println!("ARA 857 Joalheria Design {VERSAO}");
        }
        Some("--help") | Some("-h") => print!("{AJUDA}"),
        Some(outro) => return Err(format!("comando desconhecido: {outro}\n\n{AJUDA}")),
    }
    Ok(())
}

fn main() -> ExitCode {
    match rodar() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("erro: {e}");
            ExitCode::FAILURE
        }
    }
}
