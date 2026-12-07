# Pautas: Rust + IA (fontes: Let's Get Rusty, AI Engineer, Stanford Online)

> Levantado em 06/12/2026 pela API do YouTube (os ~220 vídeos mais vistos e mais recentes de cada canal).
> Regra: daqui sai **a ideia**; roteiro, código e explicação são nossos, em português. Quando um vídeo nasce de uma
> palestra ou aula, a descrição dá o crédito com link ("Inspirado na palestra X, de Y, no AI Engineer").

## O que os números dizem

| Canal | Tamanho | O que mais funciona |
|---|---|---|
| **Let's Get Rusty** (179 mil) | 4–8 min, quase todo dia | 1) **"Tudo explicado"** (_All Rust features explained_ 502 mil, _All string types_ 325 mil, _Lifetimes finally explained_ 222 mil). 2) **Iniciante com promessa curta** (_Rust for Dummies in 12 Minutes_ 604 mil, _8 deadly mistakes_ 264 mil, _5 things I wish I knew_ 250 mil). 3) **Notícia com tom forte** (_Discord is moving completely to Rust_ 146 mil, _Google released their internal Rust style guide_ 138 mil, _Amazon built a new AI agent runtime in Rust_ 95 mil). |
| **AI Engineer** (1,09 mi) | palestras de 15–25 min | **Agentes e engenharia com IA**: _Don't Build Agents, Build Skills_ (1,6 mi), _How We Build Effective Agents_ (613 mil), _12-Factor Agents_ (303 mil), _Building Agents with MCP_ (364 mil), _Production-Ready RAG_ (414 mil), _Build a Coding Agent Harness From an Empty Loop_ (70 mil em 3 dias). |
| **Stanford Online** (1,37 mi) | aulas de 60–110 min | **Fundamentos**: CS229 aula 1 (5,1 mi) e aula 2, _Regressão linear e gradiente descendente_ (2,2 mi); _Building LLMs_ (3,3 mi); CME295 _Transformers_ (1,4 mi); CS336 _LM from scratch: tokenização_ (443 mil); CS329Z, uma série inteira sobre agentes (avaliação, LLM-as-a-judge, prompt injection, como agentes de código funcionam). |

**O buraco que o Rustando ocupa:** quase ninguém faz "**o conceito de IA implementado em Rust, explicado em português**".
Os canais gringos de IA usam Python/TypeScript. O Let's Get Rusty fala de IA só como notícia.
Os dois vídeos do agente (P1/P2) já são esse formato.

## Série A: "IA em Rust na prática" (conceito do AI Engineer → código em Rust)

Cada episódio: 1 min do conceito (com crédito à palestra) → implementação → o que muda em produção.
Continua o agente da P1/P2 sempre que der, pra virar uma playlist em sequência.

| # | Episódio | De onde vem | Crates |
|---|---|---|---|
| A1 | **Skills em vez de agentes: meu agente em Rust carregando SKILL.md** | _Don't Build Agents, Build Skills_ (Anthropic, 1,6 mi) | `serde_yaml`, `walkdir` |
| A2 | **Agente de código do zero em Rust: ler, editar e rodar comandos** | _Coding Agent Harness From an Empty Loop_ (IBM) + _How Coding Agents Work_ (Stanford CS329Z #15) | `tokio::process`, `similar` |
| A3 | **RAG do zero em Rust: chunks, embeddings e busca por similaridade** | _Production-Ready RAG_ (LlamaIndex, 414 mil) | `fastembed`, `ndarray` |
| A4 | **12-Factor Agents em Rust**: os fatores que valem (dono do prompt, dono do contexto, agente como reducer) | _12-Factor Agents_ (HumanLayer, 303 mil) | — |
| A5 | **Saída estruturada com serde: o Claude respondendo direto numa struct** | tool use / structured outputs | `schemars`, `serde_json` |
| A6 | **Avaliando o agente: evals e LLM-as-a-judge em Rust** | Stanford CS329Z #12–13 + _Your LLM Judge Is Hallucinating Too_ | `insta` |
| A7 | **Prompt injection: quebrando e protegendo o meu agente** | Stanford CS329Z #14 | — |
| A8 | **Não pague preço de LLM por sim/não: classificador local em Rust** | _Stop Paying LLM Prices for Yes-or-No Answers_ (Glean) | `ort` ou `candle` |
| A9 | **Rodando um modelo local em Rust (sem Python)** | _Inference Engineering for Coding Agents_ (Baseten) | `candle` / `mistral.rs` |
| A10 | **Multi-agente com tokio: um orquestrador e subagentes** | _Multi-Agent Architecture That Actually Ships_ (Factory) | `tokio` |
| A11 | **MCP avançado: um server que economiza tokens** | LGR _A Rust MCP server that saves millions of tokens_ | `rmcp` |
| A12 | **Contexto que não estoura: compactação de histórico no agente** | _Harness Engineering_ (OpenAI) / context engineering | — |

## Série B: "Do zero em Rust" (fundamento de Stanford → implementação)

Os títulos mais vistos de Stanford são de fundamento. A versão em Rust, pequena e sem framework, é o diferencial.

| # | Episódio | Aula de origem |
|---|---|---|
| B1 | **Regressão linear e gradiente descendente em Rust** | CS229 aula 2 (2,2 mi) |
| B2 | **Autograd do zero em Rust (o "micrograd" em Rust)** | CS230 (backprop) |
| B3 | **Tokenizador BPE do zero em Rust** | CS336 aula 1 (tokenização) |
| B4 | **Self-attention do zero em Rust** | CME295 aula 1 (Transformers, 1,4 mi) |
| B5 | **Temperatura, top-k e top-p: como o LLM escolhe a próxima palavra (em Rust)** | CS336 / CME295 |
| B6 | **Rede neural que lê dígitos (MNIST) com Burn** | CS230 |
| B7 | **Embeddings e similaridade de cosseno, sem biblioteca** | CS224N / CME295 |

## Série C: Rust (ideias do Let's Get Rusty, em versão nossa)

Os formatos que mais rendem lá, feitos do nosso jeito (pt-BR, iniciante, ligado ao curso):

- **"Tudo explicado"**: _Todos os tipos de string em Rust_; _Todos os ponteiros inteligentes_; _Lifetimes sem medo_ (aponta pra aula do curso).
- **Iniciante com promessa curta**: _Rust em 12 minutos_; _8 erros que todo iniciante em Rust comete_; _5 coisas que eu queria saber antes de aprender Rust_.
- **Carreira (pt-BR)**: _Roteiro pra aprender Rust em 2027_; _Como conseguir o primeiro trabalho com Rust no Brasil_.
- **Notícia da semana** (Short ou 3–5 min): só com fonte oficial no link (blog do Rust, anúncio da empresa). Ex.: Discord migrando pra Rust; guia de estilo de Rust do Google; runtime de agentes da Amazon em Rust.

## Quem faz o quê

| Formato | Quem | Voz |
|---|---|---|
| Aulas do curso e episódios "mão no código" (A1–A12, B1–B7) | **você grava** (é o que segura retenção) | sua |
| **Explicadores de IA** (5–8 min: conceito + diagrama + código na tela) e **Shorts** de conceito | **automação** (gerador de vídeo narrado do Clipes) | voz do canal (natural, local); depois, a sua voz mapeada |
| Notícia da semana | automação, com fonte conferida | idem |

Tudo da automação sobe **privado**, e você aprova antes. Quando a narração usar a sua voz clonada (ou, no futuro, imagem
ou vídeo seus gerados), marcar **"conteúdo alterado ou sintético"** no upload.

## Ordem sugerida (próximas 6 semanas)

1. **A2 Agente de código do zero** (gravado): pega a onda da P1/P2 e da palestra que está bombando.
2. **Explicador automático: "O que é RAG, em 6 minutos"** → prepara o A3.
3. **A3 RAG do zero em Rust** (gravado).
4. **B1 Regressão linear e gradiente descendente em Rust** (gravado): a aula de origem tem 2,2 mi de views.
5. **Explicador automático: "Como um LLM escolhe a próxima palavra"** (B5 em versão curta).
6. **A1 Skills em vez de agentes** (gravado).

Shorts automáticos toda semana (máx. 2): 1 conceito de IA em 40 s + 1 erro do compilador / dica de Rust.
