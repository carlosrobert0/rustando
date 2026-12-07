# Métricas

> Use **views engajadas**, não "views". Desde 27/08/2026 o YouTube conta a view a partir do primeiro frame,
> o que infla as views de vídeos longos de 1,7 a 1,9 vezes. Por isso setembro aparece com 1.519 views
> no Studio, mas só 858 engajadas.

## Mês a mês

Fonte: YouTube Analytics via vidIQ. O CTR vem do Studio (o vidIQ não acessa).

| Mês | Views engajadas | Tempo de exibição (min) | Inscritos líquidos | CTR (Studio) | Vídeos longos publicados |
|---|---:|---:|---:|---|---:|
| jul/25 | 72 | 57 | +4 | | 4 |
| ago/25 | 100 | 209 | +6 | | 2 |
| set/25 | 54 | 59 | +7 | | 0 |
| out/25 | 46 | 84 | +2 | | 0 |
| nov/25 | 107 | 182 | +1 | | 0 |
| dez/25 | 1.563 | 1.006 | +32 | | 3 |
| jan/26 | 619 | 1.424 | +22 | | 0 |
| fev/26 | 692 | 1.562 | +22 | | 0 |
| mar/26 | 798 | 1.668 | +15 | | 1 |
| abr/26 | 1.227 | 3.106 | +30 | | 0 |
| mai/26 | 1.198 | 3.273 | +25 | | 1 |
| jun/26 | 1.043 | 2.836 | +25 | | 1 |
| jul/26 | 958 | 2.869 | +20 | | 0 |
| ago/26 | 862 | 1.695 | +29 | | 2 |
| set/26 | 858 | 2.037 | +19 | | 0 |
| out/26 (até 14) | 398 | 950 | +10 | | 2 |
| **nov/26** | | | | | |

Dez/25 teve muitas views por causa dos Shorts de struct, mas pouco tempo de exibição.

## Por vídeo

Anotar no dia 7 (D+7) e no dia 28 (D+28) depois de publicar. No Studio: abrir o vídeo → Análises.

| Vídeo | Publicado | D+7 views eng. | D+28 views eng. | CTR | % que fica até 0:30 | Duração média | Inscritos | Fonte nº 1 |
|---|---|---:|---:|---|---|---|---:|---|
| #11 Parte 1 | 15/10/26 | | | | | | | |
| #11 Parte 2 | 15/10/26 | | | | | | | |
| Projeto #1 | | | | | | | | |
| MCP Server em Rust ([BCGqlaUsEd4](https://youtu.be/BCGqlaUsEd4)) | 09/11/26 | | | | | | | |

**Onde achar no Studio**
- **CTR:** Análises do vídeo → Alcance → "Taxa de cliques de impressões".
- **% que fica até 0:30:** Análises → Engajamento → "Retenção do público". Passe o mouse sobre 0:30.
- **Fonte nº 1:** Alcance → "Tipos de origem de tráfego" (Pesquisa do YouTube, Vídeos sugeridos, Playlist...).

## Como ler

| Métrica | Ruim | Ok | Bom | Referência |
|---|---|---|---|---|
| CTR (vídeo longo) | < 2% | 2–5% | > 5% | O YouTube diz que metade dos canais fica entre 2% e 10% |
| Fica até 0:30 | < 45% | 45–60% | > 60% | Melhor vídeo do canal hoje: ~40% aos 36 s |
| % assistido (12–20 min) | < 20% | 20–35% | > 35% | #3: 31% · #4: 30% · #6: 20% |
| Inscritos por mil views | < 5 | 5–15 | > 15 | Canal hoje: 18 nos longos, 1 nos Shorts |
| Views de sugeridos | < 5% | 5–15% | > 15% | Canal hoje: 4% |

- **CTR baixo e retenção boa:** o problema é thumbnail ou título. Testar outra thumbnail ("Testar e comparar" no Studio).
- **CTR bom e retenção ruim aos 30 s:** a abertura não cumpre o que a thumbnail promete.
- **Muitas views de playlist e poucas de sugeridos:** falta tela final e card.

## Linha de base por vídeo (até 14/10/2026)

| Vídeo | Duração | Views | Views eng. | Duração média | % assistido | Inscritos |
|---|---|---:|---:|---|---:|---:|
| Começando com Rust | 6:04 | 4.486 | 3.574 | 1:34 | 25,9% | 96 |
| #3 Jogo de adivinhação | 14:15 | 1.309 | 1.294 | 4:27 | 31,3% | 16 |
| #2 Instalando no Windows | 5:19 | 1.294 | 1.257 | 1:57 | 36,7% | 13 |
| #1 Por que aprender Rust | 1:54 | 1.180 | 1.099 | 1:00 | 53,2% | 22 |
| #4 Variáveis | 15:42 | 496 | 489 | 4:40 | 29,8% | 3 |
| #4 Ownership | 19:09 | 393 | 378 | 4:48 | 25,1% | 8 |
| #7 Módulos na prática | 19:01 | 241 | 235 | 3:39 | 19,2% | 4 |
| #5 p2 Structs | 19:37 | 223 | 222 | 3:38 | 18,6% | 12 |
| #6 Enums | 19:48 | 183 | 172 | 3:58 | 20,1% | 1 |
| #5 p1 Structs | 10:19 | 169 | 164 | 2:45 | 26,8% | 5 |
| #8 Módulos | 10:42 | 102 | 92 | 2:20 | 21,9% | 3 |
| #10 Erros | 41:29 | 91 | 74 | 1:43 | 4,2% | 2 |
| #9 Coleções | 56:40 | 90 | 71 | 3:42 | 6,6% | 3 |
| macOS | 10:49 | 43 | 39 | 1:03 | 9,8% | 0 |

## Teste: projeto vs aula

O Projeto #1 é um teste do formato. No **D+28** do projeto, comparar com o **#11 Parte 1** e o **#11 Parte 2**
também no D+28 deles (12/11/2026):

| | Views engajadas D+28 | % assistido | % que fica até 0:30 | Inscritos |
|---|---:|---:|---:|---:|
| #11 Parte 1 | | | | |
| #11 Parte 2 | | | | |
| Projeto #1 | | | | |

- **Projeto ganhou em views engajadas e em % assistido:** manter um projeto a cada 3–4 aulas.
- **Empatou ou perdeu:** fazer só os projetos do próprio Book (minigrep e servidor web) e continuar o curso.
