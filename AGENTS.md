# Instruções do rats-widgets

No checkout integrado, aplique as instruções do [ecossistema rats](../../../AGENTS.md).

- Consulte o [prompt de implementação](prompts/implementacao-rats-widgets.md) e a [auditoria técnica](docs/development/auditoria.md).
- Preserve os imports públicos da fachada e o comportamento do backend Ratatui. Valide as features individualmente, incluindo a fachada sem o backend padrão.
- Mantenha `rats-input`, `rats-theme`, `rats-assets`, `rats-core` e `rats-runtime` com a mesma origem usada pelos consumidores integrados. As referências ficam em `[workspace.dependencies]` do `Cargo.toml` raiz; atualize-as junto com o `Cargo.lock` e com os demais consumidores.
