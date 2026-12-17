<p align="center"><img src="assets/logo.svg" width="110" alt="ARA 1011 logo"></p>

# ARA 1011 — Guía de Océanos

[English](README.md) · [Português](README.pt-BR.md) · [**Español**](README.es.md)

![demo](assets/demo.gif)

> El mismo mar, cuatro decisiones: pesca, buceo, conservación o navegación costera — ve, precaución o no vayas, con motivos.

ARA 1011 es un sendero de decisión para días prácticos en el mar. Elige una actividad, ajusta las condiciones — viento, olas, corriente, visibilidad, temperatura del agua y tu experiencia — y recibe un índice de idoneidad, un veredicto claro (VE / PRECAUCIÓN / NO VAYAS), los motivos nombrados y una lista de verificación por actividad. Cada actividad tiene sus tolerancias: el mar que sirve para navegar puede ser un no-vayas para bucear. Totalmente local, sin cuentas ni rastreo.

## Qué hace

- **Sendero de decisión** — cuatro nodos de actividad, cada uno puntuado en vivo para el mismo mar.
- **Motivos nombrados** — cada punto perdido dice por qué (viento fuerte, olas altas, agua fría…).
- **Listas por actividad** — plan de buceo y revisión en pareja, licencias y tamaños mínimos, permisos, cartas y reserva de combustible.
- **Interfaz trilingüe** — inglés (predeterminado), portugués y español, preferencia guardada en tu navegador.
- **API local + CLI** — `POST /api/guide` o archivo JSON de condiciones.

## Demostración

```console
$ ./bin/ara1011 demo
ARA 1011 — Ocean Guide · demo (fictional conditions, 2026-12-17)
diving: wind 20 km/h · waves 1.0 m · current 0.6 kn · visibility 8.0 km · water 24 °C · experience 3 yr
score 84.0 · verdict: GO
  - Fresh wind — near the limit
  - Moderate waves — near the limit
checklist:
  [ ] Check the official marine forecast and warnings
  ...
```

<p align="center"><img src="assets/print.png" width="820" alt="Guía de Océanos screenshot"></p>

<p align="center"><img src="assets/grafico.svg" width="720" alt="El mismo mar de la demo puntuado para las cuatro actividades, generado por el propio código"></p>

## Cómo ejecutarlo

```console
./bin/ara1011 demo                        # condiciones ficticias de la demo
./bin/ara1011 guide exemplo/condicoes.json  # tus condiciones (JSON)
./bin/ara1011 grafico assets/grafico.svg    # regenera el gráfico
./bin/ara1011 serve                       # http://127.0.0.1:10110
make check                                 # pruebas + diff del gráfico
```

Requiere toolchain de Rust (solo biblioteca estándar, cero crates). El servidor escucha solo en `127.0.0.1:10110`.

## API

| Endpoint | Descripción |
|---|---|
| `GET /api/health` | `{"ok":true,"agente":"ara1011","porta":10110}` |
| `GET /api/demo` | Orientación para las condiciones de la demo |
| `POST /api/guide` | `{activity, windKmh, waveM, currentKnots, visibilityKm, waterTempC, experienceYears}` → índice, veredicto, motivos, lista |

## Pruebas

```console
make check
```

Las pruebas de integración en Rust cubren veredictos ve/no-vayas por actividad, mismo-mar-actividades-distintas, gráfico determinista, rutas de la API, claves idénticas en los diccionarios EN/PT/ES y README interenlazados.

## Privacidad

Local y privado: las condiciones nunca salen de tu máquina, sin peticiones externas, CDNs ni telemetría; el servidor solo escucha en `127.0.0.1`.

## Límites honestos

Es una **ayuda de planificación** con fórmulas simples de penalización, **no una autoridad de seguridad**. No sustituye los pronósticos y avisos marinos oficiales, la guardia costera / autoridad marítima, las normas locales (licencias, áreas protegidas, vedas) ni tu criterio. **Ante la duda, no vayas.**

## Licencia

MIT © 2026 allyxzs — úsalo, haz un fork, vuelve a salvo.
