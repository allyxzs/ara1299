<p align="center"><img src="assets/demo.gif" alt="ARA 1299 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1299 logo" width="120"></p>

# ARA 1299 — Central Suprema Trabajo

**El catálogo arcoíris de la familia ARA 12xx — 100 agentes de trabajo, negocios y producción, buscables por tema.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1299/actions/workflows/ci.yml/badge.svg)

## Qué hace

ARA 1299 es el catálogo y centro de la familia ARA 12xx (trabajo, negocios y producción). Integra los nombres y descripciones exactos de ara1200–ara1299, cuenta agentes por tema y permite buscar/filtrar por tema, nombre, descripción o número — sin distinguir acentos — con un enlace a cada repositorio en GitHub (solo enlaces; el servidor no hace llamadas de red).

- Catálogo arcoíris neón con píldoras de tema y conteo por tema
- Búsqueda por término, tema o número (prueba `estoque`, `reunioes`, `1277`)
- Interfaz trilingüe EN (predeterminado) / PT / ES con preferencia guardada
- CLI + API JSON local, demo determinista sin conexión, grafico.svg generado por el propio código

## Interfaz

![ARA 1299](assets/print.png)

## Gráfico generado por el propio código

![chart](assets/grafico.svg)

## Ejecutar localmente

Sin dependencias externas. Solo biblioteca estándar. (Rust, sin crates externos)

```bash
./bin/ara1299 demo
./bin/ara1299 catalog estoque
./bin/ara1299 search exemplo/busca.json
./bin/ara1299 grafico assets/grafico.svg
./bin/ara1299 serve   # http://127.0.0.1:12990
make check
```

## Demo determinista (extracto)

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

## Ejemplo de entrada

Consulta [`exemplo/busca.json`](exemplo/busca.json) — una búsqueda fija de `estoque`, totalmente sin conexión. Los datos del catálogo están integrados en `src/catalogo.rs`.

## API local

| Método | Ruta | Descripción |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1299","porta":12990}` |
| GET | `/api/demo` | catálogo completo + conteo por tema |
| GET | `/api/catalog?q=&theme=` | buscar/filtrar por término y tema |
| POST | `/api/search` | buscar `{"query":"estoque","theme":""}` |

## Pruebas

```bash
make test
make check   # pruebas + diff del gráfico byte a byte + demo + ejemplo
```

## Privacidad

Se ejecuta solo en `127.0.0.1:12990`, sin conexión, sin telemetría, sin CDN y sin nube. Los únicos enlaces salientes son los de los repositorios de GitHub que hagas clic. La interfaz es trilingüe (EN predeterminado, PT, ES) con la preferencia guardada en `localStorage`.

## Límites honestos

Este centro es una instantánea integrada y sin conexión del catálogo ara1200–ara1299. No comprueba si un repositorio está en línea, renombrado o actualizado, y los nombres/descripciones se muestran tal como se definieron para la familia, en portugués.

## Licencia

MIT © 2026 allyxzs. See [LICENSE](LICENSE).
