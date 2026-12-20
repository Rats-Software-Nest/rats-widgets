//! Imagem RGBA com ajuste e texto alternativo.
//!
//! O núcleo guarda os pixels já decodificados e o modo de ajuste. O backend TUI
//! desenha a imagem em células com meios-blocos; o backend GUI a entrega ao
//! rats-wgpu como camada raster. A decodificação de PNG e JPEG é opcional
//! (feature `decode`); SVG, fórmulas e diagramas são rasterizados pela
//! aplicação, que entrega o RGBA pronto.

use std::{convert::Infallible, fmt, sync::Arc};

use crate::{Event, EventResponse, Widget, WidgetId, WidgetProperties, WidgetState};

/// Pixels RGBA8 validados, compartilhados sem cópia entre quadros.
#[derive(Clone, PartialEq, Eq)]
pub struct ImageData {
    width: u32,
    height: u32,
    rgba: Arc<[u8]>,
}

impl fmt::Debug for ImageData {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ImageData")
            .field("width", &self.width)
            .field("height", &self.height)
            .finish_non_exhaustive()
    }
}

impl ImageData {
    /// Retorna `None` para imagens vazias ou buffers com tamanho diferente de
    /// `width * height * 4`.
    pub fn new(width: u32, height: u32, rgba: Arc<[u8]>) -> Option<Self> {
        let size = (width as usize)
            .checked_mul(height as usize)?
            .checked_mul(4)?;
        (size != 0 && rgba.len() == size).then_some(Self {
            width,
            height,
            rgba,
        })
    }

    /// Largura e altura em pixels.
    pub fn dimensions(&self) -> (u32, u32) {
        (self.width, self.height)
    }

    /// Pixels RGBA8 em ordem de linhas.
    pub fn rgba(&self) -> &Arc<[u8]> {
        &self.rgba
    }

    /// Decodifica PNG ou JPEG, recusando arquivos acima de `limits`.
    #[cfg(feature = "decode")]
    pub fn decode(bytes: &[u8], limits: DecodeLimits) -> Result<Self, DecodeError> {
        use image::ImageReader;
        if bytes.len() > limits.max_bytes {
            return Err(DecodeError::TooLarge);
        }
        let mut reader = ImageReader::new(std::io::Cursor::new(bytes))
            .with_guessed_format()
            .map_err(|error| DecodeError::Invalid(error.to_string()))?;
        let mut decoder_limits = image::Limits::default();
        decoder_limits.max_image_width = Some(limits.max_dimension);
        decoder_limits.max_image_height = Some(limits.max_dimension);
        decoder_limits.max_alloc = Some(limits.max_pixels.saturating_mul(4));
        reader.limits(decoder_limits);
        let image = reader.decode().map_err(|error| match error {
            image::ImageError::Limits(_) => DecodeError::TooLarge,
            image::ImageError::Unsupported(_) => DecodeError::Unsupported,
            other => DecodeError::Invalid(other.to_string()),
        })?;
        if u64::from(image.width()) * u64::from(image.height()) > limits.max_pixels {
            return Err(DecodeError::TooLarge);
        }
        let image = image.into_rgba8();
        let (width, height) = image.dimensions();
        Self::new(width, height, image.into_raw().into()).ok_or(DecodeError::Unsupported)
    }
}

/// Limites de [`ImageData::decode`].
#[cfg(feature = "decode")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DecodeLimits {
    /// Tamanho máximo do arquivo em bytes.
    pub max_bytes: usize,
    /// Largura ou altura máxima em pixels.
    pub max_dimension: u32,
    /// Total máximo de pixels.
    pub max_pixels: u64,
}

#[cfg(feature = "decode")]
impl Default for DecodeLimits {
    /// 32 MiB, 16384 px por lado e 40 milhões de pixels.
    fn default() -> Self {
        Self {
            max_bytes: 32 << 20,
            max_dimension: 16_384,
            max_pixels: 40_000_000,
        }
    }
}

/// Falha de [`ImageData::decode`].
#[cfg(feature = "decode")]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DecodeError {
    /// Arquivo ou imagem acima dos limites.
    TooLarge,
    /// Formato não reconhecido ou não habilitado.
    Unsupported,
    /// Dados corrompidos.
    Invalid(String),
}

#[cfg(feature = "decode")]
impl fmt::Display for DecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooLarge => f.write_str("imagem acima dos limites"),
            Self::Unsupported => f.write_str("formato de imagem não suportado"),
            Self::Invalid(reason) => write!(f, "imagem inválida: {reason}"),
        }
    }
}

#[cfg(feature = "decode")]
impl std::error::Error for DecodeError {}

/// Como a imagem ocupa a área do componente.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ImageFit {
    /// Estica sem preservar a proporção.
    Fill,
    /// Preserva a proporção com a imagem inteira visível.
    #[default]
    Contain,
    /// Preserva a proporção e cobre a área, recortando o excesso.
    Cover,
}

/// Dados de apresentação da imagem.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ImageView<'a> {
    /// Pixels, ou `None` enquanto a imagem carrega ou quando falhou.
    pub source: Option<&'a ImageData>,
    pub fit: ImageFit,
    /// Texto alternativo, mostrado no lugar da imagem ausente e usado como
    /// nome acessível. `None` marca a imagem como decorativa.
    pub alt: Option<&'a str>,
}

/// Imagem estática. Não recebe foco nem emite ações.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Image {
    id: WidgetId,
    source: Option<ImageData>,
    fit: ImageFit,
    alt: Option<String>,
    visible: bool,
}

impl Image {
    /// Imagem com texto alternativo. Use `None` para uma imagem decorativa.
    pub fn new(id: WidgetId, source: Option<ImageData>, alt: Option<String>) -> Self {
        Self {
            id,
            source,
            fit: ImageFit::default(),
            alt,
            visible: true,
        }
    }

    pub fn source(&self) -> Option<&ImageData> {
        self.source.as_ref()
    }

    pub fn set_source(&mut self, source: Option<ImageData>) {
        self.source = source;
    }

    pub fn fit(&self) -> ImageFit {
        self.fit
    }

    pub fn set_fit(&mut self, fit: ImageFit) {
        self.fit = fit;
    }

    pub fn set_alt(&mut self, alt: Option<String>) {
        self.alt = alt;
    }

    pub fn set_visible(&mut self, visible: bool) {
        self.visible = visible;
    }
}

impl Widget for Image {
    type Action = Infallible;
    type View<'a> = ImageView<'a>;

    fn id(&self) -> WidgetId {
        self.id
    }

    fn properties(&self) -> WidgetProperties<'_> {
        WidgetProperties {
            visible: self.visible,
            enabled: true,
            focusable: false,
            accessible_name: self.alt.as_deref(),
        }
    }

    fn state(&self) -> WidgetState {
        WidgetState::default()
    }

    fn handle_event(&mut self, _event: Event<'_>) -> EventResponse<Infallible> {
        EventResponse::Ignored
    }

    fn view(&self) -> ImageView<'_> {
        ImageView {
            source: self.source.as_ref(),
            fit: self.fit,
            alt: self.alt.as_deref(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id() -> WidgetId {
        WidgetId::new(1).unwrap()
    }

    #[test]
    fn image_data_validates_its_buffer() {
        assert!(ImageData::new(2, 1, Arc::from(vec![0; 8])).is_some());
        assert!(ImageData::new(2, 1, Arc::from(vec![0; 7])).is_none());
        assert!(ImageData::new(0, 1, Arc::from(Vec::new())).is_none());
        assert!(ImageData::new(u32::MAX, u32::MAX, Arc::from(Vec::new())).is_none());
    }

    #[test]
    fn alt_text_is_the_accessible_name() {
        let mut image = Image::new(id(), None, Some("Diagrama".into()));
        assert_eq!(image.properties().accessible_name, Some("Diagrama"));
        assert!(!image.properties().focusable);
        image.set_alt(None);
        assert_eq!(image.properties().accessible_name, None);
    }

    #[test]
    fn view_exposes_source_and_fit() {
        let data = ImageData::new(1, 1, Arc::from(vec![1, 2, 3, 4])).unwrap();
        let mut image = Image::new(id(), Some(data.clone()), None);
        assert_eq!(image.view().fit, ImageFit::Contain);
        image.set_fit(ImageFit::Cover);
        let view = image.view();
        assert_eq!(view.source, Some(&data));
        assert_eq!(view.fit, ImageFit::Cover);
        image.set_source(None);
        assert!(image.view().source.is_none());
    }

    #[cfg(feature = "decode")]
    #[test]
    fn decodes_png_within_limits() {
        // PNG 1x1 vermelho opaco.
        let png = [
            0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x48,
            0x44, 0x52, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x06, 0x00, 0x00,
            0x00, 0x1f, 0x15, 0xc4, 0x89, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x44, 0x41, 0x54, 0x78,
            0x9c, 0x63, 0xf8, 0xcf, 0xc0, 0xf0, 0x1f, 0x00, 0x05, 0x00, 0x01, 0xff, 0x89, 0x99,
            0x3d, 0x1d, 0x00, 0x00, 0x00, 0x00, 0x49, 0x45, 0x4e, 0x44, 0xae, 0x42, 0x60, 0x82,
        ];
        let data = ImageData::decode(&png, DecodeLimits::default()).unwrap();
        assert_eq!(data.dimensions(), (1, 1));
        assert_eq!(&data.rgba()[..], [255, 0, 0, 255]);
        let tiny = DecodeLimits {
            max_bytes: 10,
            ..DecodeLimits::default()
        };
        assert_eq!(ImageData::decode(&png, tiny), Err(DecodeError::TooLarge));
        assert!(matches!(
            ImageData::decode(b"not an image", DecodeLimits::default()),
            Err(DecodeError::Unsupported | DecodeError::Invalid(_))
        ));
    }
}
