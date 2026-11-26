# Rocket Carrinho

Aplicação de carrinho de compras feita em Rust com Rocket, templates Tera e SQLite. Este README descreve o estado atual do projeto e resume as mudanças em relação à cópia original `rocket-carrinho-finalizado` do treinamento Rust da DIO ([repositório](https://github.com/digitalinnovationone/treinamento_rust)).

## O que mudou em relação ao original

| Área | Projeto original | Estado atual |
| --- | --- | --- |
| Pacote Rust | Pacote `rocket-simples`, edição 2021. | Pacote `rocket-carrinho`, edição 2024. |
| Organização do código | Módulos agrupados por camada técnica, como `models`, `servicos`, `repositorios`, `dtos`, `config` e `controllers`. | Código agrupado por funcionalidade em `features/clientes`, `features/catalogo`, `features/carrinho` e `features/home`. Cada feature reúne seus modelos, serviços, repositórios, validações e controllers. |
| Módulos Rust | Declarações concentradas em módulos de camada e arquivos `mod.rs`. | Declarações migradas para arquivos nomeados, como `features.rs`, `clientes.rs` e `models.rs`, reduzindo o uso de `mod.rs`. |
| Controllers | `compras_controller` atendia tanto o catálogo quanto as operações do carrinho. | Controllers separados por feature: `catalogo_controller` e `carrinho_controller`. O `main.rs` agrega as rotas de compras e registra também as rotas de clientes e home. |
| Banco de dados | Conexão em `config/cnn.rs`. | Conexão em `infrastructure/database.rs`, com caminho configurado por `DATABASE_PATH`. O `rusqlite` usa SQLite bundled, evitando depender de uma instalação externa de `sqlite3.lib` no Windows. |
| Regras de negócio | Não havia validações de domínio equivalentes às atuais. | Entidades usam construtores validados e erros próprios (`ClienteError`, `ProdutoError` e `PedidoError`). Cliente exige nome de até 100 caracteres e telefone apenas com dígitos; produto exige nome e preço finito não negativo; pedido exige cliente válido e total finito não negativo. |
| Tratamento de erros | Erros eram convertidos em valores booleanos ou tratados localmente. | Serviços propagam `Result`; `AppError` centraliza erros de domínio, configuração e banco, mapeia-os para status HTTP e renderiza uma página de erro. Catchers globais cobrem 404, 422 e 500. |
| Formulário de cliente | Telefone era inserido sem máscara. | Cadastro e edição formatam o telefone enquanto o usuário digita e enviam apenas os dígitos ao servidor. O browser também valida nome e formato do telefone. |
| Testes | A cópia original não continha os testes unitários atuais das validações. | Há testes para limites de nome, telefone, preço, total do pedido e identificador de cliente. |
| Modelo de item do pedido | Havia um modelo `PedidoProduto` sem uso no código. | O modelo sem uso foi removido; o repositório continua cuidando da tabela de associação `pedido_produtos`. |

A organização atual segue a direção de vertical slice descrita no material de arquitetura que acompanha a cópia original. Templates, arquivos estáticos e infraestrutura compartilhada continuam em diretórios próprios.

## Estrutura atual

```text
src/
├── main.rs
├── infrastructure.rs
├── infrastructure/
│   └── database.rs
├── features.rs
└── features/
    ├── regra_de_negocio_error.rs
    ├── home.rs
    ├── home/
    │   └── home_controller.rs
    ├── clientes.rs
    ├── clientes/
    │   ├── cliente_dto.rs
    │   ├── cliente_validation.rs
    │   ├── cliente_servico.rs
    │   ├── cliente_repositorio.rs
    │   └── models/
    ├── catalogo.rs
    ├── catalogo/
    │   ├── produto_validation.rs
    │   ├── produto_servico.rs
    │   ├── produto_repositorio.rs
    │   ├── catalogo_controller.rs
    │   └── models/
    ├── carrinho.rs
    └── carrinho/
        ├── pedido_validation.rs
        ├── pedido_servico.rs
        ├── pedido_repositorio.rs
        ├── pedido_produto_repositorio.rs
        ├── carrinho_controller.rs
        ├── pedido_view.rs
        ├── produto_view.rs
        └── models/

templates/  # páginas Tera
static/     # CSS, JavaScript e outros arquivos públicos
db/         # banco SQLite e scripts SQL
```

## Validações

- **Cliente:** nome obrigatório, até 100 caracteres; telefone obrigatório e composto somente por dígitos ASCII (`0` a `9`). A máscara do formulário é apenas visual; o valor enviado ao servidor é normalizado para dígitos.
- **Produto:** nome obrigatório, até 255 caracteres; preço deve ser finito e não negativo. Preço zero é aceito.
- **Pedido:** `cliente_id` não pode ser zero; total deve ser finito e não negativo.

As regras são implementadas em módulos de validação por feature, com tipos de erro específicos por entidade. Erros de domínio e infraestrutura são convertidos em `AppError` na borda HTTP.

## Como executar

Configure `DATABASE_PATH` em um arquivo `.env` na raiz do projeto, apontando para o banco SQLite. Exemplo:

```env
DATABASE_PATH=./db/rusqlite.db
```

Compile e execute:

```powershell
cargo run
```

Execute os testes unitários:

```powershell
cargo test
```

A aplicação inicia em `http://127.0.0.1:8000`. O Rocket serve arquivos estáticos pelo caminho `/static`.

## Banco de dados local

O banco `db/rusqlite.db` foi limpo a pedido do usuário; as tabelas foram preservadas e estão sem registros. `db/script.sql` contém o esquema e dados de exemplo. Como a validação atual exige telefone apenas com dígitos, ajuste o telefone de exemplo nesse script para algo como `11987654321` antes de recriar os dados.

## Verificação

Verificações executadas durante as mudanças:

- `cargo check`
- `cargo test` — 9 testes aprovados
- `cargo run` — servidor Rocket iniciou corretamente
