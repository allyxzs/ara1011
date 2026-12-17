<p align="center"><img src="assets/logo.svg" width="110" alt="ARA 1011 logo"></p>

# ARA 1011 — Guia de Oceanos

[English](README.md) · [**Português**](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

> O mesmo mar, quatro decisões: pesca, mergulho, conservação ou navegação costeira — vai, cautela ou não vai, com motivos.

O ARA 1011 é uma trilha de decisão para dias práticos no mar. Escolha a atividade, ajuste as condições — vento, ondas, corrente, visibilidade, temperatura da água e sua experiência — e receba um índice de adequação, um veredito claro (VAI / CAUTELA / NÃO VAI), os motivos nomeados e um checklist da atividade. Cada atividade tem suas tolerâncias: o mar que serve para navegar pode ser não-vai para mergulhar. Totalmente local, sem contas, sem rastreamento.

## O que faz

- **Trilha de decisão** — quatro nós de atividade, cada um pontuado ao vivo para o mesmo mar.
- **Motivos nomeados** — cada ponto perdido diz o porquê (vento forte, ondas altas, água fria…).
- **Checklists por atividade** — plano de mergulho e checagem de dupla, licenças e tamanhos mínimos, autorizações, cartas e reserva de combustível.
- **Interface trilíngue** — inglês (padrão), português e espanhol, preferência salva no navegador.
- **API local + CLI** — `POST /api/guide` ou arquivo JSON de condições.

## Demonstração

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

<p align="center"><img src="assets/print.png" width="820" alt="Guia de Oceanos screenshot"></p>

<p align="center"><img src="assets/grafico.svg" width="720" alt="O mesmo mar da demo pontuado para as quatro atividades, gerado pelo próprio código"></p>

## Como rodar

```console
./bin/ara1011 demo                        # condições fictícias da demo
./bin/ara1011 guide exemplo/condicoes.json  # suas condições (JSON)
./bin/ara1011 grafico assets/grafico.svg    # regenera o gráfico
./bin/ara1011 serve                       # http://127.0.0.1:10110
make check                                 # testes + diff do gráfico
```

Requer toolchain Rust (só biblioteca padrão, zero crates). O servidor escuta só em `127.0.0.1:10110`.

## API

| Endpoint | Descrição |
|---|---|
| `GET /api/health` | `{"ok":true,"agente":"ara1011","porta":10110}` |
| `GET /api/demo` | Orientação para as condições da demo |
| `POST /api/guide` | `{activity, windKmh, waveM, currentKnots, visibilityKm, waterTempC, experienceYears}` → índice, veredito, motivos, checklist |

## Testes

```console
make check
```

Os testes de integração em Rust cobrem vereditos vai/não-vai por atividade, mesmo-mar-atividades-diferentes, gráfico determinístico, rotas da API, chaves idênticas nos dicionários EN/PT/ES e READMEs interligados.

## Privacidade

Local e privado: as condições nunca saem da sua máquina, sem requisições externas, CDNs nem telemetria; o servidor escuta só em `127.0.0.1`.

## Limites honestos

Isto é um **auxílio de planejamento** com fórmulas simples de penalidade, **não uma autoridade de segurança**. Não substitui previsões e avisos marítimos oficiais, a guarda costeira / autoridade marítima, regras locais (licenças, áreas protegidas, defesos) nem o seu julgamento. **Na dúvida, não vá.**

## Licença

MIT © 2026 allyxzs — use, faça fork, volte em segurança.
