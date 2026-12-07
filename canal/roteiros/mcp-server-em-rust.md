# Roteiro: MCP Server em Rust (weather server)

> ✅ Publicado em 09/11/2026: https://youtu.be/BCGqlaUsEd4

> Duração alvo: 15–18 min. Segue os [padrões do canal](../padroes.md): resultado na tela nos primeiros 5 s,
> sem apresentação antes dos 30 s, CTA depois do melhor momento.
> Base: quickstart oficial de server em Rust do modelcontextprotocol.io (crate `rmcp`).
> Legenda: **[TELA]** = o que aparece/fazer na gravação · **[FALA]** = narração.

**Título sugerido:** `MCP Server em Rust: Claude usando seu código | Projeto em Rust para iniciantes 🦀`
**Thumbnail (máx. 4 palavras):** `CLAUDE + RUST = MCP`

---

## 0:00 — Abertura (resultado na tela)

**[TELA]** Claude Desktop aberto. Digita: *"What are the active weather alerts in Texas?"*. Aparece o ícone da
tool `get_alerts`, o Claude pede permissão, roda, e responde com os alertas reais.

**[FALA]**
"Esse é o Claude Desktop chamando uma função escrita em Rust, rodando na minha máquina.
Isso se chama MCP server, e em menos de 20 minutos você vai ter o seu.
Vamos construir um weather server do zero: duas tools, `get_alerts` e `get_forecast`.
E já aviso: tem uma linha de código que, se você escrever, quebra o server inteiro sem dar erro nenhum.
Eu mostro qual é. Abre o terminal e vem comigo."

**[TELA]** Corte seco para o terminal.

---

## 0:30 — O que é MCP (rápido, 1 min)

**[TELA]** Diagrama simples: `Host (Claude Desktop) → Client → MCP Server → API externa`.

**[FALA]**
"MCP é o Model Context Protocol. É um padrão pra dar ferramentas pro LLM.
O Claude não sabe o clima de agora. Mas ele pode chamar uma tool que sabe.
Quem fala com a gente é o host, no caso o Claude Desktop. Ele inicia o nosso programa como um processo filho
e conversa com ele por JSON-RPC, usando stdin e stdout. Isso se chama transporte STDIO.
Guarda isso: stdin e stdout. Daqui a pouco isso vai importar muito."

---

## 1:30 — Pré-requisitos e setup

**[FALA]**
"Pré-requisitos: Rust 1.70 ou mais novo, o Cargo, e saber o básico de async/await.
Se você ainda não viu async, tem aula no curso, o link está na descrição."

**[TELA]** Terminal.

```bash
rustc --version
cargo --version
cargo new weather
cd weather
```

**[FALA]**
"A API que vamos usar é a do National Weather Service, o serviço de clima dos Estados Unidos.
É grátis e não precisa de chave. Só que ela cobre só locais dos EUA, então nossos testes vão ser com cidades
americanas."

### Cargo.toml

**[TELA]** Abre o `Cargo.toml` e cola as dependências.

```toml
[package]
name = "weather"
version = "0.1.0"
edition = "2024"

[dependencies]
rmcp = { version = "0.3", features = ["server", "macros", "transport-io"] }
tokio = { version = "1.46", features = ["full"] }
reqwest = { version = "0.12", features = ["json"] }
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
anyhow = "1.0"
tracing = "0.1"
tracing-subscriber = { version = "0.3", features = ["env-filter", "std", "fmt"] }
```

**[FALA]**
"Cada crate com seu papel:
`rmcp` é o SDK oficial de MCP pra Rust. Os features ligam o server, as macros e o transporte por stdio.
`tokio` é o runtime async.
`reqwest` faz as chamadas HTTP.
`serde` e `serde_json` transformam JSON em struct.
`anyhow` simplifica o tratamento de erro.
E `tracing` é pra log, e já vou explicar por que log aqui é um assunto sério."

---

## 3:30 — O erro que quebra o server (melhor gancho)

**[TELA]** Texto grande na tela, estilo alerta.

```rust
// ❌ Bad (STDIO)
println!("Processing request");

// ✅ Good (STDIO)
eprintln!("Processing request"); // writes to stderr
```

**[FALA]**
"Lembra que eu falei de stdin e stdout? O protocolo usa o stdout pra mandar as mensagens JSON-RPC.
Se você der um `println!` em qualquer lugar, esse texto vai parar no meio do JSON, o Claude não consegue mais
ler a resposta, e o server simplesmente morre. Sem stack trace, sem aviso.
Regra de ouro de server STDIO: nunca `println!`, nunca `print!`.
Use `eprintln!`, que escreve no stderr, ou uma lib de log, como `tracing`, configurada pra escrever em
stderr ou arquivo.
Se o server fosse HTTP, não teria problema. Mas o nosso é STDIO."

> **Corte pra gravar:** CTA curto aqui, logo depois do melhor momento do vídeo.
> "Se isso já te salvou de uma dor de cabeça, deixa o like e se inscreve no canal.
> Agora vamos pro código."

---

## 4:15 — Imports e constantes

**[TELA]** Abre `src/main.rs`.

```rust
use anyhow::Result;
use rmcp::{
    ServerHandler, ServiceExt,
    handler::server::{router::tool::ToolRouter, tool::Parameters},
    model::*,
    schemars, tool, tool_handler, tool_router,
};
use serde::Deserialize;
use serde::de::DeserializeOwned;

const NWS_API_BASE: &str = "https://api.weather.gov";
const USER_AGENT: &str = "weather-app/1.0";
```

**[FALA]**
"Os imports. Do `rmcp` a gente traz o trait `ServerHandler`, que define o que o nosso server é,
o `ServiceExt`, que dá o método `serve`, e as macros `tool`, `tool_router` e `tool_handler`.
O `schemars` gera o JSON Schema dos parâmetros, que é como o Claude descobre quais argumentos cada tool aceita.
E duas constantes: a URL base da API e o `USER_AGENT`. A API do NWS exige esse header, senão ela rejeita."

---

## 5:15 — Data structures (respostas da API)

**[TELA]** Cola as structs de resposta.

```rust
#[derive(Debug, Deserialize)]
struct AlertsResponse {
    features: Vec<AlertFeature>,
}

#[derive(Debug, Deserialize)]
struct AlertFeature {
    properties: AlertProperties,
}

#[derive(Debug, Deserialize)]
struct AlertProperties {
    event: Option<String>,
    #[serde(rename = "areaDesc")]
    area_desc: Option<String>,
    severity: Option<String>,
    description: Option<String>,
    instruction: Option<String>,
}

#[derive(Debug, Deserialize)]
struct PointsResponse {
    properties: PointsProperties,
}

#[derive(Debug, Deserialize)]
struct PointsProperties {
    forecast: String,
}

#[derive(Debug, Deserialize)]
struct ForecastResponse {
    properties: ForecastProperties,
}

#[derive(Debug, Deserialize)]
struct ForecastProperties {
    periods: Vec<ForecastPeriod>,
}

#[derive(Debug, Deserialize)]
struct ForecastPeriod {
    name: String,
    temperature: i32,
    #[serde(rename = "temperatureUnit")]
    temperature_unit: String,
    #[serde(rename = "windSpeed")]
    wind_speed: String,
    #[serde(rename = "windDirection")]
    wind_direction: String,
    #[serde(rename = "detailedForecast")]
    detailed_forecast: String,
}
```

**[FALA]**
"Agora as structs pra transformar o JSON da API em tipos Rust. Tudo com `#[derive(Deserialize)]`.
Três pontos importantes:
Primeiro, a gente só declara os campos que interessam. O `serde` ignora o resto do JSON.
Segundo, a API manda `areaDesc` em camelCase, e em Rust a gente usa snake_case. O
`#[serde(rename = "areaDesc")]` faz a ponte.
Terceiro, nos alertas quase tudo é `Option<String>`, porque a API nem sempre manda todos os campos.
Isso é o sistema de tipos protegendo a gente de um `null` inesperado.

E tem o fluxo da previsão do tempo, que são duas chamadas: primeiro `/points` com latitude e longitude,
que devolve a URL da previsão; depois a gente chama essa URL. Por isso existem `PointsResponse` e
`ForecastResponse`."

### Request types (o que o Claude manda)

**[TELA]**

```rust
#[derive(serde::Deserialize, schemars::JsonSchema)]
pub struct MCPForecastRequest {
    latitude: f32,
    longitude: f32,
}

#[derive(serde::Deserialize, schemars::JsonSchema)]
pub struct MCPAlertRequest {
    state: String,
}
```

**[FALA]**
"Essas outras duas structs são diferentes: elas não são a resposta da API, são os argumentos que o Claude
envia pra nossa tool.
Repare no `JsonSchema`. É dele que o `rmcp` gera a descrição dos parâmetros. O Claude lê esse schema e
descobre sozinho que `get_forecast` precisa de latitude e longitude, e `get_alerts` precisa de um estado."

---

## 7:30 — Helper functions

**[TELA]**

```rust
async fn make_nws_request<T: DeserializeOwned>(url: &str) -> Result<T> {
    let client = reqwest::Client::new();
    let rsp = client
        .get(url)
        .header(reqwest::header::USER_AGENT, USER_AGENT)
        .header(reqwest::header::ACCEPT, "application/geo+json")
        .send()
        .await?
        .error_for_status()?;
    Ok(rsp.json::<T>().await?)
}
```

**[FALA]**
"A primeira helper é uma função genérica, `make_nws_request`, e ela resolve as duas chamadas da API.
O `T` com bound `DeserializeOwned` significa: devolve qualquer tipo que o `serde` consiga montar a partir do
JSON. Quem chama decide o tipo.
Montamos o client, colocamos o `User-Agent` e o `Accept`, mandamos, e o `error_for_status` transforma um
status 4xx ou 5xx em erro de verdade. O `?` propaga tudo pro `anyhow::Result`."

**[TELA]**

```rust
fn format_alert(feature: &AlertFeature) -> String {
    let props = &feature.properties;
    format!(
        "Event: {}\nArea: {}\nSeverity: {}\nDescription: {}\nInstructions: {}",
        props.event.as_deref().unwrap_or("Unknown"),
        props.area_desc.as_deref().unwrap_or("Unknown"),
        props.severity.as_deref().unwrap_or("Unknown"),
        props
            .description
            .as_deref()
            .unwrap_or("No description available"),
        props
            .instruction
            .as_deref()
            .unwrap_or("No specific instructions provided")
    )
}

fn format_period(period: &ForecastPeriod) -> String {
    format!(
        "{}:\nTemperature: {}°{}\nWind: {} {}\nForecast: {}",
        period.name,
        period.temperature,
        period.temperature_unit,
        period.wind_speed,
        period.wind_direction,
        period.detailed_forecast
    )
}
```

**[FALA]**
"As outras duas helpers só formatam texto. O LLM lê texto, então a gente devolve uma string legível.
Destaque pro `as_deref`: ele converte `Option<String>` em `Option<&str>`, sem clonar, aí o `unwrap_or`
entrega o valor padrão quando o campo veio vazio."

---

## 9:00 — O Weather server e as tools (parte principal)

**[TELA]**

```rust
pub struct Weather {
    tool_router: ToolRouter<Weather>,
}
```

**[FALA]**
"Agora o coração do projeto. A struct `Weather` guarda um `ToolRouter`, que é a tabela que liga o nome de
cada tool à função que a executa."

**[TELA]** Escreve o bloco do `impl` aos poucos, começando só pelo `new`.

```rust
#[tool_router]
impl Weather {
    fn new() -> Self {
        Self {
            tool_router: Self::tool_router(),
        }
    }
```

**[FALA]**
"O atributo `#[tool_router]` em cima do `impl` faz a mágica: ele procura todo método marcado com `#[tool]`
e gera a função `tool_router()` com o roteamento pronto. A gente só chama ela dentro do `new`."

### Tool 1: get_alerts

**[TELA]**

```rust
    #[tool(description = "Get weather alerts for a US state.")]
    async fn get_alerts(
        &self,
        Parameters(MCPAlertRequest { state }): Parameters<MCPAlertRequest>,
    ) -> String {
        let url = format!(
            "{}/alerts/active/area/{}",
            NWS_API_BASE,
            state.to_uppercase()
        );

        match make_nws_request::<AlertsResponse>(&url).await {
            Ok(data) => {
                if data.features.is_empty() {
                    "No active alerts for this state.".to_string()
                } else {
                    data.features
                        .iter()
                        .map(format_alert)
                        .collect::<Vec<_>>()
                        .join("\n---\n")
                }
            }
            Err(_) => "Unable to fetch alerts or no alerts found.".to_string(),
        }
    }
```

**[FALA]**
"Primeira tool. O `#[tool]` marca o método, e a `description` é o texto que o Claude lê pra decidir quando
usar essa tool. Escreva isso pensando no LLM: claro e específico.
Nos parâmetros, o `Parameters` com destructuring já entrega o `state` pronto.
Montamos a URL com o estado em maiúsculas, porque a API quer `TX`, e não `tx`.
Depois um `match` no resultado: se não tem alerta, mensagem amigável; se tem, `iter`, `map` com o
`format_alert`, `collect` e `join` com um separador.
E repara numa decisão de design: no erro a gente não devolve `Err`, devolve uma mensagem de texto. Assim o
Claude lê o problema e consegue explicar pro usuário."

### Tool 2: get_forecast

**[TELA]**

```rust
    #[tool(description = "Get weather forecast for a location.")]
    async fn get_forecast(
        &self,
        Parameters(MCPForecastRequest {
            latitude,
            longitude,
        }): Parameters<MCPForecastRequest>,
    ) -> String {
        let points_url = format!("{NWS_API_BASE}/points/{latitude},{longitude}");
        let Ok(points_data) = make_nws_request::<PointsResponse>(&points_url).await else {
            return "Unable to fetch forecast data for this location.".to_string();
        };

        let forecast_url = points_data.properties.forecast;

        let Ok(forecast_data) = make_nws_request::<ForecastResponse>(&forecast_url).await else {
            return "Unable to fetch forecast data for this location.".to_string();
        };

        let periods = &forecast_data.properties.periods;
        let forecast_summary: String = periods
            .iter()
            .take(5) // Next 5 periods only
            .map(format_period)
            .collect::<Vec<String>>()
            .join("\n---\n");
        forecast_summary
    }
}
```

**[FALA]**
"Segunda tool, a previsão. Aqui são as duas chamadas que eu falei.
Primeira: `/points` com latitude e longitude, que devolve a URL da previsão para aquele ponto.
Repare no `let ... else`: se der erro, retorna cedo com a mensagem. É bem mais limpo do que um `match`
aninhado.
Segunda: chamamos a URL da previsão.
No final, `take(5)`: só os próximos cinco períodos. Mandar a semana inteira só gasta token à toa.
E fechamos o `impl`."

---

## 12:00 — ServerHandler e main

**[TELA]**

```rust
#[tool_handler]
impl ServerHandler for Weather {
    fn get_info(&self) -> ServerInfo {
        ServerInfo {
            capabilities: ServerCapabilities::builder().enable_tools().build(),
            ..Default::default()
        }
    }
}
```

**[FALA]**
"Agora o trait `ServerHandler`. O `get_info` é o que o server responde quando o cliente pergunta:
'o que você sabe fazer?'. A gente avisa que tem tools habilitadas. O `#[tool_handler]` conecta o router às
requisições de `tools/list` e `tools/call`, e o resto vem do `Default`."

**[TELA]**

```rust
#[tokio::main]
async fn main() -> Result<()> {
    let transport = (tokio::io::stdin(), tokio::io::stdout());
    let service = Weather::new().serve(transport).await?;
    service.waiting().await?;
    Ok(())
}
```

**[FALA]**
"E a `main`. `#[tokio::main]` pra ter o runtime async. O transport é literalmente o par `stdin` e `stdout`.
Chamamos `serve`, e o `waiting` mantém o processo vivo até o cliente desconectar.
E olha: nenhum `println!` em lugar nenhum do código. Era essa a armadilha."

---

## 13:00 — Build

**[TELA]**

```bash
cargo build --release
pwd
```

**[FALA]**
"Compila em release. O binário fica em `target/release/weather`.
Roda um `pwd` e copia o caminho absoluto. Precisamos dele no próximo passo."

> **Edição:** cortar a espera da compilação. Se aparecer erro de compilação por versão do `rmcp`,
> deixar na gravação e mostrar a correção (a API do crate muda entre versões; fixar `0.3` como no Cargo.toml).

---

## 13:45 — Configurando o Claude Desktop

**[TELA]** Abre o arquivo de configuração.

```bash
# macOS
code ~/Library/Application\ Support/Claude/claude_desktop_config.json
# Linux
code ~/.config/Claude/claude_desktop_config.json
```

```json
{
  "mcpServers": {
    "weather": {
      "command": "/ABSOLUTE/PATH/TO/PARENT/FOLDER/weather/target/release/weather"
    }
  }
}
```

**[FALA]**
"Abre o `claude_desktop_config.json`, e se o arquivo não existir, cria.
Dentro de `mcpServers` a gente registra o nosso server com o nome `weather` e o `command`, que é o caminho
**absoluto** do binário. Caminho relativo não funciona.
No Windows: barras duplas ou barras normais no JSON, e o `.exe` no final.
Salva, fecha o Claude Desktop **por completo** e abre de novo."

---

## 14:30 — Testando

**[TELA]** No Claude Desktop, clica no `+` → Connectors, mostrando o `weather` na lista.

**[FALA]**
"Clica no ícone de mais, passa o mouse em Connectors. O `weather` está lá. Se não aparecer, olha o
troubleshooting no final."

**[TELA]** Pergunta 1: *"What's the weather in Sacramento?"* → o Claude chama `get_forecast`, aparece a
previsão.

**[FALA]**
"Repara: eu não passei latitude nem longitude. O Claude sabe as coordenadas de Sacramento, escolhe a tool
certa, preenche os parâmetros e depois escreve a resposta em linguagem natural."

**[TELA]** Pergunta 2: *"What are the active weather alerts in Texas?"* → chama `get_alerts`.

**[FALA]**
"E agora os alertas do Texas. De novo ele decide sozinho qual tool usar.
Lembrando: só funciona pra locais dos Estados Unidos, porque é a API do serviço meteorológico americano."

---

## 15:30 — O que acontece por baixo dos panos

**[TELA]** Diagrama animado, passo a passo.

**[FALA]**
"Resumindo o que aconteceu a cada pergunta:
Um, o cliente manda sua pergunta pro Claude, junto com a lista de tools.
Dois, o Claude analisa e decide qual tool usar.
Três, o cliente executa a tool no nosso MCP server, via JSON-RPC pelo stdio.
Quatro, o resultado volta pro Claude.
Cinco, ele escreve a resposta em linguagem natural.
Seis, aparece na sua tela.
O Claude não sabe Rust, não sabe da API do NWS. Ele só conhece o nome, a descrição e o schema das tools.
Por isso a `description` importa tanto."

---

## 16:30 — Troubleshooting (rápido)

**[FALA]**
"Se o server não aparecer:
Confira se o caminho do binário é absoluto e se o arquivo existe.
Rode o binário direto no terminal pra ver se ele inicia.
Confira se o JSON do config é válido.
Reinicie o Claude Desktop de verdade, não só feche a janela.
Procure no código qualquer `println!` perdido.
Se a tool aparece mas responde 'Unable to fetch', é a API: confira se a localização é dos EUA e se você tem
internet."

---

## 17:15 — Encerramento (≤ 20 s, sem "tchau" longo)

**[TELA]** Tela final: próximo vídeo + playlist.

**[FALA]**
"Pronto: você tem um MCP server em Rust funcionando, com duas tools, conversando com o Claude.
Dá pra trocar a API do clima por qualquer coisa: seu banco de dados, arquivos, o GitHub.
Se quiser ver isso, comenta qual tool você criaria primeiro. Código e aula em texto na descrição.
Nos vemos no próximo."

---

## Descrição (rascunho)

```text
Aprenda a criar um MCP server em Rust do zero e conectar com o Claude Desktop, usando o crate rmcp, tokio, reqwest e serde.
Projeto em Rust para iniciantes, depois do Curso de Rust.

📌 Neste vídeo
• O que é MCP (Model Context Protocol)
• Por que println! quebra um server STDIO
• Structs com serde (rename, Option)
• Tools com #[tool], #[tool_router] e #[tool_handler]
• Transporte stdio com tokio
• Configurando o Claude Desktop

⏱️ Capítulos
0:00 Resultado: Claude chamando Rust
0:30 O que é MCP
1:30 Setup do projeto
3:30 O erro que quebra o server (println!)
4:15 Imports e constantes
5:15 Data structures
7:30 Helper functions
9:00 Tools: get_alerts e get_forecast
12:00 ServerHandler e main
13:00 Build
13:45 Configurando o Claude Desktop
14:30 Testando
15:30 O que acontece por baixo dos panos
16:30 Troubleshooting

💻 Código
https://github.com/carlosrobert0/rustando/tree/main/<pasta>   ← conferir se foi enviada

📚 Referência
https://modelcontextprotocol.io/quickstart/server

📺 Playlist completa do Curso de Rust
https://www.youtube.com/playlist?list=PL5_WhrqTYdknQk5oVabIuLuJFE0RFZ55B

Qual tool você criaria primeiro pro seu MCP server? Comenta aí.

#rust #rustlang #mcp #claude #programacao
```

> Ajustar os tempos dos capítulos depois da edição (tempos reais, cada capítulo com 10 s ou mais).

---

## Checklist de gravação

- [ ] Rust 1.70+ instalado e Claude Desktop atualizado
- [ ] Testar o projeto inteiro antes de gravar (versão do `rmcp` pode ter mudado)
- [ ] Gravar o Claude Desktop funcionando **primeiro**, pra usar na abertura
- [ ] Config do Claude Desktop sem outros servers aparecendo na tela
- [ ] Cortar na edição: compilação, reinício do Claude Desktop
- [ ] Zoom no editor: fonte grande, legível no celular
