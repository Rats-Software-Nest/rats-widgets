# rats-widgets

Toolkit de interfaces do ecossistema rats. A feature padrão `tui` fornece componentes e auxiliares Ratatui, incluindo o `Button` temático. A aplicação controla seu foco e sua ativação. O workspace também estabelece os crates de contratos, layout, GUI e acessibilidade.

## Desenvolvimento

Use Rust 1.92 ou posterior. Em um checkout integrado, mantenha `rats-input`, `rats-theme` e `rats-widgets` lado a lado. Para preparar os dois repositórios irmãos em um checkout isolado, execute o script abaixo. O CI obtém as revisões estáveis registradas em `.github/dependencies.lock`.

```sh
bash .github/scripts/checkout-dependencies.sh
cargo test --workspace --all-features --locked --jobs 5
```

Veja o [guia e a referência](docs/index.md), a [auditoria das fases 0 e 1](docs/development/auditoria.md) e o [changelog](CHANGELOG.md).
