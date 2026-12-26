use std::error::Error;
use std::fmt::{Display, Formatter};

use roxmltree::{Document, Node, ParsingOptions};
use svgtypes::{PathParser, PathSegment};
use tiny_skia::Path;
use tiny_skia::PathBuilder;

const SVG_NAMESPACE: &str = "http://www.w3.org/2000/svg";
pub const MAX_SVG_BYTES: usize = 524_288;
pub const MAX_PATH_BYTES: usize = 65_536;
pub const MAX_VECTOR_SIZE: u32 = 256;
const MAX_NODES: u32 = 16;

/// A validation or tessellation error in the deliberately narrow Nalar SVG profile.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SvgError {
    message: String,
}

impl SvgError {
    fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

impl Display for SvgError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl Error for SvgError {}

/// One single-colour vector path with explicit logical dimensions.
#[derive(Clone)]
pub struct VectorGraphic {
    width: u32,
    height: u32,
    path: Path,
}

impl std::fmt::Debug for VectorGraphic {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("VectorGraphic")
            .field("width", &self.width)
            .field("height", &self.height)
            .field("segments", &self.path.len())
            .finish_non_exhaustive()
    }
}

impl VectorGraphic {
    /// Parses the exact single-`path` profile used by the vendored Fluent assets.
    ///
    /// DTDs, entities, non-whitespace text, comments, processing instructions, unknown attributes or
    /// elements, transforms, relative path commands, arcs, and smooth curves are rejected.
    pub fn parse_svg(text: &str) -> Result<Self, SvgError> {
        if text.len() > MAX_SVG_BYTES {
            return Err(SvgError::new("SVG exceeds the 524288-byte limit"));
        }
        let options = ParsingOptions {
            allow_dtd: false,
            nodes_limit: MAX_NODES,
            entity_resolver: None,
        };
        let document = Document::parse_with_options(text, options)
            .map_err(|error| SvgError::new(format!("invalid XML: {error}")))?;
        let root = document.root_element();
        if root.tag_name().name() != "svg" || root.tag_name().namespace() != Some(SVG_NAMESPACE) {
            return Err(SvgError::new("root must be an SVG-namespace <svg>"));
        }
        validate_attributes(root, &["width", "height", "viewBox", "fill", "xmlns"])?;
        if root.attribute("fill") != Some("none") {
            return Err(SvgError::new("root fill must be 'none'"));
        }

        let mut path_node = None;
        for node in root.descendants() {
            if node.is_element() {
                if node == root {
                    continue;
                }
                if node != root
                    && node.parent() == Some(root)
                    && node.tag_name().name() == "path"
                    && node.tag_name().namespace() == Some(SVG_NAMESPACE)
                    && path_node.is_none()
                {
                    path_node = Some(node);
                } else {
                    return Err(SvgError::new("only one direct child <path> is allowed"));
                }
            } else if node.is_text() {
                if !node.text().unwrap_or_default().trim().is_empty() {
                    return Err(SvgError::new("non-whitespace SVG text is not allowed"));
                }
            } else {
                return Err(SvgError::new(
                    "comments and processing instructions are not allowed",
                ));
            }
        }
        let path_node = path_node.ok_or_else(|| SvgError::new("missing <path>"))?;
        validate_attributes(path_node, &["d", "fill"])?;
        if path_node.attribute("fill") != Some("#212121") {
            return Err(SvgError::new("path fill must be the audited '#212121'"));
        }
        let size = parse_square_size(root)?;
        let data = path_node
            .attribute("d")
            .ok_or_else(|| SvgError::new("path has no d attribute"))?;
        Self::build(size, size, data, false)
    }

    /// Builds a square vector from absolute M/L/H/V/C/Q/Z path data.
    ///
    /// This is intended for Nalar-owned Rust identity geometry. The Fluent XML loader is narrower and
    /// rejects quadratic commands even though this constructor accepts them for font outlines.
    pub fn from_path_data(size: u32, data: &str) -> Result<Self, SvgError> {
        Self::from_path_data_rect(size, size, data)
    }

    /// Builds a rectangular vector without distorting its logical coordinate system.
    pub fn from_path_data_rect(width: u32, height: u32, data: &str) -> Result<Self, SvgError> {
        Self::build(width, height, data, true)
    }

    fn build(width: u32, height: u32, data: &str, allow_quadratic: bool) -> Result<Self, SvgError> {
        validate_size(width)?;
        validate_size(height)?;
        if data.is_empty() || data.len() > MAX_PATH_BYTES {
            return Err(SvgError::new("path data is empty or exceeds 65536 bytes"));
        }
        let mut builder = PathBuilder::new();
        let mut current = (0.0_f64, 0.0_f64);
        let mut contour_start = current;
        let mut first = true;
        let mut last_was_move = false;

        for segment in PathParser::from(data) {
            let segment =
                segment.map_err(|error| SvgError::new(format!("invalid path: {error}")))?;
            if first && !matches!(segment, PathSegment::MoveTo { abs: true, .. }) {
                return Err(SvgError::new("path must begin with an absolute MoveTo"));
            }
            first = false;
            match segment {
                PathSegment::MoveTo { abs: true, x, y } => {
                    if last_was_move {
                        return Err(SvgError::new("consecutive MoveTo commands are not allowed"));
                    }
                    validate_coordinate(x)?;
                    validate_coordinate(y)?;
                    builder.move_to(x as f32, y as f32);
                    current = (x, y);
                    contour_start = current;
                    last_was_move = true;
                }
                PathSegment::LineTo { abs: true, x, y } => {
                    validate_coordinate(x)?;
                    validate_coordinate(y)?;
                    builder.line_to(x as f32, y as f32);
                    current = (x, y);
                    last_was_move = false;
                }
                PathSegment::HorizontalLineTo { abs: true, x } => {
                    validate_coordinate(x)?;
                    builder.line_to(x as f32, current.1 as f32);
                    current.0 = x;
                    last_was_move = false;
                }
                PathSegment::VerticalLineTo { abs: true, y } => {
                    validate_coordinate(y)?;
                    builder.line_to(current.0 as f32, y as f32);
                    current.1 = y;
                    last_was_move = false;
                }
                PathSegment::CurveTo {
                    abs: true,
                    x1,
                    y1,
                    x2,
                    y2,
                    x,
                    y,
                } => {
                    for coordinate in [x1, y1, x2, y2, x, y] {
                        validate_coordinate(coordinate)?;
                    }
                    builder.cubic_to(
                        x1 as f32, y1 as f32, x2 as f32, y2 as f32, x as f32, y as f32,
                    );
                    current = (x, y);
                    last_was_move = false;
                }
                PathSegment::Quadratic {
                    abs: true,
                    x1,
                    y1,
                    x,
                    y,
                } if allow_quadratic => {
                    for coordinate in [x1, y1, x, y] {
                        validate_coordinate(coordinate)?;
                    }
                    builder.quad_to(x1 as f32, y1 as f32, x as f32, y as f32);
                    current = (x, y);
                    last_was_move = false;
                }
                PathSegment::ClosePath { .. } => {
                    builder.close();
                    current = contour_start;
                    last_was_move = false;
                }
                _ => {
                    return Err(SvgError::new(
                        "relative, smooth, arc, or otherwise unsupported path command",
                    ));
                }
            }
        }
        if first {
            return Err(SvgError::new("path has no commands"));
        }
        let path = builder
            .finish()
            .ok_or_else(|| SvgError::new("path could not be tessellated"))?;
        let bounds = path
            .compute_tight_bounds()
            .ok_or_else(|| SvgError::new("path has no finite bounds"))?;
        if bounds.width() <= 0.0 || bounds.height() <= 0.0 {
            return Err(SvgError::new("path has an empty bounding box"));
        }
        Ok(Self {
            width,
            height,
            path,
        })
    }

    pub const fn width(&self) -> u32 {
        self.width
    }

    pub const fn height(&self) -> u32 {
        self.height
    }

    pub fn path(&self) -> &Path {
        &self.path
    }
}

fn validate_attributes(node: Node<'_, '_>, allowed: &[&str]) -> Result<(), SvgError> {
    for attribute in node.attributes() {
        if !allowed.contains(&attribute.name()) {
            return Err(SvgError::new(format!(
                "unsupported attribute '{}' on <{}>",
                attribute.name(),
                node.tag_name().name()
            )));
        }
    }
    Ok(())
}

fn parse_square_size(root: Node<'_, '_>) -> Result<u32, SvgError> {
    let width = parse_number(
        root.attribute("width")
            .ok_or_else(|| SvgError::new("missing SVG width"))?,
    )?;
    let height = parse_number(
        root.attribute("height")
            .ok_or_else(|| SvgError::new("missing SVG height"))?,
    )?;
    let view_box = root
        .attribute("viewBox")
        .ok_or_else(|| SvgError::new("missing SVG viewBox"))?;
    let values: Vec<f64> = view_box
        .split_whitespace()
        .map(parse_number)
        .collect::<Result<_, _>>()?;
    if values.len() != 4
        || values[0] != 0.0
        || values[1] != 0.0
        || values[2] != width
        || values[3] != height
        || width != height
        || width.fract() != 0.0
        || width < 1.0
        || width > f64::from(MAX_VECTOR_SIZE)
    {
        return Err(SvgError::new(
            "SVG must have an integer square size and matching 0 0 N N viewBox",
        ));
    }
    Ok(width as u32)
}

fn parse_number(text: &str) -> Result<f64, SvgError> {
    let value = text
        .parse::<f64>()
        .map_err(|_| SvgError::new(format!("invalid number '{text}'")))?;
    validate_coordinate(value)?;
    Ok(value)
}

fn validate_coordinate(value: f64) -> Result<(), SvgError> {
    if !value.is_finite() || value.abs() > 1_000_000.0 {
        return Err(SvgError::new("non-finite or excessive path coordinate"));
    }
    Ok(())
}

fn validate_size(size: u32) -> Result<(), SvgError> {
    if size == 0 || size > MAX_VECTOR_SIZE {
        return Err(SvgError::new("vector size must be in 1..=256"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::VectorGraphic;

    const VALID: &str = r##"<svg width="16" height="16" viewBox="0 0 16 16" fill="none" xmlns="http://www.w3.org/2000/svg">
<path d="M1 1H15V15H1Z" fill="#212121"/>
</svg>"##;

    #[test]
    fn parses_the_audited_profile() {
        let graphic = VectorGraphic::parse_svg(VALID).unwrap();
        assert_eq!((graphic.width(), graphic.height()), (16, 16));
        assert!(!graphic.path().is_empty());
    }

    #[test]
    fn rejects_active_or_external_content() {
        for invalid in [
            VALID.replace("<path", "<script>alert(1)</script><path"),
            VALID.replace("d=\"M1", "d=\"m1"),
            VALID.replace(
                "fill=\"#212121\"",
                "fill=\"#212121\" transform=\"scale(2)\"",
            ),
            VALID.replace(
                "<svg ",
                "<!DOCTYPE svg [<!ENTITY x SYSTEM \"file:///etc/passwd\">]><svg ",
            ),
            VALID.replace("</svg>", "<!-- comment --></svg>"),
        ] {
            assert!(VectorGraphic::parse_svg(&invalid).is_err(), "{invalid}");
        }
    }

    #[test]
    fn rejects_empty_and_non_square_geometry() {
        assert!(VectorGraphic::from_path_data(16, "M1 1Z").is_err());
        assert!(
            VectorGraphic::parse_svg(
                &VALID.replace("viewBox=\"0 0 16 16\"", "viewBox=\"0 0 15 16\"")
            )
            .is_err()
        );
    }

    #[test]
    fn identity_profile_accepts_absolute_quadratics() {
        let graphic = VectorGraphic::from_path_data(16, "M1 15Q8 -2 15 15Z").unwrap();
        assert_eq!((graphic.width(), graphic.height()), (16, 16));
        assert!(
            VectorGraphic::parse_svg(&VALID.replace("M1 1H15V15H1Z", "M1 15Q8 -2 15 15Z")).is_err()
        );
    }
}
