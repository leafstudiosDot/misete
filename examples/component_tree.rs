use misete::core::{
    component::{Element, ElementId, ElementStyle},
    geometry::Color,
    tree::UiTree,
};

fn main() {
    let title = Element::text(ElementId::new(2), "Welcome to Misete");

    let button = Element::button(ElementId::new(3), "Get Started").with_style(ElementStyle {
        background: Some(Color::rgba(0.2, 0.7, 0.4, 1.0)),
        foreground: Some(Color::WHITE),
        corner_radius: 12.0,
    });

    let root = Element::container(ElementId::new(1))
        .with_child(title)
        .with_child(button);

    let tree = UiTree::new(root).expect("Invalid Misete UI tree");

    println!("Misete Framework");
    println!("Elements: {}", tree.element_count());

    print_element(tree.root(), 0);
}

fn print_element(element: &Element, depth: usize) {
    let indent = "  ".repeat(depth);

    println!(
        "{}{:?} (ID: {})",
        indent,
        element.kind(),
        element.id().get()
    );

    for child in element.children() {
        print_element(child, depth + 1);
    }
}
