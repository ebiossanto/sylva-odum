# Repositórios, ferramentas, venues, grupos e coleções de preprints

> Documento da revisão bibliográfica profunda (Sylva P0). **Data da campanha de verificação: 18/10/2026.**
> **Diagnóstico cético** (aplicado a todo o documento): itens marcados ⚠️ NV **não foram
> acessados** nesta campanha (rate limit, bloqueio ou decisão de escopo) — a entrada existe
> como referência de memória e **deve ser verificada antes de citar** em qualquer texto público.
> Itens ✅ repo foram acessados diretamente em 18/10/2026. Itens ✅ CR/✅ OA são APIs, não
> repositórios de dados.

---

## 1. APIs e coleções usadas na campanha

| Recurso | URL | Status | Uso nesta revisão |
|---|---|---|---|
| Crossref API | `api.crossref.org` | ✅ acesso direto em 18/10/2026 | lookup por DOI + buscas bibliográficas; 43 DOIs confirmados |
| OpenAlex API | `api.openalex.org` | ✅ acesso direto em 18/10/2026 | buscas temáticas (incl. tipo `book`); apoio para Holland/Kauffman e verificação do repositório HAL |
| arXiv API | `export.arxiv.org/api` | ✅ acesso direto em 18/10/2026 | 3 preprints (não revisados por pares) |
| Semantic Scholar API | `api.semanticscholar.org` | ⚠️ HTTP 429 (rate limit) | não contribuiu; rever em data posterior |
| Google Books API | `books.google.com` | ⚠️ HTTP 429 (rate limit) | não contribuiu; rever em data posterior |

## 2. Plataformas de simulação (concorrentes/complementares)

| Ferramenta | URL | Status | Relação com Sylva |
|---|---|---|---|
| Mesa (Python) | `github.com/mesa/mesa` | ✅ repo acessado em 18/10/2026; JOSS `10.21105/joss.07668` (✅ CR) | ABM ecológico; **não** tem determinismo por semente + fronteira de invariantes — concorrente de simulação, não de arquitetura |
| NetLogo | `ccl.northwestern.edu/netlogo` | ✅ repo acessado em 18/10/2026 (página oficial; NetLogo Desktop/NetLogo Web/NetTango; conferência NetLogo 2026 ativa) | plataforma ABM clássica; verificar licença de uso em trabalhos derivados antes de citar |
| Repast | `repast.github.io` | ✅ repo acessado em 18/10/2026 | Repast Simphony 2.11.0 (Java, 2024); Repast HPC 2.3.1 (C++, 2021); **Repast for Python 1.3.0 (out. 2026)** — distributed ABM toolkit |
| GAMA Platform | `gama-platform.org` | ✅ repo acessado em 18/10/2026 | plataforma de modelagem baseada em agentes para domínios ecológicos/urbanos; versão 2025-06; licença GFDL |

## 3. Venues e séries (onde publicar / onde buscar)

| Venue | Status | Nota |
|---|---|---|
| MEDES (ACM Int. Conf. on Management of Emergent Digital EcoSystems) | ✅ CR em 18/10/2026 — série confirmada no Crossref (prefixo ACM `10.1145`); MEDES'10 (Briscoe, "Complex adaptive digital EcoSystems", `10.1145/1936254.1936262`); MEDES'11 (Zhang & Jacob, "Places for digital ecosystems", `10.1145/2077489.2077516`) | série natural para "digital ecosystems"; submeter quando houver resultados empíricos |
| FedCSIS | ⚠️ NV (não verificado) | federação de conferências CS; sessões relevantes a computação de sistemas |
| CSMR-WCRE | ✅ CR (via paper DIVERSIFY `10.1109/CSMR-WCRE.2014.6747203`) | manutenção/engenharia reversa; linha INRIA de ecosystems |
| ICARIS (Artificial Immune Systems) | ✅ CR (via `10.1007/978-3-540-30552-1_1` e `_2`) | imunologia computacional; análogos de diversidade/frente de defesa |
| ICE/ITMC | ✅ CR (via `10.1109/ICE/ITMC65658.2025.11106539`) | conferência de computação evolutiva; contexto para H1/H2 |
| SEAA | ✅ CR (via `10.1109/SEAA64295.2024.00022`) | software engineering; contexto para ecossistemas de software |

## 4. Grupos, projetos e coleções

| Item | Status | Nota |
|---|---|---|
| Santa Fe Institute | ✅ repo acessado em 18/10/2026 (`santafe.edu`; seção de publicações e researchers ativa; SFI Press) | casa da linha de CAS (Holland, Kauffman, Langton) |
| HAL / INRIA (`inria.hal.science` / `api.archives-ouvertes.fr`) | ✅ API acessada em 18/10/2026 — pesquisa por "Towards Ecology Inspired Software Engineering" retornou 1 resultado: `hal-00694276v2` (produzido em 2012-05-04). Nota: o portal HAL está protegido por anti-bot (Anubis proof-of-work) para scraping; usar a API JSON (`api.archives-ouvertes.fr/search/`) | repositório aberto da linha Baudry/Monperrus/DIVERSIFY; paper precursor localizado via API |
| DIVERSIFY project (INRIA) | ✅ ax/arXiv (paper `arXiv:1205.1102` + CSMR-WCRE 2014) | projeto encerrado; paper revisado em CSMR-WCRE serve como fonte canônica |

## 5. Ferramentas citadas indiretamente (via papers verificados)

| Ferramenta | Origem verificada | Status |
|---|---|---|
| Dynamo (Amazon) | DeCandia et al. 2007, `10.1145/1294261.1294281` | ✅ CR (paper); ferramenta interna AWS — sem repositório público |
| Gossip toolkit (Jelasity et al.) | `10.1145/1082469.1082470` | ✅ CR (paper); implementação referenciada no paper — verificar disponibilidade antes de usar |

---

## Pendências de verificação deste documento

1. Semantic Scholar e Google Books: retry em data posterior (HTTP 429 em 18/10/2026 — segunda tentativa também retornou 429).
2. ~~URLs institucionais não testadas: NetLogo, Repast, GAMA, Santa Fe Institute, HAL/INRIA~~ — **resolvido em 18/10/2026** (todos verificados; ver tabelas acima).
3. ~~Prefixos DOI e escopo exato de MEDES e FedCSIS~~ — **MEDES resolvido** (✅ CR, prefixo ACM 10.1145); **FedCSIS permanece ⚠️ NV** (não localizado via Crossref).
4. Disponibilidade de código do gossip toolkit (Jelasity 2005) — depende de página não testada.
5. Licenças de NetLogo e Repast para uso em trabalhos derivados (páginas oficiais confirmam distribuição livre; texto da licença não verificado).
