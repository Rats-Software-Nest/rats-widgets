use rats_widgets_layout::{
    Alignment, Axis, CellMetrics, CellPoint, CellRect, Constraints, GridLayout, Justify,
    LayoutError, Limits, LinearItem, LinearLayout, Point, Rect, Size, Track, Viewport, align_in,
};

fn rect(x: f64, y: f64, width: f64, height: f64) -> Rect {
    Rect::new(x, y, width, height).unwrap()
}

fn size(width: f64, height: f64) -> Size {
    Size::new(width, height).unwrap()
}

fn point(x: f64, y: f64) -> Point {
    Point::new(x, y).unwrap()
}

fn limits(min: f64, max: f64) -> Limits {
    Limits::new(min, max).unwrap()
}

fn linear(axis: Axis, gap: f64, justify: Justify) -> LinearLayout {
    LinearLayout { axis, gap, justify }
}

fn cell(column: i32, row: i32) -> CellPoint {
    CellPoint { column, row }
}

#[test]
fn intersection_and_hit_testing_use_half_open_edges() {
    let first = rect(-2.0, -1.0, 8.0, 4.0);
    let second = rect(4.0, 1.0, 4.0, 5.0);
    assert!(first.contains(point(-2.0, -1.0)));
    assert!(!first.contains(point(6.0, 2.0)));
    assert!(!first.contains(point(0.0, 3.0)));
    assert_eq!(first.intersection(second), Some(rect(4.0, 1.0, 2.0, 2.0)));
    assert_eq!(first.intersection(rect(6.0, 1.0, 2.0, 2.0)), None);
    assert_eq!(first.intersection(rect(1.0, 0.0, 0.0, 1.0)), None);
}

#[test]
fn alignment_caps_stretch_and_preserves_minimum_when_the_parent_is_smaller() {
    let bounds = rect(3.0, 4.0, 10.0, 4.0);
    let constraints = Constraints {
        width: limits(2.0, 6.0),
        height: limits(5.0, 8.0),
    };
    let positioned = align_in(
        bounds,
        size(3.0, 2.0),
        constraints,
        Alignment::Stretch,
        Alignment::End,
    )
    .unwrap();
    assert_eq!(positioned, rect(3.0, 4.0, 6.0, 5.0));
    let positioned = align_in(
        bounds,
        size(4.0, 2.0),
        Constraints::default(),
        Alignment::End,
        Alignment::Center,
    )
    .unwrap();
    assert_eq!(positioned, rect(9.0, 5.0, 4.0, 2.0));
}

#[test]
fn horizontal_flow_redistributes_growth_after_one_item_reaches_its_maximum() {
    let first = LinearItem {
        preferred: size(5.0, 3.0),
        constraints: Constraints {
            width: limits(0.0, 8.0),
            ..Constraints::default()
        },
        grow: 3.0,
        cross_alignment: Alignment::Center,
    };
    let second = LinearItem {
        grow: 1.0,
        cross_alignment: Alignment::Stretch,
        constraints: Constraints::default(),
        ..first
    };
    let layout = linear(Axis::Horizontal, 2.0, Justify::Start);
    let result = layout
        .arrange(rect(10.0, 20.0, 30.0, 7.0), &[first, second])
        .unwrap();
    assert_eq!(
        result.items,
        [rect(10.0, 22.0, 8.0, 3.0), rect(20.0, 20.0, 20.0, 7.0)]
    );
    assert_eq!(result.content_size, size(30.0, 7.0));
}

#[test]
fn horizontal_flow_shrinks_proportionally_to_capacity_and_reports_overflow() {
    let item = |preferred, minimum| LinearItem {
        preferred: size(preferred, 1.0),
        constraints: Constraints {
            width: limits(minimum, f64::INFINITY),
            ..Constraints::default()
        },
        ..LinearItem::default()
    };
    let items = [item(8.0, 4.0), item(6.0, 2.0)];
    let layout = linear(Axis::Horizontal, 2.0, Justify::End);
    let fit = layout.arrange(rect(0.0, 0.0, 12.0, 2.0), &items).unwrap();
    assert_eq!(
        fit.items,
        [rect(0.0, 0.0, 6.0, 1.0), rect(8.0, 0.0, 4.0, 1.0)]
    );
    let overflow = layout.arrange(rect(0.0, 0.0, 5.0, 2.0), &items).unwrap();
    assert_eq!(
        overflow.items,
        [rect(0.0, 0.0, 4.0, 1.0), rect(6.0, 0.0, 2.0, 1.0)]
    );
    assert_eq!(overflow.content_size, size(8.0, 1.0));
}

#[test]
fn vertical_flow_centers_items_and_counts_only_the_gaps_between_them() {
    let item = LinearItem {
        preferred: size(3.0, 2.0),
        cross_alignment: Alignment::End,
        ..LinearItem::default()
    };
    let layout = linear(Axis::Vertical, 1.0, Justify::Center);
    let result = layout
        .arrange(rect(1.0, 2.0, 5.0, 9.0), &[item, item])
        .unwrap();
    assert_eq!(
        result.items,
        [rect(3.0, 4.0, 3.0, 2.0), rect(3.0, 7.0, 3.0, 2.0)]
    );
    assert_eq!(result.content_size, size(5.0, 7.0));
    assert_eq!(
        layout
            .arrange(rect(1.0, 2.0, 5.0, 9.0), &[])
            .unwrap()
            .content_size,
        Size::default()
    );
}

#[test]
fn adjacent_fractional_items_share_the_same_edge() {
    let item = LinearItem {
        preferred: size(0.1, 1.0),
        ..LinearItem::default()
    };
    let layout = linear(Axis::Horizontal, 0.0, Justify::Start);
    let result = layout
        .arrange(rect(123.45, 2.0, 5.0, 9.0), &[item; 10])
        .unwrap();
    for pair in result.items.windows(2) {
        assert_eq!(pair[0].end().x(), pair[1].origin().x());
        assert_eq!(pair[0].intersection(pair[1]), None);
    }
}

#[test]
fn grid_combines_fixed_and_flexible_tracks_and_resolves_spans() {
    let columns = [
        Track::fixed(6.0).unwrap(),
        Track::new(4.0, Limits::default(), 1.0).unwrap(),
        Track::new(4.0, Limits::default(), 2.0).unwrap(),
    ];
    let rows = [
        Track::fixed(2.0).unwrap(),
        Track::new(3.0, Limits::default(), 1.0).unwrap(),
    ];
    let grid = GridLayout {
        columns: &columns,
        rows: &rows,
        column_gap: 2.0,
        row_gap: 1.0,
    }
    .arrange(rect(3.0, 4.0, 30.0, 9.0))
    .unwrap();
    assert_eq!(grid.cell(0, 0), Some(rect(3.0, 4.0, 6.0, 2.0)));
    assert_eq!(grid.cell(1, 2), Some(rect(21.0, 7.0, 12.0, 6.0)));
    assert_eq!(grid.region(0..2, 1..3), Some(rect(11.0, 4.0, 22.0, 9.0)));
    assert_eq!(grid.region(0..0, 0..1), None);
    assert_eq!(grid.region(0..3, 0..1), None);
    assert_eq!(grid.cell(usize::MAX, 0), None);
    assert_eq!(grid.content_size(), size(30.0, 9.0));
}

#[test]
fn grid_and_linear_flow_compose_with_viewport_clipping_and_hit_testing() {
    let rows = [Track::fixed(3.0).unwrap(); 2];
    let grid = GridLayout {
        columns: &[Track::fixed(10.0).unwrap()],
        rows: &rows,
        column_gap: 0.0,
        row_gap: 1.0,
    }
    .arrange(rect(0.0, 0.0, 10.0, 4.0))
    .unwrap();
    let item = LinearItem {
        preferred: size(5.0, 2.0),
        ..LinearItem::default()
    };
    let inside = linear(Axis::Horizontal, 0.0, Justify::Start)
        .arrange(grid.cell(1, 0).unwrap(), &[item])
        .unwrap();
    let mut viewport = Viewport::new(
        rect(10.0, 20.0, 8.0, 4.0),
        grid.content_size(),
        point(99.0, 99.0),
    );
    assert_eq!(viewport.offset(), point(2.0, 3.0));
    let placement = viewport.place(inside.items[0]).unwrap();
    assert_eq!(placement.bounds, rect(8.0, 21.0, 5.0, 2.0));
    assert_eq!(placement.visible, Some(rect(10.0, 21.0, 3.0, 2.0)));
    let content_point = viewport.content_point(point(10.0, 21.0)).unwrap().unwrap();
    assert!(inside.items[0].contains(content_point));
    assert_eq!(viewport.content_point(point(18.0, 21.0)).unwrap(), None);
    assert_eq!(
        viewport.place(grid.cell(0, 0).unwrap()).unwrap().visible,
        None
    );
    viewport.scroll_to(point(-3.0, 4.0));
    assert_eq!(viewport.offset(), point(0.0, 3.0));
}

#[test]
fn converting_to_cells_covers_partial_negative_coordinates_and_preserves_empty_axes() {
    let metrics = CellMetrics::new(point(4.0, 8.0), size(2.0, 4.0)).unwrap();
    let covered = metrics.covering_cells(rect(1.0, 3.0, 5.0, 8.0)).unwrap();
    assert_eq!(covered.origin(), cell(-2, -2));
    assert_eq!(covered.end(), cell(1, 1));
    assert_eq!((covered.columns(), covered.rows()), (3, 3));
    assert_eq!(
        metrics.graphics_rect(covered).unwrap(),
        rect(0.0, 0.0, 6.0, 12.0)
    );

    let empty_axis = metrics.covering_cells(rect(1.0, 3.0, 0.0, 8.0)).unwrap();
    assert_eq!(empty_axis.origin(), cell(-2, -2));
    assert_eq!(empty_axis.end(), cell(-2, 1));
}

#[test]
fn fractional_cell_boundaries_round_trip_with_a_translated_origin() {
    let metrics = CellMetrics::new(point(2.3, -4.0), size(0.1, 0.7)).unwrap();
    let cells = CellRect::from_edges(cell(-43, 31), cell(43, 47)).unwrap();
    let graphics = metrics.graphics_rect(cells).unwrap();
    assert_eq!(metrics.covering_cells(graphics).unwrap(), cells);
    assert_eq!(metrics.cell_at(graphics.origin()).unwrap(), cells.origin());
    assert_eq!(metrics.cell_at(graphics.end()).unwrap(), cells.end());
}

#[test]
fn invalid_geometry_constraints_and_unrepresentable_coordinates_are_reported() {
    assert_eq!(Point::new(0.0, f64::NAN), Err(LayoutError::InvalidGeometry));
    assert_eq!(Size::new(-1.0, 0.0), Err(LayoutError::InvalidGeometry));
    assert_eq!(
        Rect::new(f64::MAX, 0.0, f64::MAX, 1.0),
        Err(LayoutError::Overflow)
    );
    assert_eq!(Limits::new(2.0, 1.0), Err(LayoutError::InvalidConstraint));
    assert_eq!(
        Track::new(0.0, Limits::default(), f64::INFINITY),
        Err(LayoutError::InvalidConstraint)
    );
    assert_eq!(
        linear(Axis::Horizontal, -1.0, Justify::Start).arrange(Rect::default(), &[]),
        Err(LayoutError::InvalidConstraint)
    );
    assert_eq!(
        CellMetrics::new(Point::default(), size(0.0, 1.0)),
        Err(LayoutError::InvalidGeometry)
    );
    let metrics = CellMetrics::new(Point::default(), size(1.0, 1.0)).unwrap();
    assert_eq!(
        metrics.cell_at(point(f64::from(i32::MAX), 0.0)),
        Ok(cell(i32::MAX, 0))
    );
    assert_eq!(
        metrics.cell_at(point(f64::from(i32::MAX) + 1.0, 0.0)),
        Err(LayoutError::Overflow)
    );
    assert_eq!(
        metrics.covering_cells(rect(f64::from(i32::MAX), 0.0, 1.0, 1.0)),
        Err(LayoutError::Overflow)
    );
}
