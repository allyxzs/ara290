# ARA 290 · Privacidade em Comunidades

![Demonstração do ARA 290](assets/demo.gif)

<p align="center"><img src="assets/logo.svg" width="120" alt="Logo do ARA 290: matriz de células ciano, âmbar e vermelha"></p>

> **Consentimento e limites do compartilhamento** — o que compartilhar,
> com quem, para quê e até quando.

O ARA 290 monta a **matriz de consentimento** de uma comunidade: cada
dado compartilhado × quem pode vê-lo (ninguém, família, amigos,
comunidade, público), com risco calculado por sensibilidade × alcance
e penalidades para consentimento vencido e finalidade ausente. Tudo
**100% local e privado** — nenhum dado real é consultado ou enviado.

## O que ele faz

- **Matriz dado × público** — visualização direta de quem vê o quê,
  com células acesas em ciano (ok), âmbar (risco) e vermelho
  (bloqueado).
- **Risco por item** — peso da sensibilidade (baixa 1, média 2, alta 4,
  crítica 8) × alcance do público mais amplo, +8 se o consentimento
  venceu e o dado continua compartilhado, +4 sem finalidade declarada.
- **Bloqueio sem negociação** — dado alto/crítico visível ao público é
  classificado **bloqueado** e derruba a proteção.
- **Proteção 0–100** e nível geral (*Bem protegido* até *Requer ação
  imediata*), com recomendações nomeadas por dado.
- **Segredos mascarados** — `token=…`, `senha: …` e sequências longas
  no campo `valor` viram `••••` em qualquer saída.

> **Ressalva honesta:** isto é uma ferramenta de organização e revisão,
> não aconselhamento jurídico nem garantia de conformidade com a LGPD
> ou qualquer lei. Consentimento de verdade envolve contexto, idade,
> finalidade e revogação fácil — a matriz ajuda a enxergar, quem decide
> é a comunidade e as pessoas donas dos dados.

## Demonstração

Comunidade fictícia, offline e determinística (`./bin/ara290 demo`):

```text
ARA 290 · Privacidade em Comunidades — Clube de Leitura Girassol (fictício)
Proteção: 51/100 · Requer ação imediata · 9 item(ns), 1 bloqueado(s)
Matriz de consentimento (dado → quem vê · risco):
  - apelido no clube [baixa] → comunidade, público · risco 4 · ok
  - foto de perfil [média] → comunidade · risco 6 · ok
  - e-mail [média] → amigos · risco 4 · ok
  - telefone [alta] → família · risco 4 · ok
  - endereço de casa [alta] → comunidade, público · risco 20 · bloqueado
      ⚠ sem finalidade declarada para o compartilhamento
      ⚠ dado sensível visível para o público
  - localização em tempo real [crítica] → comunidade · risco 32 · alto
      ⚠ consentimento vencido há 12 dia(s) e o dado continua compartilhado
      ⚠ dado crítico além do círculo próximo
  - lista de leitura [baixa] → público · risco 4 · ok
  - chave da sala de leitura [crítica] → amigos · risco 16 · alto
      ⚠ havia um segredo no valor e ele foi mascarado
  - documento de identidade [crítica] → ninguém · risco 0 · ok
```

![Print da matriz preto ciano](assets/print.png)

![Gráfico de risco por dado gerado pelo próprio código](assets/grafico.svg)

## Como rodar

Rust estável, zero crates externas.

```sh
./bin/ara290 demo                                      # demonstração offline
./bin/ara290 avaliar exemplo/compartilhamentos.json    # matriz do arquivo
./bin/ara290 grafico assets/grafico.svg                # SVG determinístico
./bin/ara290 serve                                     # UI em http://127.0.0.1:2900/
./bin/ara290 --version
```

A entrada é um JSON com `comunidade` e `itens` (`dado`,
`sensibilidade`, `publicos`, `finalidade`, `consentimentoDias` —
dias restantes, negativo = vencido — e `valor` opcional) — veja
[`exemplo/compartilhamentos.json`](exemplo/compartilhamentos.json).

## API local

Servidor só em `127.0.0.1:2900`, sem rede externa:

| Rota | Descrição |
| --- | --- |
| `GET /` | matriz de consentimento preto ciano |
| `GET /api/health` | `{"ok":true,"agente":"ara290","porta":2900,…}` |
| `GET /api/demo` | resultado da demonstração em JSON |
| `POST /api/avaliar` | corpo = JSON da comunidade → resultado |

## Testes

```sh
make test    # cargo test
make check   # testes + gráfico byte a byte + demo + exemplo
```

Cobrem o parser JSON, bloqueio de dado sensível no público,
penalidades de consentimento/finalidade, mascaramento, validação,
determinismo da demo/gráfico, página e servidor (health, demo, POST,
404).

## Privacidade

Nada sai da sua máquina: sem CDN, sem telemetria, sem chamadas
externas. A matriz que você colar é analisada em memória e segredos
nela são mascarados antes de qualquer exibição.

## Licença

MIT — Copyright (c) 2026 allyxzs. Veja [`LICENSE`](LICENSE).
