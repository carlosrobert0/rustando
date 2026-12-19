# Roteiro: API de controle de gastos em Rust (CRUD com Axum + SQLite), sem narração

> Formato novo: **sem fala**. Só a tela sendo construída passo a passo, textos curtos na tela e você filmado num
> canto, trabalhando. Duração alvo depois da edição: **14–17 min** (a digitação acelerada na edição).
> Legenda: **[TELA]** = o que aparece · **[TEXTO]** = texto sobreposto na edição · **[DIGITAR]** = código pra
> escrever · **[CHECK]** = rodar e mostrar o resultado.

## Por que este vídeo

- **Axum é o framework web mais usado em Rust, com folga.** No crates.io (18/12/2026), nos últimos 90 dias:
  Axum 210 mi downloads, Actix Web 14,8 mi, Rocket 2,1 mi. Os guias de 2026 tratam o Axum como o padrão pra API nova.
- **CRUD é o formato que o público procura** quando quer ver um framework na prática, e controle de gastos é útil no
  dia a dia. O resumo do mês em reais é o resultado que vai pra abertura e pra thumbnail.
- Não conflita com a série de níveis: lá o CRUD é de tarefas.

## O que a pesquisa diz sobre vídeo sem narração

- **O texto na tela é o roteiro.** Ele é escrito antes de gravar, não inventado na edição. Cada etapa tem um texto
  de abertura ("o que vamos fazer"), textos curtos durante e um resultado no fim.
- **Pouco texto de cada vez:** no máximo 2 linhas, até ~40 caracteres por linha, e tempo suficiente pra ler
  (regra prática: 1 segundo a cada 3 palavras, mínimo 2 s).
- **Sem fala, a abertura precisa ser visual:** o resultado logo no 1º segundo, e não um texto explicando.
- **Indicador de progresso** segura quem está assistindo: "Etapa 2/5" fixo num canto.
- **SEO:** sem fala, o YouTube não tem transcrição pra indexar. Suba uma legenda (.srt) com os textos da tela
  (dá pra gerar a partir deste roteiro) e capriche no título, na descrição e nos capítulos.
- **Por que as pessoas assistem:** quem gosta do formato diz que tutorial narrado às vezes cansa e que só quer ver
  alguém programando com calma. O público é outro: assiste de fundo, gosta de ritmo e de música.

**Risco:** o ponto forte do canal hoje é a explicação narrada (a retenção do meio das aulas está entre as
melhores). Trate este vídeo como um **teste de formato** e compare no D+28 com o Projeto #1
([métricas](../metricas.md)).

## Ficha

**Título:** `Projeto em Rust para iniciantes: API de controle de gastos com Axum (CRUD) | Curso de Rust`
**Thumbnail (máx. 4 palavras):** `R$ 2.426,30` grande em laranja + `API EM RUST`, com o JSON do resumo ao fundo
**Versões testadas (18/12/2026):** `axum 0.8.9`, `sqlx 0.9.0` (SQLite), `chrono 0.4`, `serde 1`, Rust 1.99, macOS.
Todas as saídas de terminal abaixo são reais. O código de cada etapa compila sozinho.
**Padrão de código:** nomes em inglês (`Expense`, `amount_cents`, `/expenses`); o que o usuário lê fica em
português (mensagens de erro, textos na tela, `R$`). Sem narração, isso também ajuda quem não fala português
a acompanhar o código.

## Setup da gravação

- **Layout:** editor à esquerda (~65%), terminal à direita, e a câmera num canto (sugestão: inferior direito,
  ~20% da largura). Na câmera: você trabalhando normal, café, sem olhar pra câmera.
- **Dois terminais:** um com o `cargo run` (servidor) e outro com o `curl`.
- **Áudio:** sem voz. Música lo-fi baixa + o som do teclado (se o teclado for bonito de ouvir, deixe alto).
- **Fixo no canto superior:** `Etapa N/5 — <nome>`.
- **Fonte grande** no editor e no terminal (dá pra ler no celular?).
- Instale o `jq` antes (`brew install jq`): deixa o JSON colorido no terminal.
- **Digite de verdade** e acelere na edição (2–4x). Nas partes repetitivas (os `bind`), pode colar.

---

## 0:00 — Abertura (resultado, ~10 s)

**[TELA]** Terminal, fonte enorme:

```bash
curl -s 'localhost:3000/expenses/summary?month=2026-12' | jq
```

```json
{
  "month": "2026-12",
  "total": "R$ 2.426,30",
  "by_category": [
    { "category": "housing",   "total": "R$ 1.800,00" },
    { "category": "food",      "total": "R$ 531,80" },
    { "category": "leisure",   "total": "R$ 60,00" },
    { "category": "transport", "total": "R$ 34,50" }
  ]
}
```

> O `jq` mostra cada objeto em várias linhas. Acima está compactado só pra caber no roteiro.

**[TEXTO]** (entra junto com o JSON, 3 s cada)
1. `Minha API em Rust sabe pra onde foi meu dinheiro.`
2. `CRUD completo com Axum + SQLite.`
3. `Do cargo new até aqui. Bora. 🦀`

**[TELA]** Corte seco pro terminal vazio.

---

## Etapa 1/5 — Servidor no ar (~1 min)

**[TEXTO]** `Etapa 1: um servidor Axum respondendo`

**[DIGITAR]**

```bash
cargo new expenses
cd expenses
cargo add axum
cargo add tokio --features full
cargo add sqlx --features runtime-tokio,sqlite,chrono
cargo add serde --features derive
cargo add chrono --features serde
```

**[TEXTO]** (sobre os `cargo add`, um por linha, 2 s cada)
- `axum → o framework web`
- `tokio → roda o async`
- `sqlx → fala com o banco`
- `serde → JSON ↔ struct`
- `chrono → datas`

**[DIGITAR]** `src/main.rs`:

```rust
use axum::{Router, routing::get};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let app = Router::new().route("/", get(|| async { "API de gastos 🦀" }));

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await?;
    println!("API de gastos rodando em http://localhost:3000");
    axum::serve(listener, app).await?;
    Ok(())
}
```

**[TEXTO]** (no `Router`) `Router: cada rota liga um caminho a uma função`

**[CHECK]**

```bash
cargo run
# API de gastos rodando em http://localhost:3000

curl localhost:3000
# API de gastos 🦀
```

**[TEXTO]** `✅ Servidor no ar.`

---

## Etapa 2/5 — Banco, modelos e as duas primeiras rotas (~4 min)

**[TEXTO]** `Etapa 2: criar e listar gastos`

### A tabela

**[DIGITAR]** `migrations/0001_create_expenses.sql`:

```sql
CREATE TABLE expenses (
    id            INTEGER PRIMARY KEY AUTOINCREMENT,
    description   TEXT    NOT NULL,
    amount_cents  INTEGER NOT NULL,
    category      TEXT    NOT NULL,
    date          TEXT    NOT NULL
);
```

**[TEXTO]** `Migration: o SQLx cria a tabela sozinho ao subir.`

### Por que centavos (pausa de 10 s)

**[TELA]** Num arquivo à parte, `examples/float.rs`:

```rust
fn main() {
    let coffee = 0.10;
    let bread = 0.20;
    println!("f64: {}", coffee + bread);

    let coffee_cents = 10;
    let bread_cents = 20;
    println!("i64: {}", coffee_cents + bread_cents);
}
```

```bash
cargo run -q --example float
# f64: 0.30000000000000004
# i64: 30
```

**[TEXTO]**
1. `Dinheiro em f64? 0,10 + 0,20 = 0,30000000000000004`
2. `Por isso: valor em centavos, i64. R$ 458,90 = 45890`

### Os modelos

**[DIGITAR]** No topo do `main.rs`, os imports novos:

```rust
use axum::{
    Json, Router,
    extract::State,
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::get,
};
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, SqlitePool, sqlite::SqliteConnectOptions};
```

**[DIGITAR]**

```rust
#[derive(Debug, Clone, Copy, Serialize, Deserialize, sqlx::Type)]
#[serde(rename_all = "lowercase")]
#[sqlx(rename_all = "lowercase")]
enum Category {
    Food,
    Transport,
    Housing,
    Leisure,
    Other,
}

#[derive(Deserialize)]
struct NewExpense {
    description: String,
    amount_cents: i64,
    category: Category,
    date: NaiveDate,
}

#[derive(Serialize, FromRow)]
struct Expense {
    id: i64,
    description: String,
    amount_cents: i64,
    category: Category,
    date: NaiveDate,
}
```

**[TEXTO]**
- (no `enum`) `Category é um enum: só esses 5 valores existem.`
- (no `rename_all`) `No JSON e no banco: "food", minúsculo.`
- (no `NewExpense`) `O que chega no POST (sem id).`
- (no `Expense`) `O que sai da API (com id).`
- (no `NaiveDate`) `Data de verdade, não String.`

### Erros da API

**[DIGITAR]**

```rust
enum AppError {
    NotFound,
    Invalid(&'static str),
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
            AppError::NotFound => (StatusCode::NOT_FOUND, "Gasto não encontrado").into_response(),
            AppError::Invalid(msg) => (StatusCode::BAD_REQUEST, msg).into_response(),
            AppError::Database(err) => {
                eprintln!("database error: {err}");
                (StatusCode::INTERNAL_SERVER_ERROR, "Erro interno").into_response()
            }
        }
    }
}
```

**[TEXTO]**
- (no `enum`) `Tudo que pode dar errado, num enum.`
- (no `From`) `From: faz o ? converter erro do banco sozinho.`
- (no `IntoResponse`) `Cada erro vira um status HTTP: 404, 400, 500.`

### Criar e listar

**[DIGITAR]**

```rust
async fn create_expense(
    State(pool): State<SqlitePool>,
    Json(input): Json<NewExpense>,
) -> Result<(StatusCode, Json<Expense>), AppError> {
    let expense = sqlx::query_as::<_, Expense>(
        "INSERT INTO expenses (description, amount_cents, category, date)
         VALUES (?, ?, ?, ?) RETURNING *",
    )
    .bind(&input.description)
    .bind(input.amount_cents)
    .bind(input.category)
    .bind(input.date)
    .fetch_one(&pool)
    .await?;

    Ok((StatusCode::CREATED, Json(expense)))
}

async fn list_expenses(State(pool): State<SqlitePool>) -> Result<Json<Vec<Expense>>, AppError> {
    let expenses = sqlx::query_as::<_, Expense>("SELECT * FROM expenses ORDER BY date DESC")
        .fetch_all(&pool)
        .await?;

    Ok(Json(expenses))
}
```

**[TEXTO]**
- (nos parâmetros) `Extractors: State = o banco, Json = o corpo do POST.`
- (no `?, ?, ?, ?`) `bind() em vez de format!: sem SQL injection.`
- (no `RETURNING *`) `Insere e já devolve o gasto com id.`

**[DIGITAR]** A `main` vira:

```rust
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let options = SqliteConnectOptions::new()
        .filename("expenses.db")
        .create_if_missing(true);
    let pool = SqlitePool::connect_with(options).await?;
    sqlx::migrate!().run(&pool).await?;

    let app = Router::new()
        .route("/expenses", get(list_expenses).post(create_expense))
        .with_state(pool);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await?;
    println!("API de gastos rodando em http://localhost:3000");
    axum::serve(listener, app).await?;
    Ok(())
}
```

**[TEXTO]**
- (no `SqlitePool`) `Pool: conexões abertas, reaproveitadas.`
- (no `.route`) `GET e POST na mesma rota.`

**[CHECK]** `cargo run`. Aparece um warning. **Deixe na tela:**

```text
warning: variants `NotFound` and `Invalid` are never constructed
```

**[TEXTO]** `Warning, não erro: ainda não usamos esses dois. Já já.`

```bash
curl -X POST localhost:3000/expenses \
  -H 'Content-Type: application/json' \
  -d '{"description":"Mercado","amount_cents":45890,"category":"food","date":"2026-12-05"}'
# {"id":1,"description":"Mercado","amount_cents":45890,"category":"food","date":"2026-12-05"}

curl -s localhost:3000/expenses | jq
```

**[TEXTO]** `✅ C e R do CRUD: Create e Read.`

---

## Etapa 3/5 — Buscar, editar e apagar (~3 min)

**[TEXTO]** `Etapa 3: o resto do CRUD`

**[DIGITAR]** No import: `extract::State` → `extract::{Path, State}`. Depois:

```rust
async fn get_expense(
    State(pool): State<SqlitePool>,
    Path(id): Path<i64>,
) -> Result<Json<Expense>, AppError> {
    let expense = sqlx::query_as::<_, Expense>("SELECT * FROM expenses WHERE id = ?")
        .bind(id)
        .fetch_optional(&pool)
        .await?
        .ok_or(AppError::NotFound)?;

    Ok(Json(expense))
}

async fn update_expense(
    State(pool): State<SqlitePool>,
    Path(id): Path<i64>,
    Json(input): Json<NewExpense>,
) -> Result<Json<Expense>, AppError> {
    let expense = sqlx::query_as::<_, Expense>(
        "UPDATE expenses SET description = ?, amount_cents = ?, category = ?, date = ?
         WHERE id = ? RETURNING *",
    )
    .bind(&input.description)
    .bind(input.amount_cents)
    .bind(input.category)
    .bind(input.date)
    .bind(id)
    .fetch_optional(&pool)
    .await?
    .ok_or(AppError::NotFound)?;

    Ok(Json(expense))
}

async fn delete_expense(
    State(pool): State<SqlitePool>,
    Path(id): Path<i64>,
) -> Result<StatusCode, AppError> {
    let result = sqlx::query("DELETE FROM expenses WHERE id = ?")
        .bind(id)
        .execute(&pool)
        .await?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound);
    }
    Ok(StatusCode::NO_CONTENT)
}
```

**[DIGITAR]** No `Router`, depois da rota `/expenses`:

```rust
        .route(
            "/expenses/{id}",
            get(get_expense).put(update_expense).delete(delete_expense),
        )
```

**[TEXTO]**
- (no `Path(id): Path<i64>`) `Path: o {id} da URL, já como número.`
- (no `fetch_optional`) `Não achou? None em vez de erro.`
- (no `ok_or`) `None vira 404. Sem unwrap, sem panic.`
- (no `rows_affected`) `Apagou 0 linhas? Não existia: 404.`
- (no `{id}`) `Axum 0.8: {id} entre chaves (o antigo :id não funciona mais).`

**[CHECK]** Reinicia o servidor. Cria mais alguns gastos (pode colar):

```bash
P() { curl -s -X POST localhost:3000/expenses -H 'Content-Type: application/json' -d "$1"; echo; }
P '{"description":"Aluguel","amount_cents":180000,"category":"housing","date":"2026-12-01"}'
P '{"description":"Uber","amount_cents":3450,"category":"transport","date":"2026-12-10"}'
P '{"description":"iFood","amount_cents":7290,"category":"food","date":"2026-12-12"}'
P '{"description":"Cinema","amount_cents":6000,"category":"leisure","date":"2026-12-14"}'
P '{"description":"Padaria","amount_cents":1850,"category":"food","date":"2026-11-28"}'
```

> Esses dados são os mesmos dos testes, então o resumo da etapa 5 bate com a abertura (R$ 2.426,30).
> Se editar ou apagar algum gasto daqui pra frente, o total muda. Na sequência abaixo, edite e apague só o gasto
> de teste (id 7).

```bash
curl -X POST localhost:3000/expenses -H 'Content-Type: application/json' \
  -d '{"description":"Teste","amount_cents":100,"category":"other","date":"2026-12-15"}'
# {"id":7,"description":"Teste","amount_cents":100,"category":"other","date":"2026-12-15"}

curl localhost:3000/expenses/7
# {"id":7,"description":"Teste",...}

curl -X PUT localhost:3000/expenses/7 -H 'Content-Type: application/json' \
  -d '{"description":"Teste editado","amount_cents":250,"category":"other","date":"2026-12-15"}'
# {"id":7,"description":"Teste editado","amount_cents":250,...}

curl -i -X DELETE localhost:3000/expenses/7
# HTTP/1.1 204 No Content

curl -X DELETE localhost:3000/expenses/7
# Gasto não encontrado        (404)

curl localhost:3000/expenses/abc
# Invalid URL: Cannot parse `abc` to a `i64`        (400)
```

**[TEXTO]**
- (no 204) `Apagado.`
- (no 2º DELETE) `Apagar de novo: 404, não panic.`
- (no `abc`) `Path<i64> recusou "abc" sozinho.`
- (fim) `✅ CRUD completo: Create, Read, Update, Delete.`

---

## Etapa 4/5 — Validação e filtro (~2 min)

**[TEXTO]** `Etapa 4: o que o tipo já valida, e o que falta`

**[CHECK] primeiro, sem mudar nada:** mostrar o que o Rust já recusa sozinho.

```bash
P '{"description":"x","amount_cents":100,"category":"beer","date":"2026-12-05"}'
# category: unknown variant `beer`, expected one of `food`, `transport`, `housing`, `leisure`, `other`   (422)

P '{"description":"x","amount_cents":100,"category":"food","date":"05/12/2026"}'
# date: input contains invalid characters   (422)

P '{"description":"x","amount_cents":10.5,"category":"food","date":"2026-12-05"}'
# amount_cents: invalid type: floating point `10.5`, expected i64   (422)
```

> A mensagem completa começa com `Failed to deserialize the JSON body into the target type:`. Mostre inteira.

**[TEXTO]**
1. `Ninguém escreveu essas validações.`
2. `O enum, o NaiveDate e o i64 recusaram sozinhos.`

**[TEXTO]** (antes de digitar) `Mas valor negativo e descrição vazia passam. Vamos barrar.`

**[DIGITAR]**

```rust
fn validate(expense: &NewExpense) -> Result<(), AppError> {
    if expense.description.trim().is_empty() {
        return Err(AppError::Invalid("A descrição não pode ser vazia"));
    }
    if expense.amount_cents <= 0 {
        return Err(AppError::Invalid("O valor tem que ser maior que zero"));
    }
    Ok(())
}
```

E na **primeira linha** do `create_expense` e do `update_expense`:

```rust
    validate(&input)?;
```

**[TEXTO]** `Agora o Invalid é usado: o warning some.`

### Filtro por categoria

**[DIGITAR]** No import: `extract::{Path, Query, State}`. Depois:

```rust
#[derive(Deserialize)]
struct Filter {
    category: Option<Category>,
}
```

E o `list_expenses` vira:

```rust
async fn list_expenses(
    State(pool): State<SqlitePool>,
    Query(filter): Query<Filter>,
) -> Result<Json<Vec<Expense>>, AppError> {
    let expenses = sqlx::query_as::<_, Expense>(
        "SELECT * FROM expenses WHERE ?1 IS NULL OR category = ?1 ORDER BY date DESC",
    )
    .bind(filter.category)
    .fetch_all(&pool)
    .await?;

    Ok(Json(expenses))
}
```

**[TEXTO]**
- (no `Option`) `?category= é opcional: Option.`
- (no `?1 IS NULL OR`) `Sem filtro, traz tudo. Com filtro, só a categoria.`

**[CHECK]**

```bash
P '{"description":"x","amount_cents":-5,"category":"food","date":"2026-12-05"}'
# O valor tem que ser maior que zero   (400)

P '{"description":"  ","amount_cents":5,"category":"food","date":"2026-12-05"}'
# A descrição não pode ser vazia   (400)

curl -s 'localhost:3000/expenses?category=food' | jq -c '.[]'
# {"id":4,"description":"iFood","amount_cents":7290,"category":"food","date":"2026-12-12"}
# {"id":1,"description":"Mercado","amount_cents":45890,"category":"food","date":"2026-12-05"}
# {"id":6,"description":"Padaria","amount_cents":1850,"category":"food","date":"2026-11-28"}

curl 'localhost:3000/expenses?category=xyz'
# Failed to deserialize query string: category: unknown variant `xyz`, ...   (400)
```

**[TEXTO]** `✅ Dados ruins não entram.`

---

## Etapa 5/5 — O resumo do mês (~3 min, o melhor momento)

**[TEXTO]** `Etapa 5: pra onde foi meu dinheiro?`

**[DIGITAR]**

```rust
#[derive(Deserialize)]
struct MonthQuery {
    month: String,
}

#[derive(FromRow)]
struct CategoryTotal {
    category: Category,
    total_cents: i64,
}

#[derive(Serialize)]
struct SummaryLine {
    category: Category,
    total: String,
}

#[derive(Serialize)]
struct Summary {
    month: String,
    total: String,
    by_category: Vec<SummaryLine>,
}
```

**[DIGITAR]**

```rust
fn format_brl(cents: i64) -> String {
    let whole = (cents / 100).to_string();
    let mut with_dots = String::new();
    for (i, c) in whole.chars().enumerate() {
        if i > 0 && (whole.len() - i) % 3 == 0 {
            with_dots.push('.');
        }
        with_dots.push(c);
    }
    format!("R$ {with_dots},{:02}", cents % 100)
}
```

**[TEXTO]**
- `242630 centavos → "R$ 2.426,30"`
- (no `% 3`) `Um ponto a cada 3 dígitos.`
- (no `{:02}`) `Centavos sempre com 2 dígitos: 5 → "05".`

**[DIGITAR]**

```rust
async fn summary(
    State(pool): State<SqlitePool>,
    Query(MonthQuery { month }): Query<MonthQuery>,
) -> Result<Json<Summary>, AppError> {
    let totals = sqlx::query_as::<_, CategoryTotal>(
        "SELECT category, SUM(amount_cents) AS total_cents FROM expenses
         WHERE strftime('%Y-%m', date) = ?
         GROUP BY category ORDER BY total_cents DESC",
    )
    .bind(&month)
    .fetch_all(&pool)
    .await?;

    let total: i64 = totals.iter().map(|t| t.total_cents).sum();
    let by_category = totals
        .iter()
        .map(|t| SummaryLine {
            category: t.category,
            total: format_brl(t.total_cents),
        })
        .collect();

    Ok(Json(Summary {
        month,
        total: format_brl(total),
        by_category,
    }))
}
```

**[DIGITAR]** No `Router`, **antes** da rota `{id}`:

```rust
        .route("/expenses/summary", get(summary))
```

**[TEXTO]**
- (no `GROUP BY`) `O banco soma por categoria.`
- (no `.sum()`) `O Rust soma o total. Em centavos: conta exata.`
- (no `.map`) `Só no fim vira texto em reais.`

**[CHECK]** Reinicia e:

```bash
curl -s 'localhost:3000/expenses/summary?month=2026-12' | jq
```

```json
{
  "month": "2026-12",
  "total": "R$ 2.426,30",
  "by_category": [
    { "category": "housing",   "total": "R$ 1.800,00" },
    { "category": "food",      "total": "R$ 531,80" },
    { "category": "leisure",   "total": "R$ 60,00" },
    { "category": "transport", "total": "R$ 34,50" }
  ]
}
```

**[TEXTO]** `R$ 2.426,30. Moradia ganhou. 🦀` (segura 3 s)

```bash
curl -s 'localhost:3000/expenses/summary?month=2026-11' | jq -c
# {"month":"2026-11","total":"R$ 18,50","by_category":[{"category":"food","total":"R$ 18,50"}]}
```

**[TEXTO]** `Novembro: só a padaria. Cada mês separado.`

**[TELA]** `Ctrl+C`, `cargo run` de novo, o mesmo resumo: igual.

**[TEXTO]** `Desliguei e liguei: tudo salvo no expenses.db.`

> **CTA aqui** (texto, 4 s): `Curtiu ver uma API nascer em Rust? Deixa o like e se inscreve. 🦀`
> Na câmera: um joinha, se quiser.

---

## Final — O que você usou (~40 s)

**[TELA]** Scroll lento pelo `main.rs` final, com cada trecho destacado quando o texto aparece.

**[TEXTO]** (3 s cada)
1. `enum → Category e AppError`
2. `Option e Result → 404 sem panic`
3. `traits → From e IntoResponse`
4. `i64 em centavos → dinheiro sem erro de arredondamento`
5. `Zero unwrap no código.`

**[TEXTO]** `Código completo na descrição. Qual app você quer ver em Rust? Comenta. 👇`

**[TELA]** Tela final (próximo vídeo + playlist), ~15 s, com a música subindo.

---

## Código final (`src/main.rs`, compilado e testado em 18/12/2026)

`migrations/0001_create_expenses.sql`: igual à Etapa 2.

```rust
use axum::{
    Json, Router,
    extract::{Path, Query, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::get,
};
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, SqlitePool, sqlite::SqliteConnectOptions};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, sqlx::Type)]
#[serde(rename_all = "lowercase")]
#[sqlx(rename_all = "lowercase")]
enum Category {
    Food,
    Transport,
    Housing,
    Leisure,
    Other,
}

#[derive(Deserialize)]
struct NewExpense {
    description: String,
    amount_cents: i64,
    category: Category,
    date: NaiveDate,
}

#[derive(Serialize, FromRow)]
struct Expense {
    id: i64,
    description: String,
    amount_cents: i64,
    category: Category,
    date: NaiveDate,
}

#[derive(Deserialize)]
struct Filter {
    category: Option<Category>,
}

#[derive(Deserialize)]
struct MonthQuery {
    month: String,
}

#[derive(FromRow)]
struct CategoryTotal {
    category: Category,
    total_cents: i64,
}

#[derive(Serialize)]
struct SummaryLine {
    category: Category,
    total: String,
}

#[derive(Serialize)]
struct Summary {
    month: String,
    total: String,
    by_category: Vec<SummaryLine>,
}

enum AppError {
    NotFound,
    Invalid(&'static str),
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
            AppError::NotFound => (StatusCode::NOT_FOUND, "Gasto não encontrado").into_response(),
            AppError::Invalid(msg) => (StatusCode::BAD_REQUEST, msg).into_response(),
            AppError::Database(err) => {
                eprintln!("database error: {err}");
                (StatusCode::INTERNAL_SERVER_ERROR, "Erro interno").into_response()
            }
        }
    }
}

fn validate(expense: &NewExpense) -> Result<(), AppError> {
    if expense.description.trim().is_empty() {
        return Err(AppError::Invalid("A descrição não pode ser vazia"));
    }
    if expense.amount_cents <= 0 {
        return Err(AppError::Invalid("O valor tem que ser maior que zero"));
    }
    Ok(())
}

fn format_brl(cents: i64) -> String {
    let whole = (cents / 100).to_string();
    let mut with_dots = String::new();
    for (i, c) in whole.chars().enumerate() {
        if i > 0 && (whole.len() - i) % 3 == 0 {
            with_dots.push('.');
        }
        with_dots.push(c);
    }
    format!("R$ {with_dots},{:02}", cents % 100)
}

async fn create_expense(
    State(pool): State<SqlitePool>,
    Json(input): Json<NewExpense>,
) -> Result<(StatusCode, Json<Expense>), AppError> {
    validate(&input)?;
    let expense = sqlx::query_as::<_, Expense>(
        "INSERT INTO expenses (description, amount_cents, category, date)
         VALUES (?, ?, ?, ?) RETURNING *",
    )
    .bind(&input.description)
    .bind(input.amount_cents)
    .bind(input.category)
    .bind(input.date)
    .fetch_one(&pool)
    .await?;

    Ok((StatusCode::CREATED, Json(expense)))
}

async fn list_expenses(
    State(pool): State<SqlitePool>,
    Query(filter): Query<Filter>,
) -> Result<Json<Vec<Expense>>, AppError> {
    let expenses = sqlx::query_as::<_, Expense>(
        "SELECT * FROM expenses WHERE ?1 IS NULL OR category = ?1 ORDER BY date DESC",
    )
    .bind(filter.category)
    .fetch_all(&pool)
    .await?;

    Ok(Json(expenses))
}

async fn get_expense(
    State(pool): State<SqlitePool>,
    Path(id): Path<i64>,
) -> Result<Json<Expense>, AppError> {
    let expense = sqlx::query_as::<_, Expense>("SELECT * FROM expenses WHERE id = ?")
        .bind(id)
        .fetch_optional(&pool)
        .await?
        .ok_or(AppError::NotFound)?;

    Ok(Json(expense))
}

async fn update_expense(
    State(pool): State<SqlitePool>,
    Path(id): Path<i64>,
    Json(input): Json<NewExpense>,
) -> Result<Json<Expense>, AppError> {
    validate(&input)?;
    let expense = sqlx::query_as::<_, Expense>(
        "UPDATE expenses SET description = ?, amount_cents = ?, category = ?, date = ?
         WHERE id = ? RETURNING *",
    )
    .bind(&input.description)
    .bind(input.amount_cents)
    .bind(input.category)
    .bind(input.date)
    .bind(id)
    .fetch_optional(&pool)
    .await?
    .ok_or(AppError::NotFound)?;

    Ok(Json(expense))
}

async fn delete_expense(
    State(pool): State<SqlitePool>,
    Path(id): Path<i64>,
) -> Result<StatusCode, AppError> {
    let result = sqlx::query("DELETE FROM expenses WHERE id = ?")
        .bind(id)
        .execute(&pool)
        .await?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound);
    }
    Ok(StatusCode::NO_CONTENT)
}

async fn summary(
    State(pool): State<SqlitePool>,
    Query(MonthQuery { month }): Query<MonthQuery>,
) -> Result<Json<Summary>, AppError> {
    let totals = sqlx::query_as::<_, CategoryTotal>(
        "SELECT category, SUM(amount_cents) AS total_cents FROM expenses
         WHERE strftime('%Y-%m', date) = ?
         GROUP BY category ORDER BY total_cents DESC",
    )
    .bind(&month)
    .fetch_all(&pool)
    .await?;

    let total: i64 = totals.iter().map(|t| t.total_cents).sum();
    let by_category = totals
        .iter()
        .map(|t| SummaryLine {
            category: t.category,
            total: format_brl(t.total_cents),
        })
        .collect();

    Ok(Json(Summary {
        month,
        total: format_brl(total),
        by_category,
    }))
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let options = SqliteConnectOptions::new()
        .filename("expenses.db")
        .create_if_missing(true);
    let pool = SqlitePool::connect_with(options).await?;
    sqlx::migrate!().run(&pool).await?;

    let app = Router::new()
        .route("/expenses", get(list_expenses).post(create_expense))
        .route("/expenses/summary", get(summary))
        .route(
            "/expenses/{id}",
            get(get_expense).put(update_expense).delete(delete_expense),
        )
        .with_state(pool);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await?;
    println!("API de gastos rodando em http://localhost:3000");
    axum::serve(listener, app).await?;
    Ok(())
}
```

---

## Descrição (rascunho)

```text
Crie uma API REST em Rust do zero: um controle de gastos com CRUD completo, filtro por categoria e resumo do mês em reais, usando Axum, SQLx e SQLite. Sem narração, só código, passo a passo.
Projeto do Curso de Rust: enums, Option, Result e traits na prática.

📌 Neste vídeo
• CRUD completo com Axum 0.8: GET, POST, PUT e DELETE
• SQLite com SQLx: migrations, bind, RETURNING e GROUP BY
• Por que dinheiro em f64 dá errado (e centavos em i64)
• Validação de graça com enum, NaiveDate e serde
• Erros da API com enum + IntoResponse + From
• Filtros com Query e Option

⏱️ Capítulos
0:00 O resultado: resumo do mês em reais
0:15 Etapa 1: servidor Axum no ar
1:15 Etapa 2: banco, modelos, criar e listar
5:15 Etapa 3: buscar, editar e apagar
8:15 Etapa 4: validação e filtro
10:15 Etapa 5: resumo do mês
13:15 O que você usou do curso

💻 Código da aula
https://github.com/carlosrobert0/rustando/tree/main/expenses   ← conferir se foi enviada

📚 Referência
https://docs.rs/axum/0.8
https://docs.rs/sqlx/0.9

📺 Playlist completa do Curso de Rust
https://www.youtube.com/playlist?list=PL5_WhrqTYdknQk5oVabIuLuJFE0RFZ55B

Qual app você quer ver construído em Rust? Comenta aí.

#rust #rustlang #axum #api #crud #programacao
```

> Ajustar os tempos dos capítulos depois da edição.

---

## Checklist

- [ ] `jq` instalado; `expenses.db` apagado antes de gravar
- [ ] Gravar a abertura **por último**, com os 6 gastos já criados (o total tem que dar R$ 2.426,30)
- [ ] Na etapa 3, editar e apagar **só** o gasto de teste (id 7), pra o resumo continuar batendo
- [ ] Deixar o warning da etapa 2 visível por alguns segundos (vira gancho pra etapa 4)
- [ ] "Etapa N/5" fixo no canto em todas as etapas
- [ ] Textos: no máximo 2 linhas, ~40 caracteres por linha, 1 s a cada 3 palavras (mínimo 2 s)
- [ ] Gerar a legenda `.srt` com os textos da tela e subir no YouTube (sem fala, é o que o YouTube indexa)
- [ ] Anotar em [métricas](../metricas.md) como teste de formato (sem narração), pra comparar no D+28
