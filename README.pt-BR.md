<p align="center"><img src="assets/demo.gif" alt="ARA 1299 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1299 logo" width="120"></p>

# ARA 1299 — Central Suprema Trabalho

**O catálogo arco-íris da família ARA 12xx — 100 agentes de trabalho, negócios & produção, buscáveis por tema.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1299/actions/workflows/ci.yml/badge.svg)

## O que faz

O ARA 1299 é o catálogo e hub da família ARA 12xx (trabalho, negócios & produção). Ele embute nomes e descrições exatos de ara1200–ara1299, conta agentes por tema e permite buscar/filtrar por tema, nome, descrição ou número — sem diferenciar acentos — com link para cada repositório no GitHub (só links; o servidor não faz chamadas de rede).

- Catálogo arco-íris neon com pílulas de tema e contagem por tema
- Busca por termo, tema ou número (tente `estoque`, `reunioes`, `1277`)
- Interface trilíngue EN (padrão) / PT / ES com preferência salva
- CLI + API JSON local, demo determinística offline, grafico.svg gerado pelo próprio código

## Interface

![ARA 1299](assets/print.png)

## Gráfico gerado pelo próprio código

![chart](assets/grafico.svg)

## Rodar localmente

Sem dependências externas. Só biblioteca padrão. (Rust, sem crates externas)

```bash
./bin/ara1299 demo
./bin/ara1299 catalog estoque
./bin/ara1299 search exemplo/busca.json
./bin/ara1299 grafico assets/grafico.svg
./bin/ara1299 serve   # http://127.0.0.1:12990
make check
```

## Demo determinística (trecho)

```text
ARA 1299 — Supreme Work Hub (demo, 2026-12-17)
- ara1200 Gestor de Vendas                       [Vendas] https://github.com/allyxzs/ara1200
- ara1201 Consultor de Vendas                    [Vendas] https://github.com/allyxzs/ara1201
- ara1202 Painel de Vendas                       [Vendas] https://github.com/allyxzs/ara1202
…
- ara1298 Assistente de Pequenas Lojas           [Pequenas Lojas] https://github.com/allyxzs/ara1298
- ara1299 Central Suprema Trabalho               [Central / Hub] https://github.com/allyxzs/ara1299
100 agents · 21 themes · showing 100 (query "", theme "")
  Vendas 5 · Estoque 5 · Logística 5 · … · Pequenas Lojas 4 · Central / Hub 1
```

## Exemplo de entrada

Veja [`exemplo/busca.json`](exemplo/busca.json) — busca fixa por `estoque`, totalmente offline. Os dados do catálogo estão embutidos em `src/catalogo.rs`.

## API local

| Método | Rota | Descrição |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1299","porta":12990}` |
| GET | `/api/demo` | catálogo completo + contagem por tema |
| GET | `/api/catalog?q=&theme=` | buscar/filtrar por termo e tema |
| POST | `/api/search` | buscar `{"query":"estoque","theme":""}` |

## Testes

```bash
make test
make check   # testes + diff do gráfico byte a byte + demo + exemplo
```

## Privacidade

Roda só em `127.0.0.1:12990`, offline, sem telemetria, sem CDN e sem nuvem. Os únicos links de saída são os dos repositórios no GitHub que você clicar. A interface é trilíngue (EN padrão, PT, ES) com a preferência salva em `localStorage`.

## Limites honestos

Este hub é um retrato embutido e offline do catálogo ara1200–ara1299. Ele não confere se um repositório está online, renomeado ou atualizado, e nomes/descrições aparecem exatamente como definidos para a família, em português.

## Licença

MIT © 2026 allyxzs. See [LICENSE](LICENSE).
