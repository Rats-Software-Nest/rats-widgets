# rats-widgets

Toolkit de interfaces do ecossistema rats. A feature padrão `tui` fornece componentes e auxiliares Ratatui, incluindo o `Button` temático. A aplicação controla seu foco e sua ativação. O workspace também estabelece os crates de contratos, layout, GUI e acessibilidade.

## Desenvolvimento

Use Rust 1.92 ou posterior. As dependências rats ficam em `[workspace.dependencies]` como dependências Git, fixadas na tag de release ou em um `rev` da `main`; um clone isolado compila sem repositórios irmãos. Para validar contra um checkout local de uma irmã, use um patch temporário sem commitá-lo, por exemplo `--config 'patch."https://github.com/Rats-Software-Nest/rats-theme".rats-theme.path="../rats-theme"'`.

```sh
cargo test --workspace --all-features --locked --jobs 5
```

Veja o [guia e a referência](docs/index.md), a [auditoria das fases 0 e 1](docs/development/auditoria.md) e o [changelog](CHANGELOG.md).
