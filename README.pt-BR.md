<p align="center"><img src="assets/demo.gif" alt="Demo do ARA 1463" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="Logo do ARA 1463" width="120"></p>

# ARA 1463 — Laboratório de GPS e Navegação

**Onde os círculos concordam? Laboratório 2D de trilateração por satélite que resolve posição do receptor + viés de relógio por mínimos quadrados — só na sua máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1463/actions/workflows/ci.yml/badge.svg)

## O que faz

O ARA 1463 é um laboratório de trilateração por satélite. Cada satélite em (x, y) informa uma pseudodistância — distância verdadeira mais o viés do relógio do receptor, em metros. Mínimos quadrados por Gauss-Newton resolve a posição do receptor (x, y) e o viés de relógio juntos, e reporta resíduos por satélite, RMS dos resíduos e GDOP aproximado, `sqrt(traço((HᵀH)⁻¹))`, para ver como a geometria dos satélites amplifica o ruído.

- Herói de círculos de trilateração: um círculo por satélite (raio = pseudodistância − viés resolvido) se intersectando no receptor
- Controles de pseudodistância que adicionam ruído e recalculam a posição ao vivo pela API local
- Validação de entrada: mínimo de 3 satélites, pseudodistâncias finitas e não negativas, geometria duplicada e (quase) colinear/degenerada detectada
- Interface trilíngue EN (padrão) / PT / ES com preferência salva
- CLI + API JSON local, demo determinística offline, gráfico SVG gerado pelo próprio código

## Interface

![ARA 1463](assets/print.png)

## Gráfico gerado pelo próprio código

![gráfico](assets/grafico.svg)

## Como rodar

Sem dependências externas. Só biblioteca padrão. (Rust, sem crates externas)

```bash
./bin/ara1463 demo
./bin/ara1463 demo --lang pt        # também: --lang es
./bin/ara1463 solve exemplo/satelites.json
./bin/ara1463 grafico assets/grafico.svg
./bin/ara1463 serve   # http://127.0.0.1:14630
make check
```

## Demo determinística

```text
ARA 1463 — GPS and Navigation Lab (demo, 2026-12-18)
receiver x=120.50 m  y=79.88 m  clock bias=15.10 m  RMS=0.722 m  GDOP=1.02  (6 iterations)
- satellite SV-01  pseudorange   580.42 m  residual +0.194 m
- satellite SV-02  pseudorange   479.95 m  residual -0.959 m
- satellite SV-03  pseudorange   518.79 m  residual +0.817 m
- satellite SV-04  pseudorange   606.73 m  residual -0.726 m
- satellite SV-05  pseudorange   549.67 m  residual +0.674 m
```

## Exemplo de entrada

Veja [`exemplo/satelites.json`](exemplo/satelites.json) — dados fictícios e fixos (data de referência 2026-12-18), totalmente offline. Cada satélite é `{"name":"SV-01","x":-400,"y":300,"pseudorange":580.424}` (metros).

## API local

| Método | Rota | Descrição |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1463","porta":14630}` |
| GET | `/api/demo` | solução determinística da demo |
| POST | `/api/solve` | resolve `{"satellites":[{"name","x","y","pseudorange"}, ...]}` (mín. 3) |

O JSON da solução traz `x`, `y`, `clock_bias`, `rms`, `gdop`, `iterations` e, por satélite, `corrected_range` + `residual`.

## Testes

```bash
make test
make check   # testes + diff byte a byte do gráfico + demo + exemplo
```

8 testes de integração: recuperação exata de receptor conhecido, solução da demo, mínimo de 3 satélites, validação/geometria degenerada, leitura do exemplo + JSON, gráfico determinístico, página trilíngue (chaves i18n equivalentes) e READMEs trilíngues.

## Privacidade

Roda só em `127.0.0.1:14630`, offline, sem telemetria, sem CDN e sem nuvem. Seus dados nunca saem da sua máquina. A interface é trilíngue (EN padrão, PT, ES) com a preferência salva em `localStorage`.

## Limites honestos

Este é um modelo 2D educacional simplificado, com satélites inventados num plano. **Não** é um receptor GNSS real, não usa sinais, efemérides, atmosfera nem correções de relatividade reais, e **não** deve ser usado para navegação.

## Licença

MIT © 2026 allyxzs. Veja [LICENSE](LICENSE).
