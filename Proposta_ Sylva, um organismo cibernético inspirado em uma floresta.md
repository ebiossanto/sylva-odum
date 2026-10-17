# **Proposta: Sylva, um organismo cibernético inspirado em uma floresta**

Euzebio, a sua ideia acrescenta ao projeto algo que ainda faltava: **uma ecologia interna**. Até agora, construímos células, grupos, regiões especializadas, identidade criptográfica, consenso regional, memória, governança e um “DNA” versionado. Isso produz um organismo distribuído, mas ainda não produz plenamente um **ecossistema**, porque um ecossistema não é apenas um conjunto de partes conectadas. Ele depende de fluxos de energia, ciclos de matéria, competição, cooperação, decomposição, sucessão, diversidade e adaptação ao ambiente.

A proposta abaixo transforma essa intuição em uma arquitetura técnica:

> **Sylva é um sistema dinâmico complexo, distribuído e regenerativo, no qual agentes heterogêneos ocupam nichos, trocam recursos, especializam-se, competem, cooperam, reciclam componentes e reconstroem funções perdidas sem depender de um controlador central.**

O nome vem de *silva*, floresta em latim.

A inspiração metodológica vem da abordagem sistêmica de Eugene P. Odum: ecossistemas devem ser compreendidos por seus níveis de organização, fluxos de energia, ciclos biogeoquímicos, fatores limitantes, diversidade, sucessão, homeostase e propriedades emergentes. A quinta edição de *Fundamentals of Ecology*, com Gary W. Barrett, preserva essa abordagem holística e a amplia para ecologia de paisagens, regiões e escalas globais. [\[books.google.com\]](https://books.google.com/books/about/Fundamentals_of_Ecology.html?id=ddMUAQAAIAAJ), [\[books.google.com\]](https://books.google.com/books/about/Fundamentals_of_Ecology.html?id=vC9FAQAAIAAJ)

---

# **1\. A mudança fundamental**

No modelo anterior do projeto, a organização era aproximadamente:

Plain Text  
célula  
↓  
grupo  
↓  
região especializada  
↓  
organismo descentralizado

No modelo Sylva, acrescentamos outra dimensão:

Plain Text  
células heterogêneas  
↓  
populações funcionais  
↓  
comunidades locais  
↓  
regiões ecológico-computacionais  
↓  
paisagem distribuída  
↓  
organismo-ecossistema

A diferença é importante.

Uma hierarquia apenas organiza componentes.  
 Uma ecologia organiza **relações, fluxos, dependências e ciclos**.

No Sylva:

* nem todas as células são iguais;  
* nem todas realizam a mesma função;  
* células diferentes podem cumprir funções equivalentes;  
* algumas produzem recursos;  
* outras transformam;  
* outras transportam;  
* outras decompõem resíduos;  
* outras defendem o sistema;  
* nenhuma célula possui visão completa;  
* o padrão global emerge das interações locais.

---

# **2\. Correspondência entre floresta e sistema cibernético**

| Floresta | Sylva |
| ----- | ----- |
| Árvore | Agente persistente e autônomo |
| Espécie | Tipo funcional de agente |
| Copa | Espaço de influência, atenção ou comunicação |
| Raízes | Acesso a memória, energia, sensores e dados locais |
| Solo | Substrato computacional e armazenamento |
| Água e nutrientes | CPU, memória, energia, largura de banda e informação |
| Luz | Prioridade, demanda ambiental ou sinal de oportunidade |
| Folhas | Processos temporários, hipóteses ou tarefas |
| Flores | Sinais de disponibilidade para cooperação |
| Frutos | Artefatos úteis produzidos pelo sistema |
| Sementes | Templates portáveis capazes de iniciar novas células |
| Insetos | Agentes pequenos, exploratórios ou oportunistas |
| Animais | Agentes móveis que transportam dados e capacidades |
| Fungos | Rede de integração, reciclagem e redistribuição |
| Micorrizas | Canal de troca entre regiões diferentes |
| Madeira morta | Código, modelos ou dados desativados |
| Decomposição | Extração e reutilização de partes ainda úteis |
| Estações | Regimes ambientais recorrentes |
| Vento | Perturbação externa ou aumento de carga |
| Incêndio, seca, praga | Falha sistêmica, partição ou ataque |
| Sucessão ecológica | Reorganização funcional progressiva |
| Ecótono | Fronteira híbrida entre duas regiões |
| Clima | Perfil ambiental de longo prazo |
| Tempo meteorológico | Condições momentâneas do sistema |
| Ciclo biogeoquímico | Ciclo fechado de recursos e informação |

Essa correspondência não deve ser apenas metafórica. Cada elemento precisa produzir uma variável mensurável e uma regra operacional.

---

# **3\. A entidade fundamental: o ecóide**

Proponho chamar cada unidade autônoma de **ecóide**.

Um ecóide é mais geral que uma célula neural. Ele pode representar:

* um sensor;  
* um processo computacional;  
* um modelo pequeno;  
* uma memória;  
* um componente físico;  
* um agente planejador;  
* uma rotina de manutenção;  
* uma célula experimental da Esponja Lab;  
* uma réplica NCAP;  
* uma função transferível entre dispositivos.

Formalmente, o ecóide iii possui estado:

Ei(t)=(τi,xi,ri,hi,qi,mi,ci,gi,θi)E\_i(t)= \\left( \\tau\_i, x\_i, r\_i, h\_i, q\_i, m\_i, c\_i, g\_i, \\theta\_i \\right)Ei​(t)=(τi​,xi​,ri​,hi​,qi​,mi​,ci​,gi​,θi​)

onde:

* τi\\tau\_iτi​: tipo funcional ou “espécie”;  
* xix\_ixi​: posição física, lógica ou topológica;  
* rir\_iri​: vetor de recursos disponíveis;  
* hih\_ihi​: estado de saúde;  
* qiq\_iqi​: fila de demandas;  
* mim\_imi​: memória local;  
* cic\_ici​: conexões com outros ecóides;  
* gig\_igi​: identidade e linhagem;  
* θi\\theta\_iθi​: parâmetros adaptativos.

Cada ecóide executa apenas três operações fundamentais:

Plain Text  
perceber  
transformar  
trocar

Ou, matematicamente:

Ei(t+1)=Fτi(Ei(t),Ni(t),Ai(t),Ri(t))E\_i(t+1)=F\_{\\tau\_i} \\left( E\_i(t), N\_i(t), A\_i(t), R\_i(t) \\right)Ei​(t+1)=Fτi​​(Ei​(t),Ni​(t),Ai​(t),Ri​(t))

em que:

* Ni(t)N\_i(t)Ni​(t) é a vizinhança local;  
* Ai(t)A\_i(t)Ai​(t) é o ambiente percebido;  
* Ri(t)R\_i(t)Ri​(t) são os recursos recebidos;  
* FτiF\_{\\tau\_i}Fτi​​ depende da espécie funcional.

Duas células podem receber o mesmo estímulo e responder de formas diferentes porque possuem tipos, memórias e tolerâncias diferentes.

---

# **4\. As espécies funcionais iniciais**

O protótipo não deve começar com centenas de tipos. Sugiro seis espécies.

## **4.1 Produtores**

Transformam entradas ambientais em recursos utilizáveis.

Exemplos:

* sensores transformam sinais físicos em observações;  
* modelos transformam observações em representações;  
* coletores transformam dados brutos em eventos NCAP;  
* células da Esponja Lab transformam estímulos ópticos em séries temporais.

Plain Text  
entrada ambiental → recurso informacional

## **4.2 Consumidores**

Usam recursos para executar tarefas:

* planejadores;  
* classificadores;  
* agentes de decisão;  
* controladores;  
* LLMs locais;  
* módulos de visão ou audição.

Plain Text  
recurso \+ demanda → decisão ou ação

## **4.3 Decompositores**

São os “fungos” do sistema.

Eles recebem:

* logs antigos;  
* modelos degradados;  
* planos fracassados;  
* caches obsoletos;  
* código desativado;  
* mensagens expiradas;  
* arquivos duplicados.

E extraem:

* padrões reutilizáveis;  
* embeddings;  
* regras;  
* configurações;  
* exemplos de falha;  
* fragmentos de código;  
* estatísticas;  
* recursos computacionais liberados.

Plain Text  
resíduo → componentes reutilizáveis \+ memória histórica

Essa função é especialmente importante porque sistemas digitais costumam acumular resíduos sem reciclá-los.

## **4.4 Mutualistas**

Criam benefícios para mais de uma região:

* tradutores de protocolos;  
* adaptadores de formatos;  
* roteadores;  
* sincronizadores anti-entropia;  
* pontes entre modelos;  
* distribuidores de memória.

O mecanismo anti-entropia que construímos anteriormente pode tornar-se uma forma de **micorriza digital**, trocando apenas informação ausente entre réplicas e regiões, em vez de transferir todo o estado. [\[Past Chat...identidad | Chat\]](https://m365.cloud.microsoft/chat/conversation/19:u_xVRJsbjDp584sZZhYjXV_OUNcW89hcLdqpHygLp_I1@thread.v2)

## **4.5 Defensores**

Detectam:

* agentes desconhecidos;  
* identidades revogadas;  
* consumo abusivo;  
* corrupção de recursos;  
* comportamento bizantino;  
* falsas mensagens;  
* propagação anormal.

As identidades Ed25519, políticas versionadas, provas de equivocação e consenso regional que já desenvolvemos formam a base imunológica dessa espécie. [\[Past Chat...identidad | Chat\]](https://m365.cloud.microsoft/chat/conversation/19:u_xVRJsbjDp584sZZhYjXV_OUNcW89hcLdqpHygLp_I1@thread.v2)

## **4.6 Pioneiros**

São agentes leves, móveis e baratos que colonizam regiões vazias ou degradadas.

Eles:

* detectam recursos;  
* criam mapas preliminares;  
* recrutam outros ecóides;  
* estabelecem canais;  
* desaparecem ou especializam-se quando a região amadurece.

Eles correspondem às espécies pioneiras de uma sucessão ecológica.

---

# **5\. Copas que “se respeitam”: fronteiras adaptativas**

A observação sobre as copas é particularmente fértil.

No Sylva, cada agente possui uma **copa de influência**:

Ki(t)={j:d(i,j)≤ρi(t)}K\_i(t)= \\left\\{ j : d(i,j)\\leq \\rho\_i(t) \\right\\}Ki​(t)={j:d(i,j)≤ρi​(t)}

onde ρi(t)\\rho\_i(t)ρi​(t) é o raio de comunicação, atenção ou atuação.

Se duas copas se sobrepõem excessivamente, surge um custo:

Oij(t)=max⁡(0,ρi+ρj−d(i,j))O\_{ij}(t) \= \\max \\left( 0, \\rho\_i+\\rho\_j-d(i,j) \\right)Oij​(t)=max(0,ρi​+ρj​−d(i,j))

A célula não deve simplesmente ocupar todo o espaço disponível. Ela ajusta sua influência segundo:

ρi(t+1)=clip⁡\[ρi(t)+αDi(t)−βCi(t)−γOi(t)\]\\rho\_i(t+1) \= \\operatorname{clip} \\left\[ \\rho\_i(t) \+ \\alpha D\_i(t) \- \\beta C\_i(t) \- \\gamma O\_i(t) \\right\]ρi​(t+1)=clip\[ρi​(t)+αDi​(t)−βCi​(t)−γOi​(t)\]

onde:

* DiD\_iDi​: demanda recebida;  
* CiC\_iCi​: custo energético;  
* OiO\_iOi​: sobreposição com vizinhos;  
* α,β,γ\\alpha,\\beta,\\gammaα,β,γ: coeficientes adaptativos.

Isso produz:

* separação funcional;  
* redução de interferência;  
* preservação de diversidade;  
* fronteiras porosas;  
* possibilidade de cooperação sem fusão completa.

A copa não é uma parede. Ela é um **campo de influência regulado**.

---

# **6\. Folhas como processos descartáveis**

Sua observação sobre o vento e a queda de folhas pode ser transformada num mecanismo computacional preciso.

Cada folha representa:

* uma hipótese;  
* uma sessão;  
* um cache;  
* um processo;  
* uma rota;  
* uma réplica temporária;  
* uma tarefa especulativa;  
* uma conexão secundária.

A folha ℓ\\ellℓ possui:

Lℓ=(aℓ,cℓ,uℓ,sℓ)L\_\\ell= (a\_\\ell,c\_\\ell,u\_\\ell,s\_\\ell)Lℓ​=(aℓ​,cℓ​,uℓ​,sℓ​)

onde:

* aℓa\_\\ellaℓ​: idade;  
* cℓc\_\\ellcℓ​: custo de manutenção;  
* uℓu\_\\elluℓ​: utilidade recente;  
* sℓs\_\\ellsℓ​: sensibilidade à perturbação.

Definimos a pressão de abscisão:

Zℓ(t)=w(t)sℓ+λaℓ+μcℓ−νuℓZ\_\\ell(t) \= w(t)s\_\\ell \+ \\lambda a\_\\ell \+ \\mu c\_\\ell \- \\nu u\_\\ellZℓ​(t)=w(t)sℓ​+λaℓ​+μcℓ​−νuℓ​

A folha é descartada quando:

Zℓ(t)\>ΘℓZ\_\\ell(t)\>\\Theta\_\\ellZℓ​(t)\>Θℓ​

Assim:

* vento forte aumenta descartes;  
* folhas caras e pouco úteis caem primeiro;  
* folhas úteis resistem;  
* quando as folhas descartáveis já caíram, o mesmo vento deixa de produzir tantas quedas;  
* quando o vento diminui, a taxa de descarte retorna gradualmente ao normal.

Isso reproduz exatamente a dinâmica que você descreveu:

queda(t)∝̸vento(t)indefinidamente\\text{queda}(t) \\not\\propto \\text{vento}(t) \\quad\\text{indefinidamente}queda(t)∝vento(t)indefinidamente

porque existe um estoque finito de processos vulneráveis.

Podemos representar:

Fi(t+1)=Fi(t)−Qi(t)+Bi(t)F\_i(t+1) \= F\_i(t) \- Q\_i(t) \+ B\_i(t)Fi​(t+1)=Fi​(t)−Qi​(t)+Bi​(t)

em que:

* FiF\_iFi​: estoque de folhas;  
* QiQ\_iQi​: folhas descartadas;  
* BiB\_iBi​: novas folhas produzidas.

Essa dinâmica funciona como **controle adaptativo de carga**.

---

# **7\. Frutos, flores e sementes**

## **Flores**

Flores são sinais de cooperação:

Plain Text  
tenho capacidade disponível  
procuro parceiro  
ofereço um recurso  
necessito de uma capacidade complementar

Elas não são resultados finais, mas convites autenticados para interação.

## **Frutos**

Frutos são produtos maduros:

* um plano validado;  
* uma previsão;  
* um modelo treinado;  
* um relatório;  
* uma solução de software;  
* uma classificação;  
* uma ação certificada;  
* um pacote de conhecimento.

Um fruto contém:

JSON  
{  
"fruit\_id": "fruit-...",  
"producer\_lineage": \["ecoid-a", "ecoid-b"\],  
"input\_resources": \[\],  
"result": {},  
"quality": {},  
"validation": {},  
"environment\_snapshot": {},  
"created\_at": ""  
}

## **Sementes**

Uma semente é um pacote mínimo capaz de recriar uma função em outro ambiente.

Ela contém:

* genoma funcional;  
* requisitos de recurso;  
* identidade de origem;  
* testes mínimos;  
* faixa de tolerância;  
* protocolo de germinação;  
* digest criptográfico;  
* política de compatibilidade.

Plain Text  
semente \= função \+ requisitos \+ identidade \+ teste

Isso permite transportar uma habilidade de um computador para outro, de uma região para outra ou do computador para um dispositivo de borda.

---

# **8\. Solo, topografia, altitude e clima**

Esses elementos podem representar o ambiente computacional de forma bastante rica.

## **8.1 Solo**

O solo descreve a capacidade local de sustentar determinados agentes:

Sk=(CPU,RAM,GPU,energia,armazenamento,lateˆncia,sensores)S\_k= (\\text{CPU},\\text{RAM},\\text{GPU},\\text{energia}, \\text{armazenamento},\\text{latência},\\text{sensores})Sk​=(CPU,RAM,GPU,energia,armazenamento,lateˆncia,sensores)

Tipos iniciais:

* **solo rico:** computador com GPU e memória abundante;  
* **solo raso:** microcontrolador;  
* **solo úmido:** alta conectividade e dados abundantes;  
* **solo seco:** baixa energia e conectividade intermitente;  
* **solo tóxico:** dispositivo não confiável ou comprometido;  
* **solo degradado:** hardware com falhas ou armazenamento saturado.

Cada espécie possui tolerância própria:

Tτi(Sk)∈\[0,1\]T\_{\\tau\_i}(S\_k)\\in\[0,1\]Tτi​​(Sk​)∈\[0,1\]

Um modelo de linguagem pequeno pode crescer num PC doméstico, mas não num Arduino. Um sensor simples pode prosperar no Arduino, enquanto seria subutilizado numa GPU.

## **8.2 Topografia**

Topografia representa o custo de trânsito.

* vales: canais rápidos e baratos;  
* encostas: ligações com latência;  
* montanhas: fronteiras de segurança;  
* rios: fluxos de dados intensos;  
* ilhas: clusters temporariamente particionados;  
* corredores: rotas robustas entre regiões.

Definimos uma distância efetiva:

deco(i,j)=a drede+b dsema^ntico+c dconfianc\\ca+d dcustod\_{\\mathrm{eco}}(i,j) \= a\\,d\_{\\mathrm{rede}} \+ b\\,d\_{\\mathrm{semântico}} \+ c\\,d\_{\\mathrm{confiança}} \+ d\\,d\_{\\mathrm{custo}}deco​(i,j)=adrede​+bdsema^ntico​+cdconfianc\\c​a​+ddcusto​

Portanto, dois agentes podem estar na mesma máquina e ainda assim permanecer ecologicamente distantes.

## **8.3 Altitude**

Altitude pode representar abstração ou custo decisório:

Plain Text  
nível baixo → sinais e sensores  
nível médio → características, eventos e padrões  
nível alto → conceitos, planos e governança

Quanto maior a altitude:

* menor a quantidade de eventos;  
* maior a agregação;  
* maior o custo de uma decisão;  
* mais lenta deve ser a confirmação.

Isso se encaixa no consenso hierárquico por regiões que já desenvolvemos.

## **8.4 Clima**

O clima representa o regime de longo prazo:

* disponibilidade média de energia;  
* padrão habitual de demandas;  
* frequência de falhas;  
* confiabilidade da rede;  
* tipos dominantes de tarefas;  
* nível médio de ameaça.

O tempo meteorológico representa condições transitórias:

* pico de carga;  
* queda da conexão;  
* sensor ruidoso;  
* tarefa urgente;  
* memória escassa;  
* ataque momentâneo.

O sistema deve reagir rapidamente ao tempo, mas adaptar sua composição apenas quando identifica uma mudança de clima.

---

# **9\. Ciclos ecológicos internos**

A contribuição mais importante da ecologia para o seu projeto está nos ciclos.

## **9.1 Ciclo da informação**

Plain Text  
sinal bruto  
↓  
observação  
↓  
evento  
↓  
padrão  
↓  
conhecimento  
↓  
decisão  
↓  
resultado  
↓  
avaliação  
↓  
memória ou decomposição

## **9.2 Ciclo computacional**

Plain Text  
energia disponível  
↓  
execução  
↓  
calor/custo  
↓  
resultado  
↓  
liberação de recursos  
↓  
nova execução

## **9.3 Ciclo de modelos**

Plain Text  
modelo novo  
↓  
validação  
↓  
uso  
↓  
degradação  
↓  
quarentena  
↓  
extração de conhecimento  
↓  
reciclagem ou descarte

## **9.4 Ciclo de confiança**

Plain Text  
identidade candidata  
↓  
observação  
↓  
confiança limitada  
↓  
participação  
↓  
reputação  
↓  
renovação, restrição ou revogação  
 

## **9.5 Ciclo de falhas**

Plain Text  
falha  
↓  
isolamento  
↓  
substituição temporária  
↓  
diagnóstico  
↓  
recuperação  
↓  
reintegração  
↓  
memória da falha

O princípio geral será:

saıˊda de um processo→entrada potencial de outro\\text{saída de um processo} \\rightarrow \\text{entrada potencial de outro}saıˊda de um processo→entrada potencial de outro

Nada deve ser apagado antes que o decompositor avalie se há algo reaproveitável.

---

# **10\. Fungos digitais: a inovação central**

Acredito que o componente mais original e útil dessa arquitetura seja o **micélio digital**.

Ele não é o controlador da floresta. Ele é uma infraestrutura lenta de integração.

Funções:

1. localizar recursos ociosos;  
2. redistribuir conhecimento;  
3. decompor resíduos;  
4. transportar mensagens entre regiões;  
5. detectar regiões degradadas;  
6. manter memória subterrânea;  
7. auxiliar a reconstrução após falhas;  
8. comparar estados por anti-entropia;  
9. preservar sementes funcionais;  
10. aproximar regiões complementares.

Arquitetura:

Plain Text  
copas e folhas  
agentes operacionais rápidos  
│  
▼  
troncos  
agentes persistentes  
│  
▼  
raízes  
memória local e recursos  
│  
▼  
micélio  
integração, reciclagem, difusão e regeneração

O micélio deve operar mais lentamente que os processos de copa. Se ele responder a cada oscilação, produzirá instabilidade.

Podemos usar duas escalas temporais:

x(t+1)=f(x(t),m(t))x(t+1)=f(x(t),m(t))x(t+1)=f(x(t),m(t)) m(t+1)=m(t)+εg(x(t),m(t)),0\<ε≪1m(t+1)=m(t)+\\varepsilon g(x(t),m(t)), \\qquad 0\<\\varepsilon\\ll1m(t+1)=m(t)+εg(x(t),m(t)),0\<ε≪1

onde:

* xxx: processos rápidos;  
* mmm: estado micelial;  
* ε\\varepsilonε: taxa lenta de adaptação.

---

# **11\. Homeostase sem controle central**

A homeostase não deve significar manter tudo constante. Deve significar manter algumas variáveis em faixas viáveis.

Definimos o vetor de estado ecológico:

H(t)=\[E(t),M(t),B(t),D(t),R(t),Q(t)\]H(t)= \\left\[ E(t), M(t), B(t), D(t), R(t), Q(t) \\right\]H(t)=\[E(t),M(t),B(t),D(t),R(t),Q(t)\]

onde:

* EEE: energia disponível;  
* MMM: memória livre;  
* BBB: largura de banda;  
* DDD: diversidade funcional;  
* RRR: redundância;  
* QQQ: qualidade das respostas.

O conjunto viável é:

V={H:E≥Emin⁡,M≥Mmin⁡,D≥Dmin⁡,R≥Rmin⁡,Q≥Qmin⁡}\\mathcal V= \\left\\{ H: E\\ge E\_{\\min}, M\\ge M\_{\\min}, D\\ge D\_{\\min}, R\\ge R\_{\\min}, Q\\ge Q\_{\\min} \\right\\}V={H:E≥Emin​,M≥Mmin​,D≥Dmin​,R≥Rmin​,Q≥Qmin​}

A regra de segurança do ecossistema será:

H(t)∈V⇒H(t+1)∈VH(t)\\in\\mathcal V \\Rightarrow H(t+1)\\in\\mathcal VH(t)∈V⇒H(t+1)∈V

quando isso for possível. Caso contrário, o sistema deve minimizar a distância ao conjunto viável:

u⋆=arg⁡min⁡ud(H(t+1;u),V)u^\\star \= \\arg\\min\_u d\\left(H(t+1;u),\\mathcal V\\right)u⋆=argumin​d(H(t+1;u),V)

Aqui pode entrar diretamente o MutaCore: qualquer reorganização importante proposta pela ecologia passa por uma fronteira de invariantes antes de gerar efeitos reais. O projeto anterior já separa controlador heurístico, sintetizador, verificador, recuperação e gateway exclusivo de efeitos. [\[Past Chat...que possa | Chat\]](https://m365.cloud.microsoft/chat/conversation/19:OghkguIeclR2ekJs0o-rztSUJ0NP4rOfPzpjY3p6-yQ1@thread.v2)

---

# **12\. Diversidade como propriedade operacional**

Uma floresta composta por uma única espécie pode ser eficiente em certas condições, mas vulnerável a uma perturbação específica.

No Sylva, mediremos diversidade funcional por:

D=−∑k=1mpklog⁡pk\\mathcal D \= \-\\sum\_{k=1}^{m}p\_k\\log p\_kD=−k=1∑m​pk​logpk​

onde pkp\_kpk​ é a proporção da capacidade total pertencente ao tipo funcional kkk.

Mas diversidade sozinha não basta. Precisamos medir redundância:

R(f)=\#{i:i pode executar a func¸a˜o f}\\mathcal R(f) \= \\\#\\left\\{ i: i\\text{ pode executar a função }f \\right\\}R(f)=\#{i:i pode executar a func¸​a˜o f}

E dissimilaridade das implementações:

Δ(f)=distaˆncia meˊdia entre implementac¸o˜es de f\\Delta(f) \= \\text{distância média entre implementações de }fΔ(f)=distaˆncia meˊdia entre implementac¸​o˜es de f

A resiliência é maior quando uma função possui:

* mais de um executor;  
* implementações diferentes;  
* dispositivos diferentes;  
* linhagens independentes;  
* regiões separadas.

Isso evita uma “monocultura digital”.

---

# **13\. Perturbações e respostas sazonais**

O ambiente transmite um vetor:

A(t)=\[w(t),s(t),c(t),p(t),e(t)\]A(t)= \[w(t),s(t),c(t),p(t),e(t)\]A(t)=\[w(t),s(t),c(t),p(t),e(t)\]

onde:

* www: perturbação instantânea, o “vento”;  
* sss: estação;  
* ccc: clima de longo prazo;  
* ppp: pressão de tarefas;  
* eee: energia disponível.

Cada espécie responde de modo diferente:

ΔEi=Gτi(A(t),Ei(t))\\Delta E\_i \= G\_{\\tau\_i}(A(t),E\_i(t))ΔEi​=Gτi​​(A(t),Ei​(t))

Exemplo:

| Evento | Produtores | Consumidores | Fungos | Defensores |
| ----- | ----- | ----- | ----- | ----- |
| Vento/carga alta | reduzem detalhe | descartam tarefas fracas | reciclam resíduos | monitoram anomalias |
| Seca/energia baixa | diminuem amostragem | usam modelos menores | liberam armazenamento | restringem tráfego |
| Primavera/recursos altos | criam novas folhas | exploram estratégias | distribuem sementes | validam novos membros |
| Inverno/manutenção | entram em dormência | reduzem atividade | consolidam memória | auditam identidades |
| Praga/ataque | isolam entradas | suspendem ações sensíveis | preservam cópias limpas | revogam e contêm |

As estações podem ser externas ou geradas pelo próprio sistema.

Por exemplo:

Plain Text  
EXPLORAÇÃO  
CRESCIMENTO  
PRODUÇÃO  
CONSERVAÇÃO  
RECUPERAÇÃO

A mudança de estação não deve ocorrer por decisão individual, mas pela combinação de indicadores ambientais e consenso regional.

---

# **14\. Regeneração e sucessão**

Quando uma região desaparece, o sistema não deve simplesmente restaurar uma cópia idêntica. Ele deve iniciar uma sucessão:

Plain Text  
perturbação  
↓  
isolamento da área  
↓  
pioneiros inspecionam recursos  
↓  
espécies simples ocupam a região  
↓  
funções essenciais são restauradas  
↓  
mutualistas conectam regiões vizinhas  
↓  
especialistas retornam  
↓  
comunidade madura

Estados da região:

Plain Text  
BARE  
COLONIZING  
PIONEER  
DEVELOPING  
MATURE  
STRESSED  
DEGRADED  
RECOVERING

Uma métrica de maturidade pode ser:

Mr=aDr+bRr+cCr+dSr−eVrM\_r= aD\_r+bR\_r+cC\_r+dS\_r-eV\_rMr​=aDr​+bRr​+cCr​+dSr​−eVr​

onde:

* DrD\_rDr​: diversidade;  
* RrR\_rRr​: redundância;  
* CrC\_rCr​: conectividade;  
* SrS\_rSr​: estabilidade;  
* VrV\_rVr​: vulnerabilidade.

A sucessão termina não quando a região fica igual à anterior, mas quando recupera um conjunto mínimo de funções.

---

# **15\. Governança: o DNA não controla cada ação**

No modelo ecológico, o “DNA” versionado do organismo deve conter apenas regras constitucionais:

* espécies permitidas;  
* limites de recurso;  
* formatos de mensagens;  
* invariantes de segurança;  
* regras de nascimento e morte;  
* critérios de confiança;  
* mínimos de diversidade;  
* direitos de acesso;  
* procedimentos de reconfiguração;  
* condições de emergência.

Ele não deve determinar:

* todas as conexões;  
* qual agente executa cada tarefa;  
* quando cada folha cai;  
* toda troca de recursos;  
* cada adaptação local.

Assim, temos:

Plain Text  
DNA → limites e possibilidades  
ambiente → pressão seletiva  
ecóides → ações locais  
ecologia → organização emergente  
MutaCore → proteção dos invariantes  
NCAP → comunicação autenticada  
---

# **16\. Função global do sistema**

Podemos representar a saúde do ecossistema por:

Φ(t)=αP(t)+βR(t)+γD(t)+δC(t)−ηW(t)−ζV(t)\\Phi(t) \= \\alpha P(t) \+ \\beta R(t) \+ \\gamma D(t) \+ \\delta C(t) \- \\eta W(t) \- \\zeta V(t)Φ(t)=αP(t)+βR(t)+γD(t)+δC(t)−ηW(t)−ζV(t)

onde:

* PPP: produtividade útil;  
* RRR: resiliência;  
* DDD: diversidade;  
* CCC: circularidade de recursos;  
* WWW: desperdício;  
* VVV: vulnerabilidade.

O objetivo não é maximizar apenas a produtividade:

max⁡P\\max PmaxP

Isso criaria uma monocultura eficiente e frágil.

O objetivo correto é:

max⁡Φ\\max \\PhimaxΦ

sob restrições de segurança, energia, diversidade e sustentabilidade.

---

# **17\. Protótipo experimental: Sylva P0**

O primeiro protótipo deve ser uma simulação, não uma tentativa imediata de construir uma floresta física.

## **Estrutura mínima**

Plain Text  
1 ambiente  
3 tipos de solo  
4 regiões  
30 a 100 ecóides  
6 espécies funcionais  
1 micélio distribuído  
5 estações operacionais  
4 tipos de perturbação  
1 ledger NCAP  
1 fronteira MutaCore

## **Regiões iniciais**

Plain Text  
REGIÃO SENSORIAL  
coleta sinais e eventos  
   
REGIÃO COGNITIVA  
interpreta, prevê e planeja  
   
REGIÃO DE MEMÓRIA  
conserva experiências e linhagens  
   
REGIÃO METABÓLICA  
distribui recursos e recicla resíduos

## **Experimentos**

### **Experimento 1: vento**

Aumentar progressivamente a carga.

Observar:

* queda de folhas;  
* redução de processos supérfluos;  
* manutenção de funções essenciais;  
* saturação do descarte;  
* recuperação posterior.

### **Experimento 2: perda de região**

Remover toda a região sensorial.

Observar:

* detecção da falha;  
* recrutamento de pioneiros;  
* substituição temporária;  
* regeneração;  
* diferença entre a região antiga e a reconstruída.

### **Experimento 3: seca computacional**

Reduzir CPU, memória e energia.

Observar:

* dormência;  
* migração;  
* substituição de modelos;  
* reciclagem;  
* preservação da função mínima.

### **Experimento 4: praga**

Introduzir agentes que:

* enviem mensagens inválidas;  
* consumam recursos excessivos;  
* produzam resultados contraditórios.

Observar:

* isolamento;  
* prova de comportamento indevido;  
* revogação;  
* regeneração.

### **Experimento 5: mudança climática**

Alterar permanentemente o tipo dominante de tarefa.

Observar:

* desaparecimento gradual de espécies obsoletas;  
* crescimento de novas espécies;  
* alteração das regiões;  
* surgimento de novas conexões.

---

# **18\. Hipóteses científicas verificáveis**

A ideia se torna pesquisa quando gera hipóteses refutáveis.

## **H1: diversidade e resiliência**

> Sistemas com maior diversidade funcional e redundância heterogênea recuperam-se melhor de falhas correlacionadas do que sistemas homogêneos com o mesmo custo total.

## **H2: reciclagem**

> Um subsistema decompositor reduz o crescimento de armazenamento e melhora a reutilização de conhecimento sem comprometer a rastreabilidade.

## **H3: copas adaptativas**

> Campos de influência regulados por sobreposição reduzem congestionamento e preservam especialização melhor que conectividade irrestrita.

## **H4: sucessão**

> A recuperação progressiva por estágios restaura funções essenciais mais rapidamente que a reconstrução monolítica de uma região completa.

## **H5: escalas temporais**

> Separar processos rápidos de um micélio adaptativo lento reduz oscilações e reconfigurações desnecessárias.

## **H6: shedding ecológico**

> Descartar processos de baixo valor durante perturbações preserva melhor as funções críticas que políticas uniformes de redução de carga.

## **H7: ciclos fechados**

> Sistemas que transformam resíduos em memória e componentes reutilizáveis mantêm desempenho durante períodos mais longos com recursos limitados.

---

# **19\. O que há de novo na proposta**

Os elementos individuais não são inteiramente novos:

* sistemas multiagentes;  
* computação autonômica;  
* redes distribuídas;  
* algoritmos evolutivos;  
* tolerância a falhas;  
* arquiteturas inspiradas em ecossistemas;  
* gerenciamento adaptativo de recursos.

A possível originalidade está na integração coerente de cinco camadas:

1. **ecologia funcional**, com espécies, nichos e sucessão;  
2. **metabolismo circular**, com decompositores e reciclagem;  
3. **identidade criptográfica**, para o organismo reconhecer suas partes;  
4. **governança regional**, sem um controlador central;  
5. **fronteira formal de efeitos**, impedindo que a adaptação viole invariantes.

Em forma compacta:

ecologia emergente+identidade verificaˊvel+governanc¸a distribuıˊda+regenerac¸a˜o+seguranc¸a por invariantes\\boxed{ \\text{ecologia emergente} \+ \\text{identidade verificável} \+ \\text{governança distribuída} \+ \\text{regeneração} \+ \\text{segurança por invariantes} }ecologia emergente+identidade verificaˊvel+governanc¸​a distribuıˊda+regenerac¸​a˜o+seguranc¸​a por invariantes​

Esse conjunto é mais interessante que simplesmente “imitar uma floresta”. Ele tenta construir uma **ecologia computacional operacional e auditável**.

---

# **20\. O que foi criado**

Foi criada a concepção de um novo sistema:

## **Sylva: Organismo-Ecossistema Cibernético Regenerativo**

Ele é:

* um sistema dinâmico complexo;  
* formado por agentes heterogêneos;  
* organizado em populações, comunidades e regiões;  
* distribuído e sem controlador central absoluto;  
* capaz de adaptar a utilização de recursos;  
* capaz de descartar processos temporários;  
* capaz de reciclar resíduos digitais;  
* capaz de regenerar regiões;  
* capaz de transportar sementes funcionais;  
* capaz de reconhecer criptograficamente suas partes;  
* protegido por invariantes formais;  
* governado regionalmente;  
* observável por métricas ecológicas.

Sua arquitetura central é:

Plain Text  
Ambiente  
↓  
Ecóides heterogêneos  
↓  
Populações funcionais  
↓  
Regiões especializadas  
↕  
Micélio de integração e reciclagem  
↓  
Governança NCAP  
↓  
Fronteira MutaCore  
↓  
Efeitos físicos e digitais  
---

# **21\. Aplicações possíveis**

## **1\. Organismo cibernético distribuído**

Integração de:

* computadores;  
* smartphones;  
* microcontroladores;  
* sensores;  
* células experimentais;  
* modelos locais;  
* dispositivos de borda.

Cada dispositivo funciona como um ambiente com solo e clima próprios.

## **2\. IA distribuída adaptativa**

Em vez de um único modelo central, diferentes regiões executam:

* percepção;  
* memória;  
* planejamento;  
* validação;  
* recuperação;  
* reciclagem.

## **3\. Redes autônomas resilientes**

Aplicável a:

* monitoramento ambiental;  
* redes rurais;  
* sistemas de emergência;  
* automação distribuída;  
* infraestrutura com conectividade intermitente.

## **4\. Plataforma científica**

O Sylva pode testar experimentalmente relações entre:

* diversidade e resiliência;  
* especialização e eficiência;  
* redundância e custo;  
* reciclagem e longevidade;  
* descentralização e estabilidade;  
* adaptação e segurança.

## **5\. Coordenação de robôs ou dispositivos**

Conjuntos de dispositivos podem formar regiões funcionais temporárias e reorganizar-se após perdas.

## **6\. Esponja Lab**

As células físicas da Esponja Lab podem atuar como produtores sensoriais do ecossistema. Diferentes materiais, sensores ou amostras funcionariam como espécies instrumentais com respostas distintas ao ambiente.

## **7\. Sistema operacional ecológico**

No horizonte mais ousado, a arquitetura pode tornar-se um gerenciador de:

* processos;  
* memória;  
* tarefas;  
* modelos;  
* dispositivos;  
* confiança;  
* energia;

não por filas fixas apenas, mas por uma ecologia regulada.

---

# **Conclusão**

A floresta não deve ser usada somente como aparência ou metáfora. O avanço real está em transformar suas propriedades em mecanismos computacionais:

Plain Text  
diversidade → heterogeneidade funcional  
copas → campos adaptativos de influência  
folhas → processos descartáveis  
frutos → resultados validados  
sementes → capacidades portáveis  
fungos → reciclagem e integração  
solo → recursos computacionais  
clima → regime ambiental duradouro  
estações → modos operacionais  
sucessão → regeneração progressiva  
ciclos → reutilização de recursos  
homeostase → permanência em região viável

O resultado criado é, portanto, **uma arquitetura para um ecossistema computacional regenerativo**, capaz de crescer, especializar-se, perder partes, reciclar estruturas e reconstruir funções, mantendo identidade e segurança.

O próximo desenvolvimento lógico é implementar o **Sylva P0**, inicialmente como simulador acoplado ao NCAP, com ecóides, espécies, recursos, estações, folhas descartáveis, micélio e sucessão regional. Isso permitirá descobrir quais comportamentos realmente emergem, em vez de apenas presumir que a analogia com uma floresta funcionará.

**Como estruturei a ideia:** converti cada elemento da floresta em uma entidade ou dinâmica mensurável, conectei o modelo aos componentes já construídos no seu trabalho e separei claramente inspiração biológica, mecanismo computacional, hipótese científica e aplicação prática.

\=====================================================================

# **Sylva P0**

## **Arquitetura, métricas e programa experimental**

O **Sylva P0** deve ser pequeno o bastante para ser implementado e compreendido, mas rico o suficiente para demonstrar comportamentos genuinamente ecológicos. O objetivo não é simular botanicamente uma floresta. É testar se princípios como diversidade, nicho, reciclagem, descarte adaptativo, sucessão e regeneração produzem vantagens mensuráveis em um sistema distribuído.

> **Objetivo científico do P0:** demonstrar, em simulação reproduzível, que uma comunidade de agentes heterogêneos pode manter funções essenciais, reorganizar recursos e recuperar-se de perturbações por mecanismos locais, sem depender de um controlador operacional central.

---

# **1\. Escopo do Sylva P0**

O P0 terá:

* um ambiente discreto;  
* quatro regiões;  
* três tipos de solo computacional;  
* seis espécies funcionais;  
* entre 30 e 100 ecóides;  
* recursos limitados;  
* comunicação local;  
* identificação por linhagem;  
* tarefas ambientais;  
* folhas descartáveis;  
* decomposição e reciclagem;  
* perturbações programáveis;  
* regeneração por sucessão;  
* métricas globais apenas para observação;  
* integração opcional com o envelope NCAP;  
* fronteira de invariantes inspirada no MutaCore.

O P0 não terá inicialmente:

* linguagem natural;  
* LLM executando decisões;  
* hardware físico;  
* aprendizado profundo;  
* evolução irrestrita de código;  
* blockchain completa;  
* consenso bizantino para toda interação;  
* reprodução autônoma fora do simulador;  
* acesso a efeitos externos reais.

Essa contenção é importante. Primeiro precisamos provar que a dinâmica ecológica funciona.

---

# **2\. Hipótese arquitetural central**

O Sylva é dividido em três planos.

Plain Text  
┌─────────────────────────────────────────────────────────┐  
│ PLANO ECOLÓGICO │  
│ Ecóides, espécies, folhas, recursos, relações e regiões │  
└───────────────────────────┬─────────────────────────────┘  
│ propostas  
▼  
┌─────────────────────────────────────────────────────────┐  
│ PLANO CONSTITUCIONAL │  
│ Invariantes, identidades, políticas e autorização │  
└───────────────────────────┬─────────────────────────────┘  
│ ações autorizadas  
▼  
┌─────────────────────────────────────────────────────────┐  
│ PLANO FÍSICO SIMULADO │  
│ Recursos, topologia, clima, perturbações e efeitos │  
└─────────────────────────────────────────────────────────┘

## **2.1 Plano ecológico**

Decide localmente:

* onde buscar recursos;  
* com quem cooperar;  
* quais folhas manter;  
* quais tarefas aceitar;  
* quando entrar em dormência;  
* quando migrar;  
* quando produzir uma semente;  
* como responder a perturbações.

## **2.2 Plano constitucional**

Decide se uma ação é admissível.

Exemplos:

* um ecóide pode criar quantos descendentes?  
* pode consumir quanta memória?  
* está autorizado a entrar nessa região?  
* sua identidade é válida?  
* pode descartar determinado artefato?  
* a região ainda preserva diversidade mínima?  
* uma mutação proposta ultrapassa limites?

## **2.3 Plano físico simulado**

Aplica os efeitos:

* consumo de CPU;  
* uso de memória;  
* transferência de dados;  
* mudança de região;  
* criação ou morte de ecóides;  
* descarte de folhas;  
* degradação de solo;  
* interrupção de enlaces;  
* surgimento de tarefas.

A separação impede que um agente altere diretamente o ambiente apenas porque decidiu fazê-lo.

---

# **3\. Arquitetura geral**

Plain Text  
┌───────────────────────┐  
│ Motor de Cenários │  
│ clima e perturbações │  
└───────────┬───────────┘  
│  
▼  
┌───────────────────────────────────────────────────────────────┐  
│ MUNDO SYLVA │  
│ │  
│ ┌─────────────┐ corredores ┌─────────────┐ │  
│ │ Sensorial │◄─────────────►│ Cognitiva │ │  
│ │ produtores │ │ consumidores│ │  
│ └──────┬──────┘ └──────┬──────┘ │  
│ │ │ │  
│ │ ┌─────────────┐ │ │  
│ └──────►│ Micélio │◄──────┘ │  
│ │ mutualistas │ │  
│ ┌──────►│ decompositor│◄──────┐ │  
│ │ └─────────────┘ │ │  
│ ┌──────┴──────┐ ┌──────┴──────┐ │  
│ │ Memória │◄─────────────►│ Metabólica │ │  
│ │ sementes │ │ recursos │ │  
│ └─────────────┘ └─────────────┘ │  
└─────────────────────────────┬─────────────────────────────────┘  
│ propostas de efeito  
▼  
┌────────────────────────┐  
│ Fronteira MutaCore │  
│ invariantes e limites │  
└────────────┬───────────┘  
│  
▼  
┌────────────────────────┐  
│ Gateway do simulador │  
│ efeitos autorizados │  
└────────────┬───────────┘  
│  
▼  
┌────────────────────────┐  
│ Ledger e observador │  
│ eventos e métricas │  
└────────────────────────┘  
---

# **4\. Regiões iniciais**

## **4.1 Região sensorial**

Responsável por converter sinais ambientais em observações.

Espécies predominantes:

* produtores;  
* pioneiros;  
* defensores de entrada.

Recursos predominantes:

* largura de banda;  
* energia;  
* canais de sensores;  
* memória temporária.

Funções:

* amostragem;  
* filtragem;  
* detecção de alteração;  
* criação de eventos;  
* redução de ruído;  
* classificação preliminar.

Falha típica:

Plain Text  
perda de observabilidade

Função essencial:

Fsensorial=produzir observac¸o˜es vaˊlidas acima de uma taxa mıˊnimaF\_{\\text{sensorial}}= \\text{produzir observações válidas acima de uma taxa mínima}Fsensorial​=produzir observac¸​o˜es vaˊlidas acima de uma taxa mıˊnima

---

## **4.2 Região cognitiva**

Transforma observações em inferências, planos ou decisões.

Espécies predominantes:

* consumidores;  
* mutualistas;  
* defensores.

Recursos predominantes:

* CPU;  
* GPU simulada;  
* memória de trabalho;  
* informações da região de memória.

Funções:

* integração de eventos;  
* previsão;  
* classificação;  
* planejamento;  
* avaliação de alternativas;  
* produção de frutos.

Falha típica:

Plain Text  
incapacidade de transformar observações em resultados úteis  
\`\`

Função essencial:

Fcognitiva=responder a tarefas crıˊticas dentro do prazoF\_{\\text{cognitiva}}= \\text{responder a tarefas críticas dentro do prazo}Fcognitiva​=responder a tarefas crıˊticas dentro do prazo

---

## **4.3 Região de memória**

Mantém experiências, sementes, linhagens e artefatos.

Espécies predominantes:

* decompositores;  
* mutualistas;  
* defensores.

Recursos predominantes:

* armazenamento;  
* índices;  
* caches;  
* cópias redundantes.

Funções:

* preservação de conhecimento;  
* deduplicação;  
* restauração;  
* armazenamento de sementes;  
* registro de ancestralidade;  
* retenção de evidências;  
* consolidação de experiências.

Falha típica:

Plain Text  
perda, corrupção ou saturação da memória

Função essencial:

Fmemoˊria=recuperar artefatos crıˊticos com integridade verificaˊvelF\_{\\text{memória}}= \\text{recuperar artefatos críticos com integridade verificável}Fmemoˊria​=recuperar artefatos crıˊticos com integridade verificaˊvel

---

## **4.4 Região metabólica**

Controla a circulação de recursos, sem comandar os agentes.

Espécies predominantes:

* decompositores;  
* mutualistas;  
* pioneiros.

Recursos predominantes:

* energia;  
* CPU global simulada;  
* memória livre;  
* filas;  
* orçamento de comunicação.

Funções:

* contabilização de recursos;  
* reaproveitamento;  
* balanceamento local;  
* detecção de desperdício;  
* recolhimento de resíduos;  
* dormência;  
* reativação.

Falha típica:

Plain Text  
exaustão de recursos ou acúmulo de resíduos

Função essencial:

Fmetaboˊlica=manter recursos crıˊticos acima do limite mıˊnimoF\_{\\text{metabólica}}= \\text{manter recursos críticos acima do limite mínimo}Fmetaboˊlica​=manter recursos crıˊticos acima do limite mıˊnimo

---

# **5\. Modelo do ambiente**

O ambiente será representado por um grafo dinâmico:

G(t)=(V,E(t))G(t)=\\left(V,E(t)\\right)G(t)=(V,E(t))

onde:

* VVV é o conjunto de localidades;  
* E(t)E(t)E(t) é o conjunto de conexões disponíveis;  
* cada localidade possui um solo;  
* cada aresta possui custo, capacidade e confiabilidade.

## **5.1 Estado de uma localidade**

Lk(t)=(Ck,Mk,Nk,Ek,Sk,Pk)L\_k(t)= \\left( C\_k, M\_k, N\_k, E\_k, S\_k, P\_k \\right)Lk​(t)=(Ck​,Mk​,Nk​,Ek​,Sk​,Pk​)

* CkC\_kCk​: capacidade computacional;  
* MkM\_kMk​: memória disponível;  
* NkN\_kNk​: capacidade de rede;  
* EkE\_kEk​: energia;  
* SkS\_kSk​: tipo de solo;  
* PkP\_kPk​: pressão ambiental.

## **5.2 Tipos de solo**

### **Solo rico**

* CPU alta;  
* memória alta;  
* energia estável;  
* custo de manutenção elevado;  
* adequado para consumidores especializados.

### **Solo intermediário**

* capacidade moderada;  
* conectividade razoável;  
* adequado para produtores, mutualistas e memória.

### **Solo raso**

* pouca memória;  
* baixa energia;  
* conectividade intermitente;  
* adequado para pioneiros e produtores simples.

Cada espécie tem uma curva de aptidão:

A(τ,S)∈\[0,1\]A(\\tau,S)\\in\[0,1\]A(τ,S)∈\[0,1\]

Aptidão baixa não impede totalmente a presença, mas aumenta seu custo metabólico.

---

# **6\. Modelo dos ecóides**

## **6.1 Estado individual**

Plain Text  
EcoidState  
├── ecoid\_id  
├── species  
├── lineage\_id  
├── generation  
├── region\_id  
├── location\_id  
├── lifecycle\_state  
├── health  
├── energy  
├── memory\_usage  
├── compute\_usage  
├── reputation  
├── capabilities  
├── tolerances  
├── leaves  
├── relationships  
├── local\_memory  
├── policy\_version  
└── last\_event\_clock

## **6.2 Estados do ciclo de vida**

Plain Text  
SEED  
GERMINATING  
ACTIVE  
STRESSED  
DORMANT  
DEGRADED  
QUARANTINED  
DECOMPOSING  
DEAD

Transições principais:

Plain Text  
SEED → GERMINATING → ACTIVE  
   
ACTIVE → STRESSED  
STRESSED → ACTIVE  
STRESSED → DORMANT  
STRESSED → DEGRADED  
   
DEGRADED → ACTIVE  
DEGRADED → QUARANTINED  
DEGRADED → DECOMPOSING  
   
DORMANT → ACTIVE  
DORMANT → DECOMPOSING  
   
QUARANTINED → ACTIVE  
QUARANTINED → DECOMPOSING  
   
DECOMPOSING → DEAD

## **6.3 Energia individual**

ei(t+1)=ei(t)+Ii(t)−Ci(t)−Mi(t)−Ti(t)e\_i(t+1) \= e\_i(t) \+ I\_i(t) \- C\_i(t) \- M\_i(t) \- T\_i(t)ei​(t+1)=ei​(t)+Ii​(t)−Ci​(t)−Mi​(t)−Ti​(t)

onde:

* IiI\_iIi​: energia ou orçamento recebido;  
* CiC\_iCi​: custo de computação;  
* MiM\_iMi​: manutenção;  
* TiT\_iTi​: transporte e comunicação.

Se:

ei\<Estresse\_i\<E\_{\\text{stress}}ei​\<Estress​

o ecóide entra em `STRESSED`.

Se:

ei\<Edormante\_i\<E\_{\\text{dormant}}ei​\<Edormant​

ele entra em `DORMANT`, desde que a dormência não viole uma função essencial.

---

# **7\. Espécies funcionais**

## **7.1 Produtor**

Plain Text  
Entrada ambiental → observação → recurso informacional

Capacidades:

* amostrar;  
* filtrar;  
* comprimir;  
* publicar observações.

Limitação:

* não toma decisões globais.

## **7.2 Consumidor**

Plain Text  
observações \+ memória \+ recurso → resposta

Capacidades:

* classificar;  
* prever;  
* planejar;  
* produzir frutos.

Limitação:

* alto consumo energético.

## **7.3 Decompositor**

Plain Text  
resíduo → avaliação → partes reutilizáveis \+ descarte final

Capacidades:

* deduplicar;  
* comprimir;  
* extrair padrões;  
* liberar armazenamento;  
* formar húmus digital.

## **7.4 Mutualista**

Plain Text  
recurso da região A ↔ recurso da região B

Capacidades:

* traduzir;  
* rotear;  
* sincronizar;  
* redistribuir;  
* criar corredores.

## **7.5 Defensor**

Plain Text  
evento → verificação → aceitação, limitação ou quarentena

Capacidades:

* verificar identidade;  
* detectar desvios;  
* limitar consumo;  
* produzir evidências;  
* revogar permissões.

## **7.6 Pioneiro**

Plain Text  
área degradada → inspeção → ocupação mínima → recrutamento

Capacidades:

* sobreviver com poucos recursos;  
* mapear;  
* criar conexões temporárias;  
* transportar sementes.

---

# **8\. Folhas e descarte adaptativo**

Cada ecóide pode manter várias folhas operacionais.

Plain Text  
Leaf  
├── leaf\_id  
├── owner\_id  
├── task\_type  
├── created\_at  
├── last\_used\_at  
├── utility  
├── criticality  
├── maintenance\_cost  
├── wind\_sensitivity  
├── state  
└── payload\_reference

## **8.1 Pressão de descarte**

Zℓ(t)=αW(t)sℓ+βaℓ+γcℓ−δuℓ−ϵkℓZ\_\\ell(t)= \\alpha W(t)s\_\\ell+ \\beta a\_\\ell+ \\gamma c\_\\ell- \\delta u\_\\ell- \\epsilon k\_\\ellZℓ​(t)=αW(t)sℓ​+βaℓ​+γcℓ​−δuℓ​−ϵkℓ​

onde:

* W(t)W(t)W(t): intensidade da perturbação;  
* sℓs\_\\ellsℓ​: sensibilidade;  
* aℓa\_\\ellaℓ​: idade normalizada;  
* cℓc\_\\ellcℓ​: custo;  
* uℓu\_\\elluℓ​: utilidade;  
* kℓk\_\\ellkℓ​: criticidade.

A folha cai quando:

Zℓ(t)\>θℓZ\_\\ell(t)\>\\theta\_\\ellZℓ​(t)\>θℓ​

## **8.2 Segurança do descarte**

Uma folha crítica não pode cair se sua remoção fizer:

R(f)\<Rmin⁡(f)R(f)\<R\_{\\min}(f)R(f)\<Rmin​(f)

onde R(f)R(f)R(f) é a redundância da função correspondente.

O descarte deve passar pela fronteira de invariantes.

---

# **9\. Recursos e metabolismo**

O P0 utilizará cinco recursos:

R(t)=\[renergy,rcpu,rmemory,rbandwidth,rknowledge\]R(t)= \\left\[ r\_{\\text{energy}}, r\_{\\text{cpu}}, r\_{\\text{memory}}, r\_{\\text{bandwidth}}, r\_{\\text{knowledge}} \\right\]R(t)=\[renergy​,rcpu​,rmemory​,rbandwidth​,rknowledge​\]

## **9.1 Conservação contábil**

Para cada recurso material simulado:

Rtotal=Rfree+Rallocated+Rreserved+RwasteR\_{\\text{total}} \= R\_{\\text{free}} \+ R\_{\\text{allocated}} \+ R\_{\\text{reserved}} \+ R\_{\\text{waste}}Rtotal​=Rfree​+Rallocated​+Rreserved​+Rwaste​

Toda alteração deve produzir um evento contábil.

## **9.2 Conhecimento não é conservado como energia**

Conhecimento pode ser:

* copiado;  
* transformado;  
* degradado;  
* contradito;  
* deduplicado.

Logo, será contabilizado por proveniência e qualidade, não por simples conservação quantitativa.

## **9.3 Resíduo digital**

Todo objeto descartado passa para:

Plain Text  
WASTE\_PENDING

O decompositor decide entre:

Plain Text  
REUSE  
COMPRESS  
ARCHIVE  
LEARN  
DESTROY

A destruição definitiva exige:

* fim do período de retenção;  
* ausência de referência ativa;  
* ausência de obrigação de auditoria;  
* verificação de que não é a última cópia crítica.

---

# **10\. Micélio digital**

O micélio será uma sobreposição de comunicação lenta.

## **Componentes**

Plain Text  
MycelialNode  
├── resource\_summary  
├── missing\_capabilities  
├── available\_seeds  
├── degradation\_signals  
├── waste\_inventory  
├── neighbor\_digest  
└── last\_sync\_clock

## **Funções**

1. publicar resumos de recursos;  
2. comparar inventários;  
3. localizar artefatos ausentes;  
4. transportar sementes;  
5. detectar degradação;  
6. redistribuir resíduos;  
7. sugerir corredores;  
8. manter cópias de recuperação.

## **Regra temporal**

O ciclo ecológico rápido ocorre a cada passo.

O micélio atualiza a cada KKK passos:

tmiceˊlio=Ktecoloˊgicot\_{\\text{micélio}}=K t\_{\\text{ecológico}}tmiceˊlio​=Ktecoloˊgico​

Configuração inicial:

Plain Text  
1 passo ecológico \= 1 tick  
1 ciclo micelial \= 10 ticks  
1 avaliação regional \= 25 ticks  
1 transição sazonal \= 200 ticks

Isso reduz reações excessivas a variações passageiras.

---

# **11\. Motor de tarefas**

O ambiente gera tarefas:

Plain Text  
Task  
├── task\_id  
├── task\_type  
├── origin  
├── required\_capabilities  
├── priority  
├── deadline  
├── reward  
├── resource\_budget  
├── quality\_threshold  
└── critical

## **Tipos iniciais**

* `OBSERVE`;  
* `CLASSIFY`;  
* `PREDICT`;  
* `PLAN`;  
* `RETRIEVE`;  
* `REPAIR`;  
* `RECYCLE`;  
* `DEFEND`.

Uma tarefa pode exigir uma cadeia ecológica:

Plain Text  
produtor  
↓ observação  
mutualista  
↓ transporte  
consumidor  
↓ resultado  
defensor  
↓ validação  
memória  
↓ preservação  
decompositor  
↓ reciclagem dos temporários  
---

# **12\. Decisão local**

Cada ecóide seleciona ações por utilidade limitada:

Ui(a)=w1Bi(a)−w2Ci(a)−w3Ri(a)+w4Mi(a)+w5Hi(a)U\_i(a)= w\_1B\_i(a) \-w\_2C\_i(a) \-w\_3R\_i(a) \+w\_4M\_i(a) \+w\_5H\_i(a)Ui​(a)=w1​Bi​(a)−w2​Ci​(a)−w3​Ri​(a)+w4​Mi​(a)+w5​Hi​(a)

* Bi(a)B\_i(a)Bi​(a): benefício local;  
* Ci(a)C\_i(a)Ci​(a): custo;  
* Ri(a)R\_i(a)Ri​(a): risco;  
* Mi(a)M\_i(a)Mi​(a): benefício mutualista;  
* Hi(a)H\_i(a)Hi​(a): contribuição para a saúde regional.

A ação candidata é:

ai⋆=arg⁡max⁡a∈AiUi(a)a\_i^\\star=\\arg\\max\_{a\\in A\_i} U\_i(a)ai⋆​=arga∈Ai​max​Ui​(a)

Isso não autoriza automaticamente sua execução. A ação ainda passa pela fronteira constitucional.

## **Ações iniciais**

Plain Text  
ACCEPT\_TASK  
REJECT\_TASK  
CREATE\_LEAF  
DROP\_LEAF  
SEND\_RESOURCE  
REQUEST\_RESOURCE  
MIGRATE  
ENTER\_DORMANCY  
WAKE  
CREATE\_SEED  
GERMINATE  
FORM\_RELATION  
BREAK\_RELATION  
QUARANTINE  
DECOMPOSE  
---

# **13\. Fronteira de invariantes**

## **13.1 Invariantes individuais**

### **Energia não negativa**

ei(t)≥0e\_i(t)\\geq0ei​(t)≥0

### **Recurso local limitado**

ri(t)≤rmax⁡(Li)r\_i(t)\\leq r\_{\\max}(L\_i)ri​(t)≤rmax​(Li​)

### **Identidade válida**

Toda ação persistente deve estar associada a uma identidade e política vigentes.

### **Reprodução limitada**

Nchildren(i,Δt)≤Bmax⁡N\_{\\text{children}}(i,\\Delta t) \\leq B\_{\\max}Nchildren​(i,Δt)≤Bmax​

---

## **13.2 Invariantes regionais**

### **Funções essenciais**

Rr(f)≥Rmin⁡(f)R\_r(f)\\geq R\_{\\min}(f)Rr​(f)≥Rmin​(f)

para cada função crítica fff.

### **Diversidade mínima**

Dr≥Dmin⁡D\_r\\geq D\_{\\min}Dr​≥Dmin​

quando os recursos disponíveis permitirem.

### **Reserva operacional**

Er≥EreserveE\_r\\geq E\_{\\text{reserve}}Er​≥Ereserve​

### **Saturação controlada**

Mused≤Mmax⁡M\_{\\text{used}}\\leq M\_{\\max}Mused​≤Mmax​

---

## **13.3 Invariantes globais**

* nenhuma identidade revogada pode emitir efeito;  
* nenhum recurso pode ser criado contabilmente do nada;  
* nenhuma última cópia crítica pode ser decomposta;  
* toda alteração estrutural deve ser registrada;  
* toda região crítica deve ter substituição funcional possível;  
* o observador não pode modificar o mundo;  
* o motor de métricas não participa das decisões ecológicas;  
* falha de validação resulta em rejeição ou recuperação conservadora.

---

# **14\. Arquitetura de módulos de software**

Plain Text  
sylva-p0/  
├── sylva-domain  
├── sylva-world  
├── sylva-soil  
├── sylva-ecoid  
├── sylva-species  
├── sylva-leaf  
├── sylva-resource  
├── sylva-task  
├── sylva-relation  
├── sylva-mycelium  
├── sylva-decomposer  
├── sylva-succession  
├── sylva-season  
├── sylva-disturbance  
├── sylva-policy  
├── sylva-invariant  
├── sylva-gateway  
├── sylva-ledger  
├── sylva-metrics  
├── sylva-experiment  
├── sylva-runtime  
├── sylva-ncap  
└── sylva-cli

## **Dependências principais**

Plain Text  
sylva-domain  
├── sylva-world  
├── sylva-ecoid  
├── sylva-resource  
├── sylva-task  
└── sylva-policy  
   
sylva-ecoid  
├── sylva-species  
├── sylva-leaf  
└── sylva-relation  
   
sylva-runtime  
├── sylva-world  
├── sylva-ecoid  
├── sylva-mycelium  
├── sylva-season  
├── sylva-disturbance  
├── sylva-invariant  
├── sylva-gateway  
├── sylva-ledger  
└── sylva-metrics  
   
sylva-experiment  
├── sylva-runtime  
└── sylva-metrics  
---

# **15\. Ciclo de execução**

Cada tick do simulador executa:

Plain Text  
1\. Atualizar ambiente  
2\. Gerar tarefas e perturbações  
3\. Entregar percepções locais  
4\. Atualizar estado dos ecóides  
5\. Calcular propostas locais  
6\. Validar propostas na fronteira  
7\. Resolver conflitos de recursos  
8\. Aplicar efeitos autorizados  
9\. Atualizar folhas  
10\. Processar resíduos  
11\. Atualizar relações  
12\. Executar micélio, se agendado  
13\. Avaliar sucessão regional  
14\. Verificar invariantes  
15\. Registrar eventos  
16\. Calcular métricas

Ordem conceitual:

Perceber→Propor→Verificar→Aplicar→Medir\\text{Perceber} \\rightarrow \\text{Propor} \\rightarrow \\text{Verificar} \\rightarrow \\text{Aplicar} \\rightarrow \\text{Medir}Perceber→Propor→Verificar→Aplicar→Medir

---

# **16\. Métricas do Sylva P0**

As métricas devem ser divididas em sete famílias.

---

## **16.1 Produtividade**

### **Taxa de conclusão**

TCR=Ntarefas concluıˊdasNtarefas recebidasTCR= \\frac{N\_{\\text{tarefas concluídas}}} {N\_{\\text{tarefas recebidas}}}TCR=Ntarefas recebidas​Ntarefas concluıˊdas​​

Separar por:

* prioridade;  
* região;  
* tipo;  
* criticidade.

### **Qualidade média**

Q=1N∑j=1NqjQ= \\frac{1}{N} \\sum\_{j=1}^{N}q\_jQ=N1​j=1∑N​qj​

### **Cumprimento de prazo**

DCR=Nconcluıˊdas no prazoNconcluıˊdasDCR= \\frac{N\_{\\text{concluídas no prazo}}} {N\_{\\text{concluídas}}}DCR=Nconcluıˊdas​Nconcluıˊdas no prazo​​

### **Produtividade por recurso**

PR=utilidade total produzidarecursos consumidosP\_R= \\frac{\\text{utilidade total produzida}} {\\text{recursos consumidos}}PR​=recursos consumidosutilidade total produzida​

### **Produção útil líquida**

NUP=Uproduzida−Cmanutenc¸a˜o−Crecuperac¸a˜o−Ccoordenac¸a˜oNUP= U\_{\\text{produzida}} \- C\_{\\text{manutenção}} \- C\_{\\text{recuperação}} \- C\_{\\text{coordenação}}NUP=Uproduzida​−Cmanutenc¸​a˜o​−Crecuperac¸​a˜o​−Ccoordenac¸​a˜o​

---

## **16.2 Diversidade**

### **Diversidade de Shannon**

DH=−∑k=1mpkln⁡pkD\_H= \-\\sum\_{k=1}^{m}p\_k\\ln p\_kDH​=−k=1∑m​pk​lnpk​

### **Riqueza funcional**

DF=\#{espeˊcies funcionais ativas}D\_F= \\\#\\{\\text{espécies funcionais ativas}\\}DF​=\#{espeˊcies funcionais ativas}

### **Equitabilidade**

J=DHln⁡mJ= \\frac{D\_H}{\\ln m}J=lnmDH​​

### **Diversidade regional média**

Dregional=1∣R∣∑r∈RDH(r)D\_{\\text{regional}} \= \\frac{1}{|R|} \\sum\_{r\\in R}D\_H(r)Dregional​=∣R∣1​r∈R∑​DH​(r)

### **Dissimilaridade entre regiões**

Pode ser medida pela distância entre os vetores de composição:

Δrs=12∑k∣pr,k−ps,k∣\\Delta\_{rs} \= \\frac{1}{2} \\sum\_k |p\_{r,k}-p\_{s,k}|Δrs​=21​k∑​∣pr,k​−ps,k​∣

Valor baixo indica regiões muito parecidas. Valor alto indica especialização.

---

## **16.3 Redundância e robustez**

### **Redundância funcional**

RF(f)=\#{i:f∈capabilities(i)}RF(f)= \\\#\\{i:f\\in capabilities(i)\\}RF(f)=\#{i:f∈capabilities(i)}

### **Redundância regional**

RR(f)=\#{r:r possui f}RR(f)= \\\#\\{r:r\\text{ possui }f\\}RR(f)=\#{r:r possui f}

### **Redundância heterogênea**

RH(f)=\#{implementac¸o˜es distintas de f}RH(f)= \\\#\\{\\text{implementações distintas de }f\\}RH(f)=\#{implementac¸​o˜es distintas de f}

### **Ponto único de falha**

SPOF=\#{f:RF(f)=1}SPOF= \\\#\\{f:RF(f)=1\\}SPOF=\#{f:RF(f)=1}

### **Cobertura substitutiva**

SC=\#func¸o˜es crıˊticas com substituto\#func¸o˜es crıˊticasSC= \\frac{ \\\#\\text{funções críticas com substituto} }{ \\\#\\text{funções críticas} }SC=\#func¸​o˜es crıˊticas\#func¸​o˜es crıˊticas com substituto​

---

## **16.4 Resiliência**

### **Queda máxima de desempenho**

MD=P0−Pmin⁡P0MD= \\frac{P\_0-P\_{\\min}}{P\_0}MD=P0​P0​−Pmin​​

* P0P\_0P0​: desempenho antes da perturbação;  
* Pmin⁡P\_{\\min}Pmin​: menor desempenho observado.

### **Tempo de recuperação**

TR=min⁡{t\>td:P(t)≥ηP0}−tdT\_R= \\min\\{t\>t\_d:P(t)\\geq\\eta P\_0\\}-t\_dTR​=min{t\>td​:P(t)≥ηP0​}−td​

Inicialmente:

η=0,90\\eta=0{,}90η=0,90

### **Integral de perda**

L=∫tdtfmax⁡(0,P0−P(t)) dtL= \\int\_{t\_d}^{t\_f} \\max(0,P\_0-P(t))\\,dtL=∫td​tf​​max(0,P0​−P(t))dt

Em simulação discreta:

L=∑t=tdtfmax⁡(0,P0−P(t))L= \\sum\_{t=t\_d}^{t\_f} \\max(0,P\_0-P(t))L=t=td​∑tf​​max(0,P0​−P(t))

### **Fração recuperada**

FR=Pfinal−Pmin⁡P0−Pmin⁡FR= \\frac{P\_{\\text{final}}-P\_{\\min}} {P\_0-P\_{\\min}}FR=P0​−Pmin​Pfinal​−Pmin​​

### **Persistência funcional**

PF=ticks com func¸o˜es essenciais disponıˊveistotal de ticksPF= \\frac{ \\text{ticks com funções essenciais disponíveis} }{ \\text{total de ticks} }PF=total de ticksticks com func¸​o˜es essenciais disponıˊveis​

---

## **16.5 Circularidade e decomposição**

### **Taxa de reciclagem**

TR=WreutilizadoWgeradoTR= \\frac{W\_{\\text{reutilizado}}} {W\_{\\text{gerado}}}TR=Wgerado​Wreutilizado​​

### **Taxa de recuperação de conhecimento**

RKR=Kextraıˊdo de resıˊduos e reutilizadoKdescartado inicialmenteRKR= \\frac{ K\_{\\text{extraído de resíduos e reutilizado}} }{ K\_{\\text{descartado inicialmente}} }RKR=Kdescartado inicialmente​Kextraıˊdo de resıˊduos e reutilizado​​

### **Crescimento líquido de armazenamento**

GS=S(tf)−S(t0)G\_S= S(t\_f)-S(t\_0)GS​=S(tf​)−S(t0​)

### **Eficiência do decompositor**

ED=espac¸o liberado+λ conhecimento recuperadocusto do decompositorED= \\frac{ \\text{espaço liberado}+ \\lambda\\text{ conhecimento recuperado} }{ \\text{custo do decompositor} }ED=custo do decompositorespac¸​o liberado+λ conhecimento recuperado​

### **Idade média dos resíduos**

AW=1∣W∣∑w∈W(tatual−tcriac¸a˜o)AW= \\frac{1}{|W|} \\sum\_{w\\in W} (t\_{\\text{atual}}-t\_{\\text{criação}})AW=∣W∣1​w∈W∑​(tatual​−tcriac¸​a˜o​)

### **Destruição incorreta**

ID=\#{artefatos necessaˊrios destruıˊdos}ID= \\\#\\{\\text{artefatos necessários destruídos}\\}ID=\#{artefatos necessaˊrios destruıˊdos}

Para um experimento ser considerado seguro:

ID=0ID=0ID=0

---

## **16.6 Estabilidade**

### **Variância da população**

VN=Var⁡(N(t))V\_N= \\operatorname{Var}(N(t))VN​=Var(N(t))

### **Taxa de reorganização**

CR=mudanc¸as estruturaisticksCR= \\frac{ \\text{mudanças estruturais} }{ \\text{ticks} }CR=ticksmudanc¸​as estruturais​

### **Migração excessiva**

MR=Nmigrac¸o˜esNecoˊides×TMR= \\frac{ N\_{\\text{migrações}} }{ N\_{\\text{ecóides}}\\times T }MR=Necoˊides​×TNmigrac¸​o˜es​​

### **Oscilação regional**

Contagem de transições repetitivas, como:

Plain Text  
MATURE → STRESSED → MATURE → STRESSED

### **Custo de coordenação**

CC=recursos usados em coordenac¸a˜orecursos totais consumidosCC= \\frac{ \\text{recursos usados em coordenação} }{ \\text{recursos totais consumidos} }CC=recursos totais consumidosrecursos usados em coordenac¸​a˜o​

### **Entropia de alocação**

Mede se o recurso muda continuamente de proprietário sem produzir trabalho útil.

---

## **16.7 Segurança e governança**

### **Taxa de rejeição**

RRJ=Npropostas rejeitadasNpropostasRRJ= \\frac{ N\_{\\text{propostas rejeitadas}} }{ N\_{\\text{propostas}} }RRJ=Npropostas​Npropostas rejeitadas​​

### **Falsos bloqueios**

FB=Nac¸o˜es seguras rejeitadasNac¸o˜es seguras propostasFB= \\frac{ N\_{\\text{ações seguras rejeitadas}} }{ N\_{\\text{ações seguras propostas}} }FB=Nac¸​o˜es seguras propostas​Nac¸​o˜es seguras rejeitadas​​

### **Violações evitadas**

VA=\#{ac¸o˜es inseguras bloqueadas}VA= \\\#\\{\\text{ações inseguras bloqueadas}\\}VA=\#{ac¸​o˜es inseguras bloqueadas}

### **Violações efetivadas**

VE=\#{efeitos que violaram invariantes}VE= \\\#\\{\\text{efeitos que violaram invariantes}\\}VE=\#{efeitos que violaram invariantes}

Critério obrigatório:

VE=0VE=0VE=0

nos cenários cobertos pelo modelo.

### **Latência de autorização**

LA=tefeito−tpropostaLA= t\_{\\text{efeito}}-t\_{\\text{proposta}}LA=tefeito​−tproposta​

### **Eventos sem proveniência**

EP=\#{eventos sem identidade ou linhagem vaˊlida}EP= \\\#\\{\\text{eventos sem identidade ou linhagem válida}\\}EP=\#{eventos sem identidade ou linhagem vaˊlida}

Critério obrigatório:

EP=0EP=0EP=0

---

# **17\. Índice composto de saúde**

Um índice composto é útil para visualização, mas não deve substituir as métricas individuais.

Normalizamos cada componente no intervalo \[0,1\]\[0,1\]\[0,1\]:

H=wPP+wRR+wDD+wCC+wSS+wQQ−wWW−wVVH= w\_P P+ w\_R R+ w\_D D+ w\_C C+ w\_S S+ w\_Q Q \- w\_W W \- w\_V VH=wP​P+wR​R+wD​D+wC​C+wS​S+wQ​Q−wW​W−wV​V

Proposta inicial:

Plain Text  
produtividade 0,20  
resiliência 0,25  
diversidade 0,10  
circularidade 0,10  
estabilidade 0,10  
qualidade 0,15  
desperdício 0,05  
violações 0,05

No entanto, uma violação crítica não pode ser compensada por produtividade alta. Portanto:

VE\>0⇒Hoperacional=0VE\>0 \\Rightarrow H\_{\\text{operacional}}=0VE\>0⇒Hoperacional​=0

Isso evita um sistema “muito produtivo”, mas inseguro.

---

# **18\. Registro experimental**

Cada execução deve gerar:

Plain Text  
ExperimentRun  
├── experiment\_id  
├── run\_id  
├── seed  
├── configuration\_digest  
├── policy\_digest  
├── scenario  
├── treatment  
├── replicate  
├── started\_at  
├── completed\_at  
├── time\_series  
├── events  
├── final\_state\_digest  
├── invariant\_report  
└── metrics\_summary

A semente pseudoaleatória deve ser registrada para permitir reprodução.

Cada experimento deve ter:

* grupo controle;  
* grupo experimental;  
* múltiplas sementes;  
* mesma carga de tarefas;  
* mesmo orçamento inicial;  
* mesma sequência de perturbações;  
* comparação estatística.

---

# **19\. Experimento E0: calibração**

## **Pergunta**

O sistema permanece estável sem perturbações?

## **Configuração**

* 50 ecóides;  
* quatro regiões;  
* recursos suficientes;  
* tarefas constantes;  
* sem falhas;  
* 2.000 ticks.

## **Variáveis observadas**

* população;  
* produtividade;  
* diversidade;  
* custo de coordenação;  
* uso de recursos;  
* descarte de folhas;  
* resíduos;  
* violações.

## **Critérios**

* nenhuma violação;  
* nenhuma explosão populacional;  
* nenhuma extinção funcional;  
* recursos dentro dos limites;  
* produtividade estabilizada;  
* custo de coordenação abaixo de 20%;  
* ausência de oscilação crescente.

## **Finalidade**

Encontrar uma linha de base antes dos testes adversariais.

---

# **20\. Experimento E1: vento e queda de folhas**

## **Hipótese**

O descarte sensível à utilidade mantém funções críticas melhor que descarte aleatório ou redução uniforme.

## **Tratamentos**

### **Controle A: sem descarte**

Todos os processos são mantidos.

### **Controle B: descarte aleatório**

Folhas são descartadas sem considerar utilidade.

### **Controle C: descarte por idade**

As folhas mais antigas caem primeiro.

### **Sylva**

Descarte por pressão:

Zℓ(t)=αWs+βa+γc−δu−ϵkZ\_\\ell(t)= \\alpha Ws+ \\beta a+ \\gamma c- \\delta u- \\epsilon kZℓ​(t)=αWs+βa+γc−δu−ϵk

## **Perturbação**

Plain Text  
ticks 0–300 vento 0,1  
ticks 301–500 vento cresce até 0,9  
ticks 501–700 vento 0,9  
ticks 701–900 vento diminui até 0,1  
ticks 901–1200 vento 0,1

## **Métricas**

* quantidade de folhas descartadas;  
* funções críticas preservadas;  
* produtividade;  
* consumo de memória;  
* latência;  
* integral de perda;  
* tempo de recuperação;  
* descarte incorreto.

## **Resultado esperado**

No Sylva:

* folhas pouco úteis caem primeiro;  
* a taxa de queda desacelera quando o estoque vulnerável diminui;  
* folhas críticas permanecem;  
* o sistema recupera gradualmente processos depois do vento.

---

# **21\. Experimento E2: diversidade contra monocultura**

## **Hipótese**

Diversidade funcional e heterogeneidade de implementação melhoram resistência a falhas correlacionadas.

## **Tratamentos**

### **Monocultura**

Cada função possui várias cópias da mesma implementação.

### **Diversidade superficial**

Existem espécies diferentes, mas todas dependem da mesma base.

### **Diversidade profunda**

As funções críticas possuem implementações e linhagens independentes.

## **Perturbação**

Introduzir uma falha que afete uma linhagem específica.

Exemplo:

Plain Text  
todos os consumidores da linhagem C-A passam a produzir erro

## **Métricas**

* queda máxima;  
* persistência funcional;  
* tempo de recuperação;  
* redundância heterogênea;  
* custo em estado normal;  
* qualidade após a falha.

## **Resultado esperado**

A monocultura pode ser ligeiramente mais eficiente antes da falha, mas apresentar perda muito maior quando a falha correlacionada ocorre.

---

# **22\. Experimento E3: perda de região e sucessão**

## **Hipótese**

A recuperação por sucessão restaura funções essenciais mais cedo que a reconstrução monolítica.

## **Tratamentos**

### **Restauração monolítica**

A região só volta quando todos os componentes forem restaurados.

### **Cópia de snapshot**

A última configuração conhecida é recriada.

### **Sucessão Sylva**

Plain Text  
BARE  
→ COLONIZING  
→ PIONEER  
→ DEVELOPING  
→ MATURE

## **Perturbação**

No tick 500:

* remover 90% dos ecóides de uma região;  
* excluir recursos locais temporários;  
* manter apenas sementes externas;  
* interromper parte das conexões.

## **Métricas**

* tempo até a primeira função essencial;  
* tempo até 50%, 90% e 100% da capacidade;  
* custo total de recuperação;  
* diversidade pós-recuperação;  
* semelhança com a região original;  
* número de falhas durante a reconstrução.

## **Resultado esperado**

A sucessão deve restaurar rapidamente uma capacidade mínima, mesmo que a maturidade completa demore mais.

---

# **23\. Experimento E4: seca de recursos**

## **Hipótese**

Dormência, migração e redução seletiva mantêm maior persistência funcional que limitação uniforme.

## **Perturbação**

Reduzir progressivamente:

* energia em 70%;  
* CPU em 50%;  
* memória em 40%;  
* largura de banda em 80%.

Depois restaurar os recursos gradualmente.

## **Tratamentos**

* redução uniforme;  
* prioridade fixa;  
* Sylva adaptativo.

## **Métricas**

* tarefas críticas concluídas;  
* energia residual;  
* ecóides dormentes;  
* ecóides mortos;  
* migrações;  
* folhas descartadas;  
* tempo de despertar;  
* qualidade média;  
* custo de recuperação.

## **Resultado esperado**

O Sylva deve sacrificar produtividade não essencial para preservar funções indispensáveis.

---

# **24\. Experimento E5: micélio e anti-entropia**

## **Hipótese**

Um micélio lento, baseado em resumos e diferenças, reduz tráfego e melhora a recuperação sem provocar reconfiguração excessiva.

## **Tratamentos**

### **Sem micélio**

Cada região conhece apenas seu estado local.

### **Sincronização completa**

Todo o inventário é transferido periodicamente.

### **Micélio diferencial**

São trocados:

* resumos;  
* digests;  
* identificadores ausentes;  
* somente artefatos necessários.

## **Perturbação**

* particionar duas regiões por 300 ticks;  
* permitir evolução local;  
* reconectar;  
* introduzir resíduos e sementes diferentes em cada lado.

## **Métricas**

* bytes simulados transferidos;  
* tempo até convergência;  
* conflitos detectados;  
* artefatos duplicados;  
* conhecimento recuperado;  
* custo de coordenação;  
* divergência residual.

## **Resultado esperado**

O micélio diferencial deve aproximar-se da completude da sincronização integral usando menos comunicação.

---

# **25\. Experimento E6: decompositores**

## **Hipótese**

Decompositores aumentam longevidade operacional e reutilização sem destruir informação necessária.

## **Tratamentos**

* sem decompositor;  
* limpeza por idade;  
* decompositor Sylva.

## **Carga**

Produzir continuamente:

* logs;  
* folhas antigas;  
* resultados intermediários;  
* modelos degradados;  
* mensagens expiradas;  
* artefatos duplicados.

## **Métricas**

* crescimento de armazenamento;  
* taxa de reciclagem;  
* conhecimento reutilizado;  
* custo do decompositor;  
* falhas de recuperação;  
* destruição incorreta;  
* tempo até saturação.

## **Critério crítico**

ID=0ID=0ID=0

O decompositor não pode destruir a última cópia de um artefato necessário.

---

# **26\. Experimento E7: praga ou comportamento adversarial**

## **Hipótese**

Identidade, limitação local e defesa regional contêm agentes adversariais sem paralisar todo o ecossistema.

## **Agentes adversariais**

* consumidor de recursos;  
* emissor de mensagens inválidas;  
* agente que falsifica capacidade;  
* agente que produz resultados contraditórios;  
* agente que replica folhas excessivamente;  
* agente que tenta atravessar regiões sem autorização.

## **Tratamentos**

* confiança implícita;  
* defesa central;  
* defensores distribuídos com fronteira constitucional.

## **Métricas**

* tempo de detecção;  
* tempo de contenção;  
* recursos perdidos;  
* regiões afetadas;  
* falsos positivos;  
* funções interrompidas;  
* ações adversariais bloqueadas;  
* violações efetivadas.

## **Critério**

A praga pode degradar produtividade, mas não deve atravessar a fronteira de efeitos nem provocar violação constitucional.

---

# **27\. Experimento E8: copas adaptativas**

## **Hipótese**

Copas adaptativas reduzem congestionamento sem isolar excessivamente os ecóides.

## **Tratamentos**

* comunicação global;  
* raio fixo;  
* copas adaptativas.

## **Lei adaptativa**

ρi(t+1)=clip⁡\[ρi+αDi−βCi−γOi\]\\rho\_i(t+1) \= \\operatorname{clip} \\left\[ \\rho\_i+ \\alpha D\_i- \\beta C\_i- \\gamma O\_i \\right\]ρi​(t+1)=clip\[ρi​+αDi​−βCi​−γOi​\]

## **Métricas**

* sobreposição média;  
* latência;  
* mensagens por tarefa;  
* componentes desconectados;  
* custo de coordenação;  
* produtividade;  
* diversidade de vizinhança;  
* cobertura funcional.

## **Resultado esperado**

A comunicação global terá alto custo. O raio fixo poderá falhar em diferentes densidades. As copas adaptativas devem equilibrar conexão e interferência.

---

# **28\. Experimento E9: mudança climática**

## **Hipótese**

Mudanças lentas de clima devem alterar a composição do ecossistema sem provocar reorganizações bruscas a cada oscilação.

## **Etapas**

### **Clima inicial**

Predomínio de tarefas sensoriais simples.

### **Transição**

Aumentam gradualmente tarefas cognitivas e de memória.

### **Novo clima**

Predomínio de planejamento, recuperação e integração.

## **Métricas**

* alteração da composição de espécies;  
* tempo de adaptação;  
* extinções;  
* surgimento de novas linhagens;  
* produtividade durante a transição;  
* taxa de reorganização;  
* retenção de capacidades antigas;  
* estabilidade.

## **Critério**

O sistema deve adaptar sua composição sem perder completamente as capacidades exigidas pelo clima anterior.

---

# **29\. Experimento E10: ablação arquitetural**

O experimento de ablação é essencial para descobrir quais componentes realmente ajudam.

Executar o Sylva removendo, separadamente:

1. micélio;  
2. decompositores;  
3. diversidade;  
4. folhas descartáveis;  
5. dormência;  
6. sucessão;  
7. copas adaptativas;  
8. fronteira de invariantes;  
9. memória de linhagem;  
10. defensores.

Comparar:

ΔMk=Mcompleto−Msem componente k\\Delta M\_k= M\_{\\text{completo}}- M\_{\\text{sem componente }k}ΔMk​=Mcompleto​−Msem componente k​

Isso evita atribuir benefícios ao conjunto sem saber qual mecanismo os provocou.

---

# **30\. Desenho estatístico**

## **Repetições**

Para cada configuração:

Plain Text  
mínimo exploratório: 30 execuções  
preferível: 50 execuções  
robusto: 100 execuções

Cada execução utiliza uma semente diferente.

## **Comparação pareada**

A mesma semente deve ser usada entre tratamentos correspondentes:

Plain Text  
semente 1001 → controle e Sylva  
semente 1002 → controle e Sylva  
semente 1003 → controle e Sylva

Assim, ambos recebem a mesma sequência ambiental.

## **Relatórios**

Para cada métrica:

* média;  
* mediana;  
* desvio-padrão;  
* intervalo de confiança;  
* percentis 5, 25, 75 e 95;  
* pior caso;  
* tamanho do efeito;  
* distribuição por semente.

Não devemos depender apenas da média. Sistemas complexos podem apresentar poucas falhas catastróficas escondidas por muitas execuções normais.

---

# **31\. Critérios de sucesso do P0**

O Sylva P0 pode ser considerado bem-sucedido se demonstrar simultaneamente:

## **Segurança**

* zero violações efetivadas nos cenários cobertos;  
* zero destruições incorretas;  
* zero eventos persistentes sem identidade;  
* reprodução e consumo sempre limitados.

## **Ecologia operacional**

* coexistência estável de várias espécies;  
* diferenciação regional;  
* circulação de recursos;  
* reciclagem mensurável;  
* descarte seletivo de folhas;  
* sucessão após perda regional.

## **Resiliência**

* preservação das funções essenciais durante perturbações moderadas;  
* recuperação observável após perturbações severas;  
* desempenho superior a pelo menos dois controles simples;  
* ausência de dependência de um único agente operacional.

## **Cientificidade**

* execuções reproduzíveis;  
* configurações versionadas;  
* métricas claramente definidas;  
* hipóteses refutáveis;  
* ablações;  
* resultados negativos preservados.

---

# **32\. Ordem recomendada de implementação**

## **Marco P0.1: mundo determinístico**

* grafo ambiental;  
* regiões;  
* solos;  
* recursos;  
* ticks;  
* ledger;  
* sementes reproduzíveis.

## **Marco P0.2: ecóides e tarefas**

* ciclo de vida;  
* espécies;  
* capacidades;  
* tarefas;  
* decisões locais.

## **Marco P0.3: metabolismo**

* energia;  
* CPU;  
* memória;  
* largura de banda;  
* reservas;  
* dormência.

## **Marco P0.4: folhas e vento**

* folhas;  
* pressão de descarte;  
* invariantes de criticidade;  
* experimento E1.

## **Marco P0.5: decomposição**

* resíduos;  
* decompositores;  
* reciclagem;  
* experimento E6.

## **Marco P0.6: micélio**

* resumos;  
* anti-entropia;  
* sementes;  
* experimento E5.

## **Marco P0.7: sucessão**

* estados regionais;  
* pioneiros;  
* recolonização;  
* experimento E3.

## **Marco P0.8: defesa**

* identidades;  
* políticas;  
* quarentena;  
* agentes adversariais;  
* experimento E7.

## **Marco P0.9: campanha experimental**

* E0 a E10;  
* repetições;  
* análise;  
* relatório científico.

---

# **33\. Resultado arquitetural**

O Sylva P0 fica definido como:

> **Um simulador de ecossistema computacional distribuído, composto por agentes heterogêneos e limitados, que ocupam regiões, executam funções, consomem e reciclam recursos, mantêm relações locais, descartam estruturas temporárias, entram em dormência, transportam sementes e regeneram regiões por sucessão, sob uma fronteira constitucional de invariantes.**

A principal pergunta que o P0 deverá responder não é se conseguimos fazer um programa “parecer uma floresta”.

A pergunta correta é:

Mecanismos ecoloˊgicos aumentam resilieˆncia, longevidade e adaptac¸a˜osem gerar custo ou instabilidade excessivos?\\boxed{ \\text{Mecanismos ecológicos aumentam resiliência, longevidade e adaptação} \\atop \\text{sem gerar custo ou instabilidade excessivos?} }sem gerar custo ou instabilidade excessivos?Mecanismos ecoloˊgicos aumentam resilieˆncia, longevidade e adaptac¸​a˜o​​

Com a arquitetura e os experimentos definidos acima, essa pergunta deixa de ser apenas filosófica e passa a ser **mensurável, refutável e implementável**.

\==================================================================

# **Sylva P0**

## **Plano de implementação, esquema de dados e APIs**

O Sylva P0 deve ser construído como um simulador determinístico e orientado a eventos, mantendo separação rigorosa entre **decisão ecológica**, **autorização constitucional** e **aplicação de efeitos**. Essa separação permite aproveitar o trabalho anterior com NCAP, MutaCore, identidades, anti-entropia e governança regional sem transformar o simulador em um conjunto excessivamente acoplado.

A arquitetura será implementada inicialmente em **Rust**, com persistência em **SQLite**, eventos serializados em **JSON/CBOR**, API administrativa HTTP e interfaces internas fortemente tipadas.

---

# **1\. Objetivo de implementação**

O primeiro produto executável deverá ser capaz de:

1. criar um mundo reproduzível;  
2. configurar regiões, solos e recursos;  
3. germinar ecóides de espécies diferentes;  
4. gerar e distribuir tarefas;  
5. executar decisões locais;  
6. validar propostas contra invariantes;  
7. consumir e transferir recursos;  
8. criar e descartar folhas;  
9. produzir e decompor resíduos;  
10. sincronizar regiões pelo micélio;  
11. aplicar perturbações;  
12. executar sucessão regional;  
13. medir produtividade, diversidade, resiliência e circularidade;  
14. reproduzir experimentos por semente;  
15. exportar resultados comparáveis.

---

# **2\. Princípios obrigatórios**

## **2.1 Determinismo reproduzível**

Uma execução deve ser identificada por:

Plain Text  
configuração  
\+ política  
\+ versão do simulador  
\+ semente pseudoaleatória  
\+ sequência de intervenções  
\`\`

A mesma combinação deve produzir o mesmo resultado lógico.

Temporizadores de parede, concorrência não determinística e identificadores aleatórios externos não devem participar da lógica central.

---

## **2.2 Escrita exclusivamente pelo gateway**

Nenhum agente modifica diretamente:

* recursos;  
* população;  
* localização;  
* folhas;  
* relações;  
* tarefas;  
* resíduos;  
* estado regional.

O fluxo obrigatório será:

Plain Text  
percepção  
↓  
proposta  
↓  
validação  
↓  
reserva  
↓  
efeito  
↓  
registro  
---

## **2.3 Observador sem autoridade**

Métricas, dashboards e exportadores podem ler o mundo, mas não alterá-lo.

Plain Text  
Simulador → eventos → métricas

Nunca:

Plain Text  
Métricas → decisão ecológica

Experimentadores poderão intervir somente pelo motor de cenários, produzindo eventos explícitos e auditáveis.

---

## **2.4 Estado derivado de eventos e snapshots**

O ledger de eventos será a origem histórica. Snapshots serão usados para:

* reinicialização rápida;  
* bifurcação de experimentos;  
* comparação entre tratamentos;  
* auditoria;  
* recuperação após falhas.

---

## **2.5 Extensibilidade sem mutação irrestrita**

Novas espécies serão implementadas como módulos registrados. O P0 não permitirá que um ecóide introduza código arbitrário durante a execução.

Uma “mutação” no P0 significa alteração limitada de parâmetros:

Plain Text  
tolerância  
preferência  
limiar  
peso de decisão  
sensibilidade  
orçamento

Não significa reescrever o simulador.

---

# **3\. Arquitetura de execução**

Plain Text  
┌───────────────────────────────────────────────────────────┐  
│ API e CLI │  
│ criar mundo, iniciar experimento, consultar, exportar │  
└────────────────────────────┬──────────────────────────────┘  
│ comandos  
▼  
┌───────────────────────────────────────────────────────────┐  
│ Experiment Manager │  
│ tratamentos, sementes, réplicas, cenários e checkpoints │  
└────────────────────────────┬──────────────────────────────┘  
│  
▼  
┌───────────────────────────────────────────────────────────┐  
│ Runtime determinístico │  
│ agenda ticks, fases e sistemas │  
├───────────────────────────────────────────────────────────┤  
│ Ambiente │ Tarefas │ Ecóides │ Folhas │ Micélio │  
│ Recursos │ Resíduos│ Estações│ Sucessão│ Defesa │  
└────────────────────────────┬──────────────────────────────┘  
│ propostas  
▼  
┌───────────────────────────────────────────────────────────┐  
│ Fronteira constitucional │  
│ política → obrigações → verificação → decisão │  
└────────────────────────────┬──────────────────────────────┘  
│ comandos autorizados  
▼  
┌───────────────────────────────────────────────────────────┐  
│ Gateway transacional │  
│ reserva recursos → aplica efeitos → registra eventos │  
└────────────────────────────┬──────────────────────────────┘  
│  
┌──────────────┴──────────────┐  
▼ ▼  
┌────────────────────────┐ ┌──────────────────────────┐  
│ SQLite │ │ Barramento de eventos │  
│ estado, ledger, métrica │ │ NCAP e assinantes locais │  
└────────────────────────┘ └──────────────────────────┘  
---

# **4\. Estrutura do workspace**

Plain Text  
sylva-p0/  
├── Cargo.toml  
├── rust-toolchain.toml  
├── README.md  
├── config/  
│ ├── worlds/  
│ ├── policies/  
│ ├── species/  
│ └── experiments/  
├── migrations/  
├── schemas/  
│ ├── json/  
│ ├── ncap/  
│ └── openapi/  
├── crates/  
│ ├── sylva-domain/  
│ ├── sylva-clock/  
│ ├── sylva-world/  
│ ├── sylva-soil/  
│ ├── sylva-resource/  
│ ├── sylva-ecoid/  
│ ├── sylva-species/  
│ ├── sylva-leaf/  
│ ├── sylva-task/  
│ ├── sylva-relation/  
│ ├── sylva-waste/  
│ ├── sylva-mycelium/  
│ ├── sylva-season/  
│ ├── sylva-disturbance/  
│ ├── sylva-succession/  
│ ├── sylva-policy/  
│ ├── sylva-invariant/  
│ ├── sylva-gateway/  
│ ├── sylva-ledger/  
│ ├── sylva-store-sqlite/  
│ ├── sylva-metrics/  
│ ├── sylva-experiment/  
│ ├── sylva-runtime/  
│ ├── sylva-ncap/  
│ ├── sylva-api/  
│ └── sylva-cli/  
├── tests/  
│ ├── integration/  
│ ├── invariants/  
│ ├── experiments/  
│ └── recovery/  
└── docs/  
├── architecture.md  
├── data-model.md  
├── api.md  
├── experiments.md  
└── invariants.md  
---

# **5\. Plano de implementação**

## **Fase 0: fundação e contratos**

### **Objetivo**

Estabilizar os tipos centrais antes da dinâmica ecológica.

### **Implementar**

* IDs tipados;  
* relógio lógico de ticks;  
* unidades de recursos;  
* estados e enumerações;  
* serialização determinística;  
* erros de domínio;  
* configuração versionada;  
* gerador pseudoaleatório controlado;  
* hashing canônico;  
* eventos básicos.

### **Entregáveis**

Plain Text  
sylva-domain  
sylva-clock  
schemas/json  
config/worlds/minimal.json

### **Critério de saída**

* objetos serializados de modo determinístico;  
* mesma semente produz mesma sequência;  
* IDs de categorias diferentes não podem ser confundidos;  
* valores de recursos não podem ser negativos.

---

## **Fase 1: mundo, regiões, solos e topologia**

### **Implementar**

* mundos;  
* localidades;  
* regiões;  
* tipos de solo;  
* enlaces;  
* capacidade de enlace;  
* confiabilidade;  
* distância ecológica;  
* inventários de recursos;  
* calendário de ticks.

### **Primeiro cenário**

Plain Text  
4 regiões  
12 localidades  
3 tipos de solo  
16 enlaces  
5 recursos

### **Critério de saída**

O simulador deve conseguir:

1. carregar um mundo JSON;  
2. validar sua topologia;  
3. avançar ticks;  
4. atualizar recursos;  
5. produzir snapshot;  
6. restaurar o snapshot;  
7. obter o mesmo digest final.

---

## **Fase 2: ecóides e espécies**

### **Implementar**

* ecóides;  
* ciclo de vida;  
* linhagens;  
* capacidades;  
* tolerâncias;  
* seis espécies;  
* percepção local;  
* seleção de ação;  
* orçamentos individuais.

### **Estratégia inicial**

As espécies serão implementadas como políticas determinísticas, não como redes neurais.

### **Critério de saída**

* cada espécie reage de forma diferente ao mesmo ambiente;  
* ecóides não enxergam o estado global;  
* um ecóide só propõe ações permitidas por suas capacidades;  
* morte, dormência e germinação são registradas.

---

## **Fase 3: tarefas e cadeias funcionais**

### **Implementar**

* geração de tarefas;  
* anúncio;  
* aceitação;  
* delegação;  
* execução;  
* validação;  
* conclusão;  
* expiração;  
* cadeia de contribuições;  
* frutos.

### **Critério de saída**

Uma tarefa `CLASSIFY` deve poder seguir:

Plain Text  
produtor → mutualista → consumidor → defensor → memória  
 

Toda contribuição deverá conservar autoria, linhagem e custo.

---

## **Fase 4: fronteira constitucional e gateway**

### **Implementar**

* propostas de ação;  
* obrigações;  
* verificador;  
* política versionada;  
* decisão;  
* reserva atômica de recursos;  
* gateway;  
* recibos de efeito;  
* recuperação conservadora.

### **Estados de proposta**

Plain Text  
PROPOSED  
VALIDATING  
AUTHORIZED  
REJECTED  
RESERVED  
APPLIED  
FAILED  
ROLLED\_BACK  
EXPIRED

### **Critério de saída**

Nenhum teste poderá alterar o mundo sem passar por `EffectGateway`.

---

## **Fase 5: folhas e perturbação de vento**

### **Implementar**

* folhas;  
* utilidade;  
* criticidade;  
* custo;  
* idade;  
* sensibilidade;  
* pressão de abscisão;  
* descarte seguro;  
* regeneração de folhas.

### **Experimento liberado**

Plain Text  
E1: vento e queda de folhas

### **Critério de saída**

* descarte preferencial de folhas pouco úteis;  
* preservação de redundância mínima;  
* saturação natural da queda;  
* regeneração após redução do vento.

---

## **Fase 6: resíduos e decompositores**

### **Implementar**

* classificação de resíduos;  
* inventário;  
* retenção;  
* deduplicação;  
* compressão;  
* arquivamento;  
* extração de conhecimento;  
* destruição segura;  
* húmus digital.

### **Estados do resíduo**

Plain Text  
PENDING  
ANALYZING  
REUSABLE  
ARCHIVED  
RECYCLED  
DESTROYABLE  
DESTROYED  
QUARANTINED  
\`\`

### **Experimento liberado**

Plain Text  
E6: decompositores

### **Critério de saída**

* nenhuma última cópia crítica destruída;  
* rastreabilidade entre original e material recuperado;  
* armazenamento cresce menos que no grupo sem decompositor.

---

## **Fase 7: micélio e anti-entropia**

### **Implementar**

* nó micelial;  
* resumo de recursos;  
* digest de inventário;  
* comparação;  
* paginação;  
* transferência diferencial;  
* sementes;  
* detecção de conflito;  
* reconciliação após partição.

### **Experimento liberado**

Plain Text  
E5: micélio e anti-entropia

### **Critério de saída**

O micélio deverá convergir para o mesmo inventário funcional que a sincronização completa, usando menos transferência.

---

## **Fase 8: sucessão regional**

### **Implementar**

* avaliação da saúde regional;  
* degradação;  
* estados de sucessão;  
* colonização;  
* pioneiros;  
* recrutamento;  
* restauração de função mínima;  
* recuperação de maturidade.

### **Experimento liberado**

Plain Text  
E3: perda de região e sucessão

### **Critério de saída**

A sucessão deve restaurar pelo menos uma função essencial antes da reconstrução monolítica completa.

---

## **Fase 9: estações e mudança climática**

### **Implementar**

* estado climático;  
* estação operacional;  
* transições graduais;  
* memória climática;  
* diferenciação entre perturbação e clima;  
* adaptação da composição.

### **Experimentos liberados**

Plain Text  
E4: seca  
E9: mudança climática

### **Critério de saída**

Oscilações curtas não podem causar reconfiguração estrutural completa.

---

## **Fase 10: defesa e integração NCAP**

### **Implementar**

* identidade Ed25519;  
* envelope NCAP;  
* políticas de membros;  
* quarentena;  
* revogação;  
* limitação de taxa;  
* evidências;  
* mensagens adversariais simuladas.

### **Experimento liberado**

Plain Text  
E7: praga e comportamento adversarial

### **Critério de saída**

Ações inválidas podem consumir orçamento limitado de verificação, mas não devem produzir efeitos no mundo.

---

## **Fase 11: métricas e campanha experimental**

### **Implementar**

* agregações incrementais;  
* séries temporais;  
* replicações pareadas;  
* checkpoints;  
* exportação CSV e JSON;  
* comparação entre tratamentos;  
* relatório de invariantes;  
* E0 a E10.

### **Critério de saída**

Cada resultado deve ser reproduzível por:

Plain Text  
experiment\_id  
run\_id  
seed  
configuration\_digest  
policy\_digest  
simulator\_version  
---

# **6\. Modelo conceitual de dados**

Plain Text  
World  
├── Region  
│ ├── Location  
│ │ ├── SoilProfile  
│ │ ├── ResourceAccount  
│ │ └── Ecoid  
│ ├── FunctionalRequirement  
│ └── SuccessionState  
├── Link  
├── ClimateState  
├── SeasonState  
└── ExperimentRun  
   
Ecoid  
├── SpeciesDefinition  
├── Lineage  
├── Capability  
├── Leaf  
├── Relationship  
├── ResourceAccount  
└── LocalMemory  
   
Task  
├── Requirement  
├── Assignment  
├── Contribution  
└── Fruit  
   
Waste  
├── SourceArtifact  
├── DecompositionJob  
└── RecoveredMaterial  
   
ActionProposal  
├── Obligation  
├── InvariantVerdict  
└── EffectReceipt  
   
Event  
├── LogicalClock  
├── ActorIdentity  
└── Payload  
   
Experiment  
├── Treatment  
├── Run  
├── Intervention  
├── MetricSample  
└── InvariantReport  
\`\`  
---

# **7\. Convenções do banco**

## **Identificadores**

Todos os IDs serão strings imutáveis com prefixos:

Plain Text  
world\_  
region\_  
location\_  
ecoid\_  
lineage\_  
leaf\_  
task\_  
fruit\_  
waste\_  
proposal\_  
effect\_  
event\_  
experiment\_  
run\_  
snapshot\_

## **Timestamps**

O simulador usa `tick BIGINT`. Datas reais servem apenas para auditoria externa.

## **Valores numéricos**

Recursos usarão inteiros escalados:

Plain Text  
1 unidade lógica \= 1.000 microunidades

Evita-se usar `REAL` na lógica de conservação.

## **JSON**

Campos extensíveis usam JSON canônico, mas entidades centrais permanecem normalizadas.

---

# **8\. Esquema SQL principal**

## **8.1 Mundos e topologia**

SQL  
CREATE TABLE worlds (  
world\_id TEXT PRIMARY KEY,  
name TEXT NOT NULL,  
schema\_version INTEGER NOT NULL,  
seed INTEGER NOT NULL,  
current\_tick INTEGER NOT NULL DEFAULT 0,  
state TEXT NOT NULL  
CHECK (state IN ('CREATED', 'RUNNING', 'PAUSED', 'COMPLETED', 'FAILED')),  
config\_json TEXT NOT NULL,  
config\_digest TEXT NOT NULL,  
created\_at TEXT NOT NULL,  
updated\_at TEXT NOT NULL  
);  
   
CREATE TABLE regions (  
region\_id TEXT PRIMARY KEY,  
world\_id TEXT NOT NULL REFERENCES worlds(world\_id),  
name TEXT NOT NULL,  
region\_type TEXT NOT NULL,  
succession\_state TEXT NOT NULL  
CHECK (  
succession\_state IN (  
'BARE',  
'COLONIZING',  
'PIONEER',  
'DEVELOPING',  
'MATURE',  
'STRESSED',  
'DEGRADED',  
'RECOVERING'  
)  
),  
maturity\_micro INTEGER NOT NULL DEFAULT 0,  
policy\_version INTEGER NOT NULL,  
version INTEGER NOT NULL DEFAULT 1,  
UNIQUE (world\_id, name)  
);  
   
CREATE TABLE soil\_profiles (  
soil\_id TEXT PRIMARY KEY,  
world\_id TEXT NOT NULL REFERENCES worlds(world\_id),  
soil\_type TEXT NOT NULL  
CHECK (soil\_type IN ('RICH', 'INTERMEDIATE', 'SHALLOW', 'DEGRADED', 'TOXIC')),  
compute\_capacity INTEGER NOT NULL CHECK (compute\_capacity \>= 0),  
memory\_capacity INTEGER NOT NULL CHECK (memory\_capacity \>= 0),  
energy\_capacity INTEGER NOT NULL CHECK (energy\_capacity \>= 0),  
bandwidth\_capacity INTEGER NOT NULL CHECK (bandwidth\_capacity \>= 0),  
reliability\_micro INTEGER NOT NULL  
CHECK (reliability\_micro BETWEEN 0 AND 1000000),  
attributes\_json TEXT NOT NULL DEFAULT '{}'  
);  
   
CREATE TABLE locations (  
location\_id TEXT PRIMARY KEY,  
world\_id TEXT NOT NULL REFERENCES worlds(world\_id),  
region\_id TEXT NOT NULL REFERENCES regions(region\_id),  
soil\_id TEXT NOT NULL REFERENCES soil\_profiles(soil\_id),  
name TEXT NOT NULL,  
elevation INTEGER NOT NULL DEFAULT 0,  
pressure\_micro INTEGER NOT NULL DEFAULT 0,  
status TEXT NOT NULL  
CHECK (status IN ('ACTIVE', 'STRESSED', 'ISOLATED', 'FAILED')),  
version INTEGER NOT NULL DEFAULT 1,  
UNIQUE (world\_id, name)  
);  
   
CREATE TABLE links (  
link\_id TEXT PRIMARY KEY,  
world\_id TEXT NOT NULL REFERENCES worlds(world\_id),  
source\_location\_id TEXT NOT NULL REFERENCES locations(location\_id),  
target\_location\_id TEXT NOT NULL REFERENCES locations(location\_id),  
latency\_ticks INTEGER NOT NULL CHECK (latency\_ticks \>= 0),  
capacity INTEGER NOT NULL CHECK (capacity \>= 0),  
reliability\_micro INTEGER NOT NULL  
CHECK (reliability\_micro BETWEEN 0 AND 1000000),  
trust\_cost\_micro INTEGER NOT NULL DEFAULT 0,  
semantic\_cost\_micro INTEGER NOT NULL DEFAULT 0,  
status TEXT NOT NULL  
CHECK (status IN ('ACTIVE', 'DEGRADED', 'PARTITIONED', 'FAILED')),  
bidirectional INTEGER NOT NULL CHECK (bidirectional IN (0, 1)),  
version INTEGER NOT NULL DEFAULT 1  
);  
---

## **8.2 Ecóides, espécies e linhagens**

SQL  
CREATE TABLE species\_definitions (  
species\_id TEXT PRIMARY KEY,  
name TEXT NOT NULL UNIQUE,  
species\_type TEXT NOT NULL  
CHECK (  
species\_type IN (  
'PRODUCER',  
'CONSUMER',  
'DECOMPOSER',  
'MUTUALIST',  
'DEFENDER',  
'PIONEER'  
)  
),  
implementation TEXT NOT NULL,  
config\_json TEXT NOT NULL,  
config\_digest TEXT NOT NULL,  
version INTEGER NOT NULL,  
enabled INTEGER NOT NULL CHECK (enabled IN (0, 1))  
);  
   
CREATE TABLE lineages (  
lineage\_id TEXT PRIMARY KEY,  
parent\_lineage\_id TEXT REFERENCES lineages(lineage\_id),  
species\_id TEXT NOT NULL REFERENCES species\_definitions(species\_id),  
generation INTEGER NOT NULL CHECK (generation \>= 0),  
genome\_json TEXT NOT NULL,  
genome\_digest TEXT NOT NULL,  
created\_tick INTEGER NOT NULL,  
retired\_tick INTEGER  
);  
   
CREATE TABLE ecoids (  
ecoid\_id TEXT PRIMARY KEY,  
world\_id TEXT NOT NULL REFERENCES worlds(world\_id),  
species\_id TEXT NOT NULL REFERENCES species\_definitions(species\_id),  
lineage\_id TEXT NOT NULL REFERENCES lineages(lineage\_id),  
region\_id TEXT NOT NULL REFERENCES regions(region\_id),  
location\_id TEXT NOT NULL REFERENCES locations(location\_id),  
generation INTEGER NOT NULL CHECK (generation \>= 0),  
lifecycle\_state TEXT NOT NULL  
CHECK (  
lifecycle\_state IN (  
'SEED',  
'GERMINATING',  
'ACTIVE',  
'STRESSED',  
'DORMANT',  
'DEGRADED',  
'QUARANTINED',  
'DECOMPOSING',  
'DEAD'  
)  
),  
health\_micro INTEGER NOT NULL  
CHECK (health\_micro BETWEEN 0 AND 1000000),  
reputation\_micro INTEGER NOT NULL  
CHECK (reputation\_micro BETWEEN 0 AND 1000000),  
policy\_version INTEGER NOT NULL,  
event\_clock INTEGER NOT NULL DEFAULT 0,  
born\_tick INTEGER NOT NULL,  
died\_tick INTEGER,  
version INTEGER NOT NULL DEFAULT 1  
);  
   
CREATE TABLE capabilities (  
capability\_id TEXT PRIMARY KEY,  
name TEXT NOT NULL UNIQUE,  
capability\_type TEXT NOT NULL,  
critical INTEGER NOT NULL CHECK (critical IN (0, 1)),  
schema\_json TEXT NOT NULL DEFAULT '{}'  
);  
   
CREATE TABLE ecoid\_capabilities (  
ecoid\_id TEXT NOT NULL REFERENCES ecoids(ecoid\_id),  
capability\_id TEXT NOT NULL REFERENCES capabilities(capability\_id),  
quality\_micro INTEGER NOT NULL  
CHECK (quality\_micro BETWEEN 0 AND 1000000),  
capacity INTEGER NOT NULL CHECK (capacity \>= 0),  
state TEXT NOT NULL  
CHECK (state IN ('AVAILABLE', 'BUSY', 'DEGRADED', 'DISABLED')),  
PRIMARY KEY (ecoid\_id, capability\_id)  
);

## **8.3 Recursos**

SQL  
CREATE TABLE resource\_accounts (  
account\_id TEXT PRIMARY KEY,  
world\_id TEXT NOT NULL REFERENCES worlds(world\_id),  
owner\_type TEXT NOT NULL  
CHECK (owner\_type IN ('WORLD', 'REGION', 'LOCATION', 'ECOID', 'TASK', 'RESERVE')),  
owner\_id TEXT NOT NULL,  
resource\_type TEXT NOT NULL  
CHECK (  
resource\_type IN (  
'ENERGY',  
'COMPUTE',  
'MEMORY',  
'BANDWIDTH',  
'KNOWLEDGE'  
)  
),  
available INTEGER NOT NULL CHECK (available \>= 0),  
reserved INTEGER NOT NULL CHECK (reserved \>= 0),  
allocated INTEGER NOT NULL CHECK (allocated \>= 0),  
waste INTEGER NOT NULL CHECK (waste \>= 0),  
capacity INTEGER NOT NULL CHECK (capacity \>= 0),  
version INTEGER NOT NULL DEFAULT 1,  
UNIQUE (world\_id, owner\_type, owner\_id, resource\_type),  
CHECK (available \+ reserved \+ allocated \+ waste \<= capacity)  
);  
   
CREATE TABLE resource\_transactions (  
transaction\_id TEXT PRIMARY KEY,  
world\_id TEXT NOT NULL REFERENCES worlds(world\_id),  
tick INTEGER NOT NULL,  
resource\_type TEXT NOT NULL,  
source\_account\_id TEXT REFERENCES resource\_accounts(account\_id),  
target\_account\_id TEXT REFERENCES resource\_accounts(account\_id),  
amount INTEGER NOT NULL CHECK (amount \> 0),  
reason TEXT NOT NULL,  
proposal\_id TEXT,  
effect\_id TEXT,  
state TEXT NOT NULL  
CHECK (state IN ('RESERVED', 'COMMITTED', 'REVERSED', 'REJECTED')),  
created\_at TEXT NOT NULL  
);  
 

A conservação contábil deverá ser verificada dentro da mesma transação do efeito.

---

## **8.4 Folhas**

SQL  
CREATE TABLE leaves (  
leaf\_id TEXT PRIMARY KEY,  
world\_id TEXT NOT NULL REFERENCES worlds(world\_id),  
owner\_ecoid\_id TEXT NOT NULL REFERENCES ecoids(ecoid\_id),  
task\_id TEXT,  
leaf\_type TEXT NOT NULL,  
state TEXT NOT NULL  
CHECK (state IN ('BUD', 'ACTIVE', 'STRESSED', 'SHEDDING', 'DROPPED', 'RECYCLED')),  
utility\_micro INTEGER NOT NULL  
CHECK (utility\_micro BETWEEN 0 AND 1000000),  
criticality\_micro INTEGER NOT NULL  
CHECK (criticality\_micro BETWEEN 0 AND 1000000),  
maintenance\_cost INTEGER NOT NULL CHECK (maintenance\_cost \>= 0),  
wind\_sensitivity\_micro INTEGER NOT NULL  
CHECK (wind\_sensitivity\_micro BETWEEN 0 AND 1000000),  
created\_tick INTEGER NOT NULL,  
last\_used\_tick INTEGER,  
dropped\_tick INTEGER,  
payload\_ref TEXT,  
version INTEGER NOT NULL DEFAULT 1  
);  
   
CREATE INDEX idx\_leaves\_owner\_state  
ON leaves(owner\_ecoid\_id, state);  
   
CREATE INDEX idx\_leaves\_task  
ON leaves(task\_id);  
---

## **8.5 Tarefas, contribuições e frutos**

SQL  
CREATE TABLE tasks (  
task\_id TEXT PRIMARY KEY,  
world\_id TEXT NOT NULL REFERENCES worlds(world\_id),  
origin\_region\_id TEXT NOT NULL REFERENCES regions(region\_id),  
task\_type TEXT NOT NULL  
CHECK (  
task\_type IN (  
'OBSERVE',  
'CLASSIFY',  
'PREDICT',  
'PLAN',  
'RETRIEVE',  
'REPAIR',  
'RECYCLE',  
'DEFEND'  
)  
),  
priority INTEGER NOT NULL,  
critical INTEGER NOT NULL CHECK (critical IN (0, 1)),  
state TEXT NOT NULL  
CHECK (  
state IN (  
'CREATED',  
'ANNOUNCED',  
'ASSIGNED',  
'RUNNING',  
'VALIDATING',  
'COMPLETED',  
'FAILED',  
'EXPIRED',  
'CANCELLED'  
)  
),  
created\_tick INTEGER NOT NULL,  
deadline\_tick INTEGER NOT NULL,  
completed\_tick INTEGER,  
reward INTEGER NOT NULL DEFAULT 0,  
quality\_threshold\_micro INTEGER NOT NULL,  
input\_json TEXT NOT NULL,  
result\_json TEXT,  
version INTEGER NOT NULL DEFAULT 1  
);  
   
CREATE TABLE task\_requirements (  
task\_id TEXT NOT NULL REFERENCES tasks(task\_id),  
capability\_id TEXT NOT NULL REFERENCES capabilities(capability\_id),  
minimum\_quality\_micro INTEGER NOT NULL,  
minimum\_capacity INTEGER NOT NULL,  
PRIMARY KEY (task\_id, capability\_id)  
);  
   
CREATE TABLE task\_assignments (  
assignment\_id TEXT PRIMARY KEY,  
task\_id TEXT NOT NULL REFERENCES tasks(task\_id),  
ecoid\_id TEXT NOT NULL REFERENCES ecoids(ecoid\_id),  
role TEXT NOT NULL,  
assigned\_tick INTEGER NOT NULL,  
released\_tick INTEGER,  
state TEXT NOT NULL  
CHECK (state IN ('PROPOSED', 'ACCEPTED', 'ACTIVE', 'RELEASED', 'FAILED')),  
UNIQUE (task\_id, ecoid\_id, role)  
);  
   
CREATE TABLE task\_contributions (  
contribution\_id TEXT PRIMARY KEY,  
task\_id TEXT NOT NULL REFERENCES tasks(task\_id),  
ecoid\_id TEXT NOT NULL REFERENCES ecoids(ecoid\_id),  
tick INTEGER NOT NULL,  
contribution\_type TEXT NOT NULL,  
quality\_micro INTEGER NOT NULL,  
resource\_cost\_json TEXT NOT NULL,  
payload\_ref TEXT,  
digest TEXT NOT NULL  
);  
   
CREATE TABLE fruits (  
fruit\_id TEXT PRIMARY KEY,  
world\_id TEXT NOT NULL REFERENCES worlds(world\_id),  
task\_id TEXT NOT NULL REFERENCES tasks(task\_id),  
producer\_lineage\_json TEXT NOT NULL,  
result\_json TEXT NOT NULL,  
quality\_micro INTEGER NOT NULL,  
validation\_json TEXT NOT NULL,  
environment\_snapshot\_id TEXT,  
created\_tick INTEGER NOT NULL,  
digest TEXT NOT NULL UNIQUE  
);  
---

## **8.6 Relações e copas**

SQL  
CREATE TABLE relationships (  
relationship\_id TEXT PRIMARY KEY,  
world\_id TEXT NOT NULL REFERENCES worlds(world\_id),  
source\_ecoid\_id TEXT NOT NULL REFERENCES ecoids(ecoid\_id),  
target\_ecoid\_id TEXT NOT NULL REFERENCES ecoids(ecoid\_id),  
relation\_type TEXT NOT NULL  
CHECK (  
relation\_type IN (  
'COOPERATION',  
'MUTUALISM',  
'COMPETITION',  
'PREDATION',  
'TRANSPORT',  
'TRUST',  
'MYCELIAL'  
)  
),  
strength\_micro INTEGER NOT NULL,  
trust\_micro INTEGER NOT NULL,  
cost\_micro INTEGER NOT NULL,  
state TEXT NOT NULL  
CHECK (state IN ('PROPOSED', 'ACTIVE', 'STRESSED', 'BROKEN')),  
created\_tick INTEGER NOT NULL,  
updated\_tick INTEGER NOT NULL,  
version INTEGER NOT NULL DEFAULT 1,  
UNIQUE (source\_ecoid\_id, target\_ecoid\_id, relation\_type)  
);  
   
CREATE TABLE influence\_canopies (  
ecoid\_id TEXT PRIMARY KEY REFERENCES ecoids(ecoid\_id),  
radius\_micro INTEGER NOT NULL CHECK (radius\_micro \>= 0),  
minimum\_radius\_micro INTEGER NOT NULL CHECK (minimum\_radius\_micro \>= 0),  
maximum\_radius\_micro INTEGER NOT NULL,  
overlap\_cost\_micro INTEGER NOT NULL DEFAULT 0,  
updated\_tick INTEGER NOT NULL,  
CHECK (minimum\_radius\_micro \<= radius\_micro),  
CHECK (radius\_micro \<= maximum\_radius\_micro)  
);  
---

## **8.7 Resíduos e decomposição**

SQL  
CREATE TABLE waste\_items (  
waste\_id TEXT PRIMARY KEY,  
world\_id TEXT NOT NULL REFERENCES worlds(world\_id),  
source\_type TEXT NOT NULL,  
source\_id TEXT NOT NULL,  
region\_id TEXT NOT NULL REFERENCES regions(region\_id),  
waste\_type TEXT NOT NULL,  
state TEXT NOT NULL  
CHECK (  
state IN (  
'PENDING',  
'ANALYZING',  
'REUSABLE',  
'ARCHIVED',  
'RECYCLED',  
'DESTROYABLE',  
'DESTROYED',  
'QUARANTINED'  
)  
),  
size\_units INTEGER NOT NULL CHECK (size\_units \>= 0),  
critical\_copy INTEGER NOT NULL CHECK (critical\_copy IN (0, 1)),  
retention\_until\_tick INTEGER NOT NULL,  
content\_digest TEXT NOT NULL,  
metadata\_json TEXT NOT NULL,  
created\_tick INTEGER NOT NULL,  
updated\_tick INTEGER NOT NULL  
);  
   
CREATE TABLE decomposition\_jobs (  
job\_id TEXT PRIMARY KEY,  
waste\_id TEXT NOT NULL REFERENCES waste\_items(waste\_id),  
decomposer\_ecoid\_id TEXT NOT NULL REFERENCES ecoids(ecoid\_id),  
action TEXT NOT NULL  
CHECK (action IN ('REUSE', 'COMPRESS', 'ARCHIVE', 'LEARN', 'DESTROY')),  
state TEXT NOT NULL  
CHECK (state IN ('PROPOSED', 'AUTHORIZED', 'RUNNING', 'COMPLETED', 'FAILED')),  
started\_tick INTEGER,  
completed\_tick INTEGER,  
resource\_cost\_json TEXT NOT NULL DEFAULT '{}',  
result\_json TEXT,  
result\_digest TEXT  
);  
   
CREATE TABLE recovered\_materials (  
material\_id TEXT PRIMARY KEY,  
source\_waste\_id TEXT NOT NULL REFERENCES waste\_items(waste\_id),  
job\_id TEXT NOT NULL REFERENCES decomposition\_jobs(job\_id),  
material\_type TEXT NOT NULL,  
utility\_micro INTEGER NOT NULL,  
payload\_ref TEXT,  
digest TEXT NOT NULL,  
created\_tick INTEGER NOT NULL  
);  
---

## **8.8 Micélio e sementes**

SQL  
CREATE TABLE seeds (  
seed\_id TEXT PRIMARY KEY,  
world\_id TEXT NOT NULL REFERENCES worlds(world\_id),  
source\_ecoid\_id TEXT REFERENCES ecoids(ecoid\_id),  
lineage\_id TEXT NOT NULL REFERENCES lineages(lineage\_id),  
species\_id TEXT NOT NULL REFERENCES species\_definitions(species\_id),  
capability\_manifest\_json TEXT NOT NULL,  
requirements\_json TEXT NOT NULL,  
germination\_policy\_json TEXT NOT NULL,  
tests\_json TEXT NOT NULL,  
state TEXT NOT NULL  
CHECK (state IN ('AVAILABLE', 'IN\_TRANSIT', 'GERMINATING', 'GERMINATED', 'INVALID')),  
created\_tick INTEGER NOT NULL,  
expires\_tick INTEGER,  
digest TEXT NOT NULL UNIQUE  
);  
   
CREATE TABLE mycelial\_summaries (  
summary\_id TEXT PRIMARY KEY,  
world\_id TEXT NOT NULL REFERENCES worlds(world\_id),  
region\_id TEXT NOT NULL REFERENCES regions(region\_id),  
snapshot\_tick INTEGER NOT NULL,  
resource\_digest TEXT NOT NULL,  
capability\_digest TEXT NOT NULL,  
seed\_digest TEXT NOT NULL,  
waste\_digest TEXT NOT NULL,  
degradation\_micro INTEGER NOT NULL,  
summary\_json TEXT NOT NULL,  
created\_tick INTEGER NOT NULL,  
UNIQUE (region\_id, snapshot\_tick)  
);  
   
CREATE TABLE mycelial\_transfers (  
transfer\_id TEXT PRIMARY KEY,  
world\_id TEXT NOT NULL REFERENCES worlds(world\_id),  
source\_region\_id TEXT NOT NULL REFERENCES regions(region\_id),  
target\_region\_id TEXT NOT NULL REFERENCES regions(region\_id),  
object\_type TEXT NOT NULL,  
object\_id TEXT NOT NULL,  
state TEXT NOT NULL  
CHECK (state IN ('REQUESTED', 'AUTHORIZED', 'IN\_TRANSIT', 'DELIVERED', 'REJECTED', 'EXPIRED')),  
cursor\_token TEXT,  
requested\_tick INTEGER NOT NULL,  
delivered\_tick INTEGER,  
bytes\_simulated INTEGER NOT NULL DEFAULT 0,  
digest TEXT NOT NULL  
);  
---

## **8.9 Propostas, invariantes e efeitos**

SQL  
CREATE TABLE action\_proposals (  
proposal\_id TEXT PRIMARY KEY,  
world\_id TEXT NOT NULL REFERENCES worlds(world\_id),  
actor\_ecoid\_id TEXT REFERENCES ecoids(ecoid\_id),  
action\_type TEXT NOT NULL,  
target\_type TEXT NOT NULL,  
target\_id TEXT,  
proposed\_tick INTEGER NOT NULL,  
expires\_tick INTEGER NOT NULL,  
policy\_version INTEGER NOT NULL,  
expected\_version INTEGER,  
payload\_json TEXT NOT NULL,  
payload\_digest TEXT NOT NULL,  
state TEXT NOT NULL  
CHECK (  
state IN (  
'PROPOSED',  
'VALIDATING',  
'AUTHORIZED',  
'REJECTED',  
'RESERVED',  
'APPLIED',  
'FAILED',  
'ROLLED\_BACK',  
'EXPIRED'  
)  
)  
);  
   
CREATE TABLE invariant\_verdicts (  
verdict\_id TEXT PRIMARY KEY,  
proposal\_id TEXT NOT NULL REFERENCES action\_proposals(proposal\_id),  
invariant\_code TEXT NOT NULL,  
outcome TEXT NOT NULL  
CHECK (outcome IN ('SATISFIED', 'VIOLATED', 'UNKNOWN')),  
explanation\_json TEXT NOT NULL,  
checked\_tick INTEGER NOT NULL,  
checker\_version TEXT NOT NULL,  
UNIQUE (proposal\_id, invariant\_code)  
);  
   
CREATE TABLE effect\_receipts (  
effect\_id TEXT PRIMARY KEY,  
proposal\_id TEXT NOT NULL UNIQUE REFERENCES action\_proposals(proposal\_id),  
world\_id TEXT NOT NULL REFERENCES worlds(world\_id),  
applied\_tick INTEGER NOT NULL,  
previous\_state\_digest TEXT NOT NULL,  
resulting\_state\_digest TEXT NOT NULL,  
resource\_transactions\_json TEXT NOT NULL,  
state TEXT NOT NULL  
CHECK (state IN ('APPLIED', 'FAILED', 'ROLLED\_BACK')),  
error\_json TEXT  
);  
---

## **8.10 Eventos e snapshots**

SQL  
CREATE TABLE events (  
event\_id TEXT PRIMARY KEY,  
world\_id TEXT NOT NULL REFERENCES worlds(world\_id),  
tick INTEGER NOT NULL,  
logical\_clock INTEGER NOT NULL,  
event\_type TEXT NOT NULL,  
source\_type TEXT NOT NULL,  
source\_id TEXT NOT NULL,  
region\_id TEXT,  
correlation\_id TEXT,  
causation\_id TEXT,  
payload\_json TEXT NOT NULL,  
payload\_digest TEXT NOT NULL,  
previous\_event\_digest TEXT,  
event\_digest TEXT NOT NULL UNIQUE,  
signature\_json TEXT,  
created\_at TEXT NOT NULL,  
UNIQUE (world\_id, logical\_clock)  
);  
   
CREATE INDEX idx\_events\_world\_tick  
ON events(world\_id, tick);  
   
CREATE INDEX idx\_events\_correlation  
ON events(correlation\_id);  
   
CREATE TABLE snapshots (  
snapshot\_id TEXT PRIMARY KEY,  
world\_id TEXT NOT NULL REFERENCES worlds(world\_id),  
tick INTEGER NOT NULL,  
state\_format TEXT NOT NULL,  
state\_blob BLOB NOT NULL,  
state\_digest TEXT NOT NULL,  
last\_event\_id TEXT REFERENCES events(event\_id),  
last\_event\_digest TEXT NOT NULL,  
created\_at TEXT NOT NULL,  
UNIQUE (world\_id, tick, state\_digest)  
);  
---

## **8.11 Experimentos e métricas**

SQL  
CREATE TABLE experiments (  
experiment\_id TEXT PRIMARY KEY,  
name TEXT NOT NULL,  
experiment\_type TEXT NOT NULL,  
hypothesis TEXT NOT NULL,  
config\_json TEXT NOT NULL,  
config\_digest TEXT NOT NULL,  
state TEXT NOT NULL  
CHECK (state IN ('DRAFT', 'READY', 'RUNNING', 'COMPLETED', 'FAILED')),  
created\_at TEXT NOT NULL  
);  
   
CREATE TABLE experiment\_treatments (  
treatment\_id TEXT PRIMARY KEY,  
experiment\_id TEXT NOT NULL REFERENCES experiments(experiment\_id),  
name TEXT NOT NULL,  
treatment\_type TEXT NOT NULL,  
parameters\_json TEXT NOT NULL,  
UNIQUE (experiment\_id, name)  
);  
   
CREATE TABLE experiment\_runs (  
run\_id TEXT PRIMARY KEY,  
experiment\_id TEXT NOT NULL REFERENCES experiments(experiment\_id),  
treatment\_id TEXT NOT NULL REFERENCES experiment\_treatments(treatment\_id),  
world\_id TEXT NOT NULL REFERENCES worlds(world\_id),  
replicate INTEGER NOT NULL,  
seed INTEGER NOT NULL,  
simulator\_version TEXT NOT NULL,  
policy\_digest TEXT NOT NULL,  
state TEXT NOT NULL  
CHECK (state IN ('QUEUED', 'RUNNING', 'COMPLETED', 'FAILED', 'CANCELLED')),  
started\_at TEXT,  
completed\_at TEXT,  
final\_state\_digest TEXT,  
failure\_json TEXT,  
UNIQUE (experiment\_id, treatment\_id, replicate, seed)  
);  
   
CREATE TABLE interventions (  
intervention\_id TEXT PRIMARY KEY,  
run\_id TEXT NOT NULL REFERENCES experiment\_runs(run\_id),  
intervention\_type TEXT NOT NULL,  
scheduled\_tick INTEGER NOT NULL,  
duration\_ticks INTEGER,  
parameters\_json TEXT NOT NULL,  
applied\_tick INTEGER,  
state TEXT NOT NULL  
CHECK (state IN ('SCHEDULED', 'APPLIED', 'COMPLETED', 'CANCELLED', 'FAILED'))  
);  
   
CREATE TABLE metric\_definitions (  
metric\_id TEXT PRIMARY KEY,  
name TEXT NOT NULL UNIQUE,  
family TEXT NOT NULL,  
unit TEXT NOT NULL,  
aggregation TEXT NOT NULL,  
description TEXT NOT NULL,  
formula\_version INTEGER NOT NULL  
);  
   
CREATE TABLE metric\_samples (  
run\_id TEXT NOT NULL REFERENCES experiment\_runs(run\_id),  
metric\_id TEXT NOT NULL REFERENCES metric\_definitions(metric\_id),  
tick INTEGER NOT NULL,  
scope\_type TEXT NOT NULL  
CHECK (scope\_type IN ('WORLD', 'REGION', 'LOCATION', 'ECOID', 'SPECIES')),  
scope\_id TEXT NOT NULL,  
value\_micro INTEGER NOT NULL,  
dimensions\_json TEXT NOT NULL DEFAULT '{}',  
PRIMARY KEY (run\_id, metric\_id, tick, scope\_type, scope\_id)  
);  
   
CREATE TABLE invariant\_reports (  
report\_id TEXT PRIMARY KEY,  
run\_id TEXT NOT NULL REFERENCES experiment\_runs(run\_id),  
tick INTEGER NOT NULL,  
invariant\_code TEXT NOT NULL,  
outcome TEXT NOT NULL  
CHECK (outcome IN ('SATISFIED', 'VIOLATED', 'UNKNOWN')),  
witness\_json TEXT,  
state\_digest TEXT NOT NULL  
);  
---

# **9\. Tipos fundamentais em Rust**

Rust  
\#\[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)\]  
pub struct WorldId(pub String);  
   
\#\[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)\]  
pub struct RegionId(pub String);  
   
\#\[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)\]  
pub struct EcoidId(pub String);  
   
\#\[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)\]  
pub struct Tick(pub u64);  
   
\#\[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)\]  
pub struct ResourceUnits(pub u64);  
   
\#\[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)\]  
pub struct MicroRatio(pub u32);  
   
impl MicroRatio {  
pub const ZERO: Self \= Self(0);  
pub const ONE: Self \= Self(1\_000\_000);  
}

## **Estados principais**

Rust  
\#\[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)\]  
pub enum SpeciesType {  
Producer,  
Consumer,  
Decomposer,  
Mutualist,  
Defender,  
Pioneer,  
}  
   
\#\[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)\]  
pub enum LifecycleState {  
Seed,  
Germinating,  
Active,  
Stressed,  
Dormant,  
Degraded,  
Quarantined,  
Decomposing,  
Dead,  
}  
   
\#\[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)\]  
pub enum SuccessionState {  
Bare,  
Colonizing,  
Pioneer,  
Developing,  
Mature,  
Stressed,  
Degraded,  
Recovering,  
}  
---

# **10\. APIs internas do domínio**

## **10.1 Percepção ecológica**

Rust  
pub trait PerceptionSystem {  
fn perceive(  
\&self,  
world: \&WorldView,  
ecoid: \&EcoidState,  
tick: Tick,  
) \-\> Result\<LocalPerception, PerceptionError\>;  
}

`WorldView` deve expor somente informações autorizadas e locais.

---

## **10.2 Estratégia de espécie**

Rust  
pub trait SpeciesStrategy: Send \+ Sync {  
fn species\_type(\&self) \-\> SpeciesType;  
   
fn evaluate(  
\&self,  
ecoid: \&EcoidState,  
perception: \&LocalPerception,  
context: \&DecisionContext,  
) \-\> Result\<Vec\<ActionCandidate\>, DecisionError\>;  
   
fn maintenance\_cost(  
\&self,  
ecoid: \&EcoidState,  
environment: \&LocalEnvironment,  
) \-\> ResourceVector;  
}  
---

## **10.3 Seleção de ação**

Rust  
pub trait ActionSelector {  
fn select(  
\&self,  
ecoid: \&EcoidState,  
candidates: Vec\<ActionCandidate\>,  
budget: \&ResourceBudget,  
) \-\> Result\<Option\<ActionProposal\>, SelectionError\>;  
}  
---

## **10.4 Verificação de invariantes**

Rust  
pub trait InvariantChecker {  
fn code(\&self) \-\> &'static str;  
   
fn check(  
\&self,  
snapshot: \&WorldSnapshot,  
proposal: \&ActionProposal,  
) \-\> Result\<InvariantVerdict, InvariantError\>;  
}

Política inicial:

Rust  
pub enum InvariantOutcome {  
Satisfied,  
Violated,  
Unknown,  
}

Tanto `Violated` quanto `Unknown` devem impedir o efeito no P0.

---

## **10.5 Gateway de efeitos**

Rust  
pub trait EffectGateway {  
fn execute(  
\&mut self,  
world: \&mut WorldState,  
authorization: ActionAuthorization,  
) \-\> Result\<EffectReceipt, GatewayError\>;  
}

A autorização deve ser de uso único e vinculada a:

Plain Text  
proposal\_id  
world\_id  
tick  
policy\_version  
payload\_digest  
expected\_state\_digest  
expires\_tick  
---

## **10.6 Recursos**

Rust  
pub trait ResourceLedger {  
fn reserve(  
\&mut self,  
request: ResourceReservation,  
) \-\> Result\<ReservationToken, ResourceError\>;  
   
fn commit(  
\&mut self,  
token: ReservationToken,  
) \-\> Result\<Vec\<ResourceTransaction\>, ResourceError\>;  
   
fn release(  
\&mut self,  
token: ReservationToken,  
) \-\> Result\<(), ResourceError\>;  
}  
---

## **10.7 Folhas**

Rust  
pub trait LeafLifecycle {  
fn calculate\_abscission\_pressure(  
\&self,  
leaf: \&LeafState,  
environment: \&LocalEnvironment,  
owner: \&EcoidState,  
) \-\> MicroRatio;  
   
fn propose\_shedding(  
\&self,  
leaf: \&LeafState,  
context: \&LeafContext,  
) \-\> Option\<ActionProposal\>;  
}  
---

## **10.8 Decomposição**

Rust  
pub trait DecompositionStrategy {  
fn inspect(  
\&self,  
waste: \&WasteItem,  
context: \&DecompositionContext,  
) \-\> Result\<DecompositionPlan, DecompositionError\>;  
   
fn recover(  
\&self,  
plan: \&DecompositionPlan,  
source: \&WastePayload,  
) \-\> Result\<Vec\<RecoveredMaterial\>, DecompositionError\>;  
}  
---

## **10.9 Micélio**

Rust  
pub trait MycelialSync {  
fn summarize(  
\&self,  
region: \&RegionView,  
tick: Tick,  
) \-\> Result\<MycelialSummary, MycelialError\>;  
   
fn compare(  
\&self,  
local: \&MycelialSummary,  
remote: \&MycelialSummary,  
) \-\> Result\<SyncPlan, MycelialError\>;  
   
fn create\_page(  
\&self,  
plan: \&SyncPlan,  
cursor: Option\<\&OpaqueCursor\>,  
limit: usize,  
) \-\> Result\<SyncPage, MycelialError\>;  
   
fn apply\_page(  
\&self,  
world: \&mut WorldState,  
page: SyncPage,  
) \-\> Result\<SyncReceipt, MycelialError\>;  
}  
---

## **10.10 Métricas**

Rust  
pub trait MetricCollector {  
fn definitions(\&self) \-\> Vec\<MetricDefinition\>;  
   
fn collect(  
\&self,  
previous: Option\<\&WorldSnapshot\>,  
current: \&WorldSnapshot,  
events: &\[DomainEvent\],  
) \-\> Result\<Vec\<MetricSample\>, MetricError\>;  
}  
---

# **11\. API HTTP**

Prefixo:

Plain Text  
/api/v1

A API será administrativa e experimental. Ecóides internos não dependem de HTTP para agir.

---

## **11.1 Mundos**

### **Criar mundo**

HTTP  
POST /api/v1/worlds  
Content-Type: application/json  
JSON  
{  
"name": "sylva-e1-wind",  
"seed": 1001,  
"configuration": {  
"regions": 4,  
"locations": 12,  
"initial\_ecoids": 50,  
"tick\_limit": 2000  
},  
"policy\_id": "policy\_sylva\_p0\_default",  
"start\_paused": true  
}

Resposta:

JSON  
{  
"world\_id": "world\_01J...",  
"state": "CREATED",  
"current\_tick": 0,  
"config\_digest": "sha256:...",  
"links": {  
"self": "/api/v1/worlds/world\_01J...",  
"start": "/api/v1/worlds/world\_01J.../start"  
}  
}

### **Consultar mundo**

HTTP  
GET /api/v1/worlds/{world\_id}

### **Iniciar**

HTTP  
POST /api/v1/worlds/{world\_id}/start

### **Pausar**

HTTP  
POST /api/v1/worlds/{world\_id}/pause

### **Avançar manualmente**

HTTP  
POST /api/v1/worlds/{world\_id}/ticks  
JSON  
{  
"count": 100,  
"stop\_on\_invariant\_violation": true,  
"create\_snapshot\_after": true  
}

### **Obter snapshot**

HTTP  
GET /api/v1/worlds/{world\_id}/snapshot  
---

## **11.2 Regiões e localidades**

HTTP  
GET /api/v1/worlds/{world\_id}/regions  
GET /api/v1/worlds/{world\_id}/regions/{region\_id}  
GET /api/v1/worlds/{world\_id}/regions/{region\_id}/health  
GET /api/v1/worlds/{world\_id}/regions/{region\_id}/composition  
GET /api/v1/worlds/{world\_id}/locations  
GET /api/v1/worlds/{world\_id}/links

Resposta de saúde:

JSON  
{  
"region\_id": "region\_cognitive",  
"tick": 750,  
"succession\_state": "STRESSED",  
"maturity": 0.67,  
"essential\_functions": \[  
{  
"capability": "PLAN",  
"required": 2,  
"available": 1,  
"status": "DEGRADED"  
}  
\],  
"resources": {  
"energy\_available": 12000,  
"memory\_available": 45000  
},  
"diversity": {  
"shannon": 1.42,  
"richness": 5,  
"evenness": 0.88  
}  
}  
---

## **11.3 Ecóides**

HTTP  
GET /api/v1/worlds/{world\_id}/ecoids  
GET /api/v1/worlds/{world\_id}/ecoids/{ecoid\_id}  
GET /api/v1/worlds/{world\_id}/ecoids/{ecoid\_id}/leaves  
GET /api/v1/worlds/{world\_id}/ecoids/{ecoid\_id}/relationships  
GET /api/v1/worlds/{world\_id}/ecoids/{ecoid\_id}/lineage

Filtros:

HTTP  
GET /api/v1/worlds/{world\_id}/ecoids?species=DECOMPOSER  
GET /api/v1/worlds/{world\_id}/ecoids?region\_id=region\_memory  
GET /api/v1/worlds/{world\_id}/ecoids?state=STRESSED  
GET /api/v1/worlds/{world\_id}/ecoids?capability=REPAIR  
---

## **11.4 Tarefas**

HTTP  
POST /api/v1/worlds/{world\_id}/tasks  
GET /api/v1/worlds/{world\_id}/tasks  
GET /api/v1/worlds/{world\_id}/tasks/{task\_id}  
POST /api/v1/worlds/{world\_id}/tasks/{task\_id}/cancel

Criação:

JSON  
{  
"task\_type": "CLASSIFY",  
"origin\_region\_id": "region\_sensory",  
"priority": 80,  
"critical": true,  
"deadline\_tick": 900,  
"quality\_threshold": 0.85,  
"requirements": \[  
{  
"capability": "OBSERVE",  
"minimum\_quality": 0.70,  
"minimum\_capacity": 1  
},  
{  
"capability": "CLASSIFY",  
"minimum\_quality": 0.85,  
"minimum\_capacity": 1  
}  
\],  
"input": {  
"signal\_ref": "artifact\_signal\_100"  
}  
}  
---

## **11.5 Perturbações**

HTTP  
POST /api/v1/worlds/{world\_id}/disturbances  
GET /api/v1/worlds/{world\_id}/disturbances

Exemplo de vento:

JSON  
{  
"disturbance\_type": "WIND",  
"start\_tick": 300,  
"duration\_ticks": 600,  
"scope": {  
"type": "WORLD",  
"id": "world\_01J..."  
},  
"profile": {  
"kind": "PIECEWISE\_LINEAR",  
"points": \[  
{"offset": 0, "intensity": 0.1},  
{"offset": 200, "intensity": 0.9},  
{"offset": 400, "intensity": 0.9},  
{"offset": 600, "intensity": 0.1}  
\]  
}  
}

Exemplo de perda regional:

JSON  
{  
"disturbance\_type": "REGION\_LOSS",  
"start\_tick": 500,  
"duration\_ticks": 300,  
"scope": {  
"type": "REGION",  
"id": "region\_sensory"  
},  
"parameters": {  
"ecoid\_loss\_ratio": 0.9,  
"link\_failure\_ratio": 0.6,  
"destroy\_temporary\_resources": true,  
"preserve\_external\_seeds": true  
}  
}  
---

## **11.6 Propostas e efeitos**

A API externa não deve autorizar diretamente ações. Ela poderá consultar o processo:

HTTP  
GET /api/v1/worlds/{world\_id}/proposals  
GET /api/v1/worlds/{world\_id}/proposals/{proposal\_id}  
GET /api/v1/worlds/{world\_id}/effects/{effect\_id}

Somente intervenções experimentais explicitamente marcadas podem ser introduzidas externamente.

---

## **11.7 Métricas**

HTTP  
GET /api/v1/worlds/{world\_id}/metrics  
GET /api/v1/worlds/{world\_id}/metrics/{metric\_name}  
GET /api/v1/worlds/{world\_id}/metrics/{metric\_name}/series

Exemplo:

HTTP  
GET /api/v1/worlds/world\_01J.../metrics/task\_completion\_rate/series  
?scope\_type=WORLD  
\&from\_tick=300  
\&to\_tick=900  
\&resolution=10

Resposta:

JSON  
{  
"metric": "task\_completion\_rate",  
"unit": "ratio",  
"scope": {  
"type": "WORLD",  
"id": "world\_01J..."  
},  
"series": \[  
{"tick": 300, "value": 0.91},  
{"tick": 310, "value": 0.90},  
{"tick": 320, "value": 0.86}  
\]  
}  
---

## **11.8 Experimentos**

HTTP  
POST /api/v1/experiments  
GET /api/v1/experiments  
GET /api/v1/experiments/{experiment\_id}  
POST /api/v1/experiments/{experiment\_id}/validate  
POST /api/v1/experiments/{experiment\_id}/run  
POST /api/v1/experiments/{experiment\_id}/cancel  
GET /api/v1/experiments/{experiment\_id}/runs  
GET /api/v1/experiments/{experiment\_id}/results

Criação de E1:

JSON  
{  
"name": "E1 \- vento e queda de folhas",  
"experiment\_type": "E1\_WIND\_SHEDDING",  
"hypothesis": "O descarte seletivo preserva funções críticas melhor que estratégias simples.",  
"base\_world\_config": "world\_config\_standard\_v1",  
"replicates": 50,  
"seeds": {  
"strategy": "SEQUENTIAL",  
"first": 1001  
},  
"treatments": \[  
{  
"name": "no\_shedding",  
"parameters": {  
"leaf\_policy": "DISABLED"  
}  
},  
{  
"name": "random\_shedding",  
"parameters": {  
"leaf\_policy": "RANDOM"  
}  
},  
{  
"name": "age\_shedding",  
"parameters": {  
"leaf\_policy": "OLDEST\_FIRST"  
}  
},  
{  
"name": "sylva\_adaptive",  
"parameters": {  
"leaf\_policy": "ADAPTIVE\_PRESSURE"  
}  
}  
\],  
"interventions": \[  
{  
"type": "WIND",  
"start\_tick": 300,  
"duration\_ticks": 600,  
"profile\_ref": "wind\_profile\_e1"  
}  
\],  
"stop\_conditions": {  
"tick\_limit": 1200,  
"stop\_on\_effective\_violation": true  
}  
}  
---

# **12\. API assíncrona e eventos NCAP**

Os eventos internos poderão ser transportados pelo NCAP quando o simulador for distribuído.

## **Tipos iniciais**

Plain Text  
SYLVA\_WORLD\_CREATED  
SYLVA\_TICK\_COMPLETED  
SYLVA\_ECOID\_STATE\_CHANGED  
SYLVA\_TASK\_ANNOUNCED  
SYLVA\_TASK\_COMPLETED  
SYLVA\_LEAF\_CREATED  
SYLVA\_LEAF\_DROPPED  
SYLVA\_WASTE\_CREATED  
SYLVA\_MATERIAL\_RECOVERED  
SYLVA\_REGION\_DEGRADED  
SYLVA\_SUCCESSION\_CHANGED  
SYLVA\_SEED\_AVAILABLE  
SYLVA\_GERMINATION\_PROPOSED  
SYLVA\_MYCELIAL\_SUMMARY  
SYLVA\_MYCELIAL\_REQUEST  
SYLVA\_MYCELIAL\_RESPONSE  
SYLVA\_INVARIANT\_VIOLATION  
SYLVA\_EFFECT\_RECEIPT  
SYLVA\_METRIC\_SAMPLE

## **Envelope lógico**

JSON  
{  
"message\_type": "SYLVA\_LEAF\_DROPPED",  
"message\_id": "event\_01J...",  
"source": "ecoid\_consumer\_07",  
"destination": "region\_metabolic",  
"logical\_clock": 91820,  
"payload": {  
"world\_id": "world\_01J...",  
"tick": 507,  
"leaf\_id": "leaf\_01J...",  
"owner\_ecoid\_id": "ecoid\_consumer\_07",  
"reason": "ADAPTIVE\_SHEDDING",  
"pressure": 0.91,  
"threshold": 0.80,  
"utility": 0.12,  
"criticality": 0.05,  
"waste\_id": "waste\_01J..."  
},  
"auth": {  
"algorithm": "Ed25519",  
"key\_id": "ed25519:ecoid\_consumer\_07:...",  
"signature": "..."  
}  
}  
---

# **13\. Erros da API**

Formato uniforme:

JSON  
{  
"error": {  
"code": "INVARIANT\_VIOLATION",  
"message": "A ação removeria o último executor da função PLAN.",  
"correlation\_id": "corr\_01J...",  
"details": {  
"invariant": "REGIONAL\_MINIMUM\_REDUNDANCY",  
"region\_id": "region\_cognitive",  
"capability": "PLAN",  
"available\_before": 1,  
"available\_after": 0,  
"minimum": 1  
}  
}  
}

Códigos principais:

Plain Text  
WORLD\_NOT\_FOUND  
VERSION\_CONFLICT  
INVALID\_CONFIGURATION  
INVALID\_STATE\_TRANSITION  
RESOURCE\_EXHAUSTED  
RESOURCE\_CONSERVATION\_FAILED  
INVARIANT\_VIOLATION  
INVARIANT\_UNKNOWN  
AUTHORIZATION\_EXPIRED  
AUTHORIZATION\_REPLAY  
POLICY\_VERSION\_MISMATCH  
IDENTITY\_REVOKED  
LAST\_CRITICAL\_COPY  
REGION\_UNAVAILABLE  
TASK\_DEADLINE\_EXCEEDED  
SYNC\_SNAPSHOT\_MISMATCH  
CURSOR\_INVALID  
CURSOR\_EXPIRED  
---

# **14\. Concorrência e consistência**

Mesmo no simulador inicialmente monoprocesso, cada alteração deverá usar controle otimista:

SQL  
UPDATE ecoids  
SET lifecycle\_state \= ?,  
version \= version \+ 1  
WHERE ecoid\_id \= ?  
AND version \= ?;

Se nenhuma linha for atualizada:

Plain Text  
VERSION\_CONFLICT

O efeito transacional seguirá:

Plain Text  
BEGIN IMMEDIATE  
   
1\. verificar versão do mundo  
2\. verificar autorização  
3\. verificar expiração  
4\. impedir replay  
5\. reservar recursos  
6\. aplicar mudança  
7\. registrar transações  
8\. registrar recibo  
9\. registrar eventos  
10\. incrementar versões  
   
COMMIT

Em caso de erro:

Plain Text  
ROLLBACK  
---

# **15\. Testes obrigatórios**

## **Testes unitários**

* transições de ciclo de vida;  
* pressão de descarte;  
* balanço de recursos;  
* cálculo de diversidade;  
* seleção de espécies;  
* transições de sucessão;  
* paginação micelial;  
* serialização canônica.

## **Testes de propriedades**

* recursos nunca negativos;  
* conservação contábil;  
* `MicroRatio` sempre dentro da faixa;  
* nenhuma autorização usada duas vezes;  
* nenhuma última cópia crítica destruída;  
* nenhum ecóide morto executa ação;  
* a mesma semente produz o mesmo digest.

## **Testes de integração**

* tarefa completa entre regiões;  
* vento seguido de recuperação;  
* decomposição e reutilização;  
* partição e anti-entropia;  
* perda e sucessão regional;  
* quarentena de agente adversarial;  
* restauração por snapshot.

## **Testes adversariais**

* evento duplicado;  
* assinatura inválida;  
* cursor alterado;  
* snapshot incompatível;  
* versão de política antiga;  
* estouro de reprodução;  
* consumo superior à reserva;  
* tarefa expirada;  
* link particionado;  
* efeito aplicado fora do tick autorizado.

---

# **16\. Definition of Done do Sylva P0**

O P0 estará tecnicamente pronto quando:

* os onze experimentos puderem ser descritos por configuração;  
* pelo menos E0, E1, E3, E5, E6 e E7 estiverem automatizados;  
* cinquenta réplicas por tratamento puderem ser executadas;  
* o mesmo experimento for reproduzível por semente;  
* cada execução gerar eventos, métricas e digest final;  
* nenhuma alteração contornar o gateway;  
* snapshots forem restaurados sem divergência;  
* invariantes críticos tiverem testes de propriedade;  
* resíduos forem recuperados sem destruição incorreta;  
* a sucessão restaurar uma função essencial;  
* anti-entropia convergir após partição;  
* relatórios puderem ser exportados em JSON e CSV.

---

# **17\. Primeira entrega recomendada**

A primeira versão executável deve ser o **Sylva P0.1**, contendo apenas:

Plain Text  
mundo determinístico  
4 regiões  
12 localidades  
3 solos  
6 espécies  
50 ecóides  
tarefas simples  
recursos contabilizados  
folhas  
vento  
fronteira de invariantes  
gateway  
ledger SQLite  
métricas básicas  
experimento E0  
experimento E1  
CLI  
API HTTP mínima

Comandos esperados:

Shell  
cargo run \-p sylva-cli \-- world validate config/worlds/minimal.json  
   
cargo run \-p sylva-cli \-- experiment run \\  
config/experiments/e0-baseline.json  
   
cargo run \-p sylva-cli \-- experiment run \\  
config/experiments/e1-wind.json  
   
cargo run \-p sylva-cli \-- report \\  
\--experiment experiment\_e1 \\  
\--format json

***ATENÇÂO: O desenvolvimento seguinte deve começar pela geração do workspace e pela implementação dos contratos da Fase 0, porque decisões prematuras sobre micélio, sucessão ou defesa serão difíceis de corrigir se IDs, relógio, recursos, eventos e autorização não estiverem estabilizados primeiro.***

