//! Step names in chunks (#84): beside the step ends, in the extension.

use mamre_egg_walker::OpLog;

fn named() -> (OpLog<char>, Vec<u8>) {
    let mut log = OpLog::new();
    let a = log.agent("a");
    log.begin_group(a);
    log.name_step(a, "Add title");
    log.add_insert(a, &[], 0, "xy".chars());
    log.end_group(a);
    let mut bytes = Vec::new();
    log.encode_chunk(0..log.len(), &mut bytes);
    (log, bytes)
}

fn find(bytes: &[u8], what: &str) -> usize {
    bytes
        .windows(what.len())
        .position(|w| w == what.as_bytes())
        .expect("in the chunk")
}

#[test]
fn a_name_rides_beside_its_step_end() {
    let (log, bytes) = named();
    let at = find(&bytes, r#""labels":{"a":{"1":"Add title"}}"#);
    assert!(find(&bytes, r#""steps":{"a":[1]}"#) < at);
    let mut back = OpLog::<char>::new();
    back.decode_chunk(&bytes).unwrap();
    let a = back.agent("a");
    assert_eq!(back.step_name(a, 1), Some("Add title"));
    assert_eq!(back.step_history(), log.step_history());
    // And through pull.
    let mut pulled = OpLog::<char>::new();
    pulled.pull(&back);
    let a = pulled.agent("a");
    assert_eq!(pulled.step_name(a, 1), Some("Add title"));
}

#[test]
fn decoding_refuses_a_name_for_an_end_the_chunk_doesnt_carry() {
    let (_, mut bytes) = named();
    let at = find(&bytes, r#"{"1":"Add title"}"#);
    bytes[at + 2] = b'0'; // the name now says seq 0, which ends no step
    match OpLog::<char>::new().decode_chunk(&bytes) {
        Err(mamre::codec::DecodeError::Invalid(why)) => {
            assert_eq!(why, "a step's name for an end the chunk doesn't carry")
        }
        other => panic!("not refused: {:?}", other.map(|_| ())),
    }
}

#[test]
fn a_name_already_held_never_changes() {
    let (_, bytes) = named();
    let mut log = OpLog::<char>::new();
    log.decode_chunk(&bytes).unwrap();
    let mut other = bytes.clone();
    let at = find(&other, "Add title");
    other[at] = b'O'; // "Odd title": the same step, named otherwise
    log.decode_chunk(&other).unwrap();
    let a = log.agent("a");
    assert_eq!(log.step_name(a, 1), Some("Add title"));
}
