#!/usr/bin/env python3
"""Gera assets/print.png e assets/demo.gif (900x520): a bancada de ourives
com os dados reais da demo (lidos de `ara857 demo --json`); no GIF a lupa
de cabeça desce sobre a peça, a chama do maçarico tremula e a safira
brilha conforme a luz passa."""
import json
import math
import os
import subprocess

from PIL import Image, ImageDraw, ImageFont

W, H = 900, 520
FUNDO = (20, 16, 11)
MADEIRA, MADEIRA_ESC = (107, 74, 42), (64, 42, 20)
LATAO, CREME, TINTA = (201, 151, 63), (243, 234, 210), (51, 36, 15)
FELTRO, FELTRO_ESC = (44, 74, 52), (22, 40, 26)
OURO, OURO_ESC = (217, 164, 65), (156, 111, 30)
SAFIRA, SAFIRA_CLARA = (29, 78, 158), (111, 163, 232)
ACO, ACO_ESC = (201, 204, 209), (110, 116, 124)
CHAMA, CHAMA_CLARA = (111, 183, 232), (234, 246, 255)


def fonte(tamanho, negrito=False):
    for caminho in ("/usr/share/fonts/truetype/dejavu/DejaVuSerif-Bold.ttf" if negrito
                    else "/usr/share/fonts/truetype/dejavu/DejaVuSerif.ttf",
                    "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"):
        if os.path.exists(caminho):
            return ImageFont.truetype(caminho, tamanho)
    return ImageFont.load_default()


def cena(d, progresso=0.0):
    im = Image.new("RGB", (W, H), FUNDO)
    dr = ImageDraw.Draw(im)
    # tampo da bancada
    dr.rounded_rectangle([20, 16, W - 20, H - 16], 14, fill=MADEIRA,
                         outline=(36, 22, 8), width=5)
    for i in range(6):  # veios da madeira
        y = 70 + i * 74
        dr.line([30, y, W - 30, y + 6], fill=MADEIRA_ESC, width=2)
    # placa de latão
    dr.rounded_rectangle([44, 36, 540, 96], 6, fill=LATAO, outline=(36, 22, 8), width=2)
    dr.text((64, 48), "Bancada de Ourives · ARA 857", font=fonte(24, True), fill=(44, 28, 7))
    dr.text((64, 78), "Joalheria Design — peças sob medida", font=fonte(14), fill=(44, 28, 7))
    # lupa de cabeça (desce com o progresso)
    descida = int(26 * min(1.0, progresso * 1.6))
    dr.arc([596, 18, 852, 150], 180, 360, fill=(51, 56, 62), width=11)
    vy = 62 + descida
    dr.rounded_rectangle([636, vy, 812, vy + 54], 10, fill=(43, 47, 52),
                         outline=(21, 24, 27), width=3)
    for lx in (652, 736):
        dr.rounded_rectangle([lx, vy + 10, lx + 60, vy + 44], 9,
                             fill=(127, 168, 164), outline=(21, 24, 27), width=2)
        dr.ellipse([lx + 10, vy + 14, lx + 30, vy + 28], fill=(207, 228, 226))
    dr.text((724, vy + 66), "lupa de cabeça", font=fonte(13), fill=CREME, anchor="ma")
    # maçarico à esquerda, chama tremulando
    dr.rounded_rectangle([66, 300, 136, 438], 16, fill=(168, 64, 44),
                         outline=(56, 21, 14), width=3)
    dr.text((101, 356), "GÁS", font=fonte(15, True), fill=(242, 216, 184), anchor="mm")
    dr.rectangle([88, 282, 114, 302], fill=LATAO, outline=(93, 68, 16), width=2)
    dr.arc([96, 196, 196, 300], 270, 90, fill=(34, 34, 34), width=8)
    dr.line([176, 214, 226, 238], fill=ACO_ESC, width=13)
    dr.line([176, 214, 226, 238], fill=ACO, width=7)
    tremor = 10 * math.sin(progresso * math.pi * 10)
    ponta = 226 + 74 + tremor
    dr.polygon([(226, 226), (226, 250), (ponta, 238)], fill=CHAMA)
    dr.polygon([(240, 232), (240, 244), (ponta - 26, 238)], fill=CHAMA_CLARA)
    dr.ellipse([ponta + 2, 228, ponta + 22, 248], fill=(240, 160, 60))
    dr.text((101, 456), "maçarico", font=fonte(13), fill=CREME, anchor="ma")
    # feltro verde com pinças e o anel da demo
    dr.rounded_rectangle([300, 140, 640, 446], 12, fill=FELTRO, outline=FELTRO_ESC, width=4)
    dr.ellipse([330, 168, 610, 420], fill=(36, 62, 44))
    cx, cy, r = 470, 316, 86
    dr.line([cx - 52, 128, cx - 14, cy - r - 40], fill=ACO, width=12)
    dr.line([cx + 52, 128, cx + 14, cy - r - 40], fill=ACO_ESC, width=12)
    dr.ellipse([cx - r, cy - r, cx + r, cy + r], outline=OURO, width=21)
    dr.ellipse([cx - r, cy - r, cx + r, cy + r], outline=OURO_ESC, width=3)
    dr.arc([cx - r + 8, cy - r + 8, cx + r - 8, cy + r - 8], 120, 215,
           fill=(255, 255, 255), width=5)
    # safira oval facetada; o brilho anda com o progresso
    sy = cy - r - 26
    dr.ellipse([cx - 30, sy - 42, cx + 30, sy + 42], fill=SAFIRA,
               outline=SAFIRA_CLARA, width=3)
    dr.ellipse([cx - 17, sy - 25, cx + 17, sy + 25], outline=SAFIRA_CLARA, width=2)
    for ang in range(0, 360, 45):
        a = math.radians(ang)
        dr.line([cx + 17 * math.cos(a), sy + 25 * math.sin(a),
                 cx + 30 * math.cos(a), sy + 42 * math.sin(a)],
                fill=SAFIRA_CLARA, width=2)
    bx = cx - 22 + 44 * progresso
    dr.line([bx - 12, sy, bx + 12, sy], fill=(255, 255, 255), width=3)
    dr.line([bx, sy - 12, bx, sy + 12], fill=(255, 255, 255), width=3)
    for gx, gy in ((-30, -34), (30, -34), (-30, 34), (30, 34)):
        dr.ellipse([cx + gx - 6, sy + gy - 6, cx + gx + 6, sy + gy + 6],
                   fill=OURO, outline=OURO_ESC, width=2)
    dr.text((318, 420), "pinças no feltro verde", font=fonte(13),
            fill=(185, 205, 180), anchor="la")
    # tribulete à direita
    dr.polygon([(700, 420), (724, 282), (740, 282), (764, 420)], fill=ACO,
               outline=ACO_ESC)
    dr.ellipse([702, 368, 762, 384], outline=OURO, width=6)
    dr.ellipse([708, 328, 756, 342], outline=ACO, width=5)
    dr.text((732, 428), "tribulete", font=fonte(13), fill=CREME, anchor="ma")
    # ficha de bancada com os números reais
    dr.rounded_rectangle([300, 456, 856, 500], 4, fill=CREME)
    dr.text((578, 470),
            f"anel aro {d['aro']:.0f} · {d['metal_nome']} · {d['pedra_nome']} "
            f"{d['corte_nome'].lower()} {d['pedra_comprimento_mm']:.2f}×{d['pedra_mm']:.1f} mm",
            font=fonte(15, True), fill=TINTA, anchor="mm")
    dr.text((578, 491),
            f"metal {d['massa_metal_g']:.2f} g · pedra {d['quilates']:.2f} ct · "
            f"total ~{d['massa_total_g']:.2f} g · separar {d['material_a_separar_g']:.2f} g",
            font=fonte(14), fill=TINTA, anchor="mm")
    return im


def main():
    raiz = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
    saida = subprocess.run([os.path.join(raiz, "bin", "ara857"), "demo", "--json"],
                           capture_output=True, text=True, check=True).stdout
    d = json.loads(saida)
    assets = os.path.join(raiz, "assets")
    os.makedirs(assets, exist_ok=True)
    cena(d, progresso=0.35).save(os.path.join(assets, "print.png"))
    quadros = [cena(d, progresso=i / 12) for i in range(12)]
    quadros[0].save(os.path.join(assets, "demo.gif"), save_all=True,
                    append_images=quadros[1:], duration=220, loop=0)
    print("assets gerados: print.png, demo.gif")


if __name__ == "__main__":
    main()
