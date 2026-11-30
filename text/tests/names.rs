//! Step names (#84): a step can carry the name the app gives it, saved
//! and sent with the step, and read back from the history and for the
//! undo menu.

use mamre_text::{Changes, MapId, Step, Text, Value};

fn send(made: &Changes, to: &mut Text) {
    let got = to
        .receive(made.send.as_ref().expect("something to send"))
        .unwrap();
    assert!(got.reply.is_empty());
}

fn step(writer: &str, name: Option<&str>) -> Step {
    Step {
        writer: writer.into(),
        name: name.map(str::to_string),
    }
}

#[test]
fn a_named_step_is_named_on_every_replica() {
    let mut a = Text::new("ana");
    let mut b = Text::new("bo");
    a.begin_group_named("Add title");
    let one = a.insert(0, "Night").unwrap();
    let two = a
        .set(MapId::ROOT, "title", Value::Str("Night".into()))
        .unwrap();
    let end = a.end_group();
    let plain = a.insert(5, "!").unwrap();
    for made in [&one, &two, &end, &plain] {
        send(made, &mut b);
    }
    let want = [step("ana", Some("Add title")), step("ana", None)];
    assert_eq!(a.history(), want);
    assert_eq!(b.history(), want);
}

#[test]
fn the_undo_menu_says_what_it_would_undo() {
    let mut a = Text::new("ana");
    let _ = a.insert(0, "x").unwrap();
    a.begin_group_named("Add highlight");
    let _ = a.insert(1, "y").unwrap();
    let _ = a.end_group();
    assert_eq!(a.undo_name().as_deref(), Some("Add highlight"));
    assert_eq!(a.redo_name(), None);
    let _ = a.undo().unwrap();
    // The step before has no name; redo would bring back the named one.
    assert_eq!(a.undo_name(), None);
    assert_eq!(a.redo_name().as_deref(), Some("Add highlight"));
    let _ = a.redo().unwrap();
    assert_eq!(a.redo_name(), None);
    // The redo is a step of its own now; undoing it undoes the step again.
    assert!(a.undo().is_some());
    assert_eq!(a.to_string(), "x");
}

#[test]
fn a_name_is_set_once_and_an_empty_step_has_none() {
    let mut a = Text::new("ana");
    a.begin_group_named("First");
    a.name_step("Second");
    let _ = a.insert(0, "x").unwrap();
    let _ = a.end_group();
    a.begin_group_named("Nothing");
    let _ = a.end_group();
    let _ = a.insert(1, "y").unwrap();
    assert_eq!(
        a.history(),
        [step("ana", Some("Second")), step("ana", None)]
    );
}

#[test]
fn names_survive_a_file() {
    let mut a = Text::new("ana");
    a.begin_group_named("Write");
    let _ = a.insert(0, "words").unwrap();
    let _ = a.end_group();
    let mut file = Vec::new();
    a.save(&mut file);
    // A step named after the save goes in the next.
    a.begin_group_named("More");
    let _ = a.insert(5, "!").unwrap();
    let _ = a.end_group();
    a.save(&mut file);
    let b = Text::open("bo", &file).unwrap();
    assert_eq!(
        b.history(),
        [step("ana", Some("Write")), step("ana", Some("More"))]
    );
}

#[test]
#[should_panic(expected = "a step is named inside its group")]
fn a_step_is_named_inside_its_group() {
    Text::new("ana").name_step("Nope");
}

#[test]
fn a_lost_end_is_repaired_by_saying_hello() {
    let mut a = Text::new("ana");
    let mut b = Text::new("bo");
    a.begin_group_named("Typing");
    let one = a.insert(0, "ab").unwrap();
    send(&one, &mut b);
    // The end's message is lost: b has every event, but not that the
    // step ended, or its name.
    let _lost = a.end_group();
    assert_eq!(b.history(), []);
    // Hello brings it, though nothing's missing.
    let got = a.receive(&b.hello()).unwrap();
    for m in got.reply {
        let _ = b.receive(&m).unwrap();
    }
    assert_eq!(b.history(), [step("ana", Some("Typing"))]);
}
