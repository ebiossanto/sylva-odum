# Eixo B — Lacunas documentadas na literatura

> Documento da revisão bibliográfica profunda (Sylva P0). **Data da campanha de verificação: 18/10/2026.**
> Este documento lista as lacunas **genuínas** (ausência de tratamento nas fontes consultadas)
> e as lacunas **operacionais** (literatura existe, mas não cobre o recorte do Sylva).
> **Diagnóstico cético** (aplicado em todo o eixo): "não encontramos" ≠ "não existe". As buscas
> foram feitas em Crossref, OpenAlex e arXiv com termos em inglês e português, mas a ausência
> de registro pode refletir viês de indexação (livros, relatórios técnicos, teses não indexadas,
> literatura em venues não cobertos). Cada lacuna abaixo deve ser lida como *"não localizada em
> 18/10/2026 nas três bases consultadas"*, e não como afirmação universal de novidade. As lacunas
> **aumentam** o valor potencial da contribuição **e** transferem toda a carga da prova para o
> experimento — sem literatura de suporte externa, E3 e P0.Od.3 são a única defesa.

---

## B1. Sucessão ecológica como mecanismo de recuperação de sistemas distribuídos (H4, Q4, E3)

**A lacuna.** Buscas no OpenAlex (termos: ecological succession software recovery; succession
distributed systems resilience; primary secondary succession self-healing) e no Crossref não
retornaram nenhum trabalho que trate sucessão ecológica — facilitação, tolerância, competição
(Connell & Slatyer 1977 [✅ CR `10.1086/283241`]) — como mecanismo de **recuperação de sistemas
distribuídos**. A literatura de self-healing adjacentes usa outros mecanismos: reconfiguração
(Kramer & Magee 2007 [✅ CR `10.1109/FOSE.2007.19`]), reconciliação anti-entópica (Dynamo 2007
[✅ CR `10.1145/1294261.1294281`]), gossip epidêmico (Jelasity et al. 2005 [✅ CR `10.1145/1082469.1082470`]),
redundância estrutural (Georgiadis et al. 2002 [✅ CR `10.1145/582128.582135`]) — mas não
**sucessão sequencial de funções**.

**O que falta na literatura.** Nenhum trabalho localizado: (i) compara sucessão versus
reconstrução monolítica como estratégia de recuperação; (ii) define "primeira função essencial"
em termos ecológicos operacionais; (iii) mede tempo até 50/90/100% da capacidade sob um
protocolo de sucessão.

**Implicação para o Sylva.** H4 é **genuinamente nova** e, portanto, **genuinamente
arriscada**: E3 não tem resultado publicado contra o qual se calibrar. Ações derivadas:
(a) E3 deve ser desenhado com replicação estatística suficiente (Q11) — sem literatura, a
única defesa é o dado; (b) ao publicar, a lacuna é o argumento de novidade, mas exige revisão
por pares de fora da linha "digital ecosystems" (ecólogos ou people de fault tolerance).

---

## B2. Efeito de bordadura (ecotono) em sistemas artificiais (H8, P0.Od.3)

**A lacuna.** Buscas no OpenAlex (edge effect artificial systems; ecotone software; boundary
effects multi-agent systems) e no Crossref não retornaram trabalho algum sobre efeito de
bordadura aplicado a sistemas multiagente, ecossistemas computacionais ou software. Na ecologia,
o efeito de bordadura é clássico (maior diversidade e/ou vulnerabilidade em ecotonos) e aparece
como conceito derivado da ecologia de paisagem de Odum (referência conceitual 📄 local, livro
⚠️ NV). Nenhum artigo localizado o transpõe para sistemas artificiais.

**O que falta na literatura.** Definição operacional de "borda" em um ecossistema simulado
(região adjacente a fronteira de invariantes? agente vizinho de espécies distintas?);
métricas de bordadura; relação entre bordadura e resiliência.

**Implicação para o Sylva.** P0.Od.3/H8 é lacuna genuína — a Proposta já o sinaliza como
"nova hipótese". O risco é **definicional**: sem operacionalizar "borda" antes de medir, E-somente-borda
vira exercício circular. Ação derivada: definir borda geometricamente (nós na fronteira da
região perdida) e estatisticamente (taxa de inter-espécie vs. intra-espécie) **antes** de E3.

---

## B3. Razão P/R (produção/respiração) em sistemas computacionais (P0.Od.1, Q2)

**A lacuna.** A razão P/R é a métrica madurez por excelência da ecologia de Odum (páginas
504–505 dos excertos locais 📄 local; livro ⚠️ NV). Buscas no Crossref e no OpenAlex por
"production respiration ratio software ecosystem"; "P/R ratio computational ecosystem" não
retornaram trabalho que use a razão P/R como índice de maturidade de ecossistema **computacional**.
Trabalhos de ecologia de software (Manikas & Hansen 2013 [✅ CR `10.1016/j.jss.2012.12.026`])
usam outros índices (população, diversidade de módulos), não contabilidade energética.

**Implicação para o Sylva.** P0.Od.1 pode ser pioneiro, mas a *transferibilidade* da métrica
não está estabelecida: em Odum, P/R < 1 (jovem) e → 1 (maduro) é um resultado sobre fluxos
de energia reais. No Sylva, "produção" (cópia útil) e "respiração" (custo de manutenção) são
definições do modelador. **Risco**: a métrica pode convergir trivialmente por construção do
modelo, gerando falso positivo de maturidade. Ação derivada: mostrar que P/R converge em
configurações onde não foi embutida, e que P/R distingue regimes (ex.: ecossistema sob
perturbação vs. sem perturbação).

---

## B4. Tolerância óptima e stress assimétrico em ecossistemas simulados (P0.Od.5, E9)

**A lacuna.** A ecologia de stress (zona óptima, tolerância limites de Shelford) está no
livro de Odum (📄 local) e é discutida em trabalhos de modelagem ecológica (Handbook 2023
[✅ CR `10.1201/9781003276142`]; ecologia de mudança climática: Zhang 2026 [✅ CR `10.34133/research.1448`];
Maskeliūnas 2025 [✅ CR `10.15439/2025F7818`]). Porém, **nenhum trabalho localizado** opera
zonas ótimas de tolerância em agentes de software nem formaliza assimetria de stress
(facilitação em doses baixas, inibição em doses altas) em sistemas simulados.

**Implicação para o Sylva.** P0.Od.5 é aplicação pioneira de ecologia de stress a software,
com a vantagem de que o Sylva pode **impor** a curva de tolerância e medir o efeito. O risco
é trivialidade (a curva é imposta; o resultado é esperado). Ação derivada: variar a forma da
curva entre espécies e mostrar que a **posição** da zona ótima relativa ao ambiente típico
prevê extinções — ou seja, predição, não construção.

---

## B5. Crítica de escalas temporais rápidas-lentas em sistemas distribuídos (H5, Q5, E5)

**Parcialmente preenchida — mas não totalmente.** A teoria de bifurcação de sistemas
lentos-rápidos existe e é formal (Rinaldi & Scheffer 2000 [✅ CR `10.1007/s100210000045`]),
e há mecanismos computacionais de reconciliação lenta (Dynamo [✅ CR `10.1145/1294261.1294281`],
gossip [✅ CR `10.1145/1082469.1082470`]). **Nenhum trabalho localizado** conecta
explicitamente separação de escalas temporais a **redução de oscilações** em ecossistemas
computacionais — a ponte entre a teoria ecológica e o comportamento do Sylva não existe.

**Implicação para o Sylva.** H5 é **bem suportada analogicamente** (forte), mas o efeito
mensurado em E5 será a primeira evidência empírica no recorte. Ação derivada: E5 deve
reportar espectro de oscilação (não só tempo de convergência), para testar a previsão da
teoria de bifurcação — oscilação de baixa frequência amortecida pela separação de escalas.

---

## B6. Limiares e histerese na recuperação de sistemas distribuídos (E9, Q7)

**A lacuna.** A ecologia de sistemas prevê saltos abruptos e histerese (Scheffer et al. 2001
[✅ CR `10.1038/35098000`]; May 1977 [✅ CR `10.1038/269471a0`]) e caudas pesadas via
criticalidade auto-organizada (Bak et al. 1987 [✅ CR `10.1103/PhysRevLett.59.381`];
Rubinstein & Samorodnitsky 1985 em buffers [✅ CR `10.1080/00949658508810841`]). **Nenhum
trabalho localizado** trata limiares de colapso/histerese em ecossistemas computacionais.

**Implicação para o Sylva.** E9 (mudança climática) não deve pressupor adaptação suave: o
modelo de Odum (zonas de tolerância + dominância) com perturbação crescente pode exibir
**bifurcação** — recuperação possível abaixo de um limiar, estado alternativo acima. E9 deve
ser desenhado com **varredura de amplitude** e busca de limiar, e E0/E1 devem reportar
pior caso (caudas pesadas), como a §30 da Proposta já prevê. Sem essa leitura, E9 produziria
uma curva suave que contradiz a literatura verificada.

---

## B7. Síntese das lacunas × carga da prova

| Lacuna | Hipótese/Item | Literatura de suporte | Carga da prova recai em |
|---|---|---|---|
| B1 sucessão p/ recuperação | H4 / Q4 / E3 | nenhuma localizada | E3 (replicação estatística) |
| B2 efeito de bordadura | H8 / P0.Od.3 | nenhuma localizada | definição operacional + experimento |
| B3 razão P/R computacional | P0.Od.1 / Q2 | nenhuma localizada | não-trivialidade da convergência |
| B4 tolerância óptima em software | P0.Od.5 / E9 | ecologia (Odum 📄; Handbook) | predição de extinções, não construção |
| B5 escalas rápidas-lentas | H5 / Q5 / E5 | parcial (Rinaldi; Dynamo; gossip) | espectro de oscilação em E5 |
| B6 limiares/histerese | E9 / Q7 | ecologia (Scheffer; May; Bak) | varredura de amplitude em E9 |

**Aviso do eixo**: as lacunas B1–B4 são as mais valiosas e as mais perigosas — a ausência de
literatura é simultaneamente o argumento de novidade e a ausência de rede de segurança. A
estratégia recomendada é publicar primeiro os achados empíricos fortes (H5, H6 — com apoio
verificado) e posicionar B1–B4 como desdobramentos, não como teses centrais.
