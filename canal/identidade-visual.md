# Identidade visual — logo, banner, thumbnails e página do canal

> Análise de 15/10/2026. Os arquivos estão em [identidade/](identidade/). Comece pela
> [comparação](identidade/comparacao.png) e pelo [painel das thumbnails atuais](identidade/thumbnails-atuais.png).

## O que está bom e fica

- **O nome "Rustando"** (@rustando): curto, fácil de lembrar, em português e sem ambiguidade com o jogo Rust.
- **O mascote de óculos.** É o que diferencia o canal: todo canal de Rust usa o Ferris genérico, e o seu tem cara
  própria. Ele já está no banner, no avatar e nas 9 thumbnails mais vistas (Começando até #7).
- **A paleta:** fundo escuro, laranja do Rust e texto creme. Já está no banner e em quase todas as thumbnails.

## O que precisa melhorar

### 1. Banner: o nome é cortado no celular
O YouTube só garante que a faixa central de **1546 × 423 px** (num banner de 2560 × 1440) aparece em todos os
aparelhos. No banner atual, o "RUSTANDO" e o "APRENDA RUST EM PORTUGUÊS" começam fora dela: **no celular aparece
"…TANDO"**. O celular responde por 46% das views do canal. Falta também dizer o que o canal entrega e com que
frequência.

**Proposta pronta:** [identidade/banner_proposta.png](identidade/banner_proposta.png) (2560 × 1440, pronto pra
enviar). A versão [com as guias](identidade/banner_proposta_guias.png) mostra a área segura.
- Nome, "Curso de Rust em português, do zero aos projetos" e "Vídeo novo toda quinta" **dentro da área segura**.
- O mesmo mascote e a mesma paleta do banner atual.
- **Só use "toda quinta" se for manter o ritmo.** Se não, troque por "vídeo novo toda semana". Pra editar, abra
  [identidade/fonte/banner.html](identidade/fonte/banner.html) no navegador, mude o texto e tire um print em 2560 × 1440.

### 2. Avatar: ilegível no tamanho em que aparece
O avatar aparece com **24–40 px** nos comentários, na busca e na lista de inscrições. Com esse tamanho, o atual vira
uma mancha clara: o "RUSTANDO", a placa e o notebook não se leem. É também a única peça com fundo claro.

**Conceito:** [identidade/avatar_conceito.png](identidade/avatar_conceito.png) (800 × 800). Só o rosto de óculos,
fundo escuro e sem texto. Reconhecível mesmo com 24 px. É um recorte do banner pra mostrar a ideia: **a versão
final deve ser o rosto redesenhado limpo**, com uma margem em volta e as orelhas inteiras (ver "Mascote oficial").

### 3. Três estilos de thumbnail no mesmo canal
| Geração | Vídeos | Estilo |
|---|---|---|
| 1 | Começando até #7 | texto enorme condensado, "CURSO DE RUST #N", mascote de óculos com plaquinha |
| 2 | #8 e macOS | #8: infográfico azul · macOS: outro layout, Ferris pequeno |
| 3 | #9 até #11 | thumbgen: limpo e escuro, mas com o **Ferris genérico** e texto bem menor |

A geração 3 é a mais organizada, mas perdeu duas coisas da geração 1: o mascote do canal e o **texto grande**. No
celular, a thumbnail aparece com ~170 px de largura. Ali só o título é lido. Os chips de código e o subtítulo somem.

**Padrão novo (thumbgen):**
- Layout da geração 3 (badge `#N`, fundo escuro, marca RUSTANDO) com **título condensado e grande** (fonte tipo
  Anton, ~140–160 px, até 4 palavras em 2 linhas).
- **Mascote de óculos** no lugar do Ferris genérico, com a expressão ligada ao tema: assustado nos vídeos de erro,
  comemorando nos de projeto.
- Subtítulo opcional e curto. Os chips são decoração: não coloque informação importante neles.
- Antes de publicar, olhar a thumbnail com **170 px de largura**. Se o título não der pra ler, diminua as palavras.
- Não precisa refazer as antigas. Se for mexer em alguma, comece pelo #8 e pelo macOS, que são as que mais destoam.

### 4. O mascote muda de desenho a cada peça
O avatar (casco com espinhos), o banner (topo pontudo, tipo orelhas) e as thumbnails de geração 1 mostram variações
do mesmo personagem. O notebook do banner tem um texto sem sentido ("f.>"), coisa típica de imagem gerada por IA.
Falta uma **versão oficial** pra reaproveitar em tudo.

## Mascote oficial — o que pedir (pra IA de imagem ou designer)

- **Personagem:** caranguejo laranja no estilo do Ferris, com óculos redondos pretos, olhos grandes com brilho,
  sorriso aberto, contorno preto grosso e cores chapadas com sombra simples. Usar o desenho do banner atual como
  referência.
- **Arquivos:** PNG com **fundo transparente**, 2000 px, **sem nenhum texto no desenho**. O texto entra depois, por
  cima, no thumbgen ou no banner. É assim que se evita erro tipo "f.>".
- **Poses:** (1) só o rosto/cabeça de frente, pro avatar · (2) corpo inteiro acenando · (3) segurando uma placa em
  branco · (4) com notebook de tela em branco · (5) assustado (vídeos de erro do compilador) · (6) comemorando
  (vídeos de projeto) · (7) pensando (aulas de conceito).
- **Depois:** trocar o `art` dos `.json` do thumbgen por essas poses.
- **Direitos:** o Ferris é de domínio público, então pode criar em cima dele. **Não use o logo oficial do Rust** (a
  engrenagem com o R), que é marca registrada da Rust Foundation. As engrenagens genéricas do banner não têm problema.

## Paleta e fontes

| Uso | Valor |
|---|---|
| Fundo | `#0b0b0e` (thumbgen) ou `#222222` (banner). Escolha um e use nos dois |
| Laranja principal | `#F05A22` · degradê `#FFB05C → #F04E23` |
| Texto claro | `#FBEBD3` (creme) |
| Código / sucesso | `#6BCB77` (verde) |
| Títulos | condensada bem pesada (Anton ou similar) |
| Texto de apoio | Inter / Helvetica, bold |
| Código | monoespaçada (JetBrains Mono, SF Mono) |

## Página do canal (Studio → Personalização)

- **Descrição do canal.** Hoje é uma linha só. Os primeiros ~150 caracteres aparecem na busca:
```text
Curso de Rust em português, do zero aos projetos. Aulas seguindo o livro oficial (The Rust Book), com o código de todas as aulas no GitHub e projetos práticos. Vídeo novo toda quinta.

▶ Comece aqui: https://youtu.be/iZd-s9THv1U
📺 Curso completo (playlist): https://www.youtube.com/playlist?list=PL5_WhrqTYdknQk5oVabIuLuJFE0RFZ55B
💻 Código: https://github.com/carlosrobert0/rustando
📖 Curso em texto: https://rustando.vercel.app

Ownership, borrowing, structs, enums, traits, lifetimes, testes e muito mais, explicado em português, com os erros do compilador mostrados e resolvidos na tela.
```
- **Palavras-chave do canal** (Configurações → Canal): `curso de rust, rust em português, linguagem rust,
  programação rust, rust para iniciantes, aprender rust, rustlang, rust brasil, rust book`.
- **Trailer pra quem não é inscrito:** o "Começando com Rust", depois dos cortes. É o vídeo que mais converte em
  inscrito. Mais pra frente, um trailer próprio de 45–60 s.
- **Vídeo em destaque pra inscritos:** o mais recente.
- **Seções da página inicial, nesta ordem:** Curso de Rust do Zero (playlist) · Projetos em Rust · Mais populares ·
  Shorts.
- **Links no banner:** site do curso (https://rustando.vercel.app) e GitHub.
- **Marca d'água** (Personalização → Branding): o avatar novo, "vídeo inteiro". Vira um botão de inscrição em todo vídeo.

## Checklist
- [ ] Enviar o [banner novo](identidade/banner_proposta.png) (decidir antes entre "toda quinta" e "toda semana")
- [ ] Encomendar o mascote oficial (poses acima) e fazer o avatar final com o rosto
- [ ] Trocar a descrição do canal e as palavras-chave
- [ ] Trailer, vídeo em destaque, seções e marca d'água
- [ ] Thumbgen: fonte condensada, título maior e mascote de óculos (próxima thumbnail já no padrão novo)
