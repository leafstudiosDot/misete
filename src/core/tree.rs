use std::collections::HashSet;

use super::component::{Element, ElementId};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TreeError {
    DuplicateElementId(ElementId),
}

/// A retained-mode UI tree.
#[derive(Debug, Clone, PartialEq)]
pub struct UiTree {
    root: Element,
}

impl UiTree {
    pub fn new(root: Element) -> Result<Self, TreeError> {
        let mut ids = HashSet::new();

        Self::validate_ids(&root, &mut ids)?;

        Ok(Self { root })
    }

    fn validate_ids(element: &Element, ids: &mut HashSet<ElementId>) -> Result<(), TreeError> {
        if !ids.insert(element.id()) {
            return Err(TreeError::DuplicateElementId(element.id()));
        }

        for child in element.children() {
            Self::validate_ids(child, ids)?;
        }

        Ok(())
    }

    pub fn root(&self) -> &Element {
        &self.root
    }

    pub fn find(&self, id: ElementId) -> Option<&Element> {
        Self::find_element(&self.root, id)
    }

    fn find_element(element: &Element, id: ElementId) -> Option<&Element> {
        if element.id() == id {
            return Some(element);
        }

        for child in element.children() {
            if let Some(found) = Self::find_element(child, id) {
                return Some(found);
            }
        }

        None
    }

    pub fn element_count(&self) -> usize {
        Self::count_elements(&self.root)
    }

    fn count_elements(element: &Element) -> usize {
        1 + element
            .children()
            .iter()
            .map(Self::count_elements)
            .sum::<usize>()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_tree_and_counts_elements() {
        let root = Element::container(ElementId::new(1))
            .with_child(Element::text(ElementId::new(2), "Welcome"))
            .with_child(Element::button(ElementId::new(3), "Start"));

        let tree = UiTree::new(root).unwrap();

        assert_eq!(tree.element_count(), 3);
    }

    #[test]
    fn finds_element_by_id() {
        let root = Element::container(ElementId::new(1))
            .with_child(Element::button(ElementId::new(2), "Start"));

        let tree = UiTree::new(root).unwrap();

        assert!(tree.find(ElementId::new(2)).is_some());
        assert!(tree.find(ElementId::new(99)).is_none());
    }

    #[test]
    fn rejects_duplicate_ids() {
        let root = Element::container(ElementId::new(1))
            .with_child(Element::text(ElementId::new(2), "First"))
            .with_child(Element::text(ElementId::new(2), "Second"));

        assert!(matches!(
            UiTree::new(root),
            Err(TreeError::DuplicateElementId(_))
        ));
    }
}
