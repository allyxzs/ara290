#!/usr/bin/env python3
"""Gera print.png e demo.gif (PIL) refletindo a UI preto ciano do
ARA 290: matriz de consentimento dado × público."""
import os

from PIL import Image, ImageDraw, ImageFont

RAIZ = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
FONTE = "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"
FONTE_B = "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf"

BG = (5, 9, 11)
CIANO = (34, 211, 238)
CREME = (230, 251, 255)
MUDO = (127, 168, 179)
CELULA = (10, 21, 24)
AMBAR = (255, 184, 77)
VERMELHO = (255, 93, 93)

PUBLICOS = ["ninguém", "família", "amigos", "comunidade", "público"]
# (dado, sensibilidade, índices de públicos, risco, nível)
ITENS = [
    ("apelido no clube", "baixa", [3, 4], 4, "ok"),
    ("foto de perfil", "média", [3], 6, "ok"),
    ("e-mail", "média", [2], 4, "ok"),
    ("telefone", "alta", [1], 4, "ok"),
    ("endereço de casa", "alta", [3, 4], 20, "bloqueado"),
    ("localização em tempo real", "crítica", [3], 32, "alto"),
    ("lista de leitura", "baixa", [4], 4, "ok"),
    ("chave da sala", "crítica", [2], 16, "alto"),
    ("documento", "crítica", [0], 0, "ok"),
]


def fonte(tamanho, bold=False):
    return ImageFont.truetype(FONTE_B if bold else FONTE, tamanho)


def desenhar(revelados=None, protecao=None):
    if revelados is None:
        revelados = len(ITENS)
    img = Image.new("RGB", (1200, 750), BG)
    d = ImageDraw.Draw(img, "RGBA")
    d.ellipse([760, -320, 1400, 260], fill=(6, 51, 61, 140))
    d.text((48, 36), "ARA 290", font=fonte(38, True), fill=CIANO)
    d.text((252, 36), "· Privacidade em Comunidades", font=fonte(34, True), fill=CREME)
    d.text((48, 86), "Consentimento e limites do compartilhamento — 127.0.0.1:2900",
           font=fonte(20), fill=MUDO)
    d.rounded_rectangle([916, 38, 1152, 90], 26, fill=(255, 255, 255, 14),
                        outline=(34, 211, 238, 110), width=2)
    d.rounded_rectangle([926, 46, 1020, 82], 18, fill=CIANO)
    d.text((946, 53), "Matriz", font=fonte(18, True), fill=(3, 34, 43))
    d.text((1042, 53), "Avaliar", font=fonte(18), fill=CREME)
    # painel da matriz
    d.rounded_rectangle([48, 132, 876, 706], 26, fill=(255, 255, 255, 10),
                        outline=(34, 211, 238, 80), width=2)
    x_dado, largura_dado = 72, 300
    x0, largura_cel = 388, 72
    y = 158
    for j, publico in enumerate(PUBLICOS):
        d.text((x0 + j * (largura_cel + 8) + largura_cel // 2, y), publico,
               font=fonte(14, True), fill=MUDO, anchor="ma")
    d.text((820, y), "risco", font=fonte(14, True), fill=MUDO, anchor="ma")
    y += 34
    for i, (dado, sens, indices, risco, nivel) in enumerate(ITENS):
        ativo = i < revelados
        d.rounded_rectangle([x_dado, y, x_dado + largura_dado, y + 44], 12,
                            fill=(255, 255, 255, 12) if ativo else CELULA)
        if ativo:
            d.text((x_dado + 14, y + 4), dado, font=fonte(16, True), fill=CREME)
            d.text((x_dado + 14, y + 24), sens, font=fonte(13), fill=MUDO)
        for j in range(5):
            cx = x0 + j * (largura_cel + 8)
            if ativo and j in indices:
                if nivel == "bloqueado":
                    cor, fundo = VERMELHO, (255, 93, 93, 90)
                elif nivel == "ok":
                    cor, fundo = CIANO, (34, 211, 238, 60)
                else:
                    cor, fundo = AMBAR, (255, 184, 77, 70)
                d.rounded_rectangle([cx, y, cx + largura_cel, y + 44], 12,
                                    fill=fundo, outline=cor, width=2)
                d.ellipse([cx + 29, y + 15, cx + 43, y + 29], fill=cor)
            else:
                d.rounded_rectangle([cx, y, cx + largura_cel, y + 44], 12,
                                    fill=CELULA)
                d.text((cx + largura_cel // 2, y + 22), "·", font=fonte(20),
                       fill=(51, 84, 92), anchor="mm")
        if ativo:
            cor = {"ok": CIANO, "alto": AMBAR, "bloqueado": VERMELHO}[nivel]
            d.text((820, y + 22), str(risco), font=fonte(20, True), fill=cor,
                   anchor="mm")
        y += 54
    # cartão lateral
    d.rounded_rectangle([896, 132, 1152, 706], 26, fill=(255, 255, 255, 10),
                        outline=(34, 211, 238, 80), width=2)
    valor = 51 if protecao is None else round(protecao)
    d.text((924, 168), str(valor), font=fonte(84, True), fill=CIANO)
    d.text((924, 272), "Requer ação", font=fonte(24, True), fill=CREME)
    d.text((924, 304), "imediata", font=fonte(24, True), fill=CREME)
    d.text((924, 348), "9 dados · 1 bloqueado", font=fonte(17), fill=MUDO)
    linhas = ["Retire 'endereço de", "casa' do público agora.",
              "", "Consentimento vencido", "não é consentimento:", "renove ou revogue."]
    yy = 410
    for linha in linhas:
        if linha:
            d.text((924, yy), "• " + linha if yy in (410, 506) else "  " + linha,
                   font=fonte(16), fill=CREME)
        yy += 32
    return img


def main():
    assets = os.path.join(RAIZ, "assets")
    os.makedirs(assets, exist_ok=True)
    desenhar().save(os.path.join(assets, "print.png"))
    quadros = []
    for i in range(18):
        revelados = min(len(ITENS), 1 + i // 2)
        quadros.append(desenhar(revelados, protecao=100 - 49 * (i + 1) / 18)
                       .resize((800, 500)))
    quadros[0].save(os.path.join(assets, "demo.gif"), save_all=True,
                    append_images=quadros[1:], duration=110, loop=0)
    print("assets gerados: print.png, demo.gif")


if __name__ == "__main__":
    main()
