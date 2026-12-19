# Motor de layout

Use `rats_widgets::layout` habilitando a feature `layout` da fachada ou
dependa diretamente de `rats-widgets-layout`. Para selecionar a fachada sem
Ratatui, use `default-features = false, features = ["layout"]`.

<a href="../rustdoc/rats_widgets_layout/index.html">Referência Rustdoc do motor de layout</a>

## Medidas, linhas e colunas

`Point`, `Size` e `Rect` usam coordenadas lógicas `f64`. Os eixos crescem para
a direita e para baixo. As regiões incluem as bordas superior e esquerda e
excluem as opostas. Tamanhos são finitos e não negativos. Posições podem ser
negativas. `Limits` define mínimo e máximo por dimensão e permite máximo
ilimitado. Use `LayoutError` para tratar valores inválidos ou geometria fora
da representação.

Forneça a medida preferida, os limites e o peso de expansão de cada item.
`LinearLayout` organiza os itens na ordem recebida. O espaço que sobra é
distribuído pelo peso de expansão, respeitando o máximo de cada item. Quando
falta espaço, o motor reduz os tamanhos proporcionalmente à capacidade de
encolhimento até seus mínimos. Se os mínimos e os espaçamentos excederem a
área disponível, `content_size` inclui o trecho que extravasa. `Justify`
alinha o conjunto no eixo principal. No eixo transversal, use `Alignment`
para posicionar o item ou estendê-lo até o máximo permitido.

```rust
use rats_widgets::layout::{Alignment, Axis, Justify, LayoutError, LinearItem, LinearLayout, Rect, Size};

fn main() -> Result<(), LayoutError> {
    let area = Rect::new(0.0, 0.0, 80.0, 20.0)?;
    let painel = LinearItem {
        preferred: Size::new(20.0, 8.0)?,
        grow: 1.0,
        cross_alignment: Alignment::Stretch,
        ..LinearItem::default()
    };
    let layout = LinearLayout { axis: Axis::Horizontal, gap: 2.0, justify: Justify::Start };
    let paineis = layout.arrange(area, &[painel, painel])?;
    assert_eq!(paineis.items[0].size(), Size::new(39.0, 20.0)?);
    Ok(())
}
```

## Grades e composição

`GridLayout` resolve as colunas e linhas separadamente usando faixas `Track`
fixas ou flexíveis. `Grid::cell(linha, coluna)` consulta uma célula, com índices
a partir de zero. `Grid::region(linhas, colunas)` consulta o retângulo de um
intervalo semiaberto e inclui os espaços entre as faixas internas. Use
`align_in` para alinhar um item em uma célula ou passe o retângulo para outro
layout, permitindo compor linhas, colunas e grades.

## Rolagem e recorte

Calcule o layout do conteúdo com origem `(0, 0)` e passe seu `content_size`
para um `Viewport` na posição do hospedeiro. O deslocamento obtido ou definido
com `scroll_to` fica entre zero e o excesso de conteúdo em cada eixo.
`Viewport::place` devolve a posição completa do item e a parte visível para
recorte. Combine a área visível com o recorte de um ancestral por meio de
`Rect::intersection`.

No [roteador de eventos](core.md), o hospedeiro pode usar `Rect::contains`
na área visível para identificar o alvo. Use a origem da posição completa
para projetar o ponteiro em coordenadas locais, inclusive fora do recorte
durante uma captura. `Viewport::content_point` converte posições do viewport
para o espaço do conteúdo.

## Conversão para células

Construa `CellMetrics` com a posição gráfica da célula `(0, 0)` e as
dimensões positivas de uma célula. `cell_at` identifica a célula que contém
um ponto. `covering_cells` inclui toda célula tocada pela área, excluindo as
que só encostam na borda final. `graphics_rect` mapeia as bordas da região de
células de volta para coordenadas gráficas. Os índices aceitam valores
negativos para posicionamento fora da origem. Se o backend usar coordenadas
sem sinal, faça o recorte antes de adaptar essas coordenadas.
