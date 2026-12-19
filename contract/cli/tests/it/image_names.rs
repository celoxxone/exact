//! `lower-image-unnamed`: a picture with no text alternative, which a
//! blind person is told nothing of (WCAG 2.2 SC 1.1.1).

use crate::warnings::warned;

const UNNAMED: &str = "lower-image-unnamed";

/// One screen, its view's lines at 6 on, with an `Avatar` component.
fn screen(view: &str) -> String {
    let view: String = view.lines().map(|l| format!("      {l}\n")).collect();
    format!(
        "component App\n  state photo = \"assets/ada.png\"\n  action go\n    photo = \"x\"\n  view\n    column\n{view}component Avatar\n  view\n    image \"assets/ada.png\" width=40 height=40\n"
    )
}

#[test]
fn a_picture_with_no_alt_is_named_with_its_repair() {
    for view in [
        "image \"assets/ada.png\" width=40 height=40",
        "image photo width=40 height=40",
        "if photo == \"\"\n  text \"none\"\nelse\n  image photo",
    ] {
        let src = screen(view);
        let got = warned(&src);
        assert!(got.iter().any(|(id, _)| id == UNNAMED), "{view}: {got:?}");
    }
    let (_, warnings) = contract::compile_warned(&screen("image photo"));
    let w = warnings.iter().find(|w| w.id == UNNAMED).expect("warned");
    assert!(
        w.message.contains("has no `alt`") && w.message.contains("alt=\"\""),
        "{w:?}"
    );
    // A component used twice is one line, at its image.
    let twice: Vec<_> = warned(&screen("Avatar()\nAvatar()"))
        .into_iter()
        .filter(|(id, _)| id == UNNAMED)
        .collect();
    assert_eq!(twice, [(UNNAMED.to_string(), 11)]);
}

#[test]
fn a_named_hidden_decorative_or_symbol_image_is_not_named() {
    for view in [
        "image photo alt=\"Ada\"",
        // Decoration, said so.
        "image photo alt=\"\"",
        "image photo aria-hidden=true",
        "image photo aria-label=\"Ada\"",
        // A symbol's name is read; one in a button is the button's warning.
        "image \"symbol:add\"",
        // What names or hides the element covers its pictures.
        "button press=go aria-label=\"Ada's profile\"\n  image photo",
        "row role=\"img\" aria-label=\"Ada\"\n  image photo",
        "column aria-hidden=true\n  image photo",
        // A conditional source is the benefit of the doubt.
        "image (photo == \"\" ? \"symbol:person\" : photo)",
    ] {
        let got = warned(&screen(view));
        assert!(!got.iter().any(|(id, _)| id == UNNAMED), "{view}: {got:?}");
    }
}
