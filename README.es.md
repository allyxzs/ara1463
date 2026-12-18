<p align="center"><img src="assets/demo.gif" alt="Demo de ARA 1463" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="Logo de ARA 1463" width="120"></p>

# ARA 1463 — Laboratorio de GPS y Navegación

**¿Dónde concuerdan los círculos? Laboratorio 2D de trilateración por satélite que resuelve posición del receptor + sesgo de reloj por mínimos cuadrados — solo en tu máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1463/actions/workflows/ci.yml/badge.svg)

## Qué hace

ARA 1463 es un laboratorio de trilateración por satélite. Cada satélite en (x, y) informa una pseudodistancia — distancia verdadera más el sesgo del reloj del receptor, en metros. Los mínimos cuadrados de Gauss-Newton resuelven la posición del receptor (x, y) y el sesgo de reloj juntos, y reportan residuos por satélite, RMS de residuos y GDOP aproximado, `sqrt(traza((HᵀH)⁻¹))`, para ver cómo la geometría satelital amplifica el ruido.

- Héroe de círculos de trilateración: un círculo por satélite (radio = pseudodistancia − sesgo resuelto) intersectándose en el receptor
- Controles de pseudodistancia que añaden ruido y recalculan la posición en vivo mediante la API local
- Validación de entrada: mínimo de 3 satélites, pseudodistancias finitas y no negativas, geometría duplicada y (casi) colineal/degenerada detectada
- Interfaz trilingüe EN (predeterminado) / PT / ES con preferencia guardada
- CLI + API JSON local, demo determinista sin conexión, gráfico SVG generado por el propio código

## Interfaz

![ARA 1463](assets/print.png)

## Gráfico generado por el propio código

![gráfico](assets/grafico.svg)

## Cómo ejecutar

Sin dependencias externas. Solo biblioteca estándar. (Rust, sin crates externos)

```bash
./bin/ara1463 demo
./bin/ara1463 demo --lang pt        # también: --lang es
./bin/ara1463 solve exemplo/satelites.json
./bin/ara1463 grafico assets/grafico.svg
./bin/ara1463 serve   # http://127.0.0.1:14630
make check
```

## Demo determinista

```text
ARA 1463 — GPS and Navigation Lab (demo, 2026-12-18)
receiver x=120.50 m  y=79.88 m  clock bias=15.10 m  RMS=0.722 m  GDOP=1.02  (6 iterations)
- satellite SV-01  pseudorange   580.42 m  residual +0.194 m
- satellite SV-02  pseudorange   479.95 m  residual -0.959 m
- satellite SV-03  pseudorange   518.79 m  residual +0.817 m
- satellite SV-04  pseudorange   606.73 m  residual -0.726 m
- satellite SV-05  pseudorange   549.67 m  residual +0.674 m
```

## Ejemplo de entrada

Mira [`exemplo/satelites.json`](exemplo/satelites.json) — datos ficticios y fijos (fecha de referencia 2026-12-18), totalmente sin conexión. Cada satélite es `{"name":"SV-01","x":-400,"y":300,"pseudorange":580.424}` (metros).

## API local

| Método | Ruta | Descripción |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1463","porta":14630}` |
| GET | `/api/demo` | solución determinista de la demo |
| POST | `/api/solve` | resuelve `{"satellites":[{"name","x","y","pseudorange"}, ...]}` (mín. 3) |

El JSON de la solución trae `x`, `y`, `clock_bias`, `rms`, `gdop`, `iterations` y, por satélite, `corrected_range` + `residual`.

## Pruebas

```bash
make test
make check   # pruebas + diff byte a byte del gráfico + demo + ejemplo
```

8 pruebas de integración: recuperación exacta de un receptor conocido, solución de la demo, mínimo de 3 satélites, validación/geometría degenerada, lectura del ejemplo + JSON, gráfico determinista, página trilingüe (claves i18n equivalentes) y READMEs trilingües.

## Privacidad

Funciona solo en `127.0.0.1:14630`, sin conexión, sin telemetría, sin CDN y sin nube. Tus datos nunca salen de tu máquina. La interfaz es trilingüe (EN predeterminado, PT, ES) con la preferencia guardada en `localStorage`.

## Límites honestos

Este es un modelo 2D educativo simplificado, con satélites inventados en un plano. **No** es un receptor GNSS real, no usa señales, efemérides, atmósfera ni correcciones de relatividad reales, y **no** debe usarse para navegar.

## Licencia

MIT © 2026 allyxzs. Mira [LICENSE](LICENSE).
