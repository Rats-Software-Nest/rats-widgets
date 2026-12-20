# Desenvolvimento e validação

Mantenha o clone de referência em `develop` e use um worktree próprio para cada implementação. Abra um PR para `develop`, revise o diff final e aguarde os checks exigidos. O autor pode fazer a revisão do próprio diff, e o GitHub exige zero aprovações de terceiros. A promoção de `develop` para `main` passa por outro PR com os checks aplicáveis.

Em um checkout com as dependências preparadas, execute:

```sh
cargo fmt --all -- --check
cargo check --workspace --all-targets --all-features --locked --jobs 5
cargo clippy --workspace --all-targets --all-features --locked --jobs 5 -- -D warnings
cargo test --workspace --all-features --locked --jobs 5
bash .github/scripts/check-features.sh
```

O CI executa a matriz Rust em Linux, Windows e macOS. Uma execução Linux valida o Rust 1.92. As verificações isolam a fachada sem backend, cada feature e a combinação GUI, layout e acessibilidade sem TUI. Os testes usam o buffer do Ratatui para verificar aparência, foco e fallback do botão sem um terminal real.

## Documentação

Use Python 3.12 em um ambiente virtual.

```sh
python -m pip install -r docs/requirements.txt
bash .github/scripts/build-docs.sh docs/_build/html
```

O check `docs` trata avisos como erros. O workflow do Pages monta a documentação `develop/` e os diretórios de versões estáveis a partir das tags `vX.Y.Z` publicadas no histórico de `main` que já contêm a infraestrutura documental. A publicação ocorre após integração em `develop` ou publicação de uma release.

## Licença

O repositório não registra atualmente uma licença de distribuição. Os pacotes estão configurados com `publish = false`. A publicação de crates e a distribuição precisam de uma decisão de licenciamento.
