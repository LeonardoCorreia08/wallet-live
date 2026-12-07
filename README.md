# Wallet Live — Carteira de Investimentos Fullstack em Rust

Projeto desenvolvido como parte do Desafio de Projeto da DIO (Digital Innovation One) — Desenvolvendo uma Aplicação Fullstack para Carteira de Investimentos com Rust.

Aplicação Fullstack desenvolvida em **Rust** para gerenciamento de uma carteira de investimentos pessoal, conectando API REST, banco de dados PostgreSQL, autenticação segura e interface web renderizada no servidor.

---

## O que o projeto faz

O **Wallet Live** permite que pessoas usuárias criem suas contas, façam login de forma segura e gerenciem seus ativos de investimento em um só lugar. Na aplicação, é possível:

- Cadastrar e autenticar usuários com proteção de senha e sessão via JWT + cookies assinados;
- Criar, listar, editar e excluir ativos da carteira (ações, FIIs, renda fixa, criptomoedas, ETFs);
- Visualizar o resumo financeiro no dashboard com o valor total investido e a distribuição percentual por categoria;
- Consumir os mesmos dados tanto pela interface HTML quanto pela API JSON autenticada.

---

## Quais tecnologias foram usadas

- **Rust (Edition 2024)** e **Tokio** — base da aplicação e runtime assíncrono;
- **Axum 0.8** — servidor HTTP, roteamento, handlers e extractors customizados;
- **SQLx** e **PostgreSQL 16** — persistência assíncrona e migrations automáticas;
- **Askama** e **Tailwind CSS** — templates HTML compilados em tempo de build;
- **jwt-simple**, **axum-extra (`cookie-signed`)** e **password-auth** — geração/validação de JWT, cookies `HttpOnly` assinados e hash seguro de senhas;
- **thiserror** e **color-eyre** — tratamento centralizado de erros;
- **Docker Compose** — execução isolada do banco de dados PostgreSQL;
- **Insta** — testes de snapshot.

---

## Como executar a aplicação

### Pré-requisitos
- [Rust e Cargo](https://www.rust-lang.org/tools/install) instalados;
- [Docker e Docker Compose](https://docs.docker.com/get-docker/) instalados.

### Passo a passo

1. Clone o repositório e acesse a pasta do projeto:
   ```bash
   git clone <url-do-seu-repositorio>
   cd wallet-live
   ```

2. Crie o arquivo `.env` a partir do modelo `.env.example`:
   ```bash
   cp .env.example .env
   ```
   > **Atenção:** a variável `COOKIE_SECRET` deve ter **pelo menos 64 caracteres** para o funcionamento do `SignedCookieJar`.

3. Suba o banco de dados PostgreSQL com Docker:
   ```bash
   docker compose up -d
   ```

4. Execute a aplicação (as migrations do banco serão aplicadas automaticamente na inicialização):
   ```bash
   cargo run
   ```

5. Acesse no navegador:
   - Cadastro: `http://127.0.0.1:3000/register`
   - Login: `http://127.0.0.1:3000/login`
   - Dashboard: `http://127.0.0.1:3000/dashboard`

---

## Qual melhoria doi implementada

Além da estrutura base proposta no desafio, esta versão inclui:

- **Dashboard financeiro completo:** cálculo automático do patrimônio total da carteira ($\sum \text{quantidade} \times \text{preço médio}$), contagem de ativos e alocação percentual por categoria;
- **CRUD completo via HTML e API JSON:** formulários no dashboard para cadastro, edição inline e exclusão de ativos, além dos endpoints REST em `/api/assets`;
- **Validações e feedback visual:** mensagens de erro amigáveis exibidas diretamente nas páginas de login, cadastro e dashboard, bloqueando valores negativos ou campos vazios;
- **Isolamento e segurança:** cada consulta e mutação filtra pelo `user_id` extraído do JWT armazenado em cookie assinado `HttpOnly`.

---

## Como testar sua versão

Execute a suíte de testes unitários e de snapshot com:

```bash
cargo test
```

Na primeira execução, para gerar e aceitar o snapshot do `insta` automaticamente, utilize:

```bash
INSTA_UPDATE=always cargo test
```

---

## O que você aprendi durante o desafio

- Como estruturar uma aplicação web Fullstack modular em Rust usando Axum, separando configuração, modelos, rotas, autenticação e tratamento de erros;
- Como criar extractors customizados (`FromRequestParts`) para proteger rotas web e de API combinando cookies assinados e JWT;
- Como integrar consultas assíncronas e migrations no PostgreSQL usando SQLx;
- Como renderizar interfaces dinâmicas com segurança de tipos usando templates Askama e validar regras de negócio com testes de snapshot (`insta`).

# Dashboard
![Dashboard Wallet Live](docs/dashboard.png)


Projeto desenvolvido para o desafio da DIO