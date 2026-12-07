# Roteiro: Encurtador de links em Rust (Axum + SQLx + SQLite)

> Duração alvo: 16–18 min. Segue os [padrões do canal](../padroes.md).
> Legenda: **[TELA]** = o que aparece/fazer na gravação · **[FALA]** = narração.

**Por que este vídeo:** Axum 0.8 + SQLx é o stack padrão de backend em Rust em 2026, e um encurtador é útil no dia
a dia, fácil de entender, e cabe em um vídeo: três rotas, uma tabela, um redirect que funciona no navegador.

**Título sugerido:** `Projeto em Rust: encurtador de links com Axum e SQLite (API REST) | Curso de Rust`
**Thumbnail (máx. 4 palavras):** `API EM 120 LINHAS`, com o print do navegador redirecionando

**Versões testadas (09/11/2026):** `axum 0.8.9`, `sqlx 0.9.0`, `nanoid 0.5`, `url 2`, Rust 1.99, macOS.
Todas as saídas de terminal deste roteiro são reais, tiradas dos testes.

**Decisões:**
- **SQLite**, não Postgres: é um arquivo, não precisa de Docker nem de instalar banco. Quem assiste roda na hora.
- `sqlx::query` em vez da macro `query!`: a macro checa o SQL na compilação, mas exige `DATABASE_URL` e o banco
  pronto antes do `cargo build`. Fica como dica no final.

---

## 0:00 — Abertura (resultado na tela)

**[TELA]** Navegador. Digita `localhost:3000/4B2CoB` → abre o canal Rustando no YouTube.
Corte pro terminal:

```bash
curl localhost:3000/links/4B2CoB/stats
```

```json
{"code":"4B2CoB","url":"https://www.youtube.com/@rustando","clicks":2,"created_at":"2026-11-09 22:45:19"}
```

**[FALA]**
"Esse link curto é meu. Não é bit.ly, é uma API que eu escrevi em Rust, com banco de dados, contando cada clique.
São 120 linhas, com Axum e SQLx, o stack que mais se usa pra backend em Rust hoje.
Até o fim do vídeo você vai ter o seu rodando.
E a primeira versão vai aceitar 'isso não é url' como link e ainda derrubar a conexão de quem digitar um código
errado. Vou mostrar os dois bugs e como o Rust ajuda a resolver. Abre o terminal e vem comigo."

**[TELA]** Corte seco.

---

## 0:30 — O que vamos construir

**[TELA]** Tabela simples:

| Método | Rota | O que faz |
|---|---|---|
| `POST` | `/links` | recebe uma URL e devolve o código curto |
| `GET` | `/{code}` | redireciona pra URL original e conta o clique |
| `GET` | `/links/{code}/stats` | mostra a URL, os cliques e a data |

**[FALA]**
"Três rotas. Uma cria o link, uma redireciona, e uma mostra as estatísticas.
Tudo salvo num banco SQLite, que é um banco de dados inteiro num arquivo só. Sem Docker, sem instalar nada."

---

## 1:00 — Setup

**[TELA]**

```bash
cargo new encurtador
cd encurtador
```

`Cargo.toml`:

```toml
[package]
name = "encurtador"
version = "0.1.0"
edition = "2024"

[dependencies]
axum = "0.8"
tokio = { version = "1", features = ["full"] }
sqlx = { version = "0.9", features = ["runtime-tokio", "sqlite"] }
serde = { version = "1.0", features = ["derive"] }
nanoid = "0.5"
url = "2"
```

**[FALA]**
"Os crates:
`axum` é o framework web. Ele cuida das rotas, de ler o JSON e de montar as respostas.
`tokio` é o runtime async que roda o servidor. A gente ainda vai ter a aula de async no curso; por enquanto, pensa no
`.await` como 'espera essa operação terminar sem travar o servidor'.
`sqlx` fala com o banco. Ligamos o runtime do tokio e o SQLite.
`serde` converte struct em JSON e JSON em struct, igual na aula de crates.
`nanoid` gera o código curto aleatório, tipo `4B2CoB`.
E `url` valida se o que chegou é mesmo uma URL. Guarda esse, porque ele resolve o primeiro bug."

---

## 2:15 — A tabela (migration)

**[TELA]**

```bash
mkdir migrations
```

`migrations/0001_create_links.sql`:

```sql
CREATE TABLE links (
    code       TEXT PRIMARY KEY,
    url        TEXT NOT NULL,
    clicks     INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
);
```

**[FALA]**
"Uma migration é um arquivo SQL que cria ou altera o banco. O SQLx roda essas migrations sozinho quando o programa
sobe, na ordem do número no nome do arquivo.
A tabela `links`: o `code` é a chave primária, então não existem dois links com o mesmo código. A `url` original.
O `clicks` começa em zero. E o `created_at` o próprio banco preenche com a data e hora atual."

---

## 3:00 — Subindo o servidor

**[TELA]** `src/main.rs`, começando pelos imports e a `main`:

```rust
use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    response::Redirect,
    routing::{get, post},
};
use serde::{Deserialize, Serialize};
use sqlx::{SqlitePool, sqlite::SqliteConnectOptions};

const BASE_URL: &str = "http://localhost:3000";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let options = SqliteConnectOptions::new()
        .filename("links.db")
        .create_if_missing(true);
    let pool = SqlitePool::connect_with(options).await?;
    sqlx::migrate!().run(&pool).await?;

    let app = Router::new()
        .route("/links", post(create_link))
        .route("/{code}", get(redirect))
        .with_state(pool);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await?;
    println!("Rodando em {BASE_URL}");
    axum::serve(listener, app).await?;
    Ok(())
}
```

**[FALA]**
"De cima pra baixo:
`SqliteConnectOptions`: o banco é o arquivo `links.db`, e se ele não existir, cria.
`SqlitePool`: um pool é um conjunto de conexões abertas que as requisições vão reaproveitando. Abrir conexão é caro,
então a gente abre uma vez e compartilha.
`sqlx::migrate!()` lê a pasta `migrations` e cria a tabela.
Depois o `Router`: cada rota liga um método HTTP e um caminho a uma função, que o Axum chama de handler.
Repare no `{code}` entre chaves. É a sintaxe do Axum 0.8. Se você achar tutorial antigo com `:code`, não funciona
mais.
O `with_state(pool)` entrega o pool pra todos os handlers. É assim que eles acessam o banco.
E no fim, o servidor escuta na porta 3000.
O `Box<dyn std::error::Error>` no retorno é um jeito de dizer 'qualquer tipo de erro', pro `?` funcionar com erros
diferentes na mesma função."

---

## 4:30 — Criando links (versão 1)

**[TELA]** Acima da `main`:

```rust
#[derive(Deserialize)]
struct CreateLink {
    url: String,
}

#[derive(Serialize)]
struct CreatedLink {
    code: String,
    short_url: String,
}

async fn create_link(
    State(pool): State<SqlitePool>,
    Json(input): Json<CreateLink>,
) -> (StatusCode, Json<CreatedLink>) {
    let code = nanoid::nanoid!(6);
    sqlx::query("INSERT INTO links (code, url) VALUES (?, ?)")
        .bind(&code)
        .bind(&input.url)
        .execute(&pool)
        .await
        .unwrap();

    let short_url = format!("{BASE_URL}/{code}");
    (StatusCode::CREATED, Json(CreatedLink { code, short_url }))
}
```

**[FALA]**
"Duas structs: `CreateLink` é o JSON que chega, por isso `Deserialize`. `CreatedLink` é o JSON que sai, por isso
`Serialize`.
Agora olha os parâmetros do handler. Isso é o que o Axum chama de extractor. `State(pool)` pega o pool que a gente
passou no `with_state`. `Json(input)` lê o corpo da requisição e já converte pra `CreateLink`.
É destructuring de struct, igual da aula de pattern matching: o `Json(input)` desembrulha o valor de dentro.
Gera um código de 6 caracteres com o `nanoid!`, e faz o `INSERT`.
Os `?` dentro do SQL são placeholders: o `bind` coloca os valores no lugar, na ordem. **Nunca** monte SQL com
`format!` juntando o texto do usuário. Isso abre a porta pra SQL injection. O `bind` protege.
E devolve uma tupla: o status `201 Created` e o JSON. O Axum transforma essa tupla numa resposta HTTP."

---

## 6:15 — Redirecionando (versão 1)

**[TELA]**

```rust
async fn redirect(State(pool): State<SqlitePool>, Path(code): Path<String>) -> Redirect {
    let url: String =
        sqlx::query_scalar("UPDATE links SET clicks = clicks + 1 WHERE code = ? RETURNING url")
            .bind(&code)
            .fetch_one(&pool)
            .await
            .unwrap();

    Redirect::temporary(&url)
}
```

**[FALA]**
"`Path(code)` pega o pedaço `{code}` da URL.
E aqui um truque legal: um `UPDATE` só, que soma um no contador **e** devolve a URL, com o `RETURNING`. Uma ida ao
banco em vez de duas.
`query_scalar` é pra quando a query devolve um valor só, aqui a URL.
E o `Redirect::temporary` responde com status 307, que manda o navegador ir pra outra URL."

---

## 7:00 — Testando (e os dois bugs)

**[TELA]**

```bash
cargo run
```

Em outro terminal:

```bash
curl -X POST localhost:3000/links \
  -H 'Content-Type: application/json' \
  -d '{"url":"https://www.youtube.com/@rustando"}'
```

```json
{"code":"4B2CoB","short_url":"http://localhost:3000/4B2CoB"}
```

**[TELA]** Navegador: `localhost:3000/4B2CoB` → abre o canal.

**[FALA]**
"Funciona. Agora vamos tentar quebrar."

### Bug 1: aceita qualquer coisa

**[TELA]**

```bash
curl -X POST localhost:3000/links \
  -H 'Content-Type: application/json' \
  -d '{"url":"isso nao e url"}'
```

```json
{"code":"myRrD3","short_url":"http://localhost:3000/myRrD3"}
```

```bash
curl -i localhost:3000/myRrD3
```

```text
HTTP/1.1 307 Temporary Redirect
location: isso nao e url
```

**[FALA]**
"Ele salvou 'isso não é url' e agora redireciona o navegador pra lugar nenhum. Um link quebrado pra sempre no banco."

### Bug 2: código que não existe

**[TELA]**

```bash
curl localhost:3000/naoexiste
```

```text
curl: (52) Empty reply from server
```

E no terminal do servidor:

```text
thread 'tokio-rt-worker' panicked at src/main.rs:46:14:
called `Result::unwrap()` on an `Err` value: RowNotFound
```

**[FALA]**
"E esse é pior. Código que não existe: o `fetch_one` não acha a linha e devolve `Err(RowNotFound)`. O `unwrap`
transforma isso num panic, e a conexão cai sem resposta nenhuma.
O servidor continua de pé pros outros, o Axum isola cada requisição. Mas quem digitou recebeu nada, nem um 404.
Os dois bugs têm a mesma causa: a gente ignorou os erros. Agora vem a parte que mais muda o código: tratar erro do
jeito Rust."

---

## 8:45 — Tratando erros com um enum (a parte principal)

**[TELA]** Acrescenta nos imports `response::{IntoResponse, Redirect, Response}` e escreve:

```rust
enum AppError {
    InvalidUrl,
    NotFound,
    Database(sqlx::Error),
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        match self {
            AppError::InvalidUrl => (StatusCode::BAD_REQUEST, "URL inválida").into_response(),
            AppError::NotFound => (StatusCode::NOT_FOUND, "Link não encontrado").into_response(),
            AppError::Database(err) => {
                eprintln!("erro no banco: {err}");
                (StatusCode::INTERNAL_SERVER_ERROR, "Erro interno").into_response()
            }
        }
    }
}

impl From<sqlx::Error> for AppError {
    fn from(err: sqlx::Error) -> Self {
        AppError::Database(err)
    }
}
```

**[FALA]**
"Um enum com tudo que pode dar errado na nossa API: URL inválida, link não encontrado, ou erro do banco, que carrega
o erro original dentro. É a aula de enums e a aula de erros juntas.
Agora, dois traits.
`IntoResponse` é o trait do Axum que diz: 'esse tipo sabe virar uma resposta HTTP'. Com um `match`, cada variante
vira um status: 400, 404 ou 500.
Repare no erro do banco: pro usuário a gente só diz 'erro interno', e o detalhe vai pro `eprintln!`, só no log do
servidor. Mensagem de erro do banco pode vazar informação interna.
E o `From<sqlx::Error>`: ele ensina o Rust a converter um erro do SQLx num `AppError`. É isso que faz o `?`
funcionar: quando um `?` encontra um erro do banco, ele chama esse `from` sozinho."

---

## 10:30 — Handlers com Result

**[TELA]** Reescreve o `create_link`:

```rust
async fn create_link(
    State(pool): State<SqlitePool>,
    Json(input): Json<CreateLink>,
) -> Result<(StatusCode, Json<CreatedLink>), AppError> {
    let parsed = url::Url::parse(&input.url).map_err(|_| AppError::InvalidUrl)?;
    if parsed.scheme() != "http" && parsed.scheme() != "https" {
        return Err(AppError::InvalidUrl);
    }

    let code = nanoid::nanoid!(6);
    sqlx::query("INSERT INTO links (code, url) VALUES (?, ?)")
        .bind(&code)
        .bind(parsed.as_str())
        .execute(&pool)
        .await?;

    let short_url = format!("{BASE_URL}/{code}");
    Ok((StatusCode::CREATED, Json(CreatedLink { code, short_url })))
}
```

**[FALA]**
"O retorno agora é um `Result`. O Axum aceita isso porque tanto o sucesso quanto o `AppError` implementam
`IntoResponse`.
Primeira linha nova: o `Url::parse` tenta interpretar o texto. Se falhar, o `map_err` troca o erro dele pelo nosso
`InvalidUrl`, e o `?` devolve na hora.
Depois a gente checa o scheme, porque `ftp://` ou `javascript:` também são URLs válidas, mas não queremos
redirecionar pra elas.
E o `unwrap` virou `?`. Se o banco falhar, o `From` que a gente escreveu converte, e o usuário recebe um 500 em vez
de uma conexão derrubada."

**[TELA]** Reescreve o `redirect`:

```rust
async fn redirect(
    State(pool): State<SqlitePool>,
    Path(code): Path<String>,
) -> Result<Redirect, AppError> {
    let url: Option<String> =
        sqlx::query_scalar("UPDATE links SET clicks = clicks + 1 WHERE code = ? RETURNING url")
            .bind(&code)
            .fetch_optional(&pool)
            .await?;

    let url = url.ok_or(AppError::NotFound)?;
    Ok(Redirect::temporary(&url))
}
```

**[FALA]**
"A mudança chave: `fetch_one` virou `fetch_optional`. Em vez de erro quando não acha, ele devolve um `Option`:
`Some(url)` ou `None`.
E o `ok_or` converte o `Option` num `Result`: `None` vira `Err(NotFound)`, e o `?` devolve o 404.
O 'não encontrado' deixou de ser um erro do banco e virou um caso que o tipo obriga a gente a tratar."

---

## 12:15 — A rota de estatísticas

**[TELA]** Acrescenta `FromRow` no import do sqlx e escreve:

```rust
#[derive(Serialize, FromRow)]
struct Link {
    code: String,
    url: String,
    clicks: i64,
    created_at: String,
}

async fn stats(
    State(pool): State<SqlitePool>,
    Path(code): Path<String>,
) -> Result<Json<Link>, AppError> {
    let link = sqlx::query_as::<_, Link>("SELECT * FROM links WHERE code = ?")
        .bind(&code)
        .fetch_optional(&pool)
        .await?
        .ok_or(AppError::NotFound)?;

    Ok(Json(link))
}
```

E no `Router`:

```rust
        .route("/links/{code}/stats", get(stats))
```

**[FALA]**
"O `FromRow` monta a struct direto a partir de uma linha do banco, casando o nome de cada coluna com o nome de cada
campo. E o `Serialize` transforma em JSON na saída. A mesma struct serve pros dois lados.
O `query_as::<_, Link>` diz: 'cada linha do resultado vira um `Link`'. O resto é igual ao `redirect`:
`fetch_optional`, `ok_or`, `?`."

---

## 13:15 — Testando de novo (melhor momento)

**[TELA]** `cargo run` e, em outro terminal, os mesmos testes:

```bash
curl -X POST localhost:3000/links -H 'Content-Type: application/json' -d '{"url":"isso nao e url"}'
# URL inválida   (400)

curl -X POST localhost:3000/links -H 'Content-Type: application/json' -d '{"url":"ftp://x.com"}'
# URL inválida   (400)

curl localhost:3000/naoexiste
# Link não encontrado   (404)

curl -X POST localhost:3000/links -H 'Content-Type: application/json' -d '{"link":"x"}'
# Failed to deserialize the JSON body into the target type: missing field `url` at line 1 column 12   (422)
```

**[FALA]**
"Os dois bugs viraram respostas certas: 400 pra URL inválida, 404 pra código que não existe.
E olha esse último, que a gente nem programou: mandei o campo com o nome errado e o Axum respondeu 422 sozinho,
dizendo exatamente qual campo faltou. Isso vem de graça do extractor `Json` com o `serde`."

**[TELA]** Cria o link do canal, clica duas vezes no navegador, e:

```bash
curl localhost:3000/links/4B2CoB/stats
```

```json
{"code":"4B2CoB","url":"https://www.youtube.com/@rustando","clicks":2,"created_at":"2026-11-09 22:45:19"}
```

**[TELA]** `Ctrl+C` no servidor, `cargo run` de novo, e o mesmo `stats`: o link continua lá.

**[FALA]**
"Dois cliques contados. E se eu derrubar o servidor e subir de novo… o link continua lá, porque está no arquivo
`links.db`. Isso é persistência de verdade."

> **CTA aqui** (logo depois do melhor momento):
> "Se você curtiu ver uma API de verdade em 120 linhas de Rust, deixa o like e se inscreve. Ajuda muito o canal."

---

## 14:45 — O que você usou do curso

**[TELA]** O código final com destaques coloridos.

**[FALA]**
"Repara quanto do curso apareceu aqui:
Structs e `derive` nas entradas e saídas.
Um enum com dados no `AppError`, e `match` pra transformar em resposta.
`Option` e `Result` no lugar de `null` e exceção: `fetch_optional`, `ok_or`, `?`.
Traits: a gente implementou `IntoResponse` e `From`.
E nenhum `unwrap` sobrou no código final."

---

## 15:30 — Próximos passos (curto)

**[FALA]**
"Pra ir além:
Trocar o SQLite por Postgres: muda a feature do `sqlx` e a string de conexão, quase nada do resto.
Usar a macro `sqlx::query!`, que confere o SQL **na compilação**: coluna com nome errado vira erro do `cargo build`.
Deixar o usuário escolher o código, tipo `/rustando`.
E publicar na internet, pra virar seu encurtador de verdade."

---

## 16:00 — Encerramento (≤ 20 s)

**[TELA]** Tela final: próximo vídeo + playlist.

**[FALA]**
"Código completo na descrição. Comenta o que você colocaria nesse encurtador. Até o próximo."

---

## Código final (`src/main.rs`, compilado e testado em 09/11/2026)

```rust
use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Redirect, Response},
    routing::{get, post},
};
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, SqlitePool, sqlite::SqliteConnectOptions};

const BASE_URL: &str = "http://localhost:3000";

#[derive(Deserialize)]
struct CreateLink {
    url: String,
}

#[derive(Serialize)]
struct CreatedLink {
    code: String,
    short_url: String,
}

#[derive(Serialize, FromRow)]
struct Link {
    code: String,
    url: String,
    clicks: i64,
    created_at: String,
}

enum AppError {
    InvalidUrl,
    NotFound,
    Database(sqlx::Error),
}

impl From<sqlx::Error> for AppError {
    fn from(err: sqlx::Error) -> Self {
        AppError::Database(err)
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        match self {
            AppError::InvalidUrl => (StatusCode::BAD_REQUEST, "URL inválida").into_response(),
            AppError::NotFound => (StatusCode::NOT_FOUND, "Link não encontrado").into_response(),
            AppError::Database(err) => {
                eprintln!("erro no banco: {err}");
                (StatusCode::INTERNAL_SERVER_ERROR, "Erro interno").into_response()
            }
        }
    }
}

async fn create_link(
    State(pool): State<SqlitePool>,
    Json(input): Json<CreateLink>,
) -> Result<(StatusCode, Json<CreatedLink>), AppError> {
    let parsed = url::Url::parse(&input.url).map_err(|_| AppError::InvalidUrl)?;
    if parsed.scheme() != "http" && parsed.scheme() != "https" {
        return Err(AppError::InvalidUrl);
    }

    let code = nanoid::nanoid!(6);
    sqlx::query("INSERT INTO links (code, url) VALUES (?, ?)")
        .bind(&code)
        .bind(parsed.as_str())
        .execute(&pool)
        .await?;

    let short_url = format!("{BASE_URL}/{code}");
    Ok((StatusCode::CREATED, Json(CreatedLink { code, short_url })))
}

async fn redirect(
    State(pool): State<SqlitePool>,
    Path(code): Path<String>,
) -> Result<Redirect, AppError> {
    let url: Option<String> =
        sqlx::query_scalar("UPDATE links SET clicks = clicks + 1 WHERE code = ? RETURNING url")
            .bind(&code)
            .fetch_optional(&pool)
            .await?;

    let url = url.ok_or(AppError::NotFound)?;
    Ok(Redirect::temporary(&url))
}

async fn stats(
    State(pool): State<SqlitePool>,
    Path(code): Path<String>,
) -> Result<Json<Link>, AppError> {
    let link = sqlx::query_as::<_, Link>("SELECT * FROM links WHERE code = ?")
        .bind(&code)
        .fetch_optional(&pool)
        .await?
        .ok_or(AppError::NotFound)?;

    Ok(Json(link))
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let options = SqliteConnectOptions::new()
        .filename("links.db")
        .create_if_missing(true);
    let pool = SqlitePool::connect_with(options).await?;
    sqlx::migrate!().run(&pool).await?;

    let app = Router::new()
        .route("/links", post(create_link))
        .route("/links/{code}/stats", get(stats))
        .route("/{code}", get(redirect))
        .with_state(pool);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await?;
    println!("Rodando em {BASE_URL}");
    axum::serve(listener, app).await?;
    Ok(())
}
```

---

## Descrição (rascunho)

```text
Crie uma API REST em Rust do zero: um encurtador de links com Axum, SQLx e SQLite, que redireciona no navegador e conta os cliques. Projeto em Rust para iniciantes, em 120 linhas.
Projeto do Curso de Rust: usa structs, enums, Option, Result e traits na prática.

📌 Neste vídeo
• Rotas, extractors e State no Axum 0.8
• SQLite com SQLx: pool, migrations, bind e RETURNING
• Por que unwrap derruba a requisição (e como trocar por ?)
• Erros da API com enum + IntoResponse + From
• fetch_optional e ok_or pra responder 404
• Validação de URL com o crate url

⏱️ Capítulos
0:00 Meu encurtador de links em Rust
0:30 O que vamos construir
1:00 Setup e crates
2:15 A tabela (migration)
3:00 Subindo o servidor
4:30 Criando links
6:15 Redirecionando
7:00 Testando: os dois bugs
8:45 Tratando erros com enum
10:30 Handlers com Result
12:15 Rota de estatísticas
13:15 Testando de novo
14:45 O que você usou do curso
15:30 Próximos passos

💻 Código da aula
https://github.com/carlosrobert0/rustando/tree/main/encurtador   ← conferir se foi enviada

📚 Referência
https://docs.rs/axum/0.8
https://docs.rs/sqlx/0.9

📺 Playlist completa do Curso de Rust
https://www.youtube.com/playlist?list=PL5_WhrqTYdknQk5oVabIuLuJFE0RFZ55B

O que você colocaria nesse encurtador? Comenta aí.

#rust #rustlang #axum #api #programacao
```

> Ajustar os tempos dos capítulos depois da edição.

---

## Checklist de gravação

- [ ] Apagar o `links.db` antes de gravar, pra começar com o banco vazio
- [ ] Os códigos gerados pelo `nanoid` vão ser outros: trocar `4B2CoB` e `myRrD3` pelos que aparecerem
- [ ] Gravar a abertura **por último**, com o link do canal já criado e 2 cliques contados
- [ ] O número da linha no panic (`src/main.rs:46:14`) muda conforme o arquivo; usar o que aparecer
- [ ] Deixar dois terminais lado a lado: servidor à esquerda (pra ver o panic) e `curl` à direita
- [ ] Cortar na edição: download e compilação dos crates
- [ ] Fonte grande no editor, no terminal e no navegador
