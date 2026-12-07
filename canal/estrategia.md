# Estratégia de conteúdo

> Decidido em 15/10/2026. Revisar em **19/11/2026**, 28 dias depois do Projeto #1, com os números do
> [teste projeto × aula](metricas.md#teste-projeto-vs-aula).

## 1. Formato: curso em ordem + série de níveis

**Decisão:** não trocar o curso por projetos. Os dois formatos andam juntos, cada um com uma função.

### Por que o curso em ordem continua sendo a base
- **É o que as pessoas buscam:** cerca de 80% dos termos de busca que trazem gente pro canal são "curso de rust".
- **A playlist segura a audiência:** 51% de todo o tempo de exibição vem de quem assiste em sequência. O curso está
  no #11 de ~20. Mudar o formato agora quebra a sequência no meio.
- **A didática funciona:** do meio pro fim, as aulas ficam entre as melhores do YouTube em retenção pra vídeos de
  duração parecida. O que derrubava a retenção era a abertura e os vídeos de 40–57 min, não o formato.
- **Rust pede ordem:** ownership, borrowing e lifetimes precisam de explicação dedicada. Num projeto, eles aparecem
  todos juntos na primeira função mais séria, e o iniciante trava. "Explicar quando aparece" deixa buracos.

### Por que vale também uma série de níveis (projetos que evoluem)
- Cada vídeo tem um **resultado concreto**, e isso ajuda na abertura e na thumbnail, que são os pontos fracos hoje.
- O vídeo **se sustenta sozinho** e pode ser achado por busca ("fazer X em Rust"), sem depender da aula anterior.
- Depois que a pessoa sabe o básico, é o que ela quer ver.

**O limite do dado a favor de projeto:** o #3 (jogo de adivinhação) é o melhor vídeo do canal, mas está no começo
da playlist, onde chega mais gente. Com um só vídeo, não dá pra separar o efeito do formato do efeito da posição.
Por isso o teste do Projeto #1.

### Como os dois se encaixam
1. **Até o #13 (closures e iterators):** a ordem do Book continua. Cada aula ensina construindo algo pequeno, em vez
   de exemplo solto, e um projeto entra a cada 3–4 aulas ([calendário](../roteiros/README.md)).
2. **Série de níveis em paralelo:** um sistema que cresce de vídeo em vídeo (rascunho abaixo). Cada nível aponta
   pra aula do curso que explica o conceito a fundo ("travou no borrow? a #4 Parte 2 explica"). Os níveis
   trazem gente nova, e as aulas seguram essa gente na playlist.
3. **Os números decidem o ritmo (19/11):**
   - Projeto #1 bem acima das aulas no D+28 → acelerar os níveis, alternando semana sim, semana não com o curso.
   - Empate ou abaixo → os níveis começam depois que os fundamentos acabarem (#13).

## 2. Série de níveis — rascunho

**Sistema:** um gerenciador de tarefas que começa no terminal e termina como serviço web. É fácil de entender,
todo dev já usou um, e cada nível pede o próximo conceito de Rust.

| Nível | O que o sistema ganha | Conceitos que aparecem | Aula do curso que reforça |
|---|---|---|---|
| 1 | Lista de tarefas no terminal, salva em arquivo | structs, enums, Vec, `match`, `Result`, `?` | #5, #6, #9, #10 |
| 2 | Testes e comandos (`add`, `done`, `list`) | testes, `impl`, módulos | #7, #8, #12 |
| 3 | Argumentos de verdade e JSON | crates (`clap`, `serde`), traits `derive` | #11 Parte 3, #14 |
| 4 | Filtros, busca e ordenação | closures e iterators | #13 |
| 5 | Vira API REST com Axum | async, tipos genéricos na prática | #11, #17 |
| 6 | Banco de dados (SQLite) | erros com `thiserror`, lifetimes em structs | #10, #11 Parte 4 |
| 7 | Vários usuários ao mesmo tempo | `Arc`, `Mutex`, concorrência | #16 |

Regras da série:
- O título diz o resultado: "Nível 3: meu gerenciador de tarefas em Rust agora salva em JSON".
- O código inicial de cada nível fica no GitHub (`niveis/nivel-N-inicio`), pra quem chega pela busca começar dali.
- Entre 12 e 18 min, com a mesma abertura de 30 s das aulas.
- Playlist própria: "Rust na prática: do terminal à API".

## 3. Blog / site do curso e SEO

**Um blog aumenta o SEO dos vídeos?** No YouTube, quase nada diretamente. A busca do YouTube ordena os vídeos pelo
que acontece dentro dele: título, descrição e legenda batendo com a busca, e quanto as pessoas assistem.
Links de fora contam pouco, e hoje sites externos trazem só 1% das views.

**Onde o blog ajuda de verdade: no Google.**
- Tem pouco conteúdo de Rust escrito em português. Uma página bem feita pode aparecer pra "como instalar rust no
  windows" ou "ownership rust explicado", e o Google mostra o vídeo embutido junto.
- **Erros do compilador:** muita gente pesquisa a mensagem de erro, como "error E0382 borrow of moved value". Os
  roteiros novos já trazem as mensagens reais, então cada erro pode virar uma página curta com a explicação e o
  vídeo no ponto certo.
- É audiência sua, fora do algoritmo do YouTube.

**Decisão (15/10/2026):** site próprio em **Next.js 16** (o mesmo stack dos outros projetos, deploy na Vercel), no
projeto `~/Documents/rustando-site`. A ideia inicial era mdBook; o Next dá controle total de SEO e GEO (dados
estruturados, `llms.txt`, imagens de compartilhamento). Detalhes técnicos no README do projeto.
- Cada aula vira um capítulo: resumo, código, erros com as mensagens reais e o vídeo embutido.
- O material já existe: roteiros, código e as legendas corrigidas (`legendas/*.txt`) viram texto quase direto.
- Começar com 3 páginas (instalação, #3 e Projeto #1), cadastrar no Google Search Console e medir depois de 2 meses.

**Prioridade:** depois das tarefas do Studio (cortes, legendas, capítulos). O site não resolve a abertura dos
vídeos nem a legenda errada, que são os problemas que mais pesam hoje.
