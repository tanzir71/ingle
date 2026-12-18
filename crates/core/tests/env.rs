use ingle_core::contracts::engine::Env;
use ingle_core::env::RealEnv;

#[test]
fn ids_are_32_hex_characters_and_differ() {
    let (a, b) = (RealEnv.new_id(), RealEnv.new_id());
    assert!(a.len() == 32 && a.chars().all(|c| c.is_ascii_hexdigit()));
    assert_ne!(a, b);
    assert!(RealEnv.now() > 1_700_000_000_000);
}
