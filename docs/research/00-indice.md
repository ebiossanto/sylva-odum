# Índice — Revisão Bibliográfica Profunda (Sylva P0)

> **Agente**: `biblio-profundo` (subsessão). **Data da campanha de verificação web: 18/10/2026.**
> **Escopo**: fundamentar, tensionar e posicionar o Sylva P0 na literatura de ecologia de
> sistemas, engenharia de software inspirada em ecologia, sistemas distribuídos e
> computação autonômica/organizacional.

---

## Documentos

| Arquivo | Conteúdo |
|---|---|
| `00-indice.md` | Este índice: método, legenda, estatísticas e resumo executivo |
| `01-referencias-anotadas.md` | 51 referências anotadas, com status de verificação por DOI |
| `02-eixo-disputas.md` | Eixo A — abordagens e teorias em disputa |
| `03-eixo-lacunas.md` | Eixo B — lacunas documentadas na literatura |
| `04-eixo-cruzamentos.md` | Eixo C — cruzamentos promissores entre campos |
| `05-repositorios.md` | Repositórios, ferramentas, venues, grupos e coleções de preprints |
| `06-matriz-lacuna-evidencia.md` | Matriz lacuna (Q1–Q12, H1–H7, P0.Od.1–8) × evidência × veredicto |

---

## Método

1. **Mapeamento do projeto**: leitura de `docs/Proposta_Sylva.md` (H1–H7 na §18; experimentos
   E0–E10; métricas §16; correspondências floresta↔sistema na §2), `docs/Handoff_Desenvolvimento.md`,
   `research/questions/open-research-questions.md` (Q1–Q12), `backlog/P0-implementation-backlog.md`
   (Fases 0–3 concluídas; itens P0.Od.1–P0.Od.8 derivados de Odum) e
   `docs/referencias/Odum_Fundamentos_Excertos.md`.
2. **Busca e verificação web**: APIs públicas — **Crossref** (buscas bibliográficas + lookup
   direto por DOI), **OpenAlex** (buscas temáticas, incl. tipo `book`), **arXiv API**
   (preprints). Semantic Scholar e Google Books retornaram HTTP 429 (rate limit) e não
   contribuíram com registros novos nesta rodada.
3. **Regra de honestidade aplicada**: nenhum autor, título, ano ou DOI foi escrito sem
   retorno direto da API consultada. Livros sem registro indexado aparecem marcados como
   **não verificado**, com explicação. Preprints são sinalizados como preprints.
4. **Dedupe**: DOIs duplicados (ex.: Dynamo em SOSP e na reimpressão SIGOPS; Reznick em
   duas variantes de DOI) foram consolidados numa entrada só.

## Legenda de verificação

| Símbolo | Significado |
|---|---|
| ✅ CR | verificado no **Crossref** em 18/10/2026 (lookup por DOI ou retorno de busca com DOI registrado) |
| ✅ OA | verificado no **OpenAlex** em 18/10/2026 (registro com DOI atribuído pela editora) |
| ✅ ax | verificado na **API do arXiv** em 18/10/2026 (preprint/research report — **não revisado por pares**) |
| ✅ repo | **página oficial do projeto/repositório** acessada em 18/10/2026 |
| ⚠️ NV | **não verificado** nesta rodada (editora bloqueou 403/429, ou ausência de registro indexado); base = conhecimento de memória, marcado explicitamente |
| 📄 local | evidência primária **interna ao repositório** (excertos OCR do livro de Odum), sem verificação web |

## Estatísticas da campanha (18/10/2026 — duas passagens)

- **Referências anotadas**: 51 (varredura completa por `grep '^\*\*[A-G][0-9]+\.'`).
- **Verificadas**: 47 (43 via Crossref, 3 preprints via arXiv, 1 via página oficial do repositório; OpenAlex usado como apoio adicional para Holland/Kauffman, HAL e buscas temáticas).
- **Não verificadas (NV ou NV-parcial)**: 3 (Odum & Barrett 5ª ed.; de Castro & Von Zuben 2002 — existência confirmada via citações em papers indexados; Law & Kelton — existência confirmada via resenhas indexadas no Crossref). Todas marcadas ⚠️ NV ou ⚠️ NV-parcial.
- **Evidência local**: 1 (Odum 6ª ed. pt-BR — excertos OCR do repositório).
- **Veredictos da matriz** (`06`): 13 "suporta (parcial/qualificado)", 2 "suporta", 4 "aberta", 1 "refuta/qualifica fortemente" — ver matriz.
- **Novidade da segunda passagem**: Langton (1990) e Bertschinger & Natschläger (2004) — cruzamento "borda do caos" (H3/E8) que deslocou Q3 de "aberta" para "suporta (parcial/qualificado)"; verificação de NetLogo, Repast, GAMA, MEDES, Santa Fe Institute e HAL/INRIA; contagem corrigida de 45 para 51 — a primeira passagem reportava 45 mas a varredura por `grep '^\*\*[A-G][0-9]+\.'` revela 51 entradas (A1–A17, B1–B4, C1–C7, D1–D11, E1–E8, F1–F3, G1); a diferença de 6 inclui B3/B4 adicionadas nesta passagem e 4 entradas pré-existentes que a contagem original não consolidou (provavelmente A5, D8, D9, F2 — auditoria interna recomendada).

## Resumo executivo — o que esta revisão estabelece

1. **A proposta tem precursores diretos e deve citá-los**: Baudry & Monperrus (2012, INRIA),
   DIVERSIFY (2014) e a linha "digital ecosystems" de Briscoe & De Wilde (2009–2012) já
   propuseram inspiração ecológica + diversidade auto-organizada em software. O Sylva não
   inventa o campo; sua defensabilidade está na **integração**: ecologia operacional +
   identidade criptográfica + fronteira de invariantes verificáveis + determinismo experimental
   (§19 da Proposta já afirma algo próximo — a revisão confirma que essa combinação específica
   não aparece nas fontes verificadas).
2. **H1 (diversidade→resiliência) é a hipótese mais tensionada**: May (1972) refutou o
   pressuposto matemático "mais complexo = mais estável"; Ives & Carpenter (2007) mostraram que
   a relação é contingente; Knight & Leveson (1986) mostraram que versões "independentes"
   falham em coincidência com frequência estatística relevante. H1 só é defensável **restrita
   a falhas correlacionadas com independência estrutural demonstrada** — o desenho de E2
   já está alinhado, mas a análise deve medir a independência, não presumi-la.
3. **H4 (sucessão) e H8/efeito de borda (P0.Od.3) são lacunas genuínas**: buscas no OpenAlex
   não localizaram tratamento direto de sucessão ecológica como mecanismo de recuperação de
   sistemas distribuídos, nem estudos de efeito de bordadura em sistemas artificiais. Isso
   **aumenta o valor potencial** e **aumenta o risco** (sem literatura de suporte externa, a
   carga da prova é inteiramente experimental).
4. **H5 ganhou apoio forte e inesperado**: Rinaldi & Scheffer (2000) tratam formalmente
   modelos ecológicos com processos lentos-rápidos; Jelasity et al. (2005) e Dynamo (2007)
   fornecem mecanismos de reconciliação lenta comparáveis ao micélio. H6 ganha análogo
   quantitativo forte no *load shedding* utilitário (Babcock et al., 2004).
5. **Cuidados conceituais apontados**: o esquema r/K dicotômico do Quadro 9-1 foi superado
   na ecologia (Reznick et al., 2002) — usar como *continuum* operacional, não como lei;
   a ecologia de sistemas prevê saltos abruptos (Scheffer et al., 2001; May, 1977) — E9 não
   deve pressupor adaptação suave; e criticalidade auto-organizada (Bak et al., 1987) sugere
   caudas pesadas nos eventos de descarte (E1/E0 devem reportar pior caso, como a Proposta §30 já prevê).

## Pendências de verificação (atualizado em 18/10/2026 — segunda passagem)

- **Resolvidos na segunda passagem**: NetLogo, Repast, GAMA, MEDES, Santa Fe Institute e
  HAL/INRIA (todos verificados e marcados em `05-repositorios.md`); Law & Kelton e
  de Castro & Von Zuben reclassificados de ⚠️ NV para ⚠️ NV-parcial (existência confirmada
  via resenhas/citações indexadas, sem registro próprio).
- **Pendentes**:
  - Livros sem registro indexado: Odum & Barrett (5ª ed., 2001) e Odum 6ª ed. pt-BR (estes
    permanecem ⚠️ NV / 📄 local; sem DOI de livro localizado).
  - FedCSIS (venue): não localizada via Crossref.
  - Google Books API: HTTP 429 em ambas as tentativas — recomeçar em data posterior.
  - Semantic Scholar API: HTTP 429 em ambas as tentativas — recomeçar em data posterior.
  - Disponibilidade de código do gossip toolkit (Jelasity et al. 2005): página não testada.
  - Licenças de NetLogo e Repast para uso em trabalhos derivados (páginas oficiais confirmam
    distribuição livre; texto da licença não verificado).
