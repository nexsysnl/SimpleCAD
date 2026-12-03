use super::*;
#[test]
fn native_clipboard_events_and_modifiers() {
    assert_eq!(action(&Event::Cut), Some(Action::Cut));
    assert_eq!(action(&Event::Copy), Some(Action::Copy));
    assert_eq!(
        action(&Event::Paste("abc".into())),
        Some(Action::Paste("abc".into()))
    );
    let key = |key, modifiers| Event::Key {
        key,
        modifiers,
        repeat: false,
        pressed: true,
        physical_key: None,
    };
    assert_eq!(
        action(&key(Key::Delete, Modifiers::NONE)),
        Some(Action::Delete)
    );
    assert_eq!(
        action(&key(Key::S, Modifiers::COMMAND | Modifiers::SHIFT)),
        Some(Action::SaveAs)
    );
    assert_eq!(
        action(&key(Key::ArrowUp, Modifiers::COMMAND | Modifiers::SHIFT)),
        Some(Action::Nudge(2, 10))
    );
    assert_eq!(action(&key(Key::Delete, Modifiers::ALT)), None);
}
#[test]
fn nested_clipboard_round_trip() {
    let mut e = Editor::default();
    e.nodes = serde_json::from_str(include_str!("../../voorbeelden/Blok met gat.scadje")).unwrap();
    e.selected.insert(0);
    let orig = e.nodes[0].clone();
    let payload = format!(
        "{CLIP}{}",
        serde_json::to_string(&e.selection_copy()).unwrap()
    );
    e.delete_selected();
    assert!(e.nodes.is_empty());
    e.paste_payload(&payload).unwrap();
    assert_eq!(e.nodes[0].shape, orig.shape);
    assert_eq!(
        e.nodes[0].pos,
        [orig.pos[0] + 2., orig.pos[1] + 2., orig.pos[2]]
    );
    assert_eq!(e.selected, BTreeSet::from([0]));
    let before = e.nodes.clone();
    e.paste_payload("ordinary text").unwrap();
    assert!(e.paste_payload(&format!("{CLIP}oops")).is_err());
    assert_eq!(e.nodes, before);
}
#[test]
fn nudge_moves_selection_as_one() {
    let mut e = Editor::default();
    e.add(Shape::Box([10.; 3]));
    e.add(Shape::Cylinder([5.; 3]));
    e.nodes[1].pos[0] = 998.;
    let ctx = egui::Context::default();
    e.execute(&ctx, Action::SelectAll).unwrap();
    e.execute(&ctx, Action::Nudge(0, 10)).unwrap();
    assert_eq!(e.nodes[0].pos[0], 2.);
    assert_eq!(e.nodes[1].pos[0], 1000.);
}
