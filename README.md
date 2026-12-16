# ARA 857 · Joalheria Design

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="120" alt="logo do ARA 857: pinças segurando um anel de ouro com safira oval, chama do maçarico ao canto">

**Peças sob medida, na sua bancada.** Um agente local em Rust (só biblioteca
padrão, zero crates) que projeta anel e colar paramétricos: você diz o aro
ou o comprimento da corrente, a pedra, o corte e o metal — ele desenha a
peça em SVG, estima a massa do material e entrega a ficha de bancada passo
a passo. Nada sai da sua máquina.

## O que faz

- **Peça paramétrica** — anel (número do aro → Ø interno, largura e
  espessura do aro) ou colar (comprimento da corrente, elos, queda e
  pingente), desenhados em **SVG determinístico** gerado pelo próprio
  código, com a cor do metal e as facetas do corte.
- **Pedra** — diamante, safira, rubi, esmeralda, ametista, topázio e
  pérola; cortes redondo, oval, quadrado, gota, retangular e cabochão.
  Volume por fator de corte, massa e **quilates** estimados, dureza Mohs
  e o cuidado de bancada de cada pedra (a esmeralda não vai ao ultrassom,
  a ametista desbota no calor…).
- **Metal por densidade da liga** — ouro 18k/14k/rosé, prata 925, platina
  950 e paládio. Massa do metal = volume × densidade, **material a
  separar** com 8% de perda de bancada e comprimento de chapa/fio a cortar.
- **Ficha de bancada** — seis passos na ordem da oficina: cortar, recozer
  (temperatura por liga), curvar/soldar, montar a caixa, cravar por último
  e polir, com as medidas da sua peça em cada passo.
- **Bancada de ourives interativa** — tampo de madeira com pegata, **lupa
  de cabeça** que desce e amplia a peça, **maçarico** com chama azul que
  acende para soldar, **pinças** segurando a peça no feltro verde e
  tribulete ao lado. Mexeu num controle, a peça redesenha na hora.

> Estimativa de bancada, não laudo: os volumes são aproximações
> geométricas (aro como toro de perfil abaulado, corrente como fio com
> acréscimo de elos, pedra por fator de corte). Confira peso, medida e
> autenticidade da pedra na peça real antes de precificar ou vender.

## Demo (saída real, determinística)

```console
$ ./bin/ara857 demo
ARA 857 · Joalheria Design — demo determinística (2026-12-16, dados fictícios)
Anel sob medida · Ouro amarelo 18k · Safira azul Oval de 9.5 × 7.0 mm
  aro 18 · Ø interno 17.8 mm · circunferência interna 55.9 mm · aro 4.0 × 1.6 mm
  dimensões finais: 23.4 mm de altura × 21.0 mm de largura
  metal: 421.1 mm³ × 15.45 g/cm³ = 6.51 g (separar 7.03 g com 8% de perda)
  pedra: 96.0 mm³ = 0.38 g = 1.92 ct (Mohs 9.0)
  massa total estimada: 6.89 g · cortar 62.9 mm de chapa
Ficha de bancada:
  1. Cortar chapa de Ouro amarelo 18k com 62.9 mm de comprimento × 4.0 mm de largura × 1.6 mm de espessura (2 mm a mais para a emenda).
  2. Recozar a ~650 °C, curvar no tribulete até o aro 18 (Ø interno 17.8 mm) e fechar a emenda com solda de ouro 18k.
  3. Limar a solda, conferir na aneleira e arredondar as bordas internas (conforto).
  4. Montar a caixa para a Safira azul Oval de 9.5 × 7.0 mm e soldar sobre o aro.
  5. Cravar a pedra por último — cravar depois de todas as soldas (Mohs 9.0).
  6. Polir, lavar no ultrassom (se a pedra permitir) e conferir a medida final.
```

![print da bancada](assets/print.png)

## A mesma peça em cada metal

![gráfico](assets/grafico.svg)

`./bin/ara857 grafico` regenera `assets/grafico.svg` byte a byte: a peça da
demo pesada em prata, paládio, ouros e platina — para escolher a liga antes
de cortar a chapa.

## Como rodar

Requer Rust (cargo) — nenhuma crate externa é baixada.

```bash
make demo        # demo determinística no terminal
make serve       # bancada em http://127.0.0.1:8570
./bin/ara857 projetar exemplo/peca.json --svg peca.svg
./bin/ara857 demo --json
./bin/ara857 --version
```

O pedido é um JSON simples (veja `exemplo/peca.json`, um colar de prata
925 com esmeralda gota):

```json
{
  "tipo": "colar",
  "comprimento_cm": 45,
  "largura_mm": 5.0,
  "espessura_mm": 1.2,
  "metal": "prata925",
  "pedra": "esmeralda",
  "corte": "gota",
  "pedra_mm": 6.0
}
```

Para anel, troque `comprimento_cm` por `aro` (número do aro) e use
`largura_mm`/`espessura_mm` como largura e espessura do aro; no colar,
`espessura_mm` é o diâmetro do fio da corrente.

## API local

Servidor só em `127.0.0.1:8570`, sem rede externa e sem CDN:

| Rota | O que devolve |
|---|---|
| `GET /` | a bancada de ourives (lupa, maçarico, pinças, feltro) |
| `GET /api/health` | `{"ok":true,"agente":"ara857","porta":8570}` |
| `GET /api/demo` | ficha completa da demo em JSON, com o SVG da peça |
| `POST /api/projetar` | pedido JSON → ficha (dimensões, massas, quilates, passos e SVG); 400 com `erro` se algo estiver fora da faixa |

## Testes

```bash
make check   # cargo test + demo + exemplo + gráfico conferido por diff
```

13 testes (3 no núcleo, 10 de integração): aro → diâmetro, massa seguindo
a densidade de cada liga, colar com elos e queda, quilates por corte,
validações de faixa, SVG paramétrico determinístico que muda com a peça,
gráfico determinístico com todos os metais, JSON do exemplo e as rotas do
servidor (health/demo/POST/página).

## Privacidade

Local e privado por desenho: servidor apenas em `127.0.0.1`, sem telemetria,
sem CDN, sem chamadas de rede. Suas medidas, pedras e preços nunca saem da
sua máquina.

## Licença

MIT — Copyright (c) 2026 allyxzs. Veja `LICENSE`.
