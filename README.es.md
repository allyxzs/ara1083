<p align="center"><img src="assets/demo.gif" alt="ARA 1083 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1083 logo" width="120"></p>

# ARA 1083 — Guardián de Edificios

**Riesgo de incendio, eléctrico, estructural e hidráulico por edificio — con acciones de prevención, solo en tu máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1083/actions/workflows/ci.yml/badge.svg)

## Qué hace

ARA 1083 protege edificios mediante la prevención: a partir de notas de inspección (0–10) por sistema calcula un riesgo general ponderado amplificado por altura y ocupación, ordena los edificios, señala el sistema dominante y lista acciones concretas de prevención (probar alarmas, termografía, estudio estructural, localizar fugas…).

- Matriz de riesgo como héroe: una fila por edificio, celdas de colores por sistema, clic para acciones
- Modelo ponderado con factor de exposición para edificios más altos y ocupados
- Interfaz trilingüe EN (por defecto) / PT / ES con preferencia guardada
- CLI + API JSON local, demo determinista sin conexión, gráfico SVG del propio código

## Interfaz

![ARA 1083](assets/print.png)

## Gráfico generado por el propio código

![chart](assets/grafico.svg)

## Cómo ejecutarlo

Sin dependencias externas. Solo biblioteca estándar. (Rust, sin crates externas)

```bash
./bin/ara1083 demo
./bin/ara1083 assess exemplo/predios.json
./bin/ara1083 grafico assets/grafico.svg
./bin/ara1083 serve   # http://127.0.0.1:10830
make check
```

## Demo determinista

```text
ARA 1083 — Building Guardian (demo, 2026-12-17)
- Torre Aurora   overall  6.82 high     fire 8.2 electrical 6.4 structural 4.1 hydraulic 5.7 -> test_alarms, clear_exits, service_extinguishers, thermography, replace_breakers, label_panels, monitor_cracks, find_leaks, service_pumps, test_valves
- Ed. Ipê        overall  5.50 moderate fire 5.9 electrical 7.1 structural 3.2 hydraulic 4.4 -> test_alarms, clear_exits, service_extinguishers, thermography, replace_breakers, label_panels, test_valves
- Cond. Lago     overall  4.96 moderate fire 3.8 electrical 3.1 structural 6.8 hydraulic 6.1 -> test_alarms, structural_survey, monitor_cracks, restrict_loads, find_leaks, service_pumps, test_valves
- Casa Verde     overall  2.33 low      fire 2.2 electrical 2.6 structural 1.8 hydraulic 2.9 -> keep_routine
4 buildings · mean overall 4.90 · 1 high/critical · worst Torre Aurora
```

## Ejemplo de entrada

Consulta [`exemplo/`](exemplo/) — datos ficticios y fijos (fecha de referencia 2026-12-17), totalmente sin conexión.

## API local

| Método | Ruta | Descripción |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1083","porta":10830}` |
| GET | `/api/demo` | deterministic demo summary |
| POST | `/api/assess` | `{"buildings":[...]}` |

## Pruebas

```bash
make test
make check   # tests + chart byte-for-byte diff + demo + example
```

## Privacidad

Funciona solo en `127.0.0.1`, sin conexión, sin telemetría, sin CDN y sin nube. Tus datos nunca salen de tu máquina. La interfaz es trilingüe (EN por defecto, PT, ES) con la preferencia guardada en `localStorage`.

## Límites honestos

Organizador local de prevención a partir de notas que aportas. **No** sustituye la inspección de bomberos, ingenieros habilitados ni normas oficiales. En una emergencia, llama a los servicios de emergencia.

## Licencia

MIT © 2026 allyxzs. Consulta [LICENSE](LICENSE).
