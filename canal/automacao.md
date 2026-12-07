# Automação do canal (esteira semanal)

> Criado em 30/11/2026. A base continua sendo o **Curso de Rust seguindo o Rust Book, gravado por você**
> (ver [padroes.md](padroes.md) e [estrategia.md](estrategia.md)). A automação faz o trabalho de bastidor:
> pesquisa, edição, embalagem, Shorts e medição. **Nada vai a público sem o seu "sim".**

## Peças

| Peça | Onde | Estado |
|---|---|---|
| Editor (pausas, erros, gancho, capítulos, legenda, descrição, Shorts) | Clipes → aba 🎬 Editor (`localhost:4200`) | ✅ pronto (30/11) |
| Shorts 9:16 com recorte do código + fila do @rustando | Clipes → Cortes / Fila de posts | ✅ pronto |
| Thumbnail | `~/Documents/thumbgen` (preset "Projeto" + Ferris + nota à mão; PNG por linha de comando na rota `/render`) | ✅ pronto (30/11) |
| Pesquisa de pautas (outliers, formatos de título em alta, canais parecidos, transcrição/comentários de vídeos) | conector **TubeLab** (só leitura, não publica) | ⚠️ conectado em 30/11, **saldo 0 créditos**: precisa de plano/créditos |
| Métricas do canal | MCP do **vidIQ** (150 créditos/mês, renova dia 15) | ✅ existe |
| Upload + legenda + capítulos pela API | YouTube Data API (OAuth seu), aba ▶️ YouTube do Clipes | ✅ conectado (30/11); login vence a cada 7 dias |
| Curva de retenção por vídeo | YouTube Analytics API (mesma credencial) | ✅ |
| **Vídeo narrado gerado** (roteiro → voz do canal + telas + legenda) | `clipes/lib/narrado.js`, `node scripts/narrado.mjs roteiro.json` | ✅ pronto (06/12) |
| Pautas de IA + Rust | [pautas-ia-e-rust.md](pautas-ia-e-rust.md) | ✅ 06/12 |
| Gravação nova → edição automática | Clipes vigiando `~/Movies/Rustando/` | 🔜 próximo passo |

## Semana (cadência de 1 vídeo longo por quinta + 2 Shorts)

| Quando | O quê | Quem |
|---|---|---|
| **Seg 9h** | Radar de pautas: TubeLab (outliers de Rust/programação pt-BR e EN), vidIQ (buscas "curso de rust"), métricas da semana → `canal/radar/AAAA-MM-DD.md` com 3 pautas e o roteiro da próxima aula ajustado | automático |
| **Ter–Qua** | Gravar a aula. Salvar em `~/Movies/Rustando/` | **você** |
| ao salvar | Editor analisa sozinho → plano pronto → aviso no Mac | automático |
| depois do aviso | Revisar o plano (10 min: prévia editada, ligar/desligar cortes) → Renderizar | **você** |
| após o render | Thumbnail (thumbgen), título, descrição com capítulos, legenda `.srt`, Shorts renderizados | automático |
| **Qui 12h** | Publicar. Com a API: sobe **privado** com tudo preenchido, você confere e troca pra público. Sem a API: checklist com os arquivos prontos | **você aprova** |
| **Ter e Sex** | 1 Short por dia (máx. 2/semana, nunca vários no mesmo dia). "Vídeo relacionado" apontando pra aula: só pelo Studio no computador (a API não deixa) | você posta / aprova |
| **D+2 e D+7** | Pós-publicação: retenção (onde a audiência saiu) cruzada com a transcrição → vira regra em `padroes.md` e ajusta o prompt do Editor | automático |
| **Dia 15** | Revisão mensal: `metricas.md`, teste projeto × aula, plano do mês | automático + 15 min seus |

## Vídeos que eu faço sozinho (sem gravação sua)

Só **Shorts**, que entram na cota de 2 por semana, e sempre com aprovação antes de publicar:

1. **"Erro do compilador em 40 s"**: um por erro de `rustando-site/content/erros` (12 prontos: E0382, E0499, E0502, E0308…).
   O código é compilado de verdade (a mensagem do `rustc` é real), a tela é animada (digitando → erro → correção) e a legenda vem do texto do site.
2. **Cortes dos vídeos antigos**: o Editor também roda nas aulas já publicadas, o que dá estoque de Shorts sem gravar nada.

Narração: só legenda + trilha, ou TTS com a sua voz (o F5-TTS do Intérprete). Com a sua voz clonada,
**marcar "conteúdo alterado ou sintético"** no upload (regra do YouTube), e você escuta antes de aprovar.
Aulas longas do curso continuam sendo só gravadas por você: é o que dá a retenção do meio do vídeo e os 18 inscritos por mil views.

## Regras da esteira

- Público só com "sim" explícito (título, descrição, publicação, Shorts). A automação prepara e agenda **como privado**.
- Projeto de API não auditado no Google: todo upload sai privado até a auditoria. Isso é bom aqui, porque funciona como portão de aprovação.
- Quota padrão de 10 mil unidades/dia: legenda custa 400 e update 50. Upload: conferir no Cloud Console (a doc mudou em 2026).
- Desde 12/2025, vídeo vertical de até 3 min vira Short. Pelos dados do canal, os curtos (15–40 s) foram melhor, então o Editor mira 20–58 s.

## O que falta de você

1. Pôr créditos no TubeLab (o radar de segunda depende dele; sem crédito, o radar usa só o vidIQ).
2. Criar o OAuth da YouTube Data API + Analytics API (Google Cloud → projeto "rustando" → tela de consentimento → credencial "App para computador"),
   salvar o `client_secret.json` em `~/Documents/clipes/dados/` e me avisar. O login é feito por você no navegador.
3. Dizer "sim" pras tarefas agendadas (radar de segunda, pós-publicação, revisão do dia 15).

## Vídeos narrados (gerados, 06/12/2026)

- **Roteiro** em `canal/narrados/<id>.json`: cenas com as falas e a tela de cada fala (capa, texto, lista, código Rust com linhas destacadas, barras).
- **Gerar:** `cd ~/Documents/clipes && node scripts/narrado.mjs ~/Documents/rustando/canal/narrados/<id>.json` → `clipes/dados/narrados/<id>/<id>.mp4` + `.srt`.
  Short (9:16) sai com legenda queimada; 16:9 sai limpo, com o .srt pra subir junto.
- **Voz do canal:** `clipes/dados/voz-canal.json`. Desde 07/12: **a voz do Carlos** clonada pelo Chatterbox (MIT, local) a partir
  de uma gravação limpa de 1 min feita no Gravador do iPhone (sem perdas), trecho de 17 s "Pensa assim, cada valor tem um dono..."
  (`~/.local/share/rustando-voz/referencias/carlos-ref-explicando.wav`; a gravação inteira, limpa, está em `carlos-gravacao-limpa.wav`).
  Semelhança com a voz real: **0,95** (a referência antiga, tirada da aula, dava 0,84) e o "Rust" passou a sair com a pronúncia dele.
  Todo upload sai com "conteúdo alterado ou sintético". Alternativas: narrador neutro (`narrador-pt-br.wav`), Kokoro (`"motor": "kokoro"`)
  ou ElevenLabs (`"motor": "elevenlabs"`, `"voz"`: voice_id, chave em `~/.local/share/rustando-voz/elevenlabs.key`; pago, conta dele;
  a mesma gravação serve pra clonar lá).
- **Trilha de fundo (desde 07/12):** lofi gerado do zero por `clipes/voz/lofi.py` (síntese em numpy: piano elétrico, baixo, bateria
  com swing e chiado de vinil; nenhum sample de terceiros, então sem licença nem Content ID). 4 faixas de 8 min em `clipes/dados/trilhas/*.flac`;
  cada vídeo pega sempre a mesma (pelo id). Na montagem a trilha entra a −18 dB, abaixa mais quando a voz fala (sidechain) e sai em fade.
  Config em `clipes/dados/trilha.json` (`volumeDb`, `ativa`). Faixa nova: `python voz/lofi.py dados/trilhas/lofi-5.wav 5 8` e converter pra FLAC.
- **Refazer vídeo publicado** (status `"refazer"` na pauta): a esteira re-renderiza com o mesmo roteiro (voz/trilha atuais), sobe a versão nova
  com o mesmo título, descrição e playlist, coloca ela na posição da antiga e deixa a antiga **privada** (não apaga; dá pra voltar no Studio).
  O id antigo fica em `videoIdAntigo`. Em 07/12 os 20 vídeos gerados foram refeitos com a voz nova + lofi (somavam 251 views, nenhum comentário).
- Licenças: Kokoro (Apache 2.0) e Chatterbox (MIT) permitem uso comercial. O F5-TTS pt-BR foi descartado: licença não comercial.

## Playlists (06/12/2026)

| Playlist | Visibilidade | O que entra |
|---|---|---|
| Curso de Rust do Zero – Completo e Prático 🦀 | pública | aulas em ordem do Rust Book (18; corrigida a ordem do #5 e incluídos #8, #11 Parte 3 e a instalação no macOS) |
| IA em Rust na prática: agentes, MCP e LLMs 🦀 | pública | MCP Server, Agente P1, P2 → próximos da Série A |
| IA em Rust em 1 minuto (Shorts) | pública | os 11 Shorts do agente + Shorts de conceito de IA |
| Rust em 1 minuto (Shorts) | pública | Shorts de structs, enums, módulos, erros |
| Novidades do Rust | pública | notícias/versões (Série C, notícia da semana) |
| IA do zero em Rust: Machine Learning e LLMs por dentro | **privada** até o 1º vídeo | Série B |
| Rust explicado: tudo sobre cada assunto | **privada** até o 1º vídeo | Série C, "tudo explicado" |

Fora de playlist de propósito: duplicados privados (#2, #10, "Seu código em um arquivo só é um caos"), avisos de "vídeo novo",
"Details in nature", o Short do @letsgetrusty, a live e o vídeo da proposta SEFAZ-PI. As playlists vazias "InboxAI" e
"Rust Bookshelf (NotebookLM)" continuam públicas e sem vídeo (não aparecem no canal); apagar só com o seu ok.
Todo vídeo novo entra na playlist da série dele no upload.

## Esteira em loop (06/12/2026)

O Clipes (`npm start`) roda a esteira a cada 30 min: `clipes/lib/esteira.js`, config em `clipes/dados/esteira.json`, fila em `clipes/dados/esteira-pautas.json`.

1. Vê os próximos horários livres (8 dias à frente): **ter 12h Short de IA**, **sex 12h Short de Rust**, **sáb 10h explicador 16:9**.
2. Pega a próxima pauta pendente daquele tipo/série.
3. Roteiro pelo Claude (Opus) no padrão do canal, conferido: formato, tamanho das falas, e **todo código Rust da tela compila** (rustc). Até 3 tentativas.
4. Vídeo narrado na voz do canal, com cada fala conferida pelo Whisper (refaz a que sair errada).
5. Upload **privado com publishAt** (vira público sozinho no horário), legenda .srt, thumbnail (explicador), playlist da série
   (playlist privada vira pública no 1º vídeo).
6. Erro em qualquer etapa: a pauta fica `erro` com o motivo, e o horário vai pra próxima.

Pausar: `"ativo": false` em `esteira.json`. Ver a fila: `GET /api/esteira`. Rodar agora: `POST /api/esteira/ciclo`.
**Depende de:** Clipes aberto. O app do Google está em produção desde 07/12, então o login não vence mais a cada 7 dias.
