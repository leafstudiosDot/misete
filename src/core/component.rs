use super::geometry::Color;

/// Unique identifier for an element within a UI tree.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ElementId(u64);

impl ElementId {
    pub const fn new(id: u64) -> Self {
        Self(id)
    }

    pub const fn get(self) -> u64 {
        self.0
    }
}

/// Types of components supported by Misete.
#[derive(Debug, Clone, PartialEq)]
pub enum ElementKind {
    Container,
    Button { label: String },
    Text { content: String },
}

/// Visual properties shared by UI elements.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ElementStyle {
    pub background: Option<Color>,
    pub foreground: Option<Color>,
    pub corner_radius: f32,
}

impl Default for ElementStyle {
    fn default() -> Self {
        Self {
            background: None,
            foreground: None,
            corner_radius: 0.0,
        }
    }
}

/// A single node in the Misete component tree.
#[derive(Debug, Clone, PartialEq)]
pub struct Element {
    id: ElementId,
    kind: ElementKind,
    style: ElementStyle,
    children: Vec<Element>,
}

impl Element {
    pub fn new(id: ElementId, kind: ElementKind) -> Self {
        Self {
            id,
            kind,
            style: ElementStyle::default(),
            children: Vec::new(),
        }
    }

    pub fn container(id: ElementId) -> Self {
        Self::new(id, ElementKind::Container)
    }

    pub fn button(id: ElementId, label: impl Into<String>) -> Self {
        Self::new(
            id,
            ElementKind::Button {
                label: label.into(),
            },
        )
    }

    pub fn text(id: ElementId, content: impl Into<String>) -> Self {
        Self::new(
            id,
            ElementKind::Text {
                content: content.into(),
            },
        )
    }

    pub fn id(&self) -> ElementId {
        self.id
    }

    pub fn kind(&self) -> &ElementKind {
        &self.kind
    }

    pub fn style(&self) -> ElementStyle {
        self.style
    }

    pub fn set_style(&mut self, style: ElementStyle) {
        self.style = style;
    }

    pub fn with_style(mut self, style: ElementStyle) -> Self {
        self.style = style;
        self
    }

    pub fn add_child(&mut self, child: Element) {
        self.children.push(child);
    }

    pub fn with_child(mut self, child: Element) -> Self {
        self.add_child(child);
        self
    }

    pub fn children(&self) -> &[Element] {
        &self.children
    }
}
