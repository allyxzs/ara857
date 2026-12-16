//! UI-objeto do ARA 857: a bancada do ourives — tampo de madeira com
//! pegata, lupa de cabeça que desce sobre a peça, maçarico com chama,
//! pinças segurando a peça no feltro verde e tribulete ao lado.
//! Tudo inline, sem CDN; o desenho da peça vem do núcleo (SVG paramétrico).

use crate::nucleo;
use std::io::{Read, Write};
use std::net::TcpListener;

pub const PAGINA: &str = r##"<!DOCTYPE html>
<html lang="pt-BR"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>ARA 857 · Joalheria Design — bancada de ourives</title>
<style>
*{box-sizing:border-box}body{margin:0;background:#14100b;color:#e8ddc4;
font-family:Georgia,'Times New Roman',serif;padding:18px}
.bancada{max-width:1080px;margin:0 auto;background:linear-gradient(180deg,#6b4a2a,#54381e 60%,#402a14);
border:5px solid #241608;border-radius:14px;padding:18px 22px 20px;
box-shadow:0 22px 46px #000d,inset 0 2px 0 #ffffff2e}
.topo{display:flex;justify-content:space-between;align-items:flex-start;gap:16px}
.placa{background:linear-gradient(180deg,#c9973f,#a67c2a);color:#2c1c07;border:2px solid #241608;
border-radius:6px;padding:8px 16px;box-shadow:inset 0 1px 0 #ffe9b0,0 4px 8px #0008;transform:rotate(-.6deg)}
.placa h1{margin:0;font-size:23px;letter-spacing:.5px}
.placa span{font-size:12.5px;font-style:italic}
/* lupa de cabeça */
.lupa-cabeca{position:relative;width:250px;height:104px;flex:none}
.arco{position:absolute;left:18px;top:6px;width:214px;height:86px;border:9px solid #33383e;
border-bottom:none;border-radius:120px 120px 0 0}
.visor{position:absolute;left:52px;top:34px;width:146px;height:52px;background:#2b2f34;
border:3px solid #15181b;border-radius:10px;transform-origin:50% 0;
transform:rotateX(64deg);transition:transform .45s ease;box-shadow:0 10px 18px #000a}
.visor::before,.visor::after{content:"";position:absolute;top:9px;width:52px;height:30px;
border-radius:8px;background:radial-gradient(circle at 38% 34%,#cfe4e2,#7fa8a4 55%,#4c6f6c);
border:2px solid #15181b}
.visor::before{left:12px}.visor::after{right:12px}
.lupa-cabeca.baixada .visor{transform:rotateX(6deg)}
.lupa-cabeca figcaption{position:absolute;bottom:-4px;left:0;right:0;text-align:center;
font-size:12px;color:#d8c49a;font-style:italic}
.tampo{display:grid;grid-template-columns:168px 1fr 252px;gap:16px;margin-top:14px}
@media(max-width:860px){.tampo{grid-template-columns:1fr}}
/* maçarico */
.posto{background:#00000030;border:2px inset #00000055;border-radius:10px;padding:12px;text-align:center}
.posto h2{margin:0 0 8px;font-size:14px;letter-spacing:2px;color:#d8c49a;text-transform:uppercase}
.macarico{position:relative;height:210px}
.tanque{position:absolute;left:38px;bottom:8px;width:64px;height:118px;border-radius:16px 16px 10px 10px;
background:linear-gradient(90deg,#7a2d20,#a8402c 45%,#6e271b);border:2px solid #38150e}
.tanque::after{content:"GÁS";position:absolute;top:44px;left:0;right:0;color:#f2d8b8;
font-size:12px;letter-spacing:3px}
.valvula{position:absolute;left:58px;bottom:126px;width:24px;height:16px;background:#c9973f;
border:2px solid #5d4410;border-radius:3px}
.mangueira{position:absolute;left:76px;bottom:118px;width:66px;height:70px;
border:6px solid #222;border-left:none;border-bottom:none;border-radius:0 46px 0 0}
.bico{position:absolute;right:2px;top:26px;width:58px;height:13px;background:linear-gradient(180deg,#b9bec6,#6f757e);
border:2px solid #2c2f34;border-radius:6px 2px 2px 6px;transform:rotate(24deg);transform-origin:right center}
.chama{position:absolute;right:52px;top:8px;width:0;height:0;opacity:0;transition:opacity .15s;
border-top:13px solid transparent;border-bottom:13px solid transparent;border-right:64px solid #6fb7e8;
filter:drop-shadow(0 0 12px #6fb7e8)}
.chama::after{content:"";position:absolute;left:26px;top:-7px;
border-top:7px solid transparent;border-bottom:7px solid transparent;border-right:36px solid #eaf6ff}
.macarico.aceso .chama{opacity:1;animation:tremula .12s infinite alternate}
@keyframes tremula{from{transform:scaleX(.94)}to{transform:scaleX(1.06)}}
.brilho-solda{position:absolute;right:118px;top:22px;width:16px;height:16px;border-radius:50%;
background:radial-gradient(circle,#fff3c4,#f0a03c 55%,transparent 72%);opacity:0}
.macarico.aceso .brilho-solda{opacity:1}
/* feltro com pinças */
.feltro{position:relative;background:radial-gradient(ellipse at 50% 42%,#2c4a34,#1e3524 70%,#16281a);
border:3px inset #00000066;border-radius:12px;min-height:330px;overflow:hidden}
.pegata{position:absolute;left:50%;bottom:-26px;transform:translateX(-50%);width:190px;height:64px;
background:#54381e;border:3px solid #241608;border-radius:50% 50% 0 0/100% 100% 0 0;opacity:.9}
.pinca{position:absolute;top:-8px;width:11px;height:150px;z-index:3;
background:linear-gradient(90deg,#8f959e,#d4d8de 45%,#767c85);border:1px solid #2c2f34;
border-radius:3px 3px 8px 8px;transition:transform .3s ease}
.pinca.esq{left:calc(50% - 26px);transform:rotate(9deg);transform-origin:top center}
.pinca.dir{left:calc(50% + 15px);transform:rotate(-9deg);transform-origin:top center}
.feltro.aberta .pinca.esq{transform:rotate(20deg)}
.feltro.aberta .pinca.dir{transform:rotate(-20deg)}
#peca{position:absolute;left:50%;top:54%;transform:translate(-50%,-50%);width:min(330px,86%);
transition:transform .45s ease}
#peca svg{width:100%;height:auto;display:block;border-radius:8px;box-shadow:0 14px 28px #000b}
.feltro.com-lupa #peca{transform:translate(-50%,-50%) scale(1.45)}
.legenda-feltro{position:absolute;left:12px;bottom:10px;font-size:12.5px;color:#b9cdb4;font-style:italic;z-index:2}
/* tribulete + ficha */
.lado{display:flex;flex-direction:column;gap:14px}
.tribulete{position:relative;height:128px;background:#00000030;border:2px inset #00000055;border-radius:10px}
.tribulete .cone{position:absolute;left:34px;bottom:18px;width:34px;height:92px;
background:linear-gradient(90deg,#6f757e,#c9ccd1 45%,#7e838c);clip-path:polygon(38% 0,62% 0,100% 100%,0 100%)}
.tribulete .anelzinho{position:absolute;left:30px;width:42px;height:9px;border:3px solid #d9a441;border-radius:50%}
.tribulete span{position:absolute;right:12px;bottom:10px;font-size:12px;color:#d8c49a;font-style:italic}
.ficha{background:#f3ead2;color:#33240f;border-radius:3px;padding:12px 15px;transform:rotate(.7deg);
box-shadow:0 8px 16px #0009;font-size:13.5px;line-height:1.5;white-space:pre-line;min-height:150px}
.ficha b{letter-spacing:1px}
/* gaveta de controles */
.gaveta{margin-top:16px;background:linear-gradient(180deg,#4a3018,#3a2510);border:3px solid #241608;
border-radius:10px;padding:14px 16px;box-shadow:inset 0 2px 0 #ffffff22}
.gaveta .puxador{width:120px;height:10px;margin:0 auto 12px;border-radius:6px;
background:linear-gradient(180deg,#c9973f,#8a641f);border:1px solid #241608}
.controles{display:flex;gap:14px;flex-wrap:wrap;align-items:end}
.controles label{font-size:12.5px;color:#d8c49a;display:flex;flex-direction:column;gap:4px}
select,input{background:#241608;color:#f2e3c2;border:1px solid #c9973f;border-radius:5px;
padding:7px;font:inherit}
input[type=range]{accent-color:#c9973f}
button{background:linear-gradient(180deg,#e8b34b,#c9973f);color:#38220f;border:2px solid #241608;
border-radius:8px;padding:9px 15px;font:inherit;font-weight:bold;cursor:pointer;box-shadow:0 4px 0 #241608}
button:active{transform:translateY(3px);box-shadow:0 1px 0 #241608}
button.secundario{background:linear-gradient(180deg,#8f959e,#6f757e);color:#14181c}
.rodape{margin-top:13px;color:#d8c49a;font-size:13px;font-style:italic}
</style></head><body>
<div class="bancada">
 <div class="topo">
  <div class="placa"><h1>Bancada de Ourives · ARA 857</h1>
  <span>Joalheria Design — peças sob medida · 127.0.0.1:8570</span></div>
  <figure class="lupa-cabeca" id="lupa">
    <div class="arco"></div><div class="visor"></div>
    <figcaption>lupa de cabeça — baixe para inspecionar</figcaption>
  </figure>
 </div>
 <div class="tampo">
  <div class="posto">
    <h2>Maçarico</h2>
    <div class="macarico" id="macarico">
      <div class="tanque"></div><div class="valvula"></div><div class="mangueira"></div>
      <div class="bico"></div><div class="chama"></div><div class="brilho-solda"></div>
    </div>
    <button id="soldar">ACENDER E SOLDAR</button>
    <p style="font-size:12px;color:#d8c49a" id="nota-solda">chama azul, ponto de solda no feltro</p>
  </div>
  <div class="feltro" id="feltro">
    <div class="pinca esq"></div><div class="pinca dir"></div>
    <div id="peca">desenhando a peça…</div>
    <div class="pegata"></div>
    <div class="legenda-feltro">pinças segurando a peça sobre o feltro verde</div>
  </div>
  <div class="lado">
    <div class="tribulete">
      <div class="cone"></div>
      <div class="anelzinho" style="bottom:34px"></div>
      <div class="anelzinho" style="bottom:58px;border-color:#c9ccd1"></div>
      <span>tribulete de medir aro</span>
    </div>
    <div class="ficha" id="ficha">ficha de bancada…</div>
  </div>
 </div>
 <div class="gaveta"><div class="puxador"></div>
  <div class="controles">
   <label>peça <select id="tipo"><option value="anel">anel</option><option value="colar">colar</option></select></label>
   <label>metal <select id="metal">
     <option value="ouro18k">ouro 18k</option><option value="ouro14k">ouro 14k</option>
     <option value="ouro_rosa18k">ouro rosé 18k</option><option value="prata925">prata 925</option>
     <option value="platina950">platina 950</option><option value="paladio">paládio</option></select></label>
   <label>pedra <select id="pedra">
     <option value="safira">safira</option><option value="diamante">diamante</option>
     <option value="rubi">rubi</option><option value="esmeralda">esmeralda</option>
     <option value="ametista">ametista</option><option value="topazio">topázio</option>
     <option value="perola">pérola</option></select></label>
   <label>corte <select id="corte">
     <option value="oval">oval</option><option value="redondo">redondo</option>
     <option value="quadrado">quadrado</option><option value="gota">gota</option>
     <option value="retangular">retangular</option><option value="cabochão">cabochão</option></select></label>
   <label>aro <span id="aro-v">18</span><input id="aro" type="range" min="10" max="30" step="1" value="18"></label>
   <label>corrente cm <span id="comp-v">45</span><input id="comprimento" type="range" min="35" max="65" step="1" value="45"></label>
   <label>largura mm <span id="larg-v">4.0</span><input id="largura" type="range" min="2" max="8" step="0.5" value="4"></label>
   <label>espessura/fio mm <span id="esp-v">1.6</span><input id="espessura" type="range" min="0.8" max="3" step="0.2" value="1.6"></label>
   <label>pedra mm <span id="pedra-v">7</span><input id="pedra_mm" type="range" min="3" max="12" step="0.5" value="7"></label>
   <button id="projetar">PROJETAR NA BANCADA</button>
   <button id="baixar-lupa" class="secundario">BAIXAR A LUPA</button>
   <button id="abrir-pinca" class="secundario">ABRIR AS PINÇAS</button>
  </div>
 </div>
 <div class="rodape">estimativa de bancada por volume × densidade — confira peso e medida na peça real antes de precificar. CLI: <code>ara857 projetar exemplo/peca.json --svg peca.svg</code></div>
</div>
<script>
const $=id=>document.getElementById(id);
let ficha=null;
function mostrar(f){ ficha=f;
  $("peca").innerHTML=f.svg;
  const cab=f.tipo==="anel"
    ? `ANEL aro ${f.aro} · Ø interno ${f.diametro_interno_mm.toFixed(1)} mm`
    : `COLAR ${f.comprimento_cm} cm · ${f.elos} elos · queda ~${f.altura_total_mm.toFixed(0)} mm`;
  $("ficha").innerHTML="<b>FICHA DE BANCADA</b>\n"+cab+
    `\n${f.metal_nome} · ${f.pedra_nome} ${f.corte_nome} ${f.pedra_comprimento_mm.toFixed(1)}×${f.pedra_mm.toFixed(1)} mm`+
    `\nmetal ${f.massa_metal_g.toFixed(2)} g (separar ${f.material_a_separar_g.toFixed(2)} g)`+
    `\npedra ${f.massa_pedra_g.toFixed(2)} g · ${f.quilates.toFixed(2)} ct`+
    `\ntotal ~${f.massa_total_g.toFixed(2)} g · cortar ${f.chapa_ou_fio_mm.toFixed(0)} mm`+
    `\n1. ${f.passos[0]}\n2. ${f.passos[1]}`;
}
async function projetar(){
  const corpo={tipo:$("tipo").value,metal:$("metal").value,pedra:$("pedra").value,
    corte:$("corte").value,aro:+$("aro").value,comprimento_cm:+$("comprimento").value,
    largura_mm:+$("largura").value,espessura_mm:+$("espessura").value,pedra_mm:+$("pedra_mm").value};
  const r=await fetch("/api/projetar",{method:"POST",headers:{"Content-Type":"application/json"},
    body:JSON.stringify(corpo)});
  const f=await r.json();
  if(f.erro){ $("ficha").textContent="na bancada não deu: "+f.erro; return; }
  mostrar(f);
}
for(const [id,rotulo] of [["aro","aro-v"],["comprimento","comp-v"],["largura","larg-v"],
    ["espessura","esp-v"],["pedra_mm","pedra-v"]]){
  $(id).addEventListener("input",()=>{ $(rotulo).textContent=$(id).value; projetar(); });
}
for(const id of ["tipo","metal","pedra","corte"]) $(id).addEventListener("change",projetar);
$("projetar").onclick=projetar;
$("baixar-lupa").onclick=()=>{
  const baixada=$("lupa").classList.toggle("baixada");
  $("feltro").classList.toggle("com-lupa",baixada);
  $("baixar-lupa").textContent=baixada?"LEVANTAR A LUPA":"BAIXAR A LUPA";
};
$("abrir-pinca").onclick=()=>{
  const aberta=$("feltro").classList.toggle("aberta");
  $("abrir-pinca").textContent=aberta?"FECHAR AS PINÇAS":"ABRIR AS PINÇAS";
};
$("soldar").onclick=()=>{
  $("macarico").classList.add("aceso");
  $("nota-solda").textContent=ficha
    ? "soldando "+ficha.metal_nome.toLowerCase()+" — chama no ponto, sem tocar a pedra"
    : "soldando…";
  setTimeout(()=>{ $("macarico").classList.remove("aceso");
    $("nota-solda").textContent="ponto fechado; deixe esfriar no feltro"; },1900);
};
(async()=>{ mostrar(await (await fetch("/api/demo")).json()); })();
</script></body></html>
"##;

/// Roteador puro (testável sem socket): (status, tipo, corpo).
pub fn tratar(metodo: &str, caminho: &str, corpo: &str) -> (u16, &'static str, String) {
    match (metodo, caminho) {
        ("GET", "/") => (200, "text/html; charset=utf-8", PAGINA.to_string()),
        ("GET", "/api/health") => (
            200,
            "application/json; charset=utf-8",
            "{\"ok\":true,\"agente\":\"ara857\",\"porta\":8570}".into(),
        ),
        ("GET", "/api/demo") => (
            200,
            "application/json; charset=utf-8",
            nucleo::ficha_json(&nucleo::demo()),
        ),
        ("POST", "/api/projetar") => {
            let pedido = nucleo::pedido_de_json(corpo);
            match nucleo::projetar(&pedido) {
                Ok(f) => (200, "application/json; charset=utf-8", nucleo::ficha_json(&f)),
                Err(e) => (400, "application/json; charset=utf-8",
                           format!("{{\"erro\":\"{}\"}}", e.replace('"', "'"))),
            }
        }
        _ => (404, "application/json; charset=utf-8",
              "{\"erro\":\"rota não encontrada\"}".into()),
    }
}

pub fn servir(porta: u16) -> std::io::Result<()> {
    let ouvinte = TcpListener::bind(("127.0.0.1", porta))?;
    println!("ARA 857 Joalheria Design em http://127.0.0.1:{porta} (Ctrl+C para parar)");
    for fluxo in ouvinte.incoming() {
        let mut fluxo = match fluxo {
            Ok(f) => f,
            Err(_) => continue,
        };
        std::thread::spawn(move || {
            let mut buf = [0u8; 16384];
            let lidos = fluxo.read(&mut buf).unwrap_or(0);
            let pedido = String::from_utf8_lossy(&buf[..lidos]).to_string();
            let mut linhas = pedido.lines();
            let primeira = linhas.next().unwrap_or("");
            let mut partes = primeira.split_whitespace();
            let metodo = partes.next().unwrap_or("GET");
            let caminho = partes.next().unwrap_or("/").split('?').next().unwrap_or("/");
            let corpo = pedido.split("\r\n\r\n").nth(1).unwrap_or("");
            let (status, tipo, resposta) = tratar(metodo, caminho, corpo);
            let cabecalho = format!(
                "HTTP/1.1 {status} OK\r\nContent-Type: {tipo}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                resposta.len());
            let _ = fluxo.write_all(cabecalho.as_bytes());
            let _ = fluxo.write_all(resposta.as_bytes());
        });
    }
    Ok(())
}
