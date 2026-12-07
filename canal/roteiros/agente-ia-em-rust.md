# Roteiro: Agente de IA em Rust do zero (Claude + MCP)

> Duração alvo: 16–18 min. Segue os [padrões do canal](../padroes.md).
> Continuação direta do [MCP Server em Rust](mcp-server-em-rust.md) (https://youtu.be/BCGqlaUsEd4): o agente usa
> o mesmo weather server como fonte das tools.
> Legenda: **[TELA]** = o que aparece/fazer na gravação · **[FALA]** = narração.

**Por que este vídeo agora:** 10 dos 20 projetos Rust que mais cresceram no GitHub em out/2026 são infraestrutura
pra agentes de IA. E ele reaproveita o vídeo anterior: "dei tools pro Claude" → "agora eu escrevi o agente".

**Título sugerido:** `Criei meu próprio agente de IA em Rust (Claude + MCP) | Projeto em Rust`
**Thumbnail (máx. 4 palavras):** `MEU AGENTE EM RUST`, com o terminal mostrando `🔧 get_forecast`

**Decisão técnica:** sem framework de agente (Rig etc.). O agent loop é escrito na mão com `reqwest` e
`serde_json`, chamando a API do Claude por HTTP. Motivos: não existe SDK oficial da Anthropic pra Rust, o vídeo
ensina como um agente funciona por dentro, e a gente reaproveita os crates que o público já viu no vídeo do MCP.
O lado MCP usa o `rmcp` como **client**.

**Versões testadas (09/11/2026):** `rmcp 3.9` (client), `reqwest 0.12`, Rust 1.99. O weather server continua
compilado com o `rmcp 0.3` do vídeo anterior, e os dois conversam sem problema.

---

## 0:00 — Abertura (resultado na tela)

**[TELA]** Terminal, fonte grande. Já rodando:

```text
Tools disponíveis: ["get_alerts", "get_forecast"]

Você: vai chover em Sacramento amanhã?
  🔧 get_forecast {"latitude":38.58,"longitude":-121.49}

Claude: Amanhã em Sacramento ...
```

**[FALA]**
"Isso não é o Claude Desktop. É um programa de 130 linhas em Rust que eu escrevi.
Ele conversa com o Claude, decide sozinho quando chamar uma ferramenta, executa e responde.
Isso é um agente de IA, e hoje você vai escrever o seu do zero, sem framework.
No vídeo passado a gente criou um MCP server. Hoje a gente cria o outro lado: quem usa ele.
E a primeira versão vai responder… nada. Eu vou mostrar por quê. Abre o terminal e vem comigo."

**[TELA]** Corte seco.

---

## 0:30 — O que é um agente (1 min)

**[TELA]** Diagrama em loop:

```text
Você → [agente] → Claude
                    │
          "quero usar get_forecast"  (stop_reason: tool_use)
                    ▼
        [agente] → MCP server → API do clima
                    │
          resultado (tool_result)
                    ▼
                 Claude → "Amanhã em Sacramento..."  (stop_reason: end_turn)
```

**[FALA]**
"Um agente é, no fundo, um loop.
Você manda a pergunta pro Claude, junto com a lista de tools que ele pode usar.
O Claude não executa nada. Ele responde: 'quero chamar a tool tal, com esses argumentos'.
Quem executa é o nosso programa. Ele devolve o resultado, e o Claude decide: chamo outra tool ou já respondo?
Isso se repete até ele responder com texto. Esse loop é o agent loop, e a gente vai escrever ele inteiro."

---

## 1:30 — Setup

**[TELA]** Terminal. Ao lado da pasta `weather` do vídeo anterior:

```bash
cargo new agente
cd agente
```

**[TELA]** `Cargo.toml`:

```toml
[package]
name = "agente"
version = "0.1.0"
edition = "2024"

[dependencies]
rmcp = { version = "3.9", features = ["client", "transport-child-process"] }
tokio = { version = "1", features = ["full"] }
reqwest = { version = "0.12", features = ["json"] }
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
anyhow = "1.0"
```

**[FALA]**
"Quase os mesmos crates do vídeo do MCP. A diferença está no `rmcp`: lá a gente ligou `server`, aqui a gente liga
`client` e `transport-child-process`. Esse transport sobe o MCP server como processo filho e conversa com ele
pelo stdin e stdout, exatamente como o Claude Desktop fazia."

### API key

**[TELA]** console.anthropic.com → API Keys → Create Key. **Borrar a chave na edição.**

```bash
export ANTHROPIC_API_KEY="sk-ant-..."
```

**[FALA]**
"Pra falar com o Claude pela API, você precisa de uma API key, que você cria no console da Anthropic.
A gente coloca numa variável de ambiente. Nunca escreva a chave no código e nunca suba ela pro GitHub.
É pago por uso, mas cada pergunta deste vídeo custa poucos centavos."

---

## 3:00 — Imports e constantes

**[TELA]** `src/main.rs`:

```rust
use anyhow::{Result, bail};
use rmcp::{
    ServiceExt,
    model::CallToolRequestParams,
    transport::TokioChildProcess,
};
use serde::Deserialize;
use serde_json::{Value, json};
use std::io::{self, Write};
use tokio::process::Command;

const API_URL: &str = "https://api.anthropic.com/v1/messages";
const MODEL: &str = "claude-opus-5-5";
const WEATHER_SERVER: &str = "../weather/target/release/weather";
```

**[FALA]**
"A URL da API de mensagens, o modelo, que é o Claude Opus 5.5, e o caminho do binário do weather server que a gente
compilou no vídeo passado. Se você não viu, o link está aqui em cima.
O `json!` e o `Value` do `serde_json` vão ser nossos melhores amigos hoje: a API fala JSON, e o `json!` deixa
montar um JSON em Rust quase como se fosse JavaScript."

---

## 3:45 — Conectando no MCP server

**[TELA]** Começa a `main`:

```rust
#[tokio::main]
async fn main() -> Result<()> {
    let api_key = std::env::var("ANTHROPIC_API_KEY")?;
    let http = reqwest::Client::new();

    // 1. Sobe o weather server como processo filho e conecta via stdio
    let mcp = ().serve(TokioChildProcess::new(Command::new(WEATHER_SERVER))?).await?;
```

**[FALA]**
"Lemos a API key do ambiente. Se ela não existir, o `?` encerra com erro, e é isso que a gente quer.
Agora a linha mais interessante: `TokioChildProcess::new` sobe o binário do weather como processo filho.
E o `().serve(...)`: no server, a gente chamava `serve` em cima da struct `Weather`. Aqui o nosso client não
precisa de comportamento nenhum, então a gente usa o unit type, o `()`. O `rmcp` já implementa um client padrão
pra ele.
O `serve` faz o handshake do protocolo, e a partir daqui o `mcp` é a nossa conexão com o server."

> **Gancho de retenção:** "E lembra que no vídeo passado `println!` era proibido? Aqui é liberado. Daqui a pouco
> eu explico por quê."

---

## 4:45 — Descobrindo as tools

**[TELA]**

```rust
    // 2. Pergunta pro server quais tools ele tem e converte pro formato do Claude
    let tools: Vec<Value> = mcp
        .list_all_tools()
        .await?
        .into_iter()
        .map(|tool| {
            json!({
                "name": tool.name,
                "description": tool.description,
                "input_schema": tool.input_schema,
            })
        })
        .collect();

    let names: Vec<&str> = tools.iter().filter_map(|t| t["name"].as_str()).collect();
    println!("Tools disponíveis: {names:?}");
```

**[FALA]**
"`list_all_tools` pergunta pro server: 'que tools você tem?'. Isso é o `tools/list` do protocolo.
Cada tool do MCP vem com nome, descrição e o JSON Schema dos parâmetros, aquele que o `schemars` gerou a partir da
struct `MCPForecastRequest` no vídeo passado.
E olha que conveniente: a API do Claude pede exatamente essas três coisas, com os nomes `name`, `description` e
`input_schema`. Então é só um `map` convertendo um formato no outro.
Repare que o agente não sabe nada de clima. Se amanhã o server ganhar uma tool nova, o agente já usa, sem mudar uma
linha aqui."

**[TELA]** `cargo run` agora (ainda sem o resto). Mostra `Tools disponíveis: ["get_alerts", "get_forecast"]`.

**[FALA]**
"E aqui a resposta do `println!`: no server, o stdout era o canal do protocolo. Aqui, o canal com o server é o
stdin e o stdout do **processo filho**. O stdout do agente é só o nosso terminal. Pode imprimir à vontade."

---

## 6:00 — Chamando o Claude

**[TELA]** Acima da `main`, a struct da resposta:

```rust
#[derive(Debug, Deserialize)]
struct ClaudeResponse {
    content: Vec<Value>,
    stop_reason: Option<String>,
}
```

**[FALA]**
"Da resposta da API a gente só precisa de dois campos. O `content`, que é uma lista de blocos: texto, pedido de
tool e outros. A gente guarda como `Value` porque o tipo do bloco varia, e a gente vai devolver esses blocos pra API
do jeito que vieram. E o `stop_reason`, que diz **por que** o Claude parou de escrever. Guarda esse campo."

**[TELA]**

```rust
async fn ask_claude(
    http: &reqwest::Client,
    api_key: &str,
    tools: &[Value],
    messages: &[Value],
) -> Result<ClaudeResponse> {
    let body = json!({
        "model": MODEL,
        "max_tokens": 16000,
        "output_config": { "effort": "low" },
        "fallbacks": "default",
        "system": "Você é um assistente de clima. Responda sempre em português.",
        "tools": tools,
        "messages": messages,
    });

    let rsp = http
        .post(API_URL)
        .header("x-api-key", api_key)
        .header("anthropic-version", "2026-10-21")
        .header("anthropic-beta", "server-side-fallback-2026-07-01")
        .json(&body)
        .send()
        .await?;

    if !rsp.status().is_success() {
        bail!("API error {}: {}", rsp.status(), rsp.text().await?);
    }
    Ok(rsp.json::<ClaudeResponse>().await?)
}
```

**[FALA]**
"O corpo da requisição, campo por campo:
`model`: o modelo.
`max_tokens`: o limite de tamanho da resposta.
`effort` em `low`: quanto o modelo pensa antes de responder. Pra pergunta de clima, pouco esforço já resolve, e fica
mais rápido e mais barato.
`fallbacks`: se o modelo recusar o pedido por segurança, a API tenta de novo em outro modelo automaticamente. Ele
precisa daquele header `anthropic-beta`.
`system`: a instrução de comportamento. Aqui, responder em português.
`tools`: a lista que veio do MCP server.
`messages`: o histórico da conversa.

Nos headers: a API key, e o `anthropic-version`, que é obrigatório.
E se o status não for de sucesso, o `bail!` do `anyhow` devolve um erro com a mensagem da API. Isso salva horas de
debug: chave errada, campo errado, a API te diz exatamente o quê."

---

## 7:45 — A primeira tentativa (erro proposital)

**[TELA]** Versão ingênua dentro da `main`, só uma pergunta fixa:

```rust
    let messages = vec![json!({ "role": "user", "content": "Vai chover em Sacramento amanhã?" })];
    let response = ask_claude(&http, &api_key, &tools, &messages).await?;

    for block in &response.content {
        if block["type"] == "text" {
            println!("Claude: {}", block["text"]);
        }
    }
```

**[TELA]** `cargo run`. Sai pouca coisa ou nada de texto. **Gravar a saída real.**

**[FALA]**
"Roda… e o Claude não respondeu a previsão. Por quê?
Bora imprimir o `stop_reason` e o `content` inteiro."

**[TELA]** Acrescenta `println!("{:?}\n{:#?}", response.stop_reason, response.content);` e roda de novo.
Destacar `Some("tool_use")` e o bloco:

```json
{
  "type": "tool_use",
  "id": "toolu_...",
  "name": "get_forecast",
  "input": { "latitude": 38.58, "longitude": -121.49 }
}
```

**[FALA]**
"Olha aí: `stop_reason` é `tool_use`. O Claude parou no meio, porque precisa de uma informação que ele não tem.
Ele está dizendo: 'chama `get_forecast` com essa latitude e essa longitude, e me devolve o resultado'.
E repara: eu perguntei de Sacramento, e ele mesmo converteu pra coordenadas.
A gente nunca executou o pedido. Então falta a peça principal: o loop."

---

## 9:00 — O agent loop

**[TELA]** Apaga a versão ingênua. Escreve o loop de conversa:

```rust
    let mut messages: Vec<Value> = Vec::new();

    loop {
        print!("\nVocê: ");
        io::stdout().flush()?;
        let mut input = String::new();
        if io::stdin().read_line(&mut input)? == 0 || input.trim() == "sair" {
            break;
        }
        messages.push(json!({ "role": "user", "content": input.trim() }));
```

**[FALA]**
"Primeiro um loop de conversa, como num chat: lê uma linha do terminal e coloca no histórico como mensagem do
`user`. O `flush` é porque o `print!` sem `ln` não aparece na tela sozinho.
Repare que o `messages` é declarado **fora** do loop. Ele é a memória do agente: a API não guarda nada entre uma
chamada e outra, então a cada chamada a gente manda a conversa inteira."

**[TELA]** Dentro, o agent loop:

```rust
        // 3. Agent loop: chama o Claude até ele parar de pedir tools
        loop {
            let response = ask_claude(&http, &api_key, &tools, &messages).await?;
            messages.push(json!({ "role": "assistant", "content": response.content }));

            if response.stop_reason.as_deref() == Some("refusal") {
                println!("\nClaude: (o pedido foi recusado)");
                break;
            }

            if response.stop_reason.as_deref() != Some("tool_use") {
                for block in &response.content {
                    if block["type"] == "text" {
                        println!("\nClaude: {}", block["text"].as_str().unwrap_or_default());
                    }
                }
                break;
            }
```

**[FALA]**
"Agora o coração. Um loop dentro do outro.
Chama o Claude e guarda a resposta no histórico como `assistant`. E aqui um detalhe importante: a gente guarda o
`content` **inteiro**, do jeito que veio. Além de texto e pedido de tool, ele pode trazer blocos de raciocínio do
modelo, e a API espera receber tudo de volta sem alteração.
Depois a gente olha o `stop_reason`:
Se for `refusal`, o modelo recusou. Avisa e sai.
Se **não** for `tool_use`, o Claude terminou: imprime o texto e sai do loop interno, de volta pro 'Você:'.
O `as_deref` de novo, igual no vídeo do MCP: transforma `Option<String>` em `Option<&str>`, pra comparar com
`Some("tool_use")` sem clonar.
E se for `tool_use`…"

---

## 11:00 — Executando as tools no MCP server

**[TELA]**

```rust
            // 4. Executa cada tool que o Claude pediu, no MCP server
            let mut results = Vec::new();
            for block in response.content.iter().filter(|b| b["type"] == "tool_use") {
                let name = block["name"].as_str().unwrap_or_default().to_string();
                println!("  🔧 {name} {}", block["input"]);

                let params = CallToolRequestParams::new(name)
                    .with_arguments(block["input"].as_object().cloned().unwrap_or_default());
                let text = match mcp.call_tool(params).await {
                    Ok(result) => result
                        .content
                        .iter()
                        .filter_map(|c| c.as_text().map(|t| t.text.clone()))
                        .collect::<Vec<_>>()
                        .join("\n"),
                    Err(e) => format!("Erro ao chamar a tool: {e}"),
                };

                results.push(json!({
                    "type": "tool_result",
                    "tool_use_id": block["id"],
                    "content": text,
                }));
            }
            messages.push(json!({ "role": "user", "content": results }));
        }
    }

    mcp.cancel().await?;
    Ok(())
}
```

**[FALA]**
"Filtramos os blocos `tool_use`. Pode vir mais de um na mesma resposta, e daqui a pouco você vai ver isso
acontecendo.
Pra cada um: pegamos o nome, imprimimos com o emoji de ferramenta pra gente acompanhar, e montamos o
`CallToolRequestParams` com o nome e os argumentos que o Claude escolheu.
O `call_tool` manda pro weather server. É o `tools/call` do protocolo, a mesma coisa que o Claude Desktop fazia.
A resposta do MCP é uma lista de conteúdos. A gente pega os de texto e junta.
Se der erro, a gente **não** derruba o programa: manda o erro como texto pro Claude, e ele explica pro usuário. É a
mesma decisão de design do server.

Depois, cada resultado vira um bloco `tool_result`, com o `tool_use_id` do pedido. É esse id que liga a resposta ao
pedido. E os resultados vão **todos juntos numa única mensagem** do `user`. Mandar separado confunde o modelo.

E o loop volta pro começo: chama o Claude de novo, agora com o resultado no histórico.
No fim, o `cancel` encerra a conexão e o processo filho."

---

## 13:00 — Rodando (melhor momento)

**[TELA]**

```bash
cargo run
```

Pergunta 1: *"vai chover em Sacramento amanhã?"* → `🔧 get_forecast` → resposta em português.

**[FALA]**
"Agora sim. Pediu a tool, a gente executou, o Claude leu o resultado e respondeu em português, mesmo com a API do
clima respondendo em inglês."

**[TELA]** Pergunta 2 (memória): *"e no fim de semana?"*

**[FALA]**
"Eu não falei a cidade. Mas o histórico está no `messages`, então ele sabe que é Sacramento."

**[TELA]** Pergunta 3 (várias tools): *"compara o clima de Miami e Seattle e me diz se tem algum alerta na
Flórida"* → aparecem vários `🔧` seguidos (duas `get_forecast` + uma `get_alerts`).

**[FALA]**
"E agora a melhor parte. Uma pergunta só, e olha os três 🔧: ele pediu a previsão das duas cidades e os alertas da
Flórida, a gente executou tudo, e ele juntou numa resposta só.
A gente não programou essa lógica em lugar nenhum. O agente decidiu sozinho."

> **CTA aqui** (logo depois do melhor momento):
> "Se você curtiu ver um agente nascendo em 130 linhas de Rust, deixa o like e se inscreve. Ajuda demais o canal."

---

## 14:30 — O que você acabou de construir

**[TELA]** O diagrama da abertura de novo, com cada caixa apontando pra linha do código.

**[FALA]**
"Recapitulando, com o código na tela:
`TokioChildProcess` e `serve`: conecta no MCP server.
`list_all_tools`: descobre as tools e converte pro formato do Claude.
`ask_claude`: uma requisição HTTP com o histórico e as tools.
`stop_reason`: decide se o loop continua.
`call_tool` e `tool_result`: executa e devolve.
Isso é o mesmo esqueleto do Claude Code, do Cursor e dos agentes que estão no topo do GitHub em 2026. Eles têm
mais tools, mais tratamento de erro e uma interface melhor, mas o loop é esse."

---

## 15:15 — Próximos passos (curto)

**[FALA]**
"Pra ir além:
Trocar o weather server por qualquer MCP server: de arquivos, do GitHub, de banco de dados. O agente não muda.
Conectar em mais de um server ao mesmo tempo e juntar as tools.
E colocar um limite de voltas no agent loop, pra ele nunca ficar preso pedindo tool pra sempre.
No próximo vídeo a gente dá uma cara pra esse agente: uma interface de terminal de verdade, com o ratatui."

> Confirmar o tema do próximo vídeo antes de gravar essa frase. Se mudar, trocar só a última linha.

---

## 15:45 — Encerramento (≤ 20 s)

**[TELA]** Tela final: vídeo do MCP server + playlist.

**[FALA]**
"Código completo na descrição. Se você ainda não viu como o weather server foi feito, o vídeo está aqui.
Comenta qual tool você daria pro seu agente. Até o próximo."

---

## Código final (`src/main.rs`, compilado e testado em 09/11/2026)

```rust
use anyhow::{Result, bail};
use rmcp::{
    ServiceExt,
    model::CallToolRequestParams,
    transport::TokioChildProcess,
};
use serde::Deserialize;
use serde_json::{Value, json};
use std::io::{self, Write};
use tokio::process::Command;

const API_URL: &str = "https://api.anthropic.com/v1/messages";
const MODEL: &str = "claude-opus-5-5";
const WEATHER_SERVER: &str = "../weather/target/release/weather";

#[derive(Debug, Deserialize)]
struct ClaudeResponse {
    content: Vec<Value>,
    stop_reason: Option<String>,
}

async fn ask_claude(
    http: &reqwest::Client,
    api_key: &str,
    tools: &[Value],
    messages: &[Value],
) -> Result<ClaudeResponse> {
    let body = json!({
        "model": MODEL,
        "max_tokens": 16000,
        "output_config": { "effort": "low" },
        "fallbacks": "default",
        "system": "Você é um assistente de clima. Responda sempre em português.",
        "tools": tools,
        "messages": messages,
    });

    let rsp = http
        .post(API_URL)
        .header("x-api-key", api_key)
        .header("anthropic-version", "2026-10-21")
        .header("anthropic-beta", "server-side-fallback-2026-07-01")
        .json(&body)
        .send()
        .await?;

    if !rsp.status().is_success() {
        bail!("API error {}: {}", rsp.status(), rsp.text().await?);
    }
    Ok(rsp.json::<ClaudeResponse>().await?)
}

#[tokio::main]
async fn main() -> Result<()> {
    let api_key = std::env::var("ANTHROPIC_API_KEY")?;
    let http = reqwest::Client::new();

    // 1. Sobe o weather server como processo filho e conecta via stdio
    let mcp = ().serve(TokioChildProcess::new(Command::new(WEATHER_SERVER))?).await?;

    // 2. Pergunta pro server quais tools ele tem e converte pro formato do Claude
    let tools: Vec<Value> = mcp
        .list_all_tools()
        .await?
        .into_iter()
        .map(|tool| {
            json!({
                "name": tool.name,
                "description": tool.description,
                "input_schema": tool.input_schema,
            })
        })
        .collect();

    let names: Vec<&str> = tools.iter().filter_map(|t| t["name"].as_str()).collect();
    println!("Tools disponíveis: {names:?}");

    let mut messages: Vec<Value> = Vec::new();

    loop {
        print!("\nVocê: ");
        io::stdout().flush()?;
        let mut input = String::new();
        if io::stdin().read_line(&mut input)? == 0 || input.trim() == "sair" {
            break;
        }
        messages.push(json!({ "role": "user", "content": input.trim() }));

        // 3. Agent loop: chama o Claude até ele parar de pedir tools
        loop {
            let response = ask_claude(&http, &api_key, &tools, &messages).await?;
            messages.push(json!({ "role": "assistant", "content": response.content }));

            if response.stop_reason.as_deref() == Some("refusal") {
                println!("\nClaude: (o pedido foi recusado)");
                break;
            }

            if response.stop_reason.as_deref() != Some("tool_use") {
                for block in &response.content {
                    if block["type"] == "text" {
                        println!("\nClaude: {}", block["text"].as_str().unwrap_or_default());
                    }
                }
                break;
            }

            // 4. Executa cada tool que o Claude pediu, no MCP server
            let mut results = Vec::new();
            for block in response.content.iter().filter(|b| b["type"] == "tool_use") {
                let name = block["name"].as_str().unwrap_or_default().to_string();
                println!("  🔧 {name} {}", block["input"]);

                let params = CallToolRequestParams::new(name)
                    .with_arguments(block["input"].as_object().cloned().unwrap_or_default());
                let text = match mcp.call_tool(params).await {
                    Ok(result) => result
                        .content
                        .iter()
                        .filter_map(|c| c.as_text().map(|t| t.text.clone()))
                        .collect::<Vec<_>>()
                        .join("\n"),
                    Err(e) => format!("Erro ao chamar a tool: {e}"),
                };

                results.push(json!({
                    "type": "tool_result",
                    "tool_use_id": block["id"],
                    "content": text,
                }));
            }
            messages.push(json!({ "role": "user", "content": results }));
        }
    }

    mcp.cancel().await?;
    Ok(())
}
```

---

## Descrição (rascunho)

```text
Crie um agente de IA do zero em Rust: ele conversa com o Claude pela API, descobre as tools de um MCP server e decide sozinho quando usar cada uma. Sem framework, só reqwest, serde_json e rmcp.
Continuação do vídeo "MCP Server em Rust": https://youtu.be/BCGqlaUsEd4

📌 Neste vídeo
• O que é um agent loop (e por que um agente é só um loop)
• Conectar num MCP server como client, com o rmcp
• Converter tools do MCP pro formato da API do Claude
• stop_reason: tool_use, end_turn e refusal
• tool_use e tool_result na prática
• Memória da conversa com um Vec de mensagens

⏱️ Capítulos
0:00 Meu agente de IA em Rust
0:30 O que é um agente
1:30 Setup e API key
3:00 Imports e constantes
3:45 Conectando no MCP server
4:45 Descobrindo as tools
6:00 Chamando o Claude
7:45 Por que a primeira versão não responde
9:00 O agent loop
11:00 Executando as tools
13:00 Rodando: várias tools numa pergunta só
14:30 O que você construiu
15:15 Próximos passos

💻 Código
https://github.com/carlosrobert0/rustando/tree/main/agente   ← conferir se foi enviada

📚 Referência
https://platform.claude.com/docs/en/agents-and-tools/tool-use/overview
https://modelcontextprotocol.io

📺 Playlist completa do Curso de Rust
https://www.youtube.com/playlist?list=PL5_WhrqTYdknQk5oVabIuLuJFE0RFZ55B

⬅️ Vídeo anterior — MCP Server em Rust: https://youtu.be/BCGqlaUsEd4

Qual tool você daria pro seu agente? Comenta aí.

#rust #rustlang #ia #claude #mcp #programacao
```

> Ajustar os tempos dos capítulos depois da edição.

---

## Checklist de gravação

- [ ] Weather server do vídeo anterior compilado em `../weather/target/release/weather`
- [ ] `ANTHROPIC_API_KEY` exportada **antes** de abrir o gravador (e borrar se aparecer)
- [ ] Rodar o agente inteiro uma vez antes de gravar: a chamada real à API ainda não foi testada (só compilação e
      conexão com o MCP server). Se a API recusar algum campo, a mensagem do `bail!` diz qual
- [ ] Gravar a saída real da "primeira tentativa" (7:45) em vez de inventar
- [ ] Testar a pergunta 3 antes: confirmar que aparecem várias 🔧
- [ ] Cortar na edição: compilação e espera das respostas
- [ ] Fonte grande no editor e no terminal
