<p align="center"><img src="assets/demo.gif" alt="ARA 1083 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1083 logo" width="120"></p>

# ARA 1083 — Guardião de Prédios

**Risco de incêndio, elétrico, estrutural e hidráulico por prédio — com ações de prevenção, só na sua máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1083/actions/workflows/ci.yml/badge.svg)

## O que faz

O ARA 1083 protege prédios por prevenção: a partir de notas de inspeção (0–10) por sistema, calcula um risco geral ponderado amplificado por altura e ocupação, ordena os prédios, aponta o sistema dominante e lista ações concretas de prevenção (testar alarmes, termografia, laudo estrutural, localizar vazamentos…).

- Matriz de risco como herói: uma linha por prédio, células coloridas por sistema, clique para ações
- Modelo ponderado com fator de exposição para prédios mais altos e ocupados
- Interface trilíngue EN (padrão) / PT / ES com preferência salva
- CLI + API JSON local, demo determinística offline, gráfico SVG do próprio código

## Interface

![ARA 1083](assets/print.png)

## Gráfico gerado pelo próprio código

![chart](assets/grafico.svg)

## Como rodar

Sem dependências externas. Só biblioteca padrão. (Rust, sem crates externas)

```bash
./bin/ara1083 demo
./bin/ara1083 assess exemplo/predios.json
./bin/ara1083 grafico assets/grafico.svg
./bin/ara1083 serve   # http://127.0.0.1:10830
make check
```

## Demo determinística

```text
ARA 1083 — Building Guardian (demo, 2026-12-17)
- Torre Aurora   overall  6.82 high     fire 8.2 electrical 6.4 structural 4.1 hydraulic 5.7 -> test_alarms, clear_exits, service_extinguishers, thermography, replace_breakers, label_panels, monitor_cracks, find_leaks, service_pumps, test_valves
- Ed. Ipê        overall  5.50 moderate fire 5.9 electrical 7.1 structural 3.2 hydraulic 4.4 -> test_alarms, clear_exits, service_extinguishers, thermography, replace_breakers, label_panels, test_valves
- Cond. Lago     overall  4.96 moderate fire 3.8 electrical 3.1 structural 6.8 hydraulic 6.1 -> test_alarms, structural_survey, monitor_cracks, restrict_loads, find_leaks, service_pumps, test_valves
- Casa Verde     overall  2.33 low      fire 2.2 electrical 2.6 structural 1.8 hydraulic 2.9 -> keep_routine
4 buildings · mean overall 4.90 · 1 high/critical · worst Torre Aurora
```

## Exemplo de entrada

Veja [`exemplo/`](exemplo/) — dados fictícios e fixos (data de referência 2026-12-17), totalmente offline.

## API local

| Método | Rota | Descrição |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1083","porta":10830}` |
| GET | `/api/demo` | deterministic demo summary |
| POST | `/api/assess` | `{"buildings":[...]}` |

## Testes

```bash
make test
make check   # tests + chart byte-for-byte diff + demo + example
```

## Privacidade

Roda só em `127.0.0.1`, offline, sem telemetria, sem CDN e sem nuvem. Seus dados nunca saem da sua máquina. A interface é trilíngue (EN padrão, PT, ES) com a preferência salva em `localStorage`.

## Limites honestos

Organizador local de prevenção a partir de notas que você fornece. **Não** substitui vistoria do Corpo de Bombeiros, engenheiros habilitados nem normas oficiais. Em emergência, ligue para os serviços de emergência.

## Licença

MIT © 2026 allyxzs. Veja [LICENSE](LICENSE).
