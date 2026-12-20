//! Camadas raster do componente [`Image`] para backends com composição de
//! pixels (feature `raster-layer`).
//!
//! Converte o componente em [`RasterLayer`] do rats-runtime, que o rats-wgpu
//! compõe sobre a grade em resolução de pixels. Desenhe também o componente
//! com [`crate::Draw`] na mesma área: ele limpa as células sob a imagem e serve
//! de fallback em terminais, onde a camada é ignorada.
//!
//! Fica no backend Ratatui porque o rats-wgpu atual é um backend Ratatui; o
//! crate `rats-widgets-gui` continua livre de Ratatui para a renderização
//! gráfica própria da Fase 8.

use ratatui::layout::Rect;
use rats_runtime::{Fit, Placement, RasterLayer};
use rats_widgets_core::{
    Widget,
    components::{Image, ImageFit},
};

/// Modo de ajuste do runtime equivalente ao do componente.
pub fn fit(fit: ImageFit) -> Fit {
    match fit {
        ImageFit::Fill => Fit::Fill,
        ImageFit::Contain => Fit::Contain,
        ImageFit::Cover => Fit::Cover,
    }
}

/// Camada da imagem ocupando `area` inteira.
///
/// Retorna `None` se a imagem estiver oculta, sem pixels ou se a área for vazia.
pub fn image_layer(image: &Image, area: Rect) -> Option<RasterLayer> {
    image_layer_scrolled(image, area, area.into())
}

/// Camada da imagem posicionada em `placement`, recortada em `viewport`.
///
/// Para conteúdo rolável, `placement` pode começar acima ou à esquerda do
/// viewport; só a parte visível é composta.
pub fn image_layer_scrolled(
    image: &Image,
    viewport: Rect,
    placement: Placement,
) -> Option<RasterLayer> {
    if !image.properties().visible {
        return None;
    }
    let view = image.view();
    let source = view.source?;
    let (width, height) = source.dimensions();
    Some(
        RasterLayer::new(viewport, width, height, source.rgba().clone())?
            .with_placement(placement)?
            .with_fit(fit(view.fit)),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use rats_widgets_core::{WidgetId, components::ImageData};
    use std::sync::Arc;

    fn image() -> Image {
        let data = ImageData::new(2, 1, Arc::from(vec![0; 8])).unwrap();
        Image::new(WidgetId::new(1).unwrap(), Some(data), Some("logo".into()))
    }

    #[test]
    fn layers_share_pixels_and_follow_the_fit() {
        let mut image = image();
        image.set_fit(ImageFit::Cover);
        let area = Rect::new(2, 3, 10, 4);
        let layer = image_layer(&image, area).unwrap();
        assert_eq!(layer.area, area);
        assert_eq!(layer.fit(), Fit::Cover);
        assert_eq!(layer.dimensions(), (2, 1));
        assert!(Arc::ptr_eq(layer.rgba(), image.source().unwrap().rgba()));
    }

    #[test]
    fn hidden_empty_or_scrolled_out_images_have_no_layer() {
        let mut image = image();
        let viewport = Rect::new(0, 0, 20, 10);
        let above = Placement {
            x: 0,
            y: -6,
            width: 8,
            height: 4,
        };
        assert!(image_layer_scrolled(&image, viewport, above).is_none());
        let partial = Placement { y: -2, ..above };
        let layer = image_layer_scrolled(&image, viewport, partial).unwrap();
        assert_eq!(layer.area, Rect::new(0, 0, 8, 2));
        image.set_visible(false);
        assert!(image_layer(&image, viewport).is_none());
        image.set_visible(true);
        image.set_source(None);
        assert!(image_layer(&image, viewport).is_none());
    }

    #[test]
    fn fits_map_one_to_one() {
        assert_eq!(fit(ImageFit::Fill), Fit::Fill);
        assert_eq!(fit(ImageFit::Contain), Fit::Contain);
        assert_eq!(fit(ImageFit::Cover), Fit::Cover);
    }
}
